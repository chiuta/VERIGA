//! Coordonatorul verificării: coadă pe gazde, deduplicare, descoperire de linkuri,
//! ancore, fișiere orfane, retestarea linkurilor rupte.

use crate::check::{Outcome, Shared, Task, check};
use crate::config::Config;
use crate::extract::RawLink;
use crate::i18n::tr;
use crate::model::*;
use crate::trf;
use crate::urlutil::*;
use anyhow::{Context, Result, anyhow, bail};
use regex::Regex;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use tokio::sync::mpsc::UnboundedSender;
use tokio::task::JoinSet;
use url::Url;

/// Comenzi de control: oprire și pauză.
#[derive(Default)]
pub struct Control {
    cancel: AtomicBool,
    pause: AtomicBool,
}

impl Control {
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }
    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::SeqCst);
    }
    pub fn pause(&self) {
        self.pause.store(true, Ordering::SeqCst);
    }
    pub fn resume(&self) {
        self.pause.store(false, Ordering::SeqCst);
    }
    pub fn is_cancelled(&self) -> bool {
        self.cancel.load(Ordering::SeqCst)
    }
    pub fn is_paused(&self) -> bool {
        self.pause.load(Ordering::SeqCst)
    }
}

fn compile_list(label: &str, pats: &[String]) -> Result<Vec<Regex>> {
    pats.iter()
        .map(|p| {
            Regex::new(p).with_context(|| {
                trf!(
                    "expresie regulată invalidă în {label}: {p}",
                    "invalid regular expression in {label}: {p}"
                )
            })
        })
        .collect()
}

/// O verificare `integrity` cerută de o pagină pentru o subresursă.
struct SriPending {
    page: String,
    idx: usize,
    integrity: String,
    crossorigin: Option<String>,
    page_origin: String,
}

struct Coord {
    cfg: Arc<Config>,
    sh: Arc<Shared>,
    results: Vec<LinkResult>,
    index: HashMap<String, usize>,
    queues: HashMap<String, VecDeque<Task>>,
    order: VecDeque<String>,
    host_inflight: HashMap<String, usize>,
    inflight: usize,
    queued: usize,
    fragments: Vec<(String, String, Parent)>,
    anchors: HashMap<String, HashSet<String>>,
    ignored: usize,
    truncated: bool,
    pattern_hits: HashMap<String, usize>,
    excl: Vec<Regex>,
    nofollow: Vec<Regex>,
    only: Vec<Regex>,
    internal_hosts: HashSet<String>,
    file_roots: Vec<String>,
    dir_prefixes: Vec<(String, String)>,
    discover: bool,
    tx: Option<UnboundedSender<Event>>,
    started: Instant,
    done: usize,
    broken: usize,
    last_progress: Instant,
    start_urls: Vec<Url>,
    /// canonic -> scriere -> pagini în care apare
    /// ținte al căror `parse` a fost oprit doar din cauza lui nofollow
    nofollow_idx: HashSet<usize>,
    a11y: Vec<crate::a11y::A11yFinding>,
    warnings: Vec<String>,
    seo: Vec<crate::seo::SeoFinding>,
    mixed: Vec<crate::mixed::MixedFinding>,
    sri: Vec<crate::sri::SriFinding>,
    /// host:port -> (certificat observat, număr de legături verificate)
    cert_obs: std::collections::BTreeMap<String, (crate::check::CertObs, usize)>,
    sri_pending: Vec<SriPending>,
    sri_data: HashMap<usize, (Option<crate::sri::Digests>, Option<String>)>,
    https_subs: Vec<(String, Url, crate::extract::Sub)>,
    canon: Vec<(String, Url)>,
    alias_forms: HashMap<String, BTreeMap<String, BTreeSet<String>>>,
    alias_capped: bool,
}

/// Plafoane de memorie pentru urmărirea adreselor echivalente (`report_aliases`).
const MAX_ALIAS_KEYS: usize = 100_000;
const MAX_ALIAS_FORMS: usize = 10;
const MAX_ALIAS_PARENTS: usize = 20;

impl Coord {
    fn new(cfg: Arc<Config>, sh: Arc<Shared>, tx: Option<UnboundedSender<Event>>) -> Result<Self> {
        Ok(Self {
            excl: compile_list("--exclude", &cfg.exclude)?,
            nofollow: compile_list("--no-follow", &cfg.no_follow)?,
            only: compile_list("--only", &cfg.include_only)?,
            internal_hosts: cfg.internal_hosts.iter().map(|h| site_key(h)).collect(),
            cfg,
            sh,
            results: vec![],
            index: HashMap::new(),
            queues: HashMap::new(),
            order: VecDeque::new(),
            host_inflight: HashMap::new(),
            inflight: 0,
            queued: 0,
            fragments: vec![],
            anchors: HashMap::new(),
            ignored: 0,
            truncated: false,
            pattern_hits: HashMap::new(),
            file_roots: vec![],
            dir_prefixes: vec![],
            discover: true,
            tx,
            started: Instant::now(),
            done: 0,
            broken: 0,
            last_progress: Instant::now() - Duration::from_secs(1),
            start_urls: vec![],
            nofollow_idx: HashSet::new(),
            a11y: vec![],
            warnings: vec![],
            seo: vec![],
            mixed: vec![],
            sri: vec![],
            cert_obs: Default::default(),
            sri_pending: vec![],
            sri_data: HashMap::new(),
            https_subs: vec![],
            canon: vec![],
            alias_forms: HashMap::new(),
            alias_capped: false,
        })
    }

