//! Verificarea unui singur URL: HTTP(S), fișier local, FTP, mailto.

use crate::config::Config;
use crate::extract::{RawLink, extract_css, extract_html_opts};
use crate::i18n::tr;
use crate::model::*;
use crate::robots::RobotsCache;
use crate::trf;
use crate::urlutil::{is_html_ext, looks_like_html};
use futures::FutureExt;
use regex::Regex;
use reqwest::Method;
use reqwest::header::{CONTENT_LENGTH, CONTENT_TYPE, LAST_MODIFIED, LOCATION, RETRY_AFTER};
use std::collections::{HashMap, HashSet};
use std::panic::AssertUnwindSafe;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::sync::Mutex;
use url::Url;

pub struct Task {
    pub url: Url,
    pub kind: LinkKind,
    pub depth: u32,
    pub parse: bool,
    pub internal: bool,
    pub idx: usize,
    pub host: String,
    /// Originea paginii care a cerut verificarea `integrity`: resursa se descarcă integral și se rezumă.
    pub sri_origin: Option<String>,
}

pub struct Outcome {
    pub idx: usize,
    pub host: String,
    pub result: LinkResult,
    pub links: Vec<RawLink>,
    pub bad: Vec<(String, LinkKind, String)>,
    pub anchors: Option<HashSet<String>>,
    /// Constatări de accesibilitate ale numelor de legături din pagină.
    pub a11y: Vec<crate::a11y::A11yFinding>,
    /// Avertismente de sintaxă (de pildă antetul `Link`).
    pub warnings: Vec<String>,
    /// Constatări canonice/hreflang ale paginii.
    pub seo: Vec<crate::seo::SeoFinding>,
    /// Adresele canonice ale paginii (verificate la sfârșit față de rezultatele țintelor).
    pub canon: Vec<Url>,
    /// Conținut mixt găsit pe pagină.
    pub mixed: Vec<crate::mixed::MixedFinding>,
    /// Rezumatele SHA-2 ale corpului (dacă s-au cerut) și antetul `Access-Control-Allow-Origin`.
    pub digests: Option<crate::sri::Digests>,
    pub acao: Option<String>,
    /// Note `integrity` pe elemente la care atributul nu se aplică.
    pub sri: Vec<crate::sri::SriFinding>,
    /// Subresurse https de pe o pagină https (verificate la sfârșit pentru redirecționări la http).
    pub https_subs: Vec<(Url, crate::extract::Sub)>,
    /// Certificatele frunză văzute la verificarea acestei legături.
    pub certs: Vec<CertObs>,
}

/// Pauză minimă între cererile către aceeași gazdă.
#[derive(Default)]
pub struct HostGate {
    next: Mutex<HashMap<String, tokio::time::Instant>>,
}

impl HostGate {
    pub async fn wait(&self, host: &str, delay: Duration) {
        if delay.is_zero() {
            return;
        }
        let at = {
            let mut m = self.next.lock().await;
            let now = tokio::time::Instant::now();
            let at = match m.get(host) {
                Some(t) if *t > now => *t,
                _ => now,
            };
            m.insert(host.to_string(), at + delay);
            at
        };
        tokio::time::sleep_until(at).await;
    }
}

pub struct Shared {
    pub cfg: Arc<Config>,
    pub client: reqwest::Client,
    pub robots: RobotsCache,
    pub gate: HostGate,
    file_roots: Vec<PathBuf>,
    /// Anti-SSRF activ (start public + `block_private`).
    pub block_private: bool,
    /// Proxy cu rezolvare DNS la distanță (`socks5h://`): nu rezolvăm local, ca să nu scurgem DNS.
    remote_dns: bool,
    /// Gazdele private date explicit ca punct de start: singurele adrese private permise.
    start_hosts: HashSet<String>,
    priv_cache: std::sync::Mutex<HashMap<String, bool>>,
    dir_cache: std::sync::Mutex<HashMap<PathBuf, Arc<HashSet<String>>>>,
}

impl Shared {
    /// Adresa țintă este privată? (rezultat cache-uit per gazdă)
    pub async fn is_private_target(&self, u: &Url) -> bool {
        if !self.block_private {
            return false;
        }
        let Some(h) = u.host_str() else { return false };
        let key = h.to_ascii_lowercase();
        if self.start_hosts.contains(&key) {
            return false;
        }
        if let Some(v) = self.priv_cache.lock().unwrap().get(&key) {
            return *v;
        }
        let v = if self.remote_dns {
            crate::netguard::host_is_private_syntactic(h)
        } else {
            crate::netguard::host_is_private(h, u.port_or_known_default().unwrap_or(80)).await
        };
        self.priv_cache.lock().unwrap().insert(key, v);
        v
    }

    pub fn new(cfg: Arc<Config>) -> anyhow::Result<Self> {
        let mut b = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .user_agent(cfg.user_agent.clone())
            .timeout(Duration::from_secs(cfg.timeout_secs.max(1)))
            .connect_timeout(Duration::from_secs(cfg.timeout_secs.clamp(1, 20)))
            .danger_accept_invalid_certs(cfg.ignore_tls_errors)
            .tls_info(cfg.check_cert_expiry)
            .cookie_store(cfg.cookies)
            .pool_max_idle_per_host(cfg.per_host.max(1))
            .pool_idle_timeout(Duration::from_secs(20))
            // a doua rezolvare DNS (cea de la conectare) trece prin aceeași verificare anti-SSRF
            .dns_resolver(Arc::new(crate::netguard::GuardedResolver));
        if let Some(p) = &cfg.proxy {
            b = b.proxy(reqwest::Proxy::all(p.as_str())?);
        }
        let file_roots = cfg
            .start
            .iter()
            .filter_map(|s| crate::urlutil::parse_start(s).ok())
            .filter(|u| u.scheme() == "file")
            .filter_map(|u| u.to_file_path().ok())
            .filter_map(|p| p.parent().map(|x| x.to_path_buf()))
            .collect();
        // Un start privat exceptează doar gazda respectivă; un start `file://` nu exceptează nimic
        // (altfel un HTML local ostil ar putea scana rețeaua locală).
        let start_hosts: HashSet<String> = cfg
            .start
            .iter()
            .filter_map(|s| crate::urlutil::parse_start(s).ok())
            .filter(|u| u.scheme() != "file")
            .filter_map(|u| u.host_str().map(|h| h.to_ascii_lowercase()))
            .filter(|h| crate::netguard::host_is_private_syntactic(h))
            .collect();
        let block_private = cfg.block_private;
        Ok(Self {
            block_private,
            remote_dns: crate::proxy::resolves_remotely(cfg.proxy.as_deref()),
            start_hosts,
            priv_cache: std::sync::Mutex::new(HashMap::new()),
            client: b.build()?,
            robots: RobotsCache::default(),
            gate: HostGate::default(),
            file_roots,
            dir_cache: std::sync::Mutex::new(HashMap::new()),
            cfg,
        })
    }

    async fn list_dir(&self, dir: &Path) -> Option<Arc<HashSet<String>>> {
        if let Some(v) = self.dir_cache.lock().ok()?.get(dir) {
            return Some(v.clone());
        }
        let mut rd = tokio::fs::read_dir(dir).await.ok()?;
        let mut set = HashSet::new();
        while let Ok(Some(e)) = rd.next_entry().await {
            set.insert(e.file_name().to_string_lossy().to_string());
        }
        let set = Arc::new(set);
        self.dir_cache
            .lock()
            .ok()?
            .insert(dir.to_path_buf(), set.clone());
        Some(set)
    }

