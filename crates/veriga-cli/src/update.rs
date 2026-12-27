//! `veriga check-update`: întreabă, doar la cerere, dacă există o versiune mai nouă.

use anyhow::{Result, anyhow};
use clap::{CommandFactory, FromArgMatches, Parser};
use veriga_core::i18n::{self, tr};
use veriga_core::{trf, update};

#[derive(Parser, Debug)]
#[command(name = "veriga check-update")]
struct Args {
    /// Limba: ro sau en (implicit: din LANG / VERIGA_LANG)
    #[arg(long)]
    lang: Option<String>,
    /// Proxy (http://, https://, socks5://)
    #[arg(long)]
    proxy: Option<String>,
    /// Preset de proxy: tor, tor-browser, warp
    #[arg(long, value_name = "PRESET", conflicts_with = "proxy")]
    proxy_preset: Option<String>,
}

fn localized_command() -> clap::Command {
    let cmd = Args::command().about(tr(
        "Verifică, doar la cerere, dacă există o versiune nouă (contactează api.github.com; nu descarcă nimic)",
        "Check, only when asked, whether a newer version exists (contacts api.github.com; downloads nothing)",
    ));
    if !i18n::is_en() {
        return cmd;
    }
    cmd.mut_arg("lang", |a| {
        a.help("Language: ro or en (default: from LANG / VERIGA_LANG)")
    })
    .mut_arg("proxy", |a| a.help("Proxy (http://, https://, socks5://)"))
    .mut_arg("proxy_preset", |a| {
        a.help("Proxy preset: tor, tor-browser, warp")
    })
}

fn proxy_url(a: &Args) -> Result<Option<String>> {
    let Some(id) = &a.proxy_preset else {
        // `--proxy ""` înseamnă fără proxy: altfel mesajul ar spune că serverul nu vede adresa ta
        return Ok(a.proxy.clone().filter(|p| !p.trim().is_empty()));
    };
    let p = veriga_core::proxy::preset(id).ok_or_else(|| {
        anyhow!(trf!(
            "preset de proxy necunoscut „{}” (vezi veriga --list-proxy-presets)",
            "unknown proxy preset “{}” (see veriga --list-proxy-presets)",
            id
        ))
    })?;
    Ok(Some(p.url.to_string()))
}

pub async fn dispatch() -> Result<()> {
    let argv: Vec<std::ffi::OsString> = std::env::args_os().collect();
    i18n::set(&crate::pick_lang(&argv));
    let args = std::iter::once("veriga check-update".into()).chain(argv.into_iter().skip(2));
    let a = match localized_command().try_get_matches_from(args) {
        Ok(m) => Args::from_arg_matches(&m).unwrap_or_else(|e| e.exit()),
        Err(e) => e.exit(),
    };
    let proxy = proxy_url(&a)?;
    eprintln!("{}", update::notice(proxy.is_some()));
    match update::check(proxy.as_deref()).await {
        Ok(o) => println!("{}", o.message(update::CURRENT)),
        Err(e) => {
            eprintln!("{}: {e}", tr("Nu s-a putut verifica", "Could not check"));
            std::process::exit(1);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preset_becomes_its_proxy_address() {
        let a = Args::try_parse_from(["veriga check-update", "--proxy-preset", "tor"]).unwrap();
        assert_eq!(
            proxy_url(&a).unwrap().as_deref(),
            Some("socks5h://127.0.0.1:9050")
        );
        let a = Args::try_parse_from(["veriga check-update", "--proxy", "http://h:1"]).unwrap();
        assert_eq!(proxy_url(&a).unwrap().as_deref(), Some("http://h:1"));
        let a = Args::try_parse_from(["veriga check-update", "--proxy", " "]).unwrap();
        assert_eq!(proxy_url(&a).unwrap(), None);
        let a = Args::try_parse_from(["veriga check-update"]).unwrap();
        assert_eq!(proxy_url(&a).unwrap(), None);
        let a = Args::try_parse_from(["veriga check-update", "--proxy-preset", "x"]).unwrap();
        assert!(proxy_url(&a).is_err());
    }
}