    fn emit(&self, ev: Event) {
        if let Some(tx) = &self.tx {
            let _ = tx.send(ev);
        }
    }

    fn emit_progress(&mut self, force: bool) {
        if !force && self.last_progress.elapsed() < Duration::from_millis(120) {
            return;
        }
        self.last_progress = Instant::now();
        self.emit(Event::Progress(Progress {
            checked: self.done,
            queued: self.queued,
            in_flight: self.inflight,
            broken: self.broken,
            elapsed_ms: self.started.elapsed().as_millis() as u64,
        }));
    }

    fn register_start(&mut self, u: &Url) {
        match u.scheme() {
            "file" => {
                let p = dir_prefix(u);
                if !self.file_roots.contains(&p) {
                    self.file_roots.push(p);
                }
            }
            _ => {
                if let Some(h) = u.host_str() {
                    self.internal_hosts.insert(site_key(h));
                    self.dir_prefixes.push((site_key(h), dir_prefix(u)));
                }
            }
        }
        self.start_urls.push(u.clone());
    }

    fn is_internal(&self, u: &Url) -> bool {
        match u.scheme() {
            "http" | "https" => u
                .host_str()
                .map(|h| self.internal_hosts.contains(&site_key(h)))
                .unwrap_or(false),
            "file" => self
                .file_roots
                .iter()
                .any(|r| u.path().starts_with(r.as_str())),
            _ => false,
        }
    }

    fn in_start_dir(&self, u: &Url) -> bool {
        if u.scheme() == "file" {
            return true;
        }
        let Some(h) = u.host_str() else { return false };
        let h = site_key(h);
        self.dir_prefixes
            .iter()
            .any(|(sh, p)| *sh == h && u.path().starts_with(p.as_str()))
    }

    /// Decide dacă un URL se verifică și dacă i se parcurge conținutul.
    fn plan(&self, url: &Url, kind: LinkKind, depth: u32) -> Option<(bool, bool)> {
        let cfg = &self.cfg;
        match url.scheme() {
            "http" | "https" | "file" => {}
            "ftp" => {
                if !cfg.check_ftp {
                    return None;
                }
            }
            "mailto" => {
                if !cfg.check_mailto {
                    return None;
                }
            }
            other => {
                if cfg.check_nonweb && crate::nonweb::handles(other) {
                    return Some((true, false));
                }
                // Scheme non-web legitime (tel:, javascript:, data:…) se ignoră;
                // orice altceva (htp:, hxxp:, scheme necunoscute) ajunge în raport.
                if crate::urlutil::NON_WEB_SCHEMES.contains(&other) {
                    return None;
                }
                return Some((true, false));
            }
        }
        let internal = self.is_internal(url);
        if !internal && !cfg.check_external && kind != LinkKind::Start {
            return None;
        }
        if !cfg.check_resources
            && !matches!(kind, LinkKind::Start | LinkKind::Page | LinkKind::Frame)
        {
            return None;
        }
        let key = url.as_str();
        let mut parse = internal && matches!(url.scheme(), "http" | "https" | "file");
        parse &= match kind {
            LinkKind::Start => true,
            LinkKind::Page | LinkKind::Frame => looks_like_html(url),
            LinkKind::Stylesheet => true,
            LinkKind::Feed => cfg.check_feeds,
            _ => false,
        };
        if parse && kind != LinkKind::Start {
            if let Some(m) = cfg.max_depth
                && depth > m
            {
                parse = false;
            }
            if self.nofollow.iter().any(|r| r.is_match(key)) {
                parse = false;
            }
            if !self.only.is_empty() && !self.only.iter().any(|r| r.is_match(key)) {
                parse = false;
            }
            if cfg.stay_in_dir && !self.in_start_dir(url) {
                parse = false;
            }
        }
        Some((internal, parse))
    }

    /// Euristică de capcană: segmente repetate (/a/b/a/b/a/b…) sau prea multe pagini
    /// cu același șablon de cale (/calendar/2026/10/N…).
    fn is_trap(&mut self, url: &Url) -> bool {
        let segs: Vec<&str> = url.path().split('/').filter(|s| !s.is_empty()).collect();
        let mut counts: HashMap<&str, usize> = HashMap::new();
        for s in &segs {
            let c = counts.entry(s).or_default();
            *c += 1;
            if *c > 3 {
                return true;
            }
        }
        let max = self.cfg.max_per_pattern;
        if max == 0 {
            return false;
        }
        let tpl = pattern_key(url);
        let n = self.pattern_hits.entry(tpl).or_default();
        *n += 1;
        *n > max
    }

    fn push_task(&mut self, t: Task) {
        let host = t.host.clone();
        if !self.queues.contains_key(&host) {
            self.order.push_back(host.clone());
        }
        self.queues.entry(host).or_default().push_back(t);
        self.queued += 1;
    }