    /// Dacă o componentă a căii diferă de numele real doar prin majuscule
    /// (posibil pe Windows/macOS, dar linkul se strică pe servere Linux),
    /// întoarce numele real.
    pub async fn case_mismatch(&self, path: &Path) -> Option<String> {
        let root = self.file_roots.iter().find(|r| path.starts_with(r));
        let (mut cur, rel): (PathBuf, PathBuf) = match root {
            Some(r) => (r.clone(), path.strip_prefix(r).ok()?.to_path_buf()),
            None => (
                path.parent()?.to_path_buf(),
                PathBuf::from(path.file_name()?),
            ),
        };
        for comp in rel.components() {
            let name = comp.as_os_str().to_string_lossy().to_string();
            let listing = self.list_dir(&cur).await?;
            if !listing.contains(&name) {
                let lname = name.to_lowercase();
                return listing.iter().find(|n| n.to_lowercase() == lname).cloned();
            }
            cur.push(&name);
        }
        None
    }
}

enum BodyKind {
    Html,
    Css,
    Feed,
}

/// Informații din antetele răspunsului final, necesare după verificare.
#[derive(Default)]
struct HeaderInfo {
    link_values: Vec<String>,
    upgrade_insecure: bool,
    digests: Option<crate::sri::Digests>,
    acao: Option<String>,
    certs: Vec<CertObs>,
}

/// Certificatul frunză văzut la un handshake (DER) pentru un host:port.
#[derive(Clone, Debug)]
pub struct CertObs {
    pub host_port: String,
    pub host: String,
    pub der: Option<Vec<u8>>,
}

struct Body {
    kind: BodyKind,
    text: String,
}

#[derive(Default)]
struct Attempt {
    status: Option<Status>,
    http: Option<u16>,
    msg: String,
    final_url: Option<String>,
    chain: Vec<Hop>,
    ctype: Option<String>,
    size: Option<u64>,
    last_modified: Option<String>,
    body: Option<Body>,
    /// Valorile câmpurilor `Link` ale răspunsului final (dacă sunt cerute).
    hdr: HeaderInfo,
    retryable: bool,
    retry_after_ms: Option<u64>,
}

pub async fn check(sh: Arc<Shared>, t: Task) -> Outcome {
    let idx = t.idx;
    let host = t.host.clone();
    let fallback = LinkResult::new(t.url.as_str(), t.kind, t.depth, t.internal);
    match AssertUnwindSafe(check_inner(sh, t)).catch_unwind().await {
        Ok(o) => o,
        Err(_) => {
            let mut r = fallback;
            r.status = Status::ClientError;
            r.message = tr(
                "eroare internă la verificare",
                "internal error while checking",
            )
            .into();
            Outcome {
                idx,
                host,
                result: r,
                links: vec![],
                bad: vec![],
                anchors: None,
                a11y: vec![],
                warnings: vec![],
                seo: vec![],
                canon: vec![],
                mixed: vec![],
                https_subs: vec![],
                digests: None,
                acao: None,
                sri: vec![],
                certs: vec![],
            }
        }
    }
}

async fn check_inner(sh: Arc<Shared>, t: Task) -> Outcome {
    let started = Instant::now();
    let mut r = LinkResult::new(t.url.as_str(), t.kind, t.depth, t.internal);
    let mut body: Option<Body> = None;
    let mut hdr = HeaderInfo::default();
    match t.url.scheme() {
        "http" | "https" => body = http_check(&sh, &t, &mut r, &mut hdr).await,
        "file" => body = file_check(&sh, &t, &mut r).await,
        "ftp" => ftp_check(&sh, &t, &mut r).await,
        "mailto" => mailto_check(&t, &mut r),
        "tel" | "geo" | "data" if sh.cfg.check_nonweb => match crate::nonweb::validate(&t.url) {
            Some(crate::nonweb::Verdict::Valid(n)) => {
                r.status = Status::Ok;
                r.message = n;
            }
            Some(crate::nonweb::Verdict::Invalid(why)) => {
                r.status = Status::InvalidUrl;
                r.message = why;
            }
            Some(crate::nonweb::Verdict::Unchecked(why)) => {
                r.status = Status::Skipped;
                r.message = why;
            }
            None => {}
        },
        other => {
            if let Some(want) = crate::urlutil::scheme_typo_target(other) {
                r.status = Status::InvalidUrl;
                r.message = trf!(
                    "schemă greșită „{other}:” — probabil {want}:",
                    "wrong scheme “{other}:” — probably {want}:"
                );
            } else if t.kind == LinkKind::Start {
                r.status = Status::InvalidUrl;
                r.message = trf!(
                    "schemă neacceptată „{other}:” pentru pagina de start",
                    "unsupported scheme “{other}:” for the start page"
                );
            } else {
                r.status = Status::Skipped;
                r.message = trf!(
                    "schemă neacceptată „{other}:”",
                    "unsupported scheme “{other}:”"
                );
            }
        }
    }
    let mut links = vec![];
    let mut bad = vec![];
    let mut anchors = None;
    let mut a11y = vec![];
    let mut warnings: Vec<String> = vec![];
    let mut seo = vec![];
    let mut canon: Vec<Url> = vec![];
    let mut mixed = vec![];
    let mut https_subs: Vec<(Url, crate::extract::Sub)> = vec![];
    let mut sri: Vec<crate::sri::SriFinding> = vec![];
    if let Some(b) = body {
        let page_url = r
            .final_url
            .as_deref()
            .and_then(|u| Url::parse(u).ok())
            .unwrap_or_else(|| t.url.clone());
        match b.kind {
            BodyKind::Html => {
                let e = extract_html_opts(
                    &page_url,
                    &b.text,
                    sh.cfg.check_forms,
                    crate::extract::ExtractOpts {
                        keep_nonweb: sh.cfg.check_nonweb,
                        detect_feeds: sh.cfg.check_feeds,
                    },
                );
                if sh.cfg.check_seo_links {
                    seo = crate::seo::page_findings(t.url.as_str(), &e.canonicals, &e.hreflangs);
                    canon = e.canonicals.clone();
                }
                if sh.cfg.check_sri {
                    for el in &e.sri_notes {
                        sri.push(crate::sri::SriFinding {
                            page: t.url.to_string(),
                            target: el.clone(),
                            verdict: crate::sri::SriVerdict::Inapplicable,
                        });
                    }
                }
                if e.parse_truncated {
                    warnings.push(trf!(
                        "{}: pagină HTML prea complexă (peste {} de semne «<» sau NUL): analizată doar parțial",
                        "{}: HTML page too complex (over {} '<' or NUL bytes): only partly analysed",
                        page_url.as_str(),
                        crate::extract::MAX_PARSE_EVENTS
                    ));
                }
                r.title = e.title;
                r.h1 = e.h1;
                links = e.links;
                bad = e.bad;
                anchors = Some(e.anchors);
                if sh.cfg.check_link_names || sh.cfg.check_ambiguous_names {
                    let names = crate::a11y::link_names(&b.text, &page_url);
                    a11y =
                        crate::a11y::findings(t.url.as_str(), &names, sh.cfg.check_ambiguous_names);
                    if !sh.cfg.check_link_names {
                        a11y.retain(|f| f.kind == crate::a11y::A11yKind::Ambiguous);
                    }
                }
            }
            BodyKind::Css => {
                links = extract_css(&page_url, &b.text);
            }
            BodyKind::Feed => match crate::feed::extract_links(&page_url, &b.text) {
                Ok(l) => links = l,
                Err(e) => warnings.push(format!("{}: {e}", page_url.as_str())),
            },
        }
        r.parsed = true;
        r.links_found = links.len() as u32;
    }
    if !hdr.link_values.is_empty() {
        let req = r
            .final_url
            .as_deref()
            .and_then(|u| Url::parse(u).ok())
            .unwrap_or_else(|| t.url.clone());
        let parsed = crate::linkheader::parse(&hdr.link_values, &req, sh.cfg.max_link_header_links);
        for h in parsed.links {
            if sh.cfg.check_seo_links && h.rel.iter().any(|r| r == "canonical") {
                canon.push(h.target.clone());
            }
            if h.target == req {
                continue; // «<>» sau auto-referință: nu se verifică a doua oară
            }
            links.push(crate::linkheader::to_raw_link(h));
        }
        warnings.extend(
            parsed
                .warnings
                .into_iter()
                .map(|w| format!("{}: {w}", req.as_str())),
        );
        r.links_found = links.len() as u32;
    }
    if sh.cfg.check_mixed_content && !links.is_empty() {
        let page = r
            .final_url
            .as_deref()
            .and_then(|u| Url::parse(u).ok())
            .unwrap_or_else(|| t.url.clone());
        mixed = crate::mixed::findings(&page, &links, hdr.upgrade_insecure);
        if page.scheme() == "https" {
            for l in &links {
                if l.url.scheme() == "https" && l.sub != crate::extract::Sub::None {
                    https_subs.push((l.url.clone(), l.sub));
                }
            }
        }
    }
    r.elapsed_ms = started.elapsed().as_millis() as u64;
    Outcome {
        idx: t.idx,
        host: t.host,
        result: r,
        links,
        bad,
        anchors,
        a11y,
        warnings,
        seo,
        canon,
        mixed,
        https_subs,
        digests: hdr.digests,
        acao: hdr.acao,
        sri,
        certs: hdr.certs,
    }
}

