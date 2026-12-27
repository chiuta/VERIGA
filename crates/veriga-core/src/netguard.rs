//! Protecție anti-SSRF: adrese private / loopback / link-local nu sunt contactate
//! decât dacă utilizatorul a cerut explicit (singura excepție: gazda privată dată explicit ca start; un start file:// nu exceptează nimic).

use std::net::IpAddr;

pub fn ip_is_private(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v) => {
            let o = v.octets();
            v.is_loopback()
                || v.is_private()
                || v.is_link_local()
                || v.is_unspecified()
                || v.is_broadcast()
                || v.is_multicast()
                || (o[0] == 100 && (o[1] & 0xc0) == 64) // CGNAT 100.64/10
                || o[0] == 0
                || (o[0] == 192 && o[1] == 0 && o[2] == 0) // 192.0.0.0/24
                || (o[0] == 198 && (o[1] & 0xfe) == 18) // benchmark 198.18/15
        }
        IpAddr::V6(v) => {
            if let Some(m) = v.to_ipv4_mapped() {
                return ip_is_private(IpAddr::V4(m));
            }
            let s = v.segments();
            let o = v.octets();
            let embedded = |a: u8, b: u8, c: u8, d: u8| {
                ip_is_private(IpAddr::V4(std::net::Ipv4Addr::new(a, b, c, d)))
            };
            // IPv4-compatibil ::a.b.c.d (::/96, în afară de :: și ::1, tratate mai jos)
            if s[..6].iter().all(|x| *x == 0) && !v.is_loopback() && !v.is_unspecified() {
                return true;
            }
            // NAT64 64:ff9b::/96 — adresa IPv4 încorporată
            if s[..6] == [0x64, 0xff9b, 0, 0, 0, 0] && embedded(o[12], o[13], o[14], o[15]) {
                return true;
            }
            // IPv4-translated (SIIT) ::ffff:0:a.b.c.d
            if s[..6] == [0, 0, 0, 0, 0xffff, 0] && embedded(o[12], o[13], o[14], o[15]) {
                return true;
            }
            // 6to4 2002::/16 — adresa IPv4 încorporată în biții 16..48
            if s[0] == 0x2002 && embedded(o[2], o[3], o[4], o[5]) {
                return true;
            }
            v.is_loopback()
                || v.is_unspecified()
                || v.is_multicast()
                || (s[0] & 0xfe00) == 0xfc00 // ULA fc00::/7
                || (s[0] & 0xffc0) == 0xfe80 // link-local fe80::/10
                || (s[0] & 0xffc0) == 0xfec0 // site-local (depreciat) fec0::/10
        }
    }
}

/// Nume care indică rețele locale, fără DNS.
pub fn name_is_local(host: &str) -> bool {
    let h = host.trim_end_matches('.').to_ascii_lowercase();
    h == "localhost"
        || h.ends_with(".localhost")
        || h.ends_with(".local")
        || h.ends_with(".internal")
        || h.ends_with(".lan")
        || h.ends_with(".home.arpa")
        || h.ends_with(".intranet")
        || h.ends_with(".corp")
        || !h.contains('.') && h.parse::<IpAddr>().is_err()
}

/// Verificare sincronă (literal IP sau nume local). Pentru DNS vezi [`host_is_private`].
pub fn host_is_private_syntactic(host: &str) -> bool {
    let h = host.trim_matches(|c| c == '[' || c == ']');
    if let Ok(ip) = h.parse::<IpAddr>() {
        return ip_is_private(ip);
    }
    name_is_local(h)
}

/// Verificare completă: literal, nume local sau rezolvare DNS spre adrese private.
///
/// Un nume negăsit privat aici (public sau nerezolvabil) este reținut: [`GuardedResolver`] îl verifică
/// din nou în clipa conectării.
pub async fn host_is_private(host: &str, port: u16) -> bool {
    if host_is_private_syntactic(host) {
        return true;
    }
    let h = host.trim_matches(|c| c == '[' || c == ']');
    if h.parse::<IpAddr>().is_ok() {
        return false;
    }
    match tokio::net::lookup_host((h, port)).await {
        Ok(addrs) => {
            let private = addrs.into_iter().any(|a| ip_is_private(a.ip()));
            if !private {
                remember_public(h);
            }
            private
        }
        // Și un eșec de rezolvare se reține: un server DNS ostil poate răspunde întâi cu SERVFAIL
        // și apoi, la conectare, cu o adresă privată.
        Err(_) => {
            remember_public(h);
            false
        }
    }
}

/// Textul erorii date de [`GuardedResolver`]; `check::classify_error` îl recunoaște și raportează
/// legătura ca „omisă (anti-SSRF)”, nu ca eroare de DNS.
pub const REBIND_BLOCKED: &str = "veriga: private address at connect time (anti-SSRF)";