    fn add_start(&mut self, mut url: Url) {
        if self.cfg.canonical_urls {
            crate::urlutil::canonicalize(&mut url);
        }
        let key = normalize(&url);
        if self.index.contains_key(&key) {
            return;
        }
        let (internal, parse) = self.plan(&url, LinkKind::Start, 0).unwrap_or((true, true));
        let idx = self.results.len();
        self.results
            .push(LinkResult::new(url.as_str(), LinkKind::Start, 0, internal));
        self.index.insert(key, idx);
        let host = host_key(&url);
        self.push_task(Task {
            url,
            kind: LinkKind::Start,
            depth: 0,
            parse,
            internal,
            idx,
            host,
            sri_origin: None,
        });
    }

    /// Unește tipurile de relație ale unei legături noi în rezultatul țintei.
    fn merge_rel(&mut self, idx: usize, rel: &[String]) {
        if self.cfg.report_rel {
            let r = &mut self.results[idx];
            for t in rel {
                if !r.rel.contains(t) {
                    r.rel.push(t.clone());
                }
            }
        }
        // ținta devine parcursă dacă o legătură fără nofollow o cere și încă nu a pornit
        if self.cfg.honor_nofollow
            && !rel.iter().any(|t| t == "nofollow")
            && self.nofollow_idx.remove(&idx)
        {
            for q in self.queues.values_mut() {
                if let Some(t) = q.iter_mut().find(|t| t.idx == idx) {
                    t.parse = true;
                }
            }
        }
    }

    fn add_parent(&mut self, idx: usize, p: Parent) {
        let r = &mut self.results[idx];
        if r.parents.len() < 100 && !r.parents.iter().any(|x| x.url == p.url && x.text == p.text) {
            r.parents.push(p);
        }
    }

    /// Subresurse https care redirecționează la http (cererea ajunge nesigură).
    fn check_mixed_redirects(&mut self) {
        let list = std::mem::take(&mut self.https_subs);
        for (page, target, sb) in list {
            let key = normalize(&target);
            let Some(&i) = self.index.get(&key) else {
                continue;
            };
            let Some(fin) = self.results[i]
                .final_url
                .as_deref()
                .and_then(|u| Url::parse(u).ok())
            else {
                continue;
            };
            if fin.scheme() != "http" || crate::mixed::potentially_trustworthy(&fin) {
                continue;
            }
            if let Some(category) = crate::mixed::category(sb) {
                self.mixed.push(crate::mixed::MixedFinding {
                    page,
                    target: key,
                    category,
                    note: Some(format!("redirecționează la {fin}")),
                });
            }
        }
    }

    /// Constatări pentru țintele canonice, pe baza rezultatelor verificării lor.
    fn check_canonicals(&mut self) {
        let list = std::mem::take(&mut self.canon);
        for (page, target) in list {
            let mut t = target.clone();
            t.set_fragment(None);
            if self.cfg.canonical_urls {
                crate::urlutil::canonicalize(&mut t);
            }
            let key = normalize(&t);
            if key == page {
                continue; // canonica spre pagina însăși este permisă
            }
            let Some(&i) = self.index.get(&key) else {
                continue;
            };
            if let Some(f) =
                crate::seo::canonical_target_finding(&page, &key, self.results[i].status, &self.cfg)
            {
                self.seo.push(f);
            }
        }
    }

    /// Reține o scriere a unei adrese (doar cu `report_aliases`); memoria este plafonată:
    /// cel mult `MAX_ALIAS_KEYS` adrese, `MAX_ALIAS_FORMS` scrieri pe adresă și
    /// `MAX_ALIAS_PARENTS` pagini pe scriere.
    fn note_alias(&mut self, written: &str, url: &Url, parent: &Parent) {
        if written.is_empty() || !matches!(url.scheme(), "http" | "https") {
            return;
        }
        let mut k = url.clone();
        k.set_fragment(None);
        // cheia echivalentă indiferent de opțiunea de canonizare a cererilor
        crate::urlutil::canonicalize(&mut k);
        let key = k.to_string();
        let form = crate::urlutil::written_without_fragment(written);
        let forms = match self.alias_forms.get_mut(&key) {
            Some(f) => f,
            None => {
                if self.alias_forms.len() >= MAX_ALIAS_KEYS {
                    if !self.alias_capped {
                        self.alias_capped = true;
                        self.warnings.push(format!(
                            "adrese echivalente: urmărite doar primele {MAX_ALIAS_KEYS} adrese"
                        ));
                    }
                    return;
                }
                self.alias_forms.entry(key).or_default()
            }
        };
        if let Some(ps) = forms.get_mut(&form) {
            if ps.len() < MAX_ALIAS_PARENTS {
                ps.insert(parent.url.clone());
            }
        } else if forms.len() < MAX_ALIAS_FORMS {
            forms.entry(form).or_default().insert(parent.url.clone());
        }
    }

    /// Grupurile cu cel puțin două scrieri distincte ale aceleiași adrese.
    fn alias_groups(&self) -> Vec<AliasGroup> {
        let mut v: Vec<AliasGroup> = self
            .alias_forms
            .iter()
            .filter(|(_, forms)| forms.len() >= 2)
            .map(|(k, forms)| AliasGroup {
                canonical: k.clone(),
                forms: forms
                    .iter()
                    .map(|(w, ps)| AliasForm {
                        written: w.clone(),
                        parents: ps.iter().cloned().collect(),
                    })
                    .collect(),
            })
            .collect();
        v.sort_by(|a, b| a.canonical.cmp(&b.canonical));
        v
    }