// ───────────────────────────── HTTP ─────────────────────────────

fn decode(buf: &[u8], ct: Option<&str>, xml_decl: bool) -> String {
    static SNIFF: OnceLock<Regex> = OnceLock::new();
    let mut label: Option<String> = None;
    if let Some(c) = ct {
        let lc = c.to_ascii_lowercase();
        if let Some(i) = lc.find("charset=") {
            let v = c[i + 8..]
                .split(';')
                .next()
                .unwrap_or("")
                .trim()
                .trim_matches(|ch| ch == '"' || ch == '\'')
                .to_string();
            if !v.is_empty() {
                label = Some(v);
            }
        }
    }
    // BOM UTF-16/UTF-8 are prioritate: altfel un fișier UTF-16 ar fi citit ca UTF-8 și ignorat
    if let Some((enc, _)) = encoding_rs::Encoding::for_bom(buf)
        && enc != encoding_rs::UTF_8
    {
        return enc.decode(buf).0.into_owned();
    }
    if label.is_none() {
        if buf.starts_with(&[0xEF, 0xBB, 0xBF]) {
            label = Some("utf-8".into());
        } else {
            let head: String = buf
                .iter()
                .take(2048)
                .map(|b| if b.is_ascii() { *b as char } else { ' ' })
                .collect();
            let re = SNIFF.get_or_init(|| {
                Regex::new(r#"(?i)charset\s*=\s*["']?([A-Za-z0-9_\-:.]+)"#).unwrap()
            });
            if let Some(c) = re.captures(&head) {
                label = Some(c[1].to_string());
            } else if xml_decl && head.trim_start().starts_with("<?xml") {
                // declarația XML: <?xml version="1.0" encoding="ISO-8859-1"?>
                static XML_ENC: OnceLock<Regex> = OnceLock::new();
                let re = XML_ENC.get_or_init(|| {
                    Regex::new(r#"(?i)^<\?xml[^>]*?encoding\s*=\s*["']([A-Za-z0-9_\-:.]+)["']"#)
                        .unwrap()
                });
                if let Some(c) = re.captures(head.trim_start()) {
                    label = Some(c[1].to_string());
                }
            }
        }
    }
    let enc = label
        .and_then(|l| encoding_rs::Encoding::for_label(l.as_bytes()))
        .unwrap_or(encoding_rs::UTF_8);
    enc.decode(buf).0.into_owned()
}

fn classify_error(e: &reqwest::Error) -> (Status, String, bool) {
    let mut chain = e.to_string();
    let mut src: Option<&(dyn std::error::Error + 'static)> = std::error::Error::source(e);
    while let Some(s) = src {
        chain.push_str(" | ");
        chain.push_str(&s.to_string());
        src = s.source();
    }
    if chain.contains(crate::netguard::REBIND_BLOCKED) {
        return (
            Status::Skipped,
            tr(
                "adresă privată/locală blocată la conectare (anti-SSRF, DNS rebinding; vezi --allow-private)",
                "private/local address blocked at connect time (anti-SSRF, DNS rebinding; see --allow-private)",
            )
            .into(),
            false,
        );
    }
    let l = chain.to_ascii_lowercase();
    if e.is_timeout() || l.contains("timed out") {
        return (
            Status::Timeout,
            tr("timp de răspuns depășit", "response timed out").into(),
            true,
        );
    }
    if l.contains("dns")
        || l.contains("failed to lookup")
        || l.contains("name or service not known")
        || l.contains("no such host")
        || l.contains("nodename nor servname")
        || l.contains("temporary failure in name resolution")
        || l.contains("no address associated")
    {
        return (
            Status::DnsFailure,
            tr("gazda nu a fost găsită (DNS)", "host not found (DNS)").into(),
            true,
        );
    }
    if l.contains("certificate")
        || l.contains("tls")
        || l.contains("ssl")
        || l.contains("handshake")
    {
        return (
            Status::TlsError,
            trf!("eroare TLS: {}", "TLS error: {}", short(&chain)),
            false,
        );
    }
    if e.is_redirect() {
        return (
            Status::TooManyRedirects,
            tr("buclă de redirecționări", "redirect loop").into(),
            false,
        );
    }
    if e.is_builder() {
        return (Status::InvalidUrl, short(&chain), false);
    }
    let msg = if l.contains("socks") || l.contains("proxy") {
        tr("proxy-ul nu răspunde sau refuză conexiunea (pornit? adresă/port corecte? pentru Tor/WARP vezi --list-proxy-presets)", "the proxy is not answering or refuses the connection (is it running? correct address/port? for Tor/WARP see --list-proxy-presets)").to_string()
    } else if l.contains("connection refused") {
        tr(
            "conexiune refuzată de server",
            "connection refused by the server",
        )
        .to_string()
    } else if l.contains("connection reset") || l.contains("broken pipe") {
        tr(
            "conexiune resetată de server",
            "connection reset by the server",
        )
        .to_string()
    } else if l.contains("closed before message completed")
        || l.contains("unexpected eof")
        || l.contains("incomplete message")
    {
        tr(
            "serverul a închis conexiunea fără să răspundă complet",
            "the server closed the connection without a complete response",
        )
        .to_string()
    } else if l.contains("unreachable") {
        tr(
            "rețea sau gazdă inaccesibilă",
            "network or host unreachable",
        )
        .to_string()
    } else {
        trf!("eroare de rețea: {}", "network error: {}", short(&chain))
    };
    (Status::NoConnection, msg, true)
}

fn short(s: &str) -> String {
    let t = s.replace('\n', " ");
    if t.chars().count() > 200 {
        let mut o: String = t.chars().take(200).collect();
        o.push('…');
        o
    } else {
        t
    }
}

fn status_from_code(code: u16) -> Status {
    match code {
        200..=299 | 304 => Status::Ok,
        401 | 403 => Status::Forbidden,
        404 | 410 => Status::NotFound,
        400..=499 => Status::ClientError,
        500..=599 => Status::ServerError,
        _ => Status::ClientError,
    }
}

/// Antete care pot purta credențiale: nu pleacă spre alte gazde și nu se salvează.
pub fn is_sensitive_header(name: &str) -> bool {
    let n = name.trim().to_ascii_lowercase();
    n == "proxy-authorization"
        || [
            "auth", "token", "key", "secret", "cookie", "password", "session",
        ]
        .iter()
        .any(|w| n.contains(w))
}

async fn http_once(sh: &Shared, t: &Task, delay: Duration) -> Attempt {
    let cfg = &sh.cfg;
    let mut a = Attempt::default();
    let mut cur = t.url.clone();
    let mut method = if t.parse || !cfg.head_first || t.sri_origin.is_some() {
        Method::GET
    } else {
        Method::HEAD
    };
    let mut hops = 0usize;
    let mut visited: HashSet<String> = HashSet::new();
    // o redirecționare spre aceeași adresă care a setat un cookie (sesiune/consimțământ) nu e o buclă
    let mut cookie_revisits = 0u8;
    visited.insert(cur.to_string());

    loop {
        if sh.is_private_target(&cur).await {
            a.status = Some(Status::Skipped);
            a.msg = tr(
                "adresă privată/locală blocată (anti-SSRF; vezi --allow-private)",
                "private/local address blocked (anti-SSRF; see --allow-private)",
            )
            .into();
            return a;
        }
        let hk = crate::urlutil::host_key(&cur);
        sh.gate.wait(&hk, delay).await;
        let mut rb = sh.client.request(method.clone(), cur.clone());
        if let Some(o) = &t.sri_origin
            && cur.origin().ascii_serialization() != *o
        {
            // cerere de tip CORS: serverul poate răspunde diferit după Origin
            rb = rb.header(reqwest::header::ORIGIN, o.as_str());
        }
        if t.parse && method == Method::GET {
            rb = rb.header(
                reqwest::header::ACCEPT,
                "text/html,application/xhtml+xml,text/css,application/xml;q=0.9,*/*;q=0.8",
            );
        }
        // Antetele sensibile și autentificarea pleacă doar către site-ul intern de origine,
        // niciodată către alte gazde (inclusiv după redirecționări).
        // Aceeași schemă și aceeași gazdă (fără coborâre https → http).
        let same_site = cur.scheme() == t.url.scheme()
            && match (cur.host_str(), t.url.host_str()) {
                (Some(a), Some(b)) => a.eq_ignore_ascii_case(b),
                _ => false,
            }
            && cur.port_or_known_default() == t.url.port_or_known_default();
        let trusted = t.internal && same_site;
        for (k, v) in &cfg.headers {
            if !trusted && is_sensitive_header(k) {
                continue;
            }
            rb = rb.header(k.as_str(), v.as_str());
        }
        if trusted && let Some((u, p)) = &cfg.basic_auth {
            rb = rb.basic_auth(u, Some(p));
        }
        let resp = match rb.send().await {
            Ok(r) => r,
            Err(e) => {
                let (st, msg, retry) = classify_error(&e);
                a.status = Some(st);
                a.msg = msg;
                a.retryable = retry;
                return a;
            }
        };
        let code = resp.status().as_u16();
        if cfg.check_cert_expiry && cur.scheme() == "https" {
            let der = resp
                .extensions()
                .get::<reqwest::tls::TlsInfo>()
                .and_then(|i| i.peer_certificate())
                .map(<[u8]>::to_vec);
            let host = cur.host_str().unwrap_or("").to_string();
            a.hdr.certs.push(CertObs {
                host_port: format!("{host}:{}", cur.port_or_known_default().unwrap_or(443)),
                host,
                der,
            });
        }

        let set_cookie = resp.headers().contains_key(reqwest::header::SET_COOKIE);
        if (300..400).contains(&code) && code != 304 {
            let Some(loc) = resp
                .headers()
                .get(LOCATION)
                .and_then(|v| v.to_str().ok())
                .map(|s| s.to_string())
            else {
                a.status = Some(Status::BadRedirect);
                a.http = Some(code);
                a.msg = trf!(
                    "HTTP {code} fără antet Location",
                    "HTTP {code} without a Location header"
                );
                return a;
            };
            a.chain.push(Hop {
                url: cur.to_string(),
                code,
            });
            hops += 1;
            if hops > cfg.max_redirects {
                a.status = Some(Status::TooManyRedirects);
                a.http = Some(code);
                a.msg = trf!(
                    "peste {} redirecționări",
                    "more than {} redirects",
                    cfg.max_redirects
                );
                return a;
            }
            let next = match cur.join(&loc) {
                Ok(n) => n,
                Err(_) => {
                    a.status = Some(Status::BadRedirect);
                    a.http = Some(code);
                    a.msg = trf!(
                        "țintă de redirecționare invalidă: {}",
                        "invalid redirect target: {}",
                        short(&loc)
                    );
                    return a;
                }
            };
            let sets_cookie = cfg.cookies && set_cookie;
            if !visited.insert(next.to_string())
                && !(sets_cookie && cookie_revisits < 2 && {
                    cookie_revisits += 1;
                    true
                })
            {
                a.status = Some(Status::TooManyRedirects);
                a.http = Some(code);
                a.msg = tr("buclă de redirecționări", "redirect loop").into();
                return a;
            }
            if !matches!(next.scheme(), "http" | "https") {
                // o redirecționare spre file:/javascript:/data: dintr-un server la distanță nu e
                // niciodată legitimă și nu se urmează; o raportăm ca invalidă, nu ca „OK”.
                a.status = Some(Status::BadRedirect);
                a.http = Some(code);
                a.final_url = Some(format!("{}:…", next.scheme()));
                a.msg = trf!(
                    "redirecționare către schemă neacceptată ({})",
                    "redirect to an unsupported scheme ({})",
                    next.scheme()
                );
                return a;
            }
            cur = next;
            continue;
        }

        if method == Method::HEAD && code >= 400 {
            // Multe servere răspund greșit la HEAD: reîncercăm cu GET.
            method = Method::GET;
            continue;
        }

        let headers = resp.headers().clone();
        let ct = headers
            .get(CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .map(|s| s.to_string());
        let lm = headers
            .get(LAST_MODIFIED)
            .and_then(|v| v.to_str().ok())
            .map(|s| s.to_string());
        let cl = headers
            .get(CONTENT_LENGTH)
            .and_then(|v| v.to_str().ok())
            .and_then(|s| s.parse::<u64>().ok());
        a.retry_after_ms = headers
            .get(RETRY_AFTER)
            .and_then(|v| v.to_str().ok())
            .and_then(parse_retry_after_ms);
        a.http = Some(code);
        a.ctype = ct.clone().map(|c| {
            c.split(';')
                .next()
                .unwrap_or("")
                .trim()
                .to_ascii_lowercase()
        });
        a.last_modified = lm;
        a.size = cl;
        if cfg.check_mixed_content && t.parse && code < 300 {
            a.hdr.upgrade_insecure = headers
                .get_all(reqwest::header::CONTENT_SECURITY_POLICY)
                .iter()
                .filter_map(|v| v.to_str().ok())
                .any(|v| {
                    v.split(';')
                        .any(|d| d.trim().eq_ignore_ascii_case("upgrade-insecure-requests"))
                });
        }
        if cfg.check_link_header && t.parse && code < 300 {
            a.hdr.link_values = headers
                .get_all(reqwest::header::LINK)
                .iter()
                .filter_map(|v| v.to_str().ok().map(str::to_string))
                .collect();
        }
        if !a.chain.is_empty() || cur != t.url {
            a.final_url = Some(cur.to_string());
        }

        let mut st = status_from_code(code);
        if cfg.ignore_status.contains(&code) {
            st = Status::Ok;
            a.msg = trf!(
                "HTTP {code} ignorat conform configurației",
                "HTTP {code} ignored per configuration"
            );
        } else if st != Status::Ok {
            a.msg = format!(
                "HTTP {code} {}",
                resp.status().canonical_reason().unwrap_or("")
            )
            .trim()
            .to_string();
        }
        a.retryable = matches!(code, 429 | 502 | 503 | 504);

        if st == Status::Ok && !a.chain.is_empty() {
            st = Status::Redirected;
            a.msg = format!("{} → {}", a.chain.first().map(|h| h.code).unwrap_or(0), cur);
        }
        a.status = Some(st);

        let want_sri = t.sri_origin.is_some() && code < 300 && method == Method::GET;
        if want_sri {
            a.hdr.acao = headers
                .get(reqwest::header::ACCESS_CONTROL_ALLOW_ORIGIN)
                .and_then(|v| v.to_str().ok())
                .map(|s| s.trim().to_string());
        }
        // Corpul: doar pentru pagini/CSS care trebuie parcurse (sau rezumate pentru `integrity`).
        if (t.parse || want_sri) && code < 300 {
            let lower = ct.as_deref().unwrap_or("").to_ascii_lowercase();
            let kind = if !t.parse {
                None
            } else if lower.contains("html") || lower.contains("xhtml") {
                Some(BodyKind::Html)
            } else if lower.contains("css") {
                Some(BodyKind::Css)
            } else if cfg.check_feeds && (t.kind == LinkKind::Feed || lower.contains("xml")) {
                Some(BodyKind::Feed)
            } else if lower.is_empty()
                && matches!(t.kind, LinkKind::Page | LinkKind::Start | LinkKind::Frame)
                && looks_like_html(&cur)
            {
                Some(BodyKind::Html)
            } else {
                None
            };
            if kind.is_some() || want_sri {
                let mut resp = resp;
                let mut buf: Vec<u8> = Vec::new();
                let mut truncated = false;
                loop {
                    match resp.chunk().await {
                        Ok(Some(c)) => {
                            buf.extend_from_slice(&c);
                            if buf.len() >= cfg.max_body_bytes {
                                break;
                            }
                        }
                        Ok(None) => break,
                        Err(e) => {
                            if buf.is_empty() {
                                let (st, msg, retry) = classify_error(&e);
                                a.status = Some(st);
                                a.msg = msg;
                                a.retryable = retry;
                                return a;
                            }
                            truncated = true;
                            break;
                        }
                    }
                }
                // corp mai scurt decât Content-Length declarat (și fără compresie, deci comparabil)
                if !truncated
                    && !headers.contains_key(reqwest::header::CONTENT_ENCODING)
                    && a.size.is_some_and(|d| (buf.len() as u64) < d)
                    && buf.len() < cfg.max_body_bytes
                {
                    truncated = true;
                }
                if truncated {
                    // nu raportăm mărimea declarată ca fiind cea primită
                    let declared = a.size;
                    a.size = Some(buf.len() as u64);
                    if a.status == Some(Status::Ok) {
                        // conexiunea s-a închis înainte de sfârșitul răspunsului: nu e un „OK”
                        a.status = Some(Status::NoConnection);
                        a.retryable = true;
                        a.msg = trf!(
                            "răspuns trunchiat: primit {} din {} octeți",
                            "truncated response: received {} of {} bytes",
                            buf.len(),
                            declared.map_or("?".to_string(), |d| d.to_string())
                        );
                        return a;
                    }
                } else {
                    a.size = Some(a.size.unwrap_or(0).max(buf.len() as u64));
                }
                if want_sri && !truncated && buf.len() < cfg.max_body_bytes {
                    a.hdr.digests = Some(crate::sri::Digests::of(&buf));
                }
                if let Some(kind) = kind {
                    a.body = Some(Body {
                        kind,
                        text: decode(&buf, ct.as_deref(), cfg.xml_declaration_encoding),
                    });
                }
            }
        }
        return a;
    }
}

/// Limita superioară a reîncercărilor (protecție la valori absurde din configurație).
pub const MAX_RETRIES: u32 = 10;

async fn http_check(
    sh: &Shared,
    t: &Task,
    r: &mut LinkResult,
    hdr: &mut HeaderInfo,
) -> Option<Body> {
    let cfg = &sh.cfg;
    let mut delay = Duration::from_millis(cfg.delay_ms);
    // Pagina de start a fost cerută explicit de utilizator: robots.txt nu o poate
    // „ascunde” (altfel un site mort sau blocat ar ieși „0 rupte”, cod 0).
    // robots.txt nu se cere de la o țintă blocată anti-SSRF (`http_once` o raportează ca omisă)
    if t.internal
        && cfg.respect_robots
        && t.kind != LinkKind::Start
        && !sh.is_private_target(&t.url).await
    {
        let rules = sh.robots.get(&sh.client, &t.url, &cfg.robots_token()).await;
        let mut pq = t.url.path().to_string();
        if let Some(q) = t.url.query() {
            pq.push('?');
            pq.push_str(q);
        }
        if !rules.allowed(&pq) {
            r.status = Status::RobotsBlocked;
            r.message = tr("exclus de robots.txt", "excluded by robots.txt").into();
            return None;
        }
        if let Some(d) = rules.crawl_delay.filter(|d| d.is_finite()) {
            delay = delay.max(Duration::from_secs_f64(d.clamp(0.0, 30.0)));
        }
    }
    let attempts = cfg.retries.min(MAX_RETRIES).saturating_add(1);
    let mut last = Attempt::default();
    for n in 0..attempts {
        last = http_once(sh, t, delay).await;
        if last.retryable && n + 1 < attempts {
            let wait = last
                .retry_after_ms
                .unwrap_or(600 * (n as u64 + 1))
                .min(10_000);
            tokio::time::sleep(Duration::from_millis(wait)).await;
            continue;
        }
        break;
    }
    r.status = last.status.unwrap_or(Status::NoConnection);
    r.http_status = last.http;
    r.message = last.msg;
    r.final_url = last.final_url;
    r.chain = last.chain;
    r.content_type = last.ctype;
    r.size = last.size;
    r.last_modified = last.last_modified;
    *hdr = last.hdr;
    last.body
}

// ───────────────────────────── fișiere locale ─────────────────────────────

async fn file_check(sh: &Shared, t: &Task, r: &mut LinkResult) -> Option<Body> {
    let path = match t.url.to_file_path() {
        Ok(p) => p,
        Err(_) => {
            r.status = Status::InvalidUrl;
            r.message = tr("cale de fișier invalidă", "invalid file path").into();
            return None;
        }
    };
    match tokio::fs::metadata(&path).await {
        Err(e) => {
            r.status = Status::LocalMissing;
            r.message = match e.kind() {
                std::io::ErrorKind::NotFound => trf!(
                    "fișierul nu există: {}",
                    "file not found: {}",
                    path.display()
                ),
                std::io::ErrorKind::PermissionDenied => trf!(
                    "fără permisiune de citire: {}",
                    "no permission to read: {}",
                    path.display()
                ),
                _ => format!("{}: {e}", path.display()),
            };
            None
        }
        Ok(_) if sh.case_mismatch(&path).await.is_some() => {
            let actual = sh.case_mismatch(&path).await.unwrap_or_default();
            r.status = Status::LocalMissing;
            r.message = trf!(
                "diferență de majuscule: există „{actual}” — pe servere Linux linkul va eșua",
                "case mismatch: “{actual}” exists — the link will fail on Linux servers"
            );
            None
        }
        Ok(m) if m.is_dir() => {
            r.status = Status::Ok;
            r.message = tr("director", "directory").into();
            None
        }
        Ok(m) if !m.is_file() => {
            r.status = Status::Skipped;
            r.message = tr("nu este un fișier obișnuit", "not a regular file").into();
            None
        }
        Ok(m) => {
            r.status = Status::Ok;
            r.size = Some(m.len());
            r.content_type = mime_guess::from_path(&path)
                .first()
                .map(|m| m.essence_str().to_string());
            if let Ok(mt) = m.modified() {
                r.last_modified = crate::clock::http_date_from_system_time(mt);
            }
            if t.parse {
                let is_css = path
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|e| e.eq_ignore_ascii_case("css"))
                    == Some(true);
                let is_feed = sh.cfg.check_feeds
                    && !is_html_ext(&path)
                    && !is_css
                    && (t.kind == LinkKind::Feed
                        || path.extension().and_then(|e| e.to_str()).is_some_and(|e| {
                            e.eq_ignore_ascii_case("rss") || e.eq_ignore_ascii_case("atom")
                        }));
                if (is_html_ext(&path) || is_css || is_feed)
                    && let Some(bytes) = read_capped(&path, sh.cfg.max_body_bytes).await
                {
                    let cut = &bytes[..];
                    return Some(Body {
                        kind: if is_css {
                            BodyKind::Css
                        } else if is_feed {
                            BodyKind::Feed
                        } else {
                            BodyKind::Html
                        },
                        text: decode(cut, None, sh.cfg.xml_declaration_encoding),
                    });
                }
            }
            None
        }
    }
}

/// Citește cel mult `cap` octeți dintr-un fișier.
async fn read_capped(path: &Path, cap: usize) -> Option<Vec<u8>> {
    use tokio::io::AsyncReadExt;
    let f = tokio::fs::File::open(path).await.ok()?;
    let mut buf = Vec::new();
    f.take(cap as u64).read_to_end(&mut buf).await.ok()?;
    Some(buf)
}

// ───────────────────────────── mailto ─────────────────────────────

fn email_re() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| {
        Regex::new(r#"^[^@\s<>()\[\]\\,;:"]+@[^@\s<>()\[\]\\,;:"]+\.[^@\s<>()\[\]\\,;:".]{2,}$"#)
            .unwrap()
    })
}

fn mailto_check(t: &Task, r: &mut LinkResult) {
    let s = t.url.as_str();
    let rest = s.strip_prefix("mailto:").unwrap_or("");
    let (addr, query) = match rest.split_once('?') {
        Some((a, q)) => (a, q),
        None => (rest, ""),
    };
    let dec = percent_encoding::percent_decode_str(addr)
        .decode_utf8_lossy()
        .to_string();
    if dec.trim().is_empty() {
        if query.is_empty() {
            r.status = Status::InvalidEmail;
            r.message = tr("adresă de e-mail lipsă", "missing e-mail address").into();
        } else {
            r.status = Status::Ok;
            r.message = tr("mailto fără destinatar", "mailto without a recipient").into();
        }
        return;
    }
    for a in dec.split(',') {
        let a = a.trim();
        if a.is_empty() {
            continue;
        }
        if !email_re().is_match(a) {
            r.status = Status::InvalidEmail;
            r.message = trf!("adresă invalidă: {}", "invalid address: {}", short(a));
            return;
        }
    }
    r.status = Status::Ok;
    r.message = tr(
        "sintaxă validă (existența căsuței nu se verifică)",
        "valid syntax (mailbox existence is not checked)",
    )
    .into();
}

// ───────────────────────────── FTP ─────────────────────────────

async fn ftp_reply<R: tokio::io::AsyncBufRead + Unpin>(
    rd: &mut R,
) -> std::io::Result<(u16, String)> {
    use tokio::io::AsyncReadExt;
    const MAX_LINE: u64 = 4096;
    const MAX_LINES: usize = 200;
    let mut first_code: Option<String> = None;
    let mut text = String::new();
    let mut lines = 0usize;
    loop {
        let mut line = String::new();
        let n = (&mut *rd).take(MAX_LINE).read_line(&mut line).await?;
        if n == 0 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::UnexpectedEof,
                tr("conexiune închisă", "connection closed"),
            ));
        }
        lines += 1;
        if (n as u64 >= MAX_LINE && !line.ends_with('\n')) || lines > MAX_LINES {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                tr("răspuns FTP prea lung", "FTP response too long"),
            ));
        }
        let l = line.trim_end();
        text.push_str(l);
        text.push(' ');
        if l.len() >= 3 && l.as_bytes()[..3].iter().all(|b| b.is_ascii_digit()) {
            let code = &l[..3];
            match &first_code {
                None => {
                    first_code = Some(code.to_string());
                    if l.len() == 3 || l.as_bytes()[3] == b' ' {
                        break;
                    }
                }
                Some(c) => {
                    if c == code && (l.len() == 3 || l.as_bytes()[3] == b' ') {
                        break;
                    }
                }
            }
        } else if first_code.is_none() {
            break;
        }
    }
    let code = first_code.and_then(|c| c.parse::<u16>().ok()).unwrap_or(0);
    Ok((code, text.trim().to_string()))
}

