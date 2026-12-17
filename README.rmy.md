# VERIGA — kontrolipen le linkurengo (nezavisno realizipen)

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · **Romani čhib** · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Skinipen:** https://veriga.chiuta.ro/#descarca · https://github.com/chiuta/VERIGA/releases/tag/v1.5.1

Versia: 1.5.1 · Palutni nevolipen: 22 novembre 2026 · Sajto le prezentacijako: https://veriga.chiuta.ro

Jekh 64-bitoski aplikacia ano Rust vaś Windows, macOS thaj Linux (x86-64 thaj ARM64), save pharol jekh websajto
vaj jekh lokalno papko thaj kontrolil leske linkuria. Si la trin forme save si jekh sikavno modelo le rezultatengo:

| Forma | Kaj | So kerel |
|---|---|---|
| `veriga` (CLI) | terminalo, CI, kontejnerura (statiko musl binaro) | kompleto kontrolipen, raporturia, kodo andar o iklyipen |
| `veriga-gui` | nativo desktopo (egui) | tabela save šaj rigyares thaj filtrines, panel le detaliengo, pauza/stopo, eksporto |
| `web/veriga.html` | sa savo brauzeri, jekh fajlo, offline | analiza le lokalone papkosko, online sajto (ando kufia le CORS), lista URL |

O sesiuni (`.veriga`, JSON) šaj te zumaven pe maškar e trin forme.

## So kontrolil

- **HTML linkuria**: `a`, `area`, `img` (+`srcset`, `data-src`), `source`, `video`/`audio`/`track`, `embed`, `object`/`param`,
  `applet`, `iframe`/`frame`, `script`, `link` (stilo, ikonuri, preload), `form[action]` (sar kamel calo), `input[type=image]`,
  `background=`, `meta refresh`, `og:image`/`twitter:image`, `cite`, SVG `image`/`use`, `<base href>`.
- **CSS**: `url(...)` thaj `@import`, andar e `.css` fajlia sar thaj andar `<style>` thaj e atributura `style`.
- **Protokoluria**: HTTP/HTTPS (HEAD thaj, te naj, GET), `file://` thaj lokale droma, FTP (autentifikacia, `SIZE`/`CWD`),
  `mailto:` (sintaksa).
- **Redirekcie**: kompleto zindzira le kodenca le stareste, arakhipen le ciklurengo, ličimo so šaj te del, opcia „e redirekcie si zurale“.
- **Ankore `#fragment`**: kontrolime ando pharde pagine (`id` thaj `name`).
- **Orfano fajlia**: fajlia andro direktoriumo le sajtosko pe save naj ni jekh link.
- **Lokhe diferencie le bare/cire literengo** ando lokale droma (kerel buti pe Windows/macOS, phagel pe Linux).
- **robots.txt** (grupe, `Allow`/`Disallow` le `*` thaj `$`, `Crawl-delay`) thaj lipen le linkurengo andar **sitemap.xml**.
- **Dikhipena**: dublo/naj titluria, mule jevaba, statistika pal o tipo MIME.
- Kodipena le literengo (header, BOM, `<meta charset>`) — andre le purane pagine ano Windows-1250.

## Maškarutne opcie

Paralele threaduria thaj ličimo pe jekh host, timeout, neve zumavipena (le `Retry-After` pharde), maksimalno ladipen, ličimo le URL,
avrutne linkuria va/na, „te ačhes ando direktoriumo“, ekskludil / na džal pal / numa kala (regex), avre internone hostura,
HTTP kodurja so si dikhle sar OK (sar 999), User-Agent, proksi (HTTP/SOCKS), Basic autentifikacia (numa vaš internone hostura),
headerura thaj cookie, nevalide certifikatura, ačhipen maškar e rodipena.

`--honor-nofollow` — le linkuria markirime le `rel="nofollow"` si kontrolime vi akana (HTTP stare), numa e fokusno pagina na pharol pe vaś aver linkuria; sar si dino sistemo, si ndžipime. Le `--report-rel`, le `rel` tokenuria sakone linkoskere (bi diferenca maškar bare thaj cire literi, jekhutne) si vi raportime ano JSON (`rel`), CSV/TSV (kolona `Rel`) thaj paše le phagle linkuria ando tekstualno raporto; bi leste kala iklyipena si sar ando v1.1.0.