    fn add_link(&mut self, l: RawLink, parent: &Parent, parent_depth: u32) {
        let mut url = l.url;
        if self.cfg.canonical_urls {
            crate::urlutil::canonicalize(&mut url);
        }
        if self.cfg.report_aliases {
            self.note_alias(&l.written, &url, parent);
        }
        let frag = url.fragment().map(|f| f.to_string());
        url.set_fragment(None);
        let key = url.to_string();

        if let Some(f) = frag
            && self.cfg.check_fragments
            && !f.is_empty()
            && matches!(url.scheme(), "http" | "https" | "file")
            && matches!(l.kind, LinkKind::Page | LinkKind::Frame)
        {
            let p = Parent {
                url: parent.url.clone(),
                text: l.text.clone(),
                kind: l.kind,
            };
            self.fragments.push((key.clone(), f, p));
        }
        if key == parent.url {
            return; // auto-referință (ancoră în aceeași pagină)
        }
        let p = Parent {
            url: parent.url.clone(),
            text: l.text.clone(),
            kind: l.kind,
        };
        if self.excl.iter().any(|r| r.is_match(&key)) {
            self.ignored += 1;
            return;
        }
        if let Some(&i) = self.index.get(&key) {
            self.add_parent(i, p);
            self.merge_rel(i, &l.rel);
            self.note_sri(
                i,
                &url,
                l.integrity.as_ref(),
                l.crossorigin.as_ref(),
                parent,
                true,
            );
            return;
        }
        let depth = parent_depth + 1;
        if url.scheme() == "file" && !parent.url.starts_with("file:") {
            // O pagină la distanță nu are voie să ne facă să citim fișiere locale:
            // linkul se raportează, dar nu se deschide.
            if self.results.len() >= self.cfg.max_urls {
                self.truncated = true;
                return;
            }
            let idx = self.results.len();
            let mut r = LinkResult::new(&key, l.kind, depth, false);
            r.status = Status::Skipped;
            r.message = tr(
                "link file: într-o pagină la distanță — fișierul local nu se citește",
                "file link inside a remote page — the local file is not read",
            )
            .into();
            r.parents.push(p);
            self.emit(Event::Checked(Box::new(r.clone())));
            self.results.push(r);
            self.index.insert(key, idx);
            return;
        }
        let Some((internal, mut parse)) = self.plan(&url, l.kind, depth) else {
            return;
        };
        if parse && self.is_trap(&url) {
            // linkul se verifică, dar nu se mai parcurge; verificarea e marcată incompletă
            parse = false;
            self.truncated = true;
        }
        if self.results.len() >= self.cfg.max_urls {
            self.truncated = true;
            return;
        }
        let idx = self.results.len();
        let mut r = LinkResult::new(&key, l.kind, depth, internal);
        r.parents.push(p);
        if self.cfg.report_rel {
            r.rel = l.rel.clone();
        }
        if self.cfg.honor_nofollow && parse && l.rel.iter().any(|t| t == "nofollow") {
            parse = false;
            self.nofollow_idx.insert(idx);
        }
        self.results.push(r);
        self.index.insert(key, idx);
        let host = host_key(&url);
        let sri_origin = self.note_sri(
            idx,
            &url,
            l.integrity.as_ref(),
            l.crossorigin.as_ref(),
            parent,
            false,
        );
        self.push_task(Task {
            url,
            kind: l.kind,
            depth,
            parse,
            internal,
            idx,
            host,
            sri_origin,
        });
    }

    /// Înregistrează o verificare `integrity` cerută de `l`; întoarce originea paginii dacă
    /// resursa trebuie descărcată și rezumată. Pentru o țintă deja în coadă, cererea se adaugă
    /// sarcinii existente (`queued`).
    fn note_sri(
        &mut self,
        idx: usize,
        url: &Url,
        integrity: Option<&String>,
        crossorigin: Option<&String>,
        parent: &Parent,
        queued: bool,
    ) -> Option<String> {
        let integrity = integrity?;
        if !self.cfg.check_sri || !matches!(url.scheme(), "http" | "https") {
            return None;
        }
        let origin = Url::parse(&parent.url)
            .map(|u| u.origin().ascii_serialization())
            .unwrap_or_else(|_| "null".into());
        self.sri_pending.push(SriPending {
            page: parent.url.clone(),
            idx,
            integrity: integrity.clone(),
            crossorigin: crossorigin.cloned(),
            page_origin: origin.clone(),
        });
        if queued {
            for q in self.queues.values_mut() {
                if let Some(t) = q.iter_mut().find(|t| t.idx == idx)
                    && t.sri_origin.is_none()
                {
                    t.sri_origin = Some(origin.clone());
                }
            }
        }
        Some(origin)
    }