async fn ftp_cmd<W: tokio::io::AsyncWrite + Unpin, R: tokio::io::AsyncBufRead + Unpin>(
    wr: &mut W,
    rd: &mut R,
    cmd: &str,
) -> std::io::Result<(u16, String)> {
    wr.write_all(cmd.as_bytes()).await?;
    wr.write_all(b"\r\n").await?;
    wr.flush().await?;
    ftp_reply(rd).await
}

/// Utilizatorul, parola și calea decodate nu pot conține CR/LF/NUL
/// (altfel s-ar putea injecta comenzi FTP suplimentare).
fn ftp_url_has_ctl(u: &Url) -> bool {
    [u.username(), u.password().unwrap_or(""), u.path()]
        .iter()
        .any(|v| {
            percent_encoding::percent_decode_str(v).any(|b| b == b'\r' || b == b'\n' || b == 0)
        })
}

async fn ftp_probe(u: &Url) -> Result<(Option<u64>, String), (Status, String)> {
    if ftp_url_has_ctl(u) {
        return Err((
            Status::InvalidUrl,
            "URL FTP cu caractere de control (CR/LF/NUL) — refuzat".into(),
        ));
    }
    let host = u.host_str().unwrap_or("").to_string();
    let port = u.port().unwrap_or(21);
    let failed = |e: std::io::Error| {
        let m = e.to_string().to_ascii_lowercase();
        if m.contains("lookup") || m.contains("resolve") || m.contains("name or service") {
            (
                Status::DnsFailure,
                tr("gazda FTP nu a fost găsită", "FTP host not found").to_string(),
            )
        } else {
            (Status::NoConnection, short(&e.to_string()))
        }
    };
    // o singură rezolvare, verificată și folosită la conectare (anti-SSRF, DNS rebinding)
    let addrs: Vec<std::net::SocketAddr> = tokio::net::lookup_host((host.as_str(), port))
        .await
        .map_err(failed)?
        .collect();
    if crate::netguard::rebound(&host, &addrs) {
        return Err((
            Status::Skipped,
            tr(
                "adresă privată/locală blocată la conectare (anti-SSRF, DNS rebinding; vezi --allow-private)",
                "private/local address blocked at connect time (anti-SSRF, DNS rebinding; see --allow-private)",
            )
            .into(),
        ));
    }
    let stream = tokio::net::TcpStream::connect(&addrs[..])
        .await
        .map_err(failed)?;
    let io = |e: std::io::Error| (Status::FtpError, short(&e.to_string()));
    let (rd, mut wr) = stream.into_split();
    let mut rd = BufReader::new(rd);
    let (code, txt) = ftp_reply(&mut rd).await.map_err(io)?;
    if code != 220 {
        return Err((
            Status::FtpError,
            trf!(
                "salut neașteptat: {}",
                "unexpected greeting: {}",
                short(&txt)
            ),
        ));
    }
    let user = percent_encoding::percent_decode_str(u.username())
        .decode_utf8_lossy()
        .to_string();
    let user = if user.is_empty() {
        "anonymous".to_string()
    } else {
        user
    };
    let pass = u
        .password()
        .map(|p| {
            percent_encoding::percent_decode_str(p)
                .decode_utf8_lossy()
                .to_string()
        })
        .unwrap_or_else(|| "anonymous@veriga.invalid".to_string());
    let path = percent_encoding::percent_decode_str(u.path())
        .decode_utf8_lossy()
        .to_string();
    let (code, txt) = ftp_cmd(&mut wr, &mut rd, &format!("USER {user}"))
        .await
        .map_err(io)?;
    match code {
        230 => {}
        331 | 332 => {
            let (c2, t2) = ftp_cmd(&mut wr, &mut rd, &format!("PASS {pass}"))
                .await
                .map_err(io)?;
            if c2 != 230 {
                return Err((
                    Status::FtpError,
                    trf!(
                        "autentificare refuzată: {}",
                        "authentication refused: {}",
                        short(&t2)
                    ),
                ));
            }
        }
        _ => {
            return Err((
                Status::FtpError,
                trf!(
                    "autentificare refuzată: {}",
                    "authentication refused: {}",
                    short(&txt)
                ),
            ));
        }
    }
    let result: Result<(Option<u64>, String), (Status, String)>;
    if path.is_empty() || path == "/" || path.ends_with('/') {
        let (c, t) = ftp_cmd(&mut wr, &mut rd, &format!("CWD {path}"))
            .await
            .map_err(io)?;
        result = if c == 250 || c == 200 {
            Ok((None, "director FTP".into()))
        } else {
            Err((
                Status::FtpError,
                format!("director inexistent: {}", short(&t)),
            ))
        };
    } else {
        let _ = ftp_cmd(&mut wr, &mut rd, "TYPE I").await.map_err(io)?;
        let (c, t) = ftp_cmd(&mut wr, &mut rd, &format!("SIZE {path}"))
            .await
            .map_err(io)?;
        if c == 213 {
            let size = t
                .split_whitespace()
                .nth(1)
                .and_then(|s| s.parse::<u64>().ok());
            result = Ok((size, tr("fișier FTP", "FTP file").into()));
        } else if c == 550 {
            let (c2, _) = ftp_cmd(&mut wr, &mut rd, &format!("CWD {path}"))
                .await
                .map_err(io)?;
            result = if c2 == 250 {
                Ok((None, "director FTP".into()))
            } else {
                Err((
                    Status::FtpError,
                    tr("fișierul nu există (550)", "file does not exist (550)").into(),
                ))
            };
        } else if c == 500 || c == 502 || c == 504 {
            result = Ok((
                None,
                tr(
                    "serverul nu acceptă SIZE; existența nu a putut fi confirmată",
                    "the server does not support SIZE; existence could not be confirmed",
                )
                .into(),
            ));
        } else {
            result = Err((Status::FtpError, short(&t)));
        }
    }
    let _ = ftp_cmd(&mut wr, &mut rd, "QUIT").await;
    result
}