`--check-schemes` — kontrolil e sintaksa le adresengi `tel:`, `geo:` thaj `data:` (RFC 3966, RFC 5870, RFC 2397 le Fetch tolerancia pal base64); na kerdol ni jekh rodipen ando rrjeta. E nevalide si raportime sar „Nevalido URL“ le sebepesa; e adrese `data:` maj bare de 1 MiB si raportime sar nakontrolime. Sar si dino sistemo, si ndžipime (kala sheme si ignorime bi lafo).

`--check-link-names` — kalkulil o ime so si dikhlo le sakone `<a href>` (aria-labelledby, aria-label, content le `alt` le fotografiengo, pale `title`; garude content si ignorime) thaj raportil linkuria bi ime vaj numa le punktuacijaha (WCAG 2.4.4 / 4.1.2) ando tekstualno thaj JSON raporto (`a11y`). `--check-ambiguous-names` ladil jekh informativno nota kana jekhe imena (bi diferenca maškar bare thaj cire literi) sikavena pe diferente adrese ando jekh pagina. Duj si ndžipime sar si dino sistemo.

`--check-link-header` — genil e HTTP `Link` header fielduria (RFC 8288) le pharde pagengere thaj kontrolil sakone phendo cilj sar sa aver link (sursa = e rodimi pagina, sikavdi sar „Link header: …“; le `rel` tokenuria si ačhade). E phagle valoria si hramime le avertismentosa (tekstualno/JSON raporto, `warnings`); si genime maksimum 100 linkuria pe jekh jevabo. Sar si dino sistemo, si ndžipime.

`--check-seo-links` — kontrolil `rel="canonical"` (phaglo cilj, redirekcimo cilj raportime avri, but diferente canonical ando jekh pagina; jekh canonical so sikavel pe e pagina korkori si lačho, vi genimo andar o `Link` header le `--check-link-header`) thaj e valoria `hreflang` pe `link rel=alternate` / `a` (numa e BCP 47 sintaksa, bi IANA registro; `x-default` si dino sar avrutni konvencia, na sar zurali). Rezultatura si ando tekstualno thaj JSON raporto (`seo`). Sar si dino sistemo, si ndžipime.

`--check-mixed-content` — pe `https:` pagine, raportil sub-resursuria ladime pe `http:` (mixed content): fotografie, audio thaj video si „opcionalno blokibile“; scripturia, stilo fajlia, preloaduria, iframes, objekturia, fontura, CSS `@import` thaj aktie le formengere si „blokibile“. E sade navigacioni linkuria na si sub-resursuria; `localhost`, `127.0.0.0/8` thaj `[::1]` ni kana si raportime; jekh header `Content-Security-Policy: upgrade-insecure-requests` ladil jekh nota ando than te anulil o rezultato; jekh `https:` sub-resurso so redirekcil pe `http:` si vi raportimo. Rezultatura si ando tekstualno thaj JSON raporto (`mixed`). Sar si dino sistemo, si ndžipime.

`--check-feeds` — genil RSS 2.0 thaj Atom 1.0 feeduria arakhle prekal `<link rel="alternate" type="application/rss+xml|application/atom+xml">` (vaj sa savo XML jevabo kana si pharlo) thaj kontrolil e linkuria andre lende: channel/item `link`, `comments`, `enclosure@url`, `source@url`, image `url`/`link`, jekh stabilno `guid`, Atom `link@href` (naj `rel` = alternate), `content@src`, thaj linkuria ando escape/CDATA HTML deskripcie thaj ando Atom `html`/`xhtml` content. E relative adrese džan pal `xml:base`, pale pal e adresa le feedosko. Phaglo XML vaj jekh dokumento so naj feed del jekh avertismento thaj ni jekh link. Sar si dino sistemo, si ndžipime.