    /// Verdictele `integrity`, pe baza rezumatelor și a antetelor CORS ale țintelor.
    fn check_sri(&mut self) {
        use crate::sri::{Metadata, SriFinding, SriVerdict, matches, parse_metadata};
        let list = std::mem::take(&mut self.sri_pending);
        for p in list {
            let target = self.results[p.idx].url.clone();
            let mk = |verdict| SriFinding {
                page: p.page.clone(),
                target: target.clone(),
                verdict,
            };
            let entries = match parse_metadata(&p.integrity) {
                Err(_) => {
                    self.sri.push(mk(SriVerdict::InvalidSyntax));
                    continue;
                }
                Ok(Metadata::Empty) => continue,
                Ok(Metadata::NoAlgorithm) => {
                    self.sri.push(mk(SriVerdict::NoAlgorithm));
                    continue;
                }
                Ok(Metadata::Entries(e)) => e,
            };
            // mai întâi eroarea de descărcare (raportată deja ca legătură ruptă)
            if self.results[p.idx].status.is_broken(&self.cfg) {
                continue;
            }
            let cross = Url::parse(&target)
                .map(|u| u.origin().ascii_serialization() != p.page_origin)
                .unwrap_or(true);
            let fetched = self.sri_data.get(&p.idx);
            if cross {
                let acao = fetched.and_then(|f| f.1.as_deref());
                let creds = p.crossorigin.as_deref() == Some("use-credentials");
                let allowed = p.crossorigin.is_some()
                    && match acao {
                        Some("*") => !creds,
                        Some(o) => o == p.page_origin,
                        None => false,
                    };
                if !allowed {
                    self.sri.push(mk(SriVerdict::NoCors));
                    continue;
                }
            }
            let v = match fetched.and_then(|f| f.0.as_ref()) {
                None => SriVerdict::NotVerified,
                Some(d) if matches(&entries, d) => SriVerdict::Match,
                Some(_) => SriVerdict::Mismatch,
            };
            self.sri.push(mk(v));
        }
    }

    fn add_bad(&mut self, raw: String, kind: LinkKind, msg: String, parent: &Parent, depth: u32) {
        let key = format!("invalid:{raw}");
        let p = Parent {
            url: parent.url.clone(),
            text: String::new(),
            kind,
        };
        if let Some(&i) = self.index.get(&key) {
            self.add_parent(i, p);
            return;
        }
        let idx = self.results.len();
        let mut r = LinkResult::new(&raw, kind, depth + 1, true);
        r.status = Status::InvalidUrl;
        r.message = msg;
        r.parents.push(p);
        self.broken += 1;
        self.emit(Event::Checked(Box::new(r.clone())));
        self.results.push(r);
        self.index.insert(key, idx);
    }

    fn next_task(&mut self) -> Option<Task> {
        let n = self.order.len();
        let limit = self.cfg.per_host.max(1);
        for _ in 0..n {
            let host = self.order.pop_front()?;
            let inflight = *self.host_inflight.get(&host).unwrap_or(&0);
            match self.queues.get_mut(&host) {
                Some(q) if !q.is_empty() => {
                    if inflight < limit {
                        let t = q.pop_front().unwrap();
                        if q.is_empty() {
                            self.queues.remove(&host);
                        } else {
                            self.order.push_back(host.clone());
                        }
                        *self.host_inflight.entry(host).or_insert(0) += 1;
                        self.queued -= 1;
                        return Some(t);
                    } else {
                        self.order.push_back(host);
                    }
                }
                _ => {
                    self.queues.remove(&host);
                }
            }
        }
        None
    }

    fn handle(&mut self, o: Outcome) {
        self.inflight = self.inflight.saturating_sub(1);
        if let Some(c) = self.host_inflight.get_mut(&o.host) {
            *c = c.saturating_sub(1);
        }
        let idx = o.idx;
        let mut res = o.result;
        res.parents = std::mem::take(&mut self.results[idx].parents);
        res.rel = std::mem::take(&mut self.results[idx].rel);
        if let Some(a) = o.anchors {
            if let Some(f) = res.final_url.as_ref().and_then(|u| Url::parse(u).ok()) {
                self.anchors.insert(normalize(&f), a.clone());
            }
            if let Ok(u) = Url::parse(&res.url) {
                self.anchors.insert(normalize(&u), a);
            }
        }
        self.a11y.extend(o.a11y);
        self.warnings.extend(o.warnings);
        self.seo.extend(o.seo);
        self.mixed.extend(o.mixed);
        self.sri.extend(o.sri);
        for c in o.certs {
            let e = self
                .cert_obs
                .entry(c.host_port.clone())
                .or_insert((c.clone(), 0));
            e.1 += 1;
            if e.0.der.is_none() {
                e.0.der = c.der;
            }
        }
        if o.digests.is_some() || o.acao.is_some() {
            self.sri_data.insert(idx, (o.digests, o.acao));
        }
        for (u, sb) in o.https_subs {
            self.https_subs.push((res.url.clone(), u, sb));
        }
        for c in o.canon {
            self.canon.push((res.url.clone(), c));
        }
        self.done += 1;
        if res.status.is_broken(&self.cfg) {
            self.broken += 1;
        }
        self.emit(Event::Checked(Box::new(res.clone())));
        let depth = res.depth;
        let parent = Parent {
            url: res.url.clone(),
            text: String::new(),
            kind: res.kind,
        };
        self.results[idx] = res;
        if self.discover {
            for l in o.links {
                self.add_link(l, &parent, depth);
            }
            for (raw, kind, msg) in o.bad {
                self.add_bad(raw, kind, msg, &parent, depth);
            }
        }
        self.emit_progress(false);
    }