async fn ftp_check(sh: &Shared, t: &Task, r: &mut LinkResult) {
    if sh.is_private_target(&t.url).await {
        r.status = Status::Skipped;
        r.message = tr(
            "adresă privată/locală blocată (anti-SSRF; vezi --allow-private)",
            "private/local address blocked (anti-SSRF; see --allow-private)",
        )
        .into();
        return;
    }
    let to = Duration::from_secs(sh.cfg.timeout_secs.max(1));
    match tokio::time::timeout(to, ftp_probe(&t.url)).await {
        Err(_) => {
            r.status = Status::Timeout;
            r.message = tr("timp de răspuns FTP depășit", "FTP response timed out").into();
        }
        Ok(Ok((size, msg))) => {
            r.status = Status::Ok;
            r.size = size;
            r.message = msg;
        }
        Ok(Err((st, msg))) => {
            r.status = st;
            r.message = msg;
        }
    }
}

/// `Retry-After` (RFC 9110 §10.2.3): număr de secunde sau dată HTTP (IMF-fixdate).
fn parse_retry_after_ms(v: &str) -> Option<u64> {
    let v = v.trim();
    if let Ok(secs) = v.parse::<u64>() {
        return Some(secs.saturating_mul(1000));
    }
    crate::clock::millis_until_http_date(v)
}