`--check-sri` — verifikil o atributo `integrity` le `<script src>` thaj `<link rel=stylesheet|preload|modulepreload>`: sintaksa (standardo base64, lačhi lungimos le digestosko), pindžarde algoritmurja (sha256/384/512 — o maj zuralo so si ode hot phenel, sa savi leski valoria šaj te ažutil), o SHA-2 digesto le skinde bajtengo, thaj CORS vaś resursuria avrijal o origino (atributo `crossorigin` thaj jekh lačho `Access-Control-Allow-Origin`). Verdiktura: ažutil / na ažutil / nevalido sintaksa / naj pindžardo algoritmo / naj CORS / nakontrolime; `integrity` pe avre elementuria si nota sar na aplikabilo. E resursuria si skinde kompleto (GET) numa kana jekh link mangel e kontrola. Rezultatura si ando tekstualno thaj JSON raporto (`sri`). Sar si dino sistemo, si ndžipime.

`--check-cert-expiry` / `--cert-warn-days N` (sistemo 14) — genil o TLS certifikato le lastuno so sako `https` host:port sikavel ando kontrolipen thaj raportil jekh data pe host:port le numero le linkurengo kontrolime odothe: nakhlo, na valido hari, nakhel ando N dive (prago; `0` = numa nakhle), na genibilo, vaj jekh ime so na ažutil le ni jekhe SAN dromesa. Kerel buti vi le `--insecure`. Jekh proksi so astarel o TLS sikavel pesko certifikato; jekh phagli sasti ora na šaj te si arakhli. Rezultatura si ando tekstualno thaj JSON raporto (`certs`). Sar si dino sistemo, si ndžipime.

## Bilovengere, etikane proksiuria

Alosar jekh preset le `--proxy-preset tor|tor-browser|warp` (lista le `--list-proxy-presets`), vaj ando GUI telal „Bilovengero etikano proksi…“. Sa e presetura si lokale SOCKS5 endpointuria (`socks5h://127.0.0.1:…`), uso kava e imena si rezolvime le proksiposke, na tire sistemosko. Tor (volontersko, bi profito, putardo kodo) si e rekomandimi alosarin; e kontrola si ličimi pe 4 threaduria thaj 2 konekcie pe server thaj nesave sajtura phandena e Tor iklyipena, uso kava ažukar fal'ši „phagle linkuria“. Cloudflare WARP si bilovengero numa si komercialno servisi le phandlo klijentosa. E listi le putarde publike proksiurenge naj ladime le zorasa: si but drom kompromitime vaj astaren o trafiko. Tiro korkoro proksi si vi akana ando `--proxy`.

## Raportura

Korkoro HTML (putrel sa kaj), CSV, TSV, JSON, teksto, sitemap.xml, jekh sajtosko kašt, jekh sesia `.veriga`.
**Pale kontrolipen le phagle linkurengo** andar jekh garuvdi sesia (`--recheck`, jekh buton ando GUI/web).

**Alias adrese** (`--report-aliases`): diferente hramipena le jekhe adresakere (host lipen, sistemo port, bi trebuipen procentualo kodime literi, dot segmenturja) si listime sar informativne grupe ando tekstualno thaj JSON raporto (`aliases`); path/query bare-cire literi, ordino le parametrengo, e finalo slash thaj `www.` ni kana si grupime. O tracking si ličimo pe memorie (100.000 adrese, 10 hramipena pe adresa, 20 pagine pe hramipen). `--canonical-urls` maj avri kerel jekh kontrola le kale hramipenenge (thaj raportil e normalizime adresa); sar si dino sistemo, e URL si kontrolime thaj raportime sar si hramime, sar ando v1.1.0. Avre opcie ndžipime sar si dino sistemo: `--xml-encoding` (te pharol `<?xml encoding=…?>` kana naj ni header ni meta charset).