    async fn drive(&mut self, ctl: &Control) -> bool {
        let mut set: JoinSet<Outcome> = JoinSet::new();
        loop {
            if ctl.is_cancelled() {
                set.abort_all();
                while set.join_next().await.is_some() {}
                return true;
            }
            if !ctl.is_paused() {
                while self.inflight < self.cfg.threads.max(1) {
                    match self.next_task() {
                        Some(t) => {
                            self.inflight += 1;
                            set.spawn(check(self.sh.clone(), t));
                        }
                        None => break,
                    }
                }
            }
            if self.inflight == 0 && self.queued == 0 {
                return false;
            }
            tokio::select! {
                r = set.join_next(), if !set.is_empty() => {
                    match r {
                        Some(Ok(o)) => self.handle(o),
                        Some(Err(_)) => { self.inflight = self.inflight.saturating_sub(1); }
                        None => {}
                    }
                }
                _ = tokio::time::sleep(Duration::from_millis(80)) => {
                    self.emit_progress(false);
                }
            }
        }
    }

    async fn seed_sitemaps(&mut self) {
        let token = self.cfg.robots_token();
        let mut origins: HashSet<String> = HashSet::new();
        let roots = self.start_urls.clone();
        for u in roots {
            if !matches!(u.scheme(), "http" | "https") {
                continue;
            }
            let origin = format!(
                "{}://{}",
                u.scheme(),
                host_key(&u)
                    .trim_end_matches(":443")
                    .trim_end_matches(":80")
            );
            if !origins.insert(origin.clone()) || self.sh.is_private_target(&u).await {
                continue;
            }
            let rules = self.sh.robots.get(&self.sh.client, &u, &token).await;
            let mut sms = rules.sitemaps.clone();
            if sms.is_empty() {
                sms.push(format!("{origin}/sitemap.xml"));
            }
            let mut stack: Vec<(String, u32)> = sms.into_iter().map(|s| (s, 0)).collect();
            let mut visited = crate::sitemap::Visited::default();
            let mut fetched = 0;
            while let Some((sm, d)) = stack.pop() {
                if fetched >= 20 {
                    break;
                }
                if !visited.first_time(&sm) {
                    continue;
                }
                fetched += 1;
                let Ok(sm_url) = Url::parse(&sm) else {
                    continue;
                };
                if !matches!(sm_url.scheme(), "http" | "https")
                    || self.sh.is_private_target(&sm_url).await
                {
                    continue;
                }
                let Ok(mut resp) = self.sh.client.get(sm_url).send().await else {
                    continue;
                };
                if !resp.status().is_success() {
                    continue;
                }
                // octeții (eventual gzip) se citesc până la plafonul hărților de site
                let cap = self
                    .cfg
                    .max_body_bytes
                    .max(crate::sitemap::MAX_DECOMPRESSED);
                let mut buf: Vec<u8> = Vec::new();
                while let Ok(Some(c)) = resp.chunk().await {
                    buf.extend_from_slice(&c);
                    if buf.len() >= cap {
                        buf.truncate(cap);
                        break;
                    }
                }
                let parsed = match crate::sitemap::parse(&buf) {
                    Ok(p) => p,
                    Err(e) => {
                        self.emit(Event::Phase(format!("sitemap {sm}: {e}")));
                        continue;
                    }
                };
                if parsed.truncated {
                    self.emit(Event::Phase(format!(
                        "sitemap {sm}: peste {} adrese, citite doar primele",
                        crate::sitemap::MAX_LOCS
                    )));
                }
                let parent = Parent {
                    url: sm.clone(),
                    text: "sitemap".into(),
                    kind: LinkKind::Sitemap,
                };
                for l in parsed.locs {
                    if parsed.is_index {
                        if d < crate::sitemap::MAX_INDEX_DEPTH {
                            stack.push((l, d + 1));
                        }
                    } else if let Ok(url) = Url::parse(&l) {
                        self.add_link(
                            RawLink {
                                url,
                                kind: LinkKind::Page,
                                text: String::new(),
                                written: l.clone(),
                                rel: vec![],
                                sub: crate::extract::Sub::None,
                                integrity: None,
                                crossorigin: None,
                            },
                            &parent,
                            0,
                        );
                    }
                }
            }
        }
    }

    fn check_fragments(&mut self) {
        let frs = std::mem::take(&mut self.fragments);
        for (page, frag, parent) in frs {
            // directivă de text (#:~:text=…) și rute SPA (#!/…, #/…) nu sunt ancore HTML
            let frag = frag.split(":~:").next().unwrap_or("").to_string();
            if frag.is_empty()
                || frag.eq_ignore_ascii_case("top")
                || frag.starts_with('!')
                || frag.starts_with('/')
            {
                continue;
            }
            let Some(set) = self.anchors.get(&page) else {
                continue;
            };
            let decoded = percent_encoding::percent_decode_str(&frag)
                .decode_utf8_lossy()
                .to_string();
            if set.contains(&frag) || set.contains(&decoded) {
                continue;
            }
            let full = format!("{page}#{frag}");
            let key = format!("frag:{full}");
            if let Some(&i) = self.index.get(&key) {
                self.add_parent(i, parent);
                continue;
            }
            let depth = self
                .index
                .get(&page)
                .map(|&i| self.results[i].depth)
                .unwrap_or(1);
            let mut r = LinkResult::new(&full, LinkKind::Anchor, depth, true);
            r.status = Status::FragmentMissing;
            r.message = trf!(
                "ancora #{decoded} nu există în pagina țintă",
                "anchor #{decoded} does not exist on the target page"
            );
            r.parents.push(parent);
            let idx = self.results.len();
            self.broken += 1;
            self.emit(Event::Checked(Box::new(r.clone())));
            self.results.push(r);
            self.index.insert(key, idx);
        }
    }