#[cfg(test)]
mod tests {
    #[test]
    fn decode_honours_xml_declaration_encoding() {
        let b = b"<?xml version=\"1.0\" encoding=\"ISO-8859-1\"?><t>caf\xe9</t>";
        assert!(decode(b, None, true).contains("café"));
        // antetul HTTP are prioritate
        assert!(decode(b, Some("text/xml; charset=windows-1252"), true).contains("café"));
        // implicit (ca înainte): declarația XML nu e folosită
        assert!(!decode(b, None, false).contains("café"));
    }

    use super::*;

    #[tokio::test]
    async fn ftp_rebound_name_is_not_contacted() {
        // o adresă folosită numai aici: lista numelor verificate este globală
        crate::netguard::remember_public("127.0.0.2");
        let u = Url::parse("ftp://127.0.0.2:9/x").unwrap();
        assert_eq!(ftp_probe(&u).await.unwrap_err().0, Status::Skipped);
    }

    #[tokio::test]
    async fn robots_txt_is_not_fetched_from_a_blocked_target() {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        l.set_nonblocking(true).unwrap();
        let url = Url::parse(&format!("http://{}/x", l.local_addr().unwrap())).unwrap();
        let mut c = Config::with_start("https://example.com/");
        c.respect_robots = true;
        let sh = Shared::new(Arc::new(c)).unwrap();
        let t = Task {
            url,
            kind: LinkKind::Page,
            depth: 1,
            parse: false,
            internal: true,
            idx: 0,
            host: "127.0.0.1".into(),
            sri_origin: None,
        };
        let mut r = LinkResult::new(t.url.as_str(), t.kind, t.depth, t.internal);
        let mut hdr = HeaderInfo::default();
        http_check(&sh, &t, &mut r, &mut hdr).await;
        assert_eq!(r.status, Status::Skipped);
        assert!(l.accept().is_err(), "serviciul intern a fost contactat");
    }