**SARIF 2.1.0** (`-o report.sarif`): e phagle linkuria ovel `error`, e redirekcie / 401-403 / mule jevaba `warning`, e nakhade vaj orfano elementuria `note`; e lača linkuria na si iklistime. O than si e pagina (vaj o fajlo) kaj si o link, sar URI; `region.startLine` si hramime numa kana si džanlo o rando (o rezultatura le pharipnastar akana naj ni jekh rando, vaj si nakhado). O iklyipen si determinisitko thaj hramime atomikane.

**JUnit XML** (`-o report.junit`): jekh `testsuite` pe sako sursa pagina, jekh `testcase` pe sako kontrolime link (`name` = cilj, `classname` = sursa pagina). E phagle linkuria si `failure`; e timeoutura / naj konekcia si `error`; e nakhade vaj numa-pale-dikhipnaske elementuria si `skipped`; e nelegale XML 1.0 literi ovel U+FFFD. E orfano fajlia naj linkuria thaj si ačhade avri.

## CLI

```bash
veriga https://example.com -o report.html -o broken.csv --only-broken
veriga ./site --orphans ./site --fragments -o report.html          # local folder + orphans
veriga https://example.com --sitemap --stay-in-dir -d 4 -t 50
veriga --recheck session.veriga -o report.html                      # broken links only
veriga https://example.com --ignore-status 999 --exclude '/logout' -o s.veriga
```

O kodo andar o iklyipen `2` te si arakhle phagle linkuria (ažutil ando CI); `--no-fail` ndžipil les. `veriga --help` listil sa. O kodo andar o iklyipen `3` te o kerdipen sas anulime vaj kerdo cinro le `--max-urls` / `--max-per-pattern` (crawler lovuria, sistemo 5000 pagine pe jekh path šablono); `3` si maj uso `2`. `veriga check URL` si jekh le `veriga URL`.

## Kerdipen

```bash
cargo build --release                 # veriga + veriga-gui
cargo build --release -p veriga-cli   # CLI only
cargo test --workspace
```

O workflow `.github/workflows/build.yml` kerel arhive vaś: Windows x64/ARM64, macOS Intel/Apple Silicon,
Linux x64/ARM64 (glibc, le GUI), Linux x64/ARM64 vaś maj purane distribucie (`-glibc2.17`: CentOS/RHEL 7+, Debian 8+, Ubuntu 14.04+, le GUI) thaj Linux x64/ARM64 (musl, statiko CLI). O `Dockerfile` kerel jekh minimalno imaž le CLI.

## Video sikavnipena

Deš cire sikavnipena, kerde pe e čačo aplikacia, le subtitlurja ano 8 čhiba (ro, en, fr, it, es, pt, de, hu): o prvo skenipen, filturia, detalie le linkoskere, opcie, eksporto, Guardian (kamlipena; domenuria, harta, trendurja), komanda linija, e HTML versia thaj e portabilno versia. Dikh len pe https://veriga.chiuta.ro/#tutoriale vaj lel e fajlia andar `assets/tutorials/`: sako `.mp4` si le sa 8 subtitle trackurja, thaj e `.vtt` fajlia si paše. Bi zuvlo; e rovlipena si ando subtitlurja.

## Portabilno versia (PortableApps.com)

VERIGA avel vi sar jekh **PortableApps.com Format 3.9** paketo, `VERIGAPortable_<version>_Multilingual.zip` (resursuria le releaseskere). Putar les kaj kames (USB, sinkronizime papko) thaj starti `VERIGAPortable.exe`.

- Sa so kerel e aplikacia ačhel ando `Data\` (e Guardian stare ando `Data\.veriga`); ni sar na si hramime ando registro vaj `%APPDATA%`. Te našavel `Data\` si bi dar: kerdol pale.
- O launcher alosarel e x64 vaj ARM64 kerdipen pal e nativo arhitektura; `VERIGAPortable.exe session.veriga` putarel jekh garuvdi sesia (fajlo asociacia `.veriga`).
- O CLI si `App\VERIGA\veriga.exe`. O layout si kontrolimo ando CI le `portableapps/validate.py`; o kodo le launcherosko si `crates/veriga-launcher`.
- O oficialo `.paf.exe` instaleri si kerdo le PortableApps.com Installer (jekh Windows instrumento); o papko si dejà ando mangljo layout.

## Paketimen vaś mobilura thaj serverura

PWA (instalibilno, offline): <https://veriga.chiuta.ro/app/> · Termux: `packaging/termux/install.sh` · Docker: `docker run --rm ghcr.io/chiuta/veriga check https://example.org` · systemd timer, `.deb`/`.rpm`, Kubernetes CronJob thaj jekh **YunoHost** paketo: dikh [`packaging/`](packaging/README.md). Jekh nativo Android APK naj dino.

