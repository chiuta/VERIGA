//! Verificarea manuală „există o versiune nouă?”.
//!
//! Se apelează doar la cererea explicită a utilizatorului (`veriga check-update` sau butonul din
//! interfață), niciodată automat. Citește lista publică de release-uri (sau, în lipsa lor, de
//! etichete) de pe [`API_HOST`]; nu descarcă și nu instalează nimic. Serverul vede adresa IP a
//! cererii (a proxy-ului, dacă este ales unul).

use std::cmp::Ordering;
use std::time::Duration;

use serde::Deserialize;

use crate::i18n::tr;
use crate::trf;

/// Versiunea acestui program.
pub const CURRENT: &str = env!("CARGO_PKG_VERSION");
/// Singura gazdă contactată.
pub const API_HOST: &str = "api.github.com";
/// Pagina pe care o poate deschide utilizatorul ca să ia o versiune nouă.
pub const RELEASES_URL: &str = "https://github.com/chiuta/VERIGA/releases";

const API: &str = "https://api.github.com/repos/chiuta/VERIGA";
/// Un răspuns mai mare nu este o listă de release-uri.
const MAX_BODY: usize = 8 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Ident {
    // ordinea variantelor contează: în SemVer identificatorii numerici vin înaintea celor alfanumerici
    Num(u64),
    Alpha(String),
}

/// Versiune SemVer citită dintr-o etichetă (`v1.2.3`, `1.2.3-rc.1+build`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Version {
    core: [u64; 4],
    pre: Vec<Ident>,
}

impl Ord for Version {
    fn cmp(&self, o: &Self) -> Ordering {
        self.core
            .cmp(&o.core)
            .then_with(|| match (self.pre.is_empty(), o.pre.is_empty()) {
                // o pre-versiune vine înaintea versiunii finale
                (true, true) => Ordering::Equal,
                (true, false) => Ordering::Greater,
                (false, true) => Ordering::Less,
                (false, false) => self.pre.cmp(&o.pre),
            })
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

/// `None` pentru tot ce nu arată ca o versiune `v?<cifră>…` (de ex. `engine-v2`, `latest`).
pub fn parse_version(tag: &str) -> Option<Version> {
    let s = tag.strip_prefix('v').unwrap_or(tag);
    if !s.starts_with(|c: char| c.is_ascii_digit())
        || !s
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '+'))
    {
        return None;
    }
    let s = s.split('+').next().unwrap_or(s); // metadatele de build nu contează la comparare
    let (nums, pre) = match s.split_once('-') {
        Some((n, p)) => (n, Some(p)),
        None => (s, None),
    };
    let mut core = [0u64; 4];
    for (i, n) in nums.split('.').enumerate() {
        *core.get_mut(i)? = n.parse().ok()?;
    }
    let mut ids = Vec::new();
    for p in pre.into_iter().flat_map(|p| p.split('.')) {
        if p.is_empty() {
            return None;
        }
        ids.push(match p.parse() {
            Ok(n) => Ident::Num(n),
            Err(_) => Ident::Alpha(p.to_string()),
        });
    }
    Some(Version { core, pre: ids })
}

/// Eticheta cu cea mai mare versiune (ordinea din listă nu contează).
fn newest(tags: impl IntoIterator<Item = String>) -> Option<String> {
    tags.into_iter()
        .filter_map(|t| parse_version(&t).map(|v| (v, t)))
        .max_by(|a, b| a.0.cmp(&b.0))
        .map(|(_, t)| t)
}

/// Cea mai nouă versiune dintr-un răspuns `…/releases`: ciornele se sar, pre-versiunile intră.
pub fn newest_release(json: &str) -> Result<Option<String>, Error> {
    #[derive(Deserialize)]
    struct Release {
        tag_name: String,
        #[serde(default)]
        draft: bool,
    }
    let all: Vec<Release> = serde_json::from_str(json).map_err(|_| Error::BadResponse)?;
    Ok(newest(
        all.into_iter().filter(|r| !r.draft).map(|r| r.tag_name),
    ))
}

/// Cea mai nouă versiune dintr-un răspuns `…/tags`.
pub fn newest_tag(json: &str) -> Result<Option<String>, Error> {
    #[derive(Deserialize)]
    struct Tag {
        name: String,
    }
    let all: Vec<Tag> = serde_json::from_str(json).map_err(|_| Error::BadResponse)?;
    Ok(newest(all.into_iter().map(|t| t.name)))
}

/// Rezultatul verificării.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// Nimic publicat nu e mai nou decât versiunea curentă; `latest` = cea mai nouă publicată.
    UpToDate { latest: String },
    /// Există o versiune mai nouă.
    Newer { latest: String },
    /// Depozitul nu are nicio versiune.
    Nothing,
}