    #[tokio::test]
    async fn ssrf_guard_blocks_private_targets_from_public_start() {
        let cfg = Arc::new(Config::with_start("https://example.com/"));
        let sh = Shared::new(cfg).unwrap();
        assert!(sh.block_private);
        for u in [
            "http://127.0.0.1:9/",
            "http://169.254.169.254/latest/meta-data/",
            "http://[::1]/",
            "http://10.0.0.5/",
            "http://localhost/",
            "http://router/",
        ] {
            assert!(sh.is_private_target(&Url::parse(u).unwrap()).await, "{u}");
        }
        assert!(
            !sh.is_private_target(&Url::parse("http://8.8.8.8/").unwrap())
                .await
        );
        // start privat ⇒ se exceptează DOAR acea gazdă (intranet legitim), nu toate adresele private
        let local = Shared::new(Arc::new(Config::with_start("http://localhost:8080/"))).unwrap();
        assert!(local.block_private);
        assert!(
            !local
                .is_private_target(&Url::parse("http://localhost:9/x").unwrap())
                .await
        );
        for u in [
            "http://127.0.0.1/",
            "http://169.254.169.254/",
            "http://10.0.0.5/",
            "http://[::1]/",
        ] {
            assert!(
                local.is_private_target(&Url::parse(u).unwrap()).await,
                "{u}"
            );
        }
        // start file:// ⇒ nu exceptează nimic (F1)
        let f = Shared::new(Arc::new(Config::with_start("/tmp/x/index.html"))).unwrap();
        assert!(f.block_private);
        assert!(
            f.is_private_target(&Url::parse("http://127.0.0.1:9/").unwrap())
                .await
        );
        // și poate fi oprită explicit
        let mut c = Config::with_start("https://example.com/");
        c.block_private = false;
        assert!(!Shared::new(Arc::new(c)).unwrap().block_private);
    }