/// Numele de gazdă pe care verificarea anti-SSRF le-a găsit publice (litere mici, fără punct final).
fn public_names() -> &'static std::sync::Mutex<std::collections::HashSet<String>> {
    static NAMES: std::sync::OnceLock<std::sync::Mutex<std::collections::HashSet<String>>> =
        std::sync::OnceLock::new();
    NAMES.get_or_init(Default::default)
}

fn name_key(host: &str) -> String {
    host.trim_end_matches('.').to_ascii_lowercase()
}

pub(crate) fn remember_public(host: &str) {
    if let Ok(mut set) = public_names().lock() {
        set.insert(name_key(host));
    }
}

/// Un nume trecut de verificare ca public nu are voie să se rezolve, la conectare, spre o adresă
/// privată. Numele care nu au trecut prin verificare (un proxy din rețeaua locală, gazda privată
/// dată explicit ca start, totul sub `--allow-private`) nu sunt atinse.
pub(crate) fn rebound(host: &str, addrs: &[std::net::SocketAddr]) -> bool {
    addrs.iter().any(|a| ip_is_private(a.ip()))
        && public_names()
            .lock()
            .map(|set| set.contains(&name_key(host)))
            .unwrap_or(true)
}

/// Rezolvator DNS pentru clienții HTTP: închide fereastra de „DNS rebinding” dintre verificarea
/// anti-SSRF (o rezolvare) și conexiunea propriu-zisă (altă rezolvare, făcută de clientul HTTP).
/// Un server DNS ostil poate răspunde întâi cu o adresă publică și apoi cu 127.0.0.1 sau
/// 169.254.169.254; a doua rezolvare este cea folosită la conectare, deci aici se verifică.
#[derive(Debug, Default, Clone, Copy)]
pub struct GuardedResolver;

impl reqwest::dns::Resolve for GuardedResolver {
    fn resolve(&self, name: reqwest::dns::Name) -> reqwest::dns::Resolving {
        let host = name.as_str().to_string();
        Box::pin(async move {
            let addrs: Vec<std::net::SocketAddr> =
                tokio::net::lookup_host((host.as_str(), 0)).await?.collect();
            if rebound(&host, &addrs) {
                return Err(Box::new(std::io::Error::new(
                    std::io::ErrorKind::PermissionDenied,
                    REBIND_BLOCKED,
                ))
                    as Box<dyn std::error::Error + Send + Sync>);
            }
            Ok(Box::new(addrs.into_iter()) as reqwest::dns::Addrs)
        })
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_name_checked_as_public_may_not_connect_to_a_private_address() {
        let sa = |s: &str| s.parse::<std::net::SocketAddr>().unwrap();
        let private = [sa("93.184.216.34:0"), sa("127.0.0.1:0")];
        let public = [sa("93.184.216.34:0")];
        // never checked (a LAN proxy, an explicit private start host): left alone
        assert!(!super::rebound("proxy.corp.example", &private));
        super::remember_public("Rebind.Example.");
        assert!(super::rebound("rebind.example", &private));
        assert!(super::rebound(
            "REBIND.example.",
            &[sa("[::ffff:169.254.169.254]:0")]
        ));
        assert!(!super::rebound("rebind.example", &public));
    }

    use super::*;

    #[tokio::test]
    async fn a_failed_first_lookup_does_not_leave_the_name_unguarded() {
        let name = "no-such-host.invalid";
        assert!(!host_is_private(name, 80).await);
        assert!(rebound(name, &["127.0.0.1:0".parse().unwrap()]));
    }

    #[test]
    fn classifies() {
        for h in [
            "127.0.0.1",
            "10.1.2.3",
            "192.168.0.1",
            "169.254.169.254",
            "[::1]",
            "::ffff:127.0.0.1",
            "fd00::1",
            "fe80::1",
            "100.64.0.1",
            "0.0.0.0",
            "localhost",
            "foo.local",
            "router",
            "metadata.internal",
            "::127.0.0.1",
            "::8.8.8.8",
            "64:ff9b::a9fe:a9fe",
            "64:ff9b::7f00:1",
            "2002:7f00:1::1",
            "2002:c0a8:0101::1",
            "fec0::1",
            "::ffff:0:7f00:1",
        ] {
            assert!(host_is_private_syntactic(h), "{h}");
        }
        for h in [
            "8.8.8.8",
            "example.com",
            "www.exemplu.ro",
            "2606:4700::1111",
            "64:ff9b::808:808",
            "2002:808:808::1",
        ] {
            assert!(!host_is_private_syntactic(h), "{h}");
        }
    }
}