    fn find_orphans(&mut self) -> Result<()> {
        let Some(oc) = self.cfg.orphan.clone() else {
            return Ok(());
        };
        if oc.dir.as_os_str().is_empty() {
            return Ok(());
        }
        let dir = std::fs::canonicalize(&oc.dir)
            .with_context(|| format!("director orfani inexistent: {}", oc.dir.display()))?;
        let dir_str = dir.to_string_lossy().to_string();
        let dir = std::path::PathBuf::from(dir_str.trim_start_matches(r"\\?\"));
        let base: Url = match &oc.base_url {
            Some(b) => {
                let mut u = parse_start(b)
                    .or_else(|_| Url::parse(b))
                    .map_err(|e| anyhow!("{e}"))?;
                if !u.path().ends_with('/') {
                    let p = format!("{}/", u.path());
                    u.set_path(&p);
                }
                u.set_query(None);
                u.set_fragment(None);
                u
            }
            None => {
                let first = self
                    .start_urls
                    .first()
                    .ok_or_else(|| anyhow!(tr("fără URL de start", "no start URL")))?;
                if first.scheme() == "file" {
                    Url::from_directory_path(&dir).map_err(|_| anyhow!("director invalid"))?
                } else {
                    let mut u = first.clone();
                    let p = dir_prefix(first);
                    u.set_path(&p);
                    u.set_query(None);
                    u.set_fragment(None);
                    u
                }
            }
        };
        let ignore = compile_list("orphan.ignore", &oc.ignore)?;

        let mut seen: HashSet<String> = HashSet::new();
        for r in &self.results {
            if let Ok(u) = Url::parse(&r.url) {
                let mut n = u.clone();
                n.set_fragment(None);
                seen.insert(n.to_string());
                n.set_query(None);
                seen.insert(n.to_string());
            }
            if let Some(f) = r.final_url.as_ref().and_then(|f| Url::parse(f).ok()) {
                let mut n = f;
                n.set_fragment(None);
                n.set_query(None);
                seen.insert(n.to_string());
            }
        }

        const SET: &percent_encoding::AsciiSet = &percent_encoding::NON_ALPHANUMERIC
            .remove(b'/')
            .remove(b'-')
            .remove(b'_')
            .remove(b'.')
            .remove(b'~');
        let mut found = vec![];
        for entry in walkdir::WalkDir::new(&dir)
            .follow_links(false)
            .into_iter()
            .flatten()
        {
            if !entry.file_type().is_file() {
                continue;
            }
            let Ok(rel) = entry.path().strip_prefix(&dir) else {
                continue;
            };
            let rel_s = rel
                .components()
                .map(|c| c.as_os_str().to_string_lossy().to_string())
                .collect::<Vec<_>>()
                .join("/");
            if ignore.iter().any(|r| r.is_match(&rel_s)) {
                continue;
            }
            let enc = percent_encoding::utf8_percent_encode(&rel_s, SET).to_string();
            let Ok(cand) = base.join(&enc) else { continue };
            let mut ok = seen.contains(cand.as_str());
            let name = rel
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            if !ok
                && is_index_name(&name)
                && let Ok(d) = cand.join("./")
            {
                ok = seen.contains(d.as_str());
            }
            if !ok {
                found.push((cand, entry.path().to_path_buf()));
            }
        }
        found.sort_by(|a, b| a.0.as_str().cmp(b.0.as_str()));
        for (cand, path) in found {
            let mut r = LinkResult::new(cand.as_str(), LinkKind::File, 0, true);
            r.status = Status::Orphan;
            r.message = path.display().to_string();
            r.size = std::fs::metadata(&path).ok().map(|m| m.len());
            r.content_type = mime_guess::from_path(&path)
                .first()
                .map(|m| m.essence_str().to_string());
            self.emit(Event::Checked(Box::new(r.clone())));
            self.results.push(r);
        }
        Ok(())
    }

    fn mark_unchecked(&mut self) {
        for r in &mut self.results {
            if r.status == Status::Pending {
                r.status = Status::Skipped;
                r.message = tr(
                    "neverificat (oprit înainte de finalizare)",
                    "unchecked (stopped before completion)",
                )
                .into();
            }
        }
    }
}

fn now_rfc3339() -> String {
    crate::clock::now_rfc3339_utc()
}

/// Rulează o verificare completă.
pub async fn run(
    cfg: Config,
    ctl: Arc<Control>,
    tx: Option<UnboundedSender<Event>>,
) -> Result<Session> {
    if cfg.start.is_empty() {
        bail!(tr(
            "nu a fost indicat niciun URL, fișier sau director de start",
            "no start URL, file or directory was given"
        ));
    }
    let cfg = Arc::new(cfg);
    let sh = Arc::new(Shared::new(cfg.clone())?);
    let mut co = Coord::new(cfg.clone(), sh, tx)?;
    let started = now_rfc3339();
    co.emit(Event::Started);

    let mut roots = vec![];
    for s in &cfg.start {
        let u = parse_start(s)?;
        co.register_start(&u);
        roots.push(u);
    }
    for u in roots {
        co.add_start(u);
    }
    if cfg.seed_sitemaps {
        co.emit(Event::Phase("sitemap".into()));
        co.seed_sitemaps().await;
    }
    co.emit(Event::Phase("verificare".into()));
    let cancelled = co.drive(&ctl).await;
    co.emit_progress(true);

    if !cancelled {
        co.emit(Event::Phase(
            tr("ancore și orfani", "anchors and orphans").into(),
        ));
        if cfg.check_fragments {
            co.check_fragments();
        }
        co.find_orphans()?;
    }
    co.mark_unchecked();
    co.emit(Event::Finished);

    let aliases = co.alias_groups();
    let mut certs: Vec<crate::cert::CertFinding> = vec![];
    if cfg.check_cert_expiry {
        let now = crate::clock::now_unix_secs();
        for (hp, (obs, n)) in &co.cert_obs {
            certs.extend(crate::cert::findings_for(
                hp,
                &obs.host,
                obs.der.as_deref(),
                now,
                cfg.cert_warn_days,
                *n,
            ));
        }
        certs.sort();
    }
    co.check_sri();
    let mut sri = std::mem::take(&mut co.sri);
    sri.sort();
    sri.dedup();
    co.check_canonicals();
    co.check_mixed_redirects();
    let mut mixed = std::mem::take(&mut co.mixed);
    mixed.sort();
    mixed.dedup();
    let mut seo = std::mem::take(&mut co.seo);
    seo.sort();
    seo.dedup();
    let warnings = std::mem::take(&mut co.warnings);
    let mut a11y = std::mem::take(&mut co.a11y);
    a11y.sort();
    let mut config = (*cfg).clone();
    config.basic_auth = None;
    Ok(Session {
        version: 1,
        tool: "veriga".into(),
        started,
        finished: now_rfc3339(),
        config,
        results: co.results,
        ignored: co.ignored,
        truncated: co.truncated,
        cancelled,
        aliases,
        a11y,
        warnings,
        seo,
        mixed,
        sri,
        certs,
    })
}

/// Reverifică doar linkurile rupte dintr-o sesiune salvată.
pub async fn recheck(
    session: Session,
    ctl: Arc<Control>,
    tx: Option<UnboundedSender<Event>>,
) -> Result<Session> {
    let cfg = Arc::new(session.config.clone());
    let sh = Arc::new(Shared::new(cfg.clone())?);
    let mut co = Coord::new(cfg.clone(), sh, tx)?;
    co.discover = false;
    co.emit(Event::Started);
    co.results = session.results;
    for (i, r) in co.results.iter().enumerate() {
        co.index.insert(r.url.clone(), i);
    }
    for s in &cfg.start {
        if let Ok(u) = parse_start(s) {
            co.register_start(&u);
        }
    }
    let todo: Vec<usize> = co
        .results
        .iter()
        .enumerate()
        .filter(|(_, r)| {
            r.status.is_broken(&cfg)
                && !matches!(r.kind, LinkKind::Anchor | LinkKind::File)
                && Url::parse(&r.url).is_ok()
        })
        .map(|(i, _)| i)
        .collect();
    for i in todo {
        let url = Url::parse(&co.results[i].url)?;
        let internal = co.is_internal(&url);
        let kind = co.results[i].kind;
        let depth = co.results[i].depth;
        co.results[i].status = Status::Pending;
        let host = host_key(&url);
        co.push_task(Task {
            url,
            kind,
            depth,
            parse: false,
            internal,
            idx: i,
            host,
            sri_origin: None,
        });
    }
    let started = session.started;
    let cancelled = co.drive(&ctl).await;
    co.emit_progress(true);
    co.mark_unchecked();
    co.emit(Event::Finished);
    Ok(Session {
        version: 1,
        tool: "veriga".into(),
        started,
        finished: now_rfc3339(),
        config: session.config,
        results: co.results,
        ignored: session.ignored,
        truncated: session.truncated,
        cancelled,
        aliases: session.aliases,
        a11y: session.a11y,
        warnings: session.warnings,
        seo: session.seo,
        mixed: session.mixed,
        sri: session.sri,
        certs: session.certs,
    })
}

/// Șablonul de cale al unui URL: gazdă + cale cu secvențele de cifre înlocuite cu „N”
/// și numele parametrilor de interogare (fără valori).
fn pattern_key(u: &Url) -> String {
    let mut out = String::with_capacity(64);
    out.push_str(u.host_str().unwrap_or(""));
    let mut in_digits = false;
    for ch in u.path().chars() {
        if ch.is_ascii_digit() {
            if !in_digits {
                out.push('N');
            }
            in_digits = true;
        } else {
            in_digits = false;
            out.push(ch);
        }
    }
    let mut keys: Vec<String> = u.query_pairs().map(|(k, _)| k.into_owned()).collect();
    keys.sort();
    keys.dedup();
    if !keys.is_empty() {
        out.push('?');
        out.push_str(&keys.join("&"));
    }
    out
}