    #[test]
    fn utf16_pages_are_decoded_via_bom() {
        let mut b = vec![0xFF, 0xFE];
        for u in "<a href=\"/x\">ă</a>".encode_utf16() {
            b.extend_from_slice(&u.to_le_bytes());
        }
        assert!(decode(&b, None, false).contains("href=\"/x\""));
    }

    #[test]
    fn retry_after_accepts_seconds_and_http_date() {
        assert_eq!(parse_retry_after_ms("3"), Some(3000));
        assert_eq!(
            parse_retry_after_ms("Sun, 06 Nov 1994 08:49:37 GMT"),
            Some(0)
        ); // în trecut
        let fut = crate::clock::rfc2822_utc(
            jiff::Timestamp::now()
                .checked_add(jiff::SignedDuration::from_secs(30))
                .unwrap(),
        )
        .unwrap();
        let ms = parse_retry_after_ms(&fut).unwrap();
        assert!((25_000..=31_000).contains(&ms), "{ms}");
        assert_eq!(parse_retry_after_ms("curând"), None);
    }

    #[test]
    fn sensitive_headers_are_recognized() {
        for h in [
            "Authorization",
            "cookie",
            " X-Api-Key ",
            "Proxy-Authorization",
        ] {
            assert!(is_sensitive_header(h), "{h}");
        }
        assert!(!is_sensitive_header("Accept-Language"));
    }

    #[tokio::test]
    async fn detects_case_mismatch() {
        let dir = std::env::temp_dir().join(format!("veriga-case-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("Img")).unwrap();
        std::fs::write(dir.join("Img").join("Logo.png"), "x").unwrap();
        std::fs::write(dir.join("index.html"), "x").unwrap();
        let mut cfg = Config::with_start(dir.join("index.html").to_string_lossy().to_string());
        cfg.start = vec![dir.join("index.html").to_string_lossy().to_string()];
        let sh = Shared::new(Arc::new(cfg)).unwrap();
        // rădăcina e canonică (macOS: /private/var, Windows: nume lungi): construim căile din ea
        let dir = sh.file_roots[0].clone();
        assert_eq!(
            sh.case_mismatch(&dir.join("Img").join("logo.png"))
                .await
                .as_deref(),
            Some("Logo.png")
        );
        assert_eq!(
            sh.case_mismatch(&dir.join("img").join("Logo.png"))
                .await
                .as_deref(),
            Some("Img")
        );
        assert_eq!(
            sh.case_mismatch(&dir.join("Img").join("Logo.png")).await,
            None
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn sensitive_headers_broadened() {
        for h in [
            "X-Session-Id",
            "Api-Token",
            "X-Client-Secret",
            "X-Password",
            "Set-Cookie",
            "X-Auth",
            "Ocp-Apim-Subscription-Key",
        ] {
            assert!(is_sensitive_header(h), "{h}");
        }
        for h in ["Accept", "User-Agent", "Referer", "Keep-Alive"] {
            assert!(!is_sensitive_header(h), "{h}");
        }
    }

    #[tokio::test]
    async fn ftp_rejects_crlf_injection_before_connecting() {
        for u in [
            "ftp://127.0.0.1:1/a%0D%0ADELE%20important.txt",
            "ftp://u%0D%0AX:p@127.0.0.1:1/a",
            "ftp://u:p%0AQUIT@127.0.0.1:1/a",
            "ftp://127.0.0.1:1/a%00b",
        ] {
            let u = Url::parse(u).unwrap();
            assert!(ftp_url_has_ctl(&u), "{u}");
            let e = ftp_probe(&u).await.unwrap_err();
            assert_eq!(e.0, Status::InvalidUrl, "{u}");
        }
        assert!(!ftp_url_has_ctl(
            &Url::parse("ftp://ftp.example.com/pub/a%20b.txt").unwrap()
        ));
    }

    #[tokio::test]
    async fn ftp_reply_caps_line_length() {
        let mut long = "220 ".to_string();
        long.push_str(&"x".repeat(10_000));
        long.push_str("\r\n");
        let mut rd = BufReader::new(long.as_bytes());
        assert!(ftp_reply(&mut rd).await.is_err());
        let mut ok = BufReader::new(&b"220-a\r\n220 b\r\n"[..]);
        assert_eq!(ftp_reply(&mut ok).await.unwrap().0, 220);
    }

    #[tokio::test]
    async fn ftp_honours_ssrf_guard() {
        let sh = Shared::new(Arc::new(Config::with_start("https://example.com/"))).unwrap();
        let t = Task {
            url: Url::parse("ftp://127.0.0.1:1/x").unwrap(),
            kind: LinkKind::Other,
            depth: 1,
            parse: false,
            internal: false,
            idx: 0,
            host: "127.0.0.1".into(),
            sri_origin: None,
        };
        let mut r = LinkResult::new(t.url.as_str(), t.kind, 1, false);
        ftp_check(&sh, &t, &mut r).await;
        assert_eq!(r.status, Status::Skipped, "{}", r.message);
    }

    #[tokio::test]
    async fn read_capped_limits_bytes() {
        let f = std::env::temp_dir().join(format!("veriga-cap-{}.html", std::process::id()));
        std::fs::write(&f, "a".repeat(5000)).unwrap();
        assert_eq!(read_capped(&f, 100).await.unwrap().len(), 100);
        let _ = std::fs::remove_file(&f);
    }
}