## E versia ano jekh HTML fajlo

`web/veriga.html` kerel buti 100% ando brauzeri, bi server:

- **Lokalno papko** (ikal o papko le sajtosko ando brauzeri, vaj „Alosar papko“): kompleto kontrolipen le internone linkurengo, CSS, ankorengo, orfanonengo,
  le diferencie le bare/cire literengo, le dublo titlurengo. Kate naj ni jekh ličimo le brauzerosko.
- **Online sajto**: jekh brauzeri na šaj te genel e HTTP stare le avre domenurengo (CORS). Kompleto rezultatura kana o fajlo si putardo andar o
  jekh sajto, vaj prekal tiro korkoro CORS proksi (šablono `https://proxy/?u={url}`). Avrilye e avrutne linkuria si markirime
  *na kontrolibile* te o server dela jevabo, vaj *naj konekcia* te na — ni kana jekh fal'šo „OK“.
- **Lista URL / pastime HTML**.
- Na kontrolil FTP thaj na genel robots.txt (ličimi le brauzerosko). Vaś kala xasnisar o CLI/GUI.

## Guardian — kamlipen, istoria, konformitate

VERIGA si le vi e funkcie jekhe „linkosko arakhipnaske“ (inspirime le WordPress plugin *Trade-Free Link Guardian*), numa sar jekh nezavisno instrumento so kerel buti pe **fajlia**: HTML, Markdown, WordPress eksporto (WXR `.xml`, le meniurenca), thaj sitemapuria.

* **Determinisitka kamlipena, kontrolime live** — `scheme_typo` (`htp://`, `https//`), `unmangle` (duplo schema, `%20`, finalo punktuacija), `missing_scheme` (`www.…`), `tracking` (`utm_*`, `fbclid`, `gclid`…), `protocol` (http→https), `www` (konsistencia), `redirect` (numa 301/308). Jekh kamlipen si kerdo korkoro **numa te e nevi URL ladilo lačhes**; bi kontrola ačhel jekh „propozicia“.
* **Kamlipena le vastenca** — ladipen le URL, „ladipen avri le linkostar“ (ačhel o teksto), rodipen ando Wayback Machine (opt-in, ni kana akhardo korkoro).
* **Siguranca** — jekh backup pe sako lipen, jekh žurnalo le ladipenengo, sakone vaj sakone lipneskero **undo** (bajto pe bajto, vi `&amp;`); si hramime numa e bajturja andre ando span.
* **401/403 = „te dikhes pale“**, na jekh phaglo link (jekh opcia, ndžipime sar si dino sistemo).
* **Dikhipena thaj raportura** — domenuria, harta le sastipnaskiri pe pagine, „kenva“ dikhipen, redirekcie (stabilne/vaxtune), content drift (titlo/H1 pal o angluno lipen), nevi/rezolvime, trendurja andar e istoria, jekh periodikano **raporto le konformitateske**, jekh badge le efektosko (ando meniu vaj pe ≥ 3 pagine). E CSV eksporturia neutralizin e celule le formulenge.
* **404 andar e access logs** (Apache/nginx), le sugestie le redirekcienge thaj `.htaccess` eksporto.
* **Planifikipen** — `veriga wizard` (4 pasi) hramil `veriga-guardian.json`; `veriga watch --config … [--once]` si startime periodikano (vaj andar cron/Task Scheduler), ačhel e istoria, kamlil korkoro e alosarde regule thaj informil prekal webhook vaj `sendmail`.