/// Compară versiunea curentă cu cea mai nouă etichetă găsită.
pub fn evaluate(current: &str, latest: Option<String>) -> Outcome {
    let Some(tag) = latest else {
        return Outcome::Nothing;
    };
    let newer = parse_version(&tag) > parse_version(current);
    let latest = tag.strip_prefix('v').unwrap_or(&tag).to_string();
    if newer {
        Outcome::Newer { latest }
    } else {
        Outcome::UpToDate { latest }
    }
}

impl Outcome {
    pub fn message(&self, current: &str) -> String {
        match self {
            Outcome::UpToDate { latest } if latest == current => trf!(
                "ai cea mai nouă versiune ({})",
                "you have the newest version ({})",
                current
            ),
            Outcome::UpToDate { latest } => trf!(
                "ai cea mai nouă versiune ({}; ultima publicată: {})",
                "you have the newest version ({}; latest published: {})",
                current,
                latest
            ),
            Outcome::Newer { latest } => trf!(
                "există versiunea {}: {}",
                "version {} is available: {}",
                latest,
                RELEASES_URL
            ),
            Outcome::Nothing => trf!(
                "nu există încă nicio versiune publicată: {}",
                "there is no published version yet: {}",
                RELEASES_URL
            ),
        }
    }
}

/// Textul arătat înainte de cerere: cine este contactat și ce vede.
pub fn notice(via_proxy: bool) -> String {
    if via_proxy {
        trf!(
            "Se contactează {} prin proxy-ul ales (vede adresa IP a proxy-ului). Nu se descarcă și nu se instalează nimic.",
            "Contacting {} through the chosen proxy (it sees the proxy's IP address). Nothing is downloaded or installed.",
            API_HOST
        )
    } else {
        trf!(
            "Se contactează {}, care vede adresa ta IP. Nu se descarcă și nu se instalează nimic.",
            "Contacting {}, which sees your IP address. Nothing is downloaded or installed.",
            API_HOST
        )
    }
}

/// De ce nu s-a putut verifica.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// Fără legătură: DNS, conexiune, TLS sau timp depășit.
    Network(String),
    /// GitHub limitează cererile anonime pe adresă IP.
    RateLimited,
    Http(u16),
    BadResponse,
    BadProxy,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Error::Network(why) => trf!(
                "nu pot contacta {} (fără conexiune sau cerere blocată): {}",
                "cannot reach {} (offline or blocked): {}",
                API_HOST,
                why
            ),
            Error::RateLimited => tr(
                "GitHub a limitat cererile anonime de la adresa ta; încearcă din nou mai târziu",
                "GitHub has rate-limited anonymous requests from your address; try again later",
            )
            .to_string(),
            Error::Http(c) => trf!(
                "{} a răspuns cu HTTP {}",
                "{} answered HTTP {}",
                API_HOST,
                c
            ),
            Error::BadResponse => trf!(
                "răspuns de neînțeles de la {}",
                "unexpected answer from {}",
                API_HOST
            ),
            Error::BadProxy => {
                tr("adresa proxy nu este validă", "invalid proxy address").to_string()
            }
        };
        f.write_str(&s)
    }
}

impl std::error::Error for Error {}

fn network(e: reqwest::Error) -> Error {
    if e.is_timeout() {
        return Error::Network(tr("timp de răspuns depășit", "response timed out").into());
    }
    // ultima cauză din lanț spune cel mai mult („failed to lookup…”, „connection refused”…)
    let e = e.without_url();
    let mut cause: &dyn std::error::Error = &e;
    while let Some(next) = cause.source() {
        cause = next;
    }
    Error::Network(cause.to_string())
}

async fn get(client: &reqwest::Client, url: &str) -> Result<String, Error> {
    let mut r = client
        .get(url)
        .header(reqwest::header::ACCEPT, "application/vnd.github+json")
        .send()
        .await
        .map_err(network)?;
    let status = r.status().as_u16();
    if status == 429
        || (status == 403
            && r.headers()
                .get("x-ratelimit-remaining")
                .is_some_and(|v| v == "0"))
    {
        return Err(Error::RateLimited);
    }
    if status != 200 {
        return Err(Error::Http(status));
    }
    let mut body = Vec::new();
    while let Some(chunk) = r.chunk().await.map_err(network)? {
        if body.len() + chunk.len() > MAX_BODY {
            return Err(Error::BadResponse);
        }
        body.extend_from_slice(&chunk);
    }
    String::from_utf8(body).map_err(|_| Error::BadResponse)
}

/// Cererea propriu-zisă. `proxy` = proxy-ul ales de utilizator (același ca la verificarea linkurilor);
/// fără el se folosesc variabilele de mediu / proxy-ul sistemului.
pub async fn check(proxy: Option<&str>) -> Result<Outcome, Error> {
    let mut b = reqwest::Client::builder()
        .user_agent(format!("VERIGA/{CURRENT} (check-update)"))
        .timeout(Duration::from_secs(20))
        .https_only(true)
        // doar gazda anunțată utilizatorului
        .redirect(reqwest::redirect::Policy::custom(|a| {
            if a.url().host_str() == Some(API_HOST) && a.previous().len() < 3 {
                a.follow()
            } else {
                a.stop()
            }
        }));
    if let Some(p) = proxy.filter(|p| !p.trim().is_empty()) {
        b = b.proxy(reqwest::Proxy::all(p).map_err(|_| Error::BadProxy)?);
    }
    let client = b.build().map_err(network)?;
    let mut latest = newest_release(&get(&client, &format!("{API}/releases?per_page=20")).await?)?;
    if latest.is_none() {
        latest = newest_tag(&get(&client, &format!("{API}/tags?per_page=30")).await?)?;
    }
    Ok(evaluate(CURRENT, latest))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(s: &str) -> Version {
        parse_version(s).unwrap()
    }

    #[test]
    fn semver_precedence() {
        let ascending = [
            "v1.0.0-alpha",
            "v1.0.0-alpha.1",
            "v1.0.0-alpha.2",
            "v1.0.0-alpha.9",
            "v1.0.0-alpha.10",
            "v1.0.0-alpha.beta",
            "v1.0.0-beta",
            "v1.0.0-rc1",
            "v1.0.0",
            "1.5.1",
            "1.6.0-alpha.1",
            "1.6.0",
            "1.10.0",
            "2.0.0",
        ];
        for w in ascending.windows(2) {
            assert!(v(w[0]) < v(w[1]), "{} < {}", w[0], w[1]);
        }
        assert_eq!(v("v1.2"), v("1.2.0"));
        assert_eq!(v("1.2.3+build.7"), v("1.2.3"));
    }

    #[test]
    fn only_version_tags_count() {
        for bad in [
            "",
            "v",
            "latest",
            "engine-v2.0.0",
            "vx1.0",
            "1.x",
            "1.2.3-",
            "1.2.3-a..b",
            "1.2.3.4.5",
            "v1.0.0 (beta)",
            "v1.0.0\u{1b}[2J",
        ] {
            assert!(parse_version(bad).is_none(), "{bad:?}");
        }
    }

    #[test]
    fn newest_release_skips_drafts_and_foreign_tags() {
        let json = r#"[
            {"tag_name":"v1.5.1","draft":false,"prerelease":false},
            {"tag_name":"engine-v99.0.0","draft":false,"prerelease":false},
            {"tag_name":"v9.9.9","draft":true,"prerelease":false},
            {"tag_name":"v1.6.0-alpha.10","draft":false,"prerelease":true},
            {"tag_name":"v1.6.0-alpha.9","draft":false,"prerelease":true},
            {"tag_name":"v1.4.0","draft":false,"assets":[{"name":"x"}]}
        ]"#;
        assert_eq!(
            newest_release(json).unwrap().as_deref(),
            Some("v1.6.0-alpha.10")
        );
        assert_eq!(newest_release("[]").unwrap(), None);
        assert_eq!(
            newest_release(r#"{"message":"Not Found"}"#),
            Err(Error::BadResponse)
        );
        assert_eq!(newest_release("<html>"), Err(Error::BadResponse));
    }

    #[test]
    fn tags_are_the_fallback_list() {
        let json =
            r#"[{"name":"v1.0.0"},{"name":"nightly"},{"name":"v1.2.0","commit":{"sha":"x"}}]"#;
        assert_eq!(newest_tag(json).unwrap().as_deref(), Some("v1.2.0"));
        assert_eq!(newest_tag("[]").unwrap(), None);
    }

    #[test]
    fn outcomes() {
        let newer = evaluate("1.5.1", Some("v1.6.0".into()));
        assert_eq!(
            newer,
            Outcome::Newer {
                latest: "1.6.0".into()
            }
        );
        let m = newer.message("1.5.1");
        assert!(m.contains("1.6.0") && m.contains(RELEASES_URL), "{m}");
        for latest in ["v1.5.1", "v1.5.0", "v1.5.1-rc.1"] {
            assert!(
                matches!(
                    evaluate("1.5.1", Some(latest.into())),
                    Outcome::UpToDate { .. }
                ),
                "{latest}"
            );
        }
        // o versiune finală este mai nouă decât pre-versiunile ei, și invers nu
        assert!(matches!(
            evaluate("1.6.0-alpha.2", Some("v1.6.0".into())),
            Outcome::Newer { .. }
        ));
        assert_eq!(evaluate("1.5.1", None), Outcome::Nothing);
    }
}