```
veriga lint ./site                       # offline analysis
veriga fix ./site --session s.veriga     # propose + verify live (dry run)
veriga fix ./site --apply                # write, with a backup and a journal
veriga fix ./site --unlink https://dead.example/x --apply
veriga undo --list ; veriga undo --run 20261027-173720
veriga log404 access.log --known s.veriga -o redirect.htaccess
veriga guardian s.veriga --prev old.veriga --record -o guardian.html
veriga compliance s.veriga --days 30 -o compliance.html
```

GUI: o buton **🛡 Guardian**. HTML versia: e sekcia **Guardian** (e paruvdipena si kerde ando memorie; skines e fajlia vaj hramis len ando jekh papko kaj o brauzeri mukhel; e live kontrola si ličimi le CORS).

**So na šaj te ovel pale kerdo andar jekh WordPress plugin:** o rodipen `old slug` ando databaza, o hook le editoresko save, WP-Cron, multisite thaj `wp_mail`. Ando lengo than: WXR import, fajlia pe disko, `watch`/cron thaj `sendmail`/webhook. E lista le funkcienge sas kerdi pale andar e publiko dikhipen thaj andar e purane vorbe, na andar o kodo le pluginosko.

Ažutin o projekto: https://www.buymeacoffee.com/echo.of.the.strings

## Džanle ličimata

- **Rrjetako arakhipen:** e kontrola le privatne adresengi rezolvil o host, pale o HTTP klijento rezolvil les pale (si jekh DNS-rebinding prozoro); starti VERIGA pe nepačivale sajturja andar jekh rrjeta so na šaj te phagel pe privatne diapazonuria.
- **`veriga watch`** genel sistemo `./veriga-guardian.json` andar o akanutno direktoriumo, thaj kova fajlo šaj te phenel jekh `sendmail` komanda thaj e sursi vaś te hramol pale: na starti les ando jekh direktoriumo kaj na pačas.
- Na bičhal raportura le e-mailosa (SMTP) thaj na arakhel orfanonen prekal FTP — numa ando jekh lokalno direktoriumo.
- E stisnime `.xml.gz` sitemapuria si genime (gzip si arakhlo andar e pralune bajturja, na andar o extensia); e dekompresime baripen si ličimo pe 50 MB thaj jekh sitemap si genimo dži ke leski praluni 50.000 URL.
- E pagine so kerel e linkuria le JavaScriptoha na si renderime (naj brauzeri engine); si analizime o HTML so si dino.
- E grafiko interfejso sas probimo numa pe jekh virtualno ekrano (Linux/X11): crawl, filturia, detalie panel thaj Guardian. E Windows thaj macOS kerdipena si kerde le CI numa na si probime interaktivno.

## Pal e marka „clean-room“

VERIGA si jekh **nezavisno realizipen**, na jekh dokumentimo clean-room. Ni jekh formalno procedura clean-room le duj ekipenca (alag analiza thaj
realizipnaskere ekipe, verifikime specifikacie) na sas aplikimi, thaj e istoria le repozitoriumosko ajavel le jekh bari commit. O kodo sas hramime andar o
generalo ačhipen le linkuri kontrolipnaskere thaj andar publike specifikacie (HTML, CSS, HTTP, robots.txt/RFC 9309, FTP, sitemaps.org). Kova ke ni jekh kodo vaj ni jekh executabilno fajlo le avrenge link kontrolipnaskere na sas xasnime si e autoroskiri deklaracia; na si dokazime. E sesie le kerdipnaskere sas dikhle numa ando kotor, thaj kova ke nas kava xasnipen ando kotora so na sas dikhle na šaj te sikavel pes. O lil le proveniensaki thaj le putarde punkturia si ando
[docs/clean-room/PROVENANCE.md](docs/clean-room/PROVENANCE.md).

Licenca: MIT.


## Siguranca thaj o model le dukhengo

VERIGA kerel buti le nepačivale content (websajtura, eksportime fajlia, konfiguracie fajlia). Sistemo arakhipena:

- **Anti-SSRF:** e privatne/lokale cilurja (127.0.0.0/8, RFC1918, link-local, `localhost`, `.local`, IPv6 ULA) si phandle, vi pal jekh redirekcia. Eksplicito iklyipen: `--allow-private` (CLI) / o checkbox ando GUI. *Ličimo:* o DNS rebinding maškar e kontrola thaj e konekcia naj kompleto phandlo.
- **E senzitivne headerura** (`Authorization`, `Cookie`, API kluče) si bičhade numa pe e internono origino, ni kana pe avre hosturia vaj pal jekh avrutni redirekcia.
- **Injekcia filtro vaś e kamlipena:** jekh nevi URL (sar jekh dušmano `Location`) so si la vodeskere, `<`, `>`, thaj pokoj, backtickuria, backslashuria vaj parantezi ando Markdown si čhido avri (`unsafe_url_for` / `gUnsafeUrl`).
- **Siguro hramipen:** jekh jekhutno backup, atomikane hramipen, kooperativo phandipen, pale kontrola le contentoske angla o aplikipen (TOCTOU), ačhipen le permisienge/symlinkurengo; e purane propozicie si čhide avri, na aplikime pe nalačhe pozicie.
- **CSV eksporto** arakhlo katar formule (`=`, `+`, `-`, `@`).
- **Informipena:** `sendmail` si trubul te ovel jekh absoluto drom; na xasnis konfiguracie fajlia andar nepačivale sursi (šaj te kerel te startil jekh alosardo binaro).
- **Džanle ličimata:** o escape-ime HTML ando WXR na si skenimo (fal'še negativa); e web versia si ličimi le CORS; `lint` iklel le kodosa 2 kana si le arakhlipena.

## Standardura thaj konformitate (kontrolime 29.10.2026)

| Fokusi | Stari |
|---|---|
| Rust | edition **2024**, MSRV **1.88** (core + CLI; lengere dependencie phenen maksimum 1.88), GUI **1.95** (egui 0.37); `cargo clippy -- -D warnings` thaj `cargo fmt --check` ujo; `--locked` ando CI |
| Dependencie | reqwest 0.13 (rustls + platform verifier, HTTP/2, gzip/brotli/zstd), scraper 0.29, jiff 1.0, eframe/egui 0.37, rfd 0.17; `cargo audit` 0 vulnerabilitatea; `cargo deny` (advisories, licenses, sources, bans) |
| robots.txt | **RFC 9309**: jekhe grupe, eksakto ažutipen pe o product token, procentualo/UTF-8 normalizipen, `*` thaj `$`, e maj lungo regula zuralil (Allow kana si jekhe), 500 KiB ličimo, 4xx ⇒ mukhlo, 5xx/rrjeta ⇒ nadostupno, e kontrola džal maj dur (jekh mulo sajto si sikavdo sar phaglo, na „0 phagle“); e prvi pagina ni kana si phandli le robots.txt |
| HTTP | RFC 9110: `Retry-After` (sekundi/data) pe 429/503, redirekcie 301/302/303/307/308, relativo `Location`, `HEAD` thaj, te naj, `GET` |
| URL | WHATWG URL / IDNA (UTS 46) prekal o `url` crate (le `idna`) |
| Sitemap | sitemaps.org 0.9 (index + urlset) |
| Web (veriga.html) | **WCAG 2.2 AA** (axe-core 4.14: 0 violacie, svetlo/tamno tema), WAI-ARIA APG tabs le tastatura, `prefers-reduced-motion`, `forced-colors`, cilurja ≥ 24 px, `status`/`progressbar` regiuni; **CSP** le hashurja (bi `unsafe-inline` vaś scripturia), `referrer: no-referrer`; e eksportime raportura si le pengero CSP |
| Supply chain | `LICENSE` (MIT), `SECURITY.md`, `deny.toml`, Dependabot, releaseuria le SHA-256 sumenca thaj jekh atestacia le proveniensaki (Sigstore/SLSA), ni jekh action le trito ando publikipen |

Web probe: `cd web/tests && npm install && npx playwright install chromium && npm test`. Pal sakone paruvipen ando `veriga.html`: `python3 web/stamp-csp.py web/veriga.html`.
