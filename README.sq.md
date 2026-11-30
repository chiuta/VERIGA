# VERIGA — kontrollues lidhjesh (zbatim i pavarur)

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · **Shqip** · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Shkarkimi:** https://veriga.chiuta.ro/#descarca · https://github.com/chiuta/VERIGA/releases/tag/v1.5.1

Versioni: 1.5.1 · Përditësuar së fundi: 22 nëntor 2026 · Faqja e prezantimit: https://veriga.chiuta.ro

Një aplikacion 64-bitësh në Rust për Windows, macOS dhe Linux (x86-64 dhe ARM64) që eksploron një faqe interneti
ose një dosje lokale dhe kontrollon lidhjet e saj. Vjen në tri forma që ndajnë të njëjtin model rezultatesh:

| Forma | Ku | Çfarë bën |
|---|---|---|
| `veriga` (CLI) | terminal, CI, kontejnerë (binar statik musl) | kontroll i plotë, raporte, kod daljeje |
| `veriga-gui` | desktop vendas (egui) | tabelë e renditshme/e filtrueshme, panel detajesh, pauzë/ndalim, eksport |
| `web/veriga.html` | çdo shfletues, skedar i vetëm, jashtë linje | analizë e dosjes lokale, faqe në linjë (brenda kufijve të CORS), listë URL-sh |

Sesionet (`.veriga`, JSON) janë të këmbyeshme mes të tri formave.

## Çfarë kontrollon

- **Lidhjet HTML**: `a`, `area`, `img` (+`srcset`, `data-src`), `source`, `video`/`audio`/`track`, `embed`, `object`/`param`,
  `applet`, `iframe`/`frame`, `script`, `link` (stile, ikona, preload), `form[action]` (opsionale), `input[type=image]`,
  `background=`, `meta refresh`, `og:image`/`twitter:image`, `cite`, SVG `image`/`use`, `<base href>`.
- **CSS**: `url(...)` dhe `@import`, si nga skedarët `.css`, ashtu edhe nga `<style>` dhe atributet `style`.
- **Protokollet**: HTTP/HTTPS (HEAD me kalim në GET si zgjidhje rezervë), `file://` dhe shtigje lokale, FTP (autentikim, `SIZE`/`CWD`),
  `mailto:` (sintaksa).
- **Ridrejtimet**: zinxhiri i plotë me kodet e gjendjes, zbulim ciklesh, kufi i konfigurueshëm, opsion «ridrejtimet janë gabime».
- **Spirancat `#fragment`**: kontrollohen në faqet e eksploruara (`id` dhe `name`).
- **Skedarë jetimë**: skedarë në drejtorinë e faqes që asnjë lidhje nuk i tregon.
- **Mospërputhje shkronjash të mëdha/të vogla** në shtigjet lokale (funksionon në Windows/macOS, prishet në Linux).
- **robots.txt** (grupe, `Allow`/`Disallow` me `*` dhe `$`, `Crawl-delay`) dhe nisja nga **sitemap.xml**.
- **Vëzhgime**: tituj të dyfishuar/mungues, përgjigje të ngadalta, statistika sipas llojit MIME.
- Kodimet e karaktereve (header, BOM, `<meta charset>`) — përfshirë faqet e vjetra në Windows-1250.

## Opsionet kryesore

Fije të njëkohshme dhe kufi për çdo host, afat kohor, riprovime (duke respektuar `Retry-After`), thellësia maksimale, kufiri i URL-ve,
lidhje të jashtme po/jo, «qëndro në drejtori», përjashto / mos ndiq / vetëm këto (regex), host-e shtesë të brendshëm,
kode HTTP të trajtuara si OK (p.sh. 999), User-Agent, proxy (HTTP/SOCKS), autentikim Basic (vetëm për host-et e brendshëm),
header-a dhe cookie-t, certifikata të pavlefshme, vonesë mes kërkesave.

`--honor-nofollow` — lidhjet e shënuara me `rel="nofollow"` kontrollohen prapë (statusi HTTP), por faqja e synuar nuk eksplorohet për lidhje të tjera; e çaktivizuar si parazgjedhje. Me `--report-rel`, tokenët `rel` të çdo lidhjeje (pa dallim shkronjash, të veçantë) raportohen gjithashtu në JSON (`rel`), CSV/TSV (kolona `Rel`) dhe pranë lidhjeve të prishura në raportin tekst; pa të, ato dalje janë saktësisht si në v1.1.0.

`--check-schemes` — vlefëson sintaksën e adresave `tel:`, `geo:` dhe `data:` (RFC 3966, RFC 5870, RFC 2397 me tolerancën base64 të Fetch); nuk bëhet asnjë kërkesë rrjeti. Të pavlefshmet raportohen si «URL e pavlefshme» me arsyen; adresat `data:` mbi 1 MiB raportohen si të paverifikuara. E çaktivizuar si parazgjedhje (ato skema shpërfillen në heshtje).

`--check-link-names` — llogarit emrin e qasshëm të çdo `<a href>` (aria-labelledby, aria-label, përmbajtja përfshirë `alt` të imazhit, pastaj `title`; përmbajtja e fshehur shpërfillet) dhe raporton lidhjet pa emër ose vetëm me shenja pikësimi (WCAG 2.4.4 / 4.1.2) në raportet tekst dhe JSON (`a11y`). `--check-ambiguous-names` shton një shënim informues kur emra identikë (pa dallim shkronjash) çojnë në adresa të ndryshme në një faqe. Të dyja të çaktivizuara si parazgjedhje.

`--check-link-header` — lexon fushat e header-it HTTP `Link` (RFC 8288) të faqeve të eksploruara dhe kontrollon çdo objektiv të deklaruar si çdo lidhje tjetër (burimi = faqja e kërkuar, shfaqur si «Link header: …»; tokenët `rel` ruhen). Vlerat e keqformuara kapërcehen me një paralajmërim (raportet tekst/JSON, `warnings`); lexohen deri në 100 lidhje për përgjigje. E çaktivizuar si parazgjedhje.

`--check-seo-links` — kontrollon `rel="canonical"` (objektiv i prishur, objektiv i ridrejtuar i raportuar veçmas, disa canonical të ndryshëm në një faqe; një canonical që tregon vetë faqen është në rregull, lexohet edhe nga header-i `Link` me `--check-link-header`) dhe vlerat `hreflang` te `link rel=alternate` / `a` (vetëm sintaksa BCP 47, pa regjistrin IANA; `x-default` listohet si konventë e jashtme, jo si gabim). Gjetjet janë në raportet tekst dhe JSON (`seo`). E çaktivizuar si parazgjedhje.

`--check-mixed-content` — në faqet `https:`, raporton nënburimet e ngarkuara me `http:` (përmbajtje e përzier): imazhet, audioja dhe videoja janë «të bllokueshme opsionalisht»; skriptet, fletët e stilit, preload-et, iframe-t, objektet, fontet, CSS `@import` dhe veprimet e formularëve janë «të bllokueshme». Lidhjet e thjeshta të navigimit nuk janë nënburime; `localhost`, `127.0.0.0/8` dhe `[::1]` nuk raportohen kurrë; një header `Content-Security-Policy: upgrade-insecure-requests` shton një shënim në vend që ta anulojë gjetjen; një nënburim `https:` që ridrejtohet te `http:` raportohet gjithashtu. Rezultatet janë në raportet tekst dhe JSON (`mixed`). E çaktivizuar si parazgjedhje.

`--check-feeds` — lexon burimet RSS 2.0 dhe Atom 1.0 të gjetura përmes `<link rel="alternate" type="application/rss+xml|application/atom+xml">` (ose çdo përgjigje XML kur eksplorohet) dhe kontrollon lidhjet brenda tyre: channel/item `link`, `comments`, `enclosure@url`, `source@url`, image `url`/`link`, një `guid` i përhershëm, Atom `link@href` (`rel` që mungon = alternate), `content@src`, dhe lidhjet në përshkrimet HTML të escape-uara/CDATA dhe në përmbajtjen Atom `html`/`xhtml`. Adresat relative ndjekin `xml:base`, pastaj adresën e burimit. XML i keqformuar ose një dokument që nuk është burim jep një paralajmërim dhe asnjë lidhje. E çaktivizuar si parazgjedhje.

`--check-sri` — verifikon atributin `integrity` të `<script src>` dhe `<link rel=stylesheet|preload|modulepreload>`: sintaksën (base64 standard, gjatësi e saktë e digest-it), algoritmet e njohura (sha256/384/512 — vendos më i forti i pranishëm, cilado nga vlerat e tij mund të përputhet), digest-in SHA-2 të baytave të shkarkuar, dhe CORS për burimet ndërburimore (atributi `crossorigin` plus një `Access-Control-Allow-Origin` përputhës). Verdiktet: përputhet / nuk përputhet / sintaksë e pavlefshme / asnjë algoritëm i njohur / pa CORS / i paverifikuar; `integrity` në elemente të tjera shënohet si i pazbatueshëm. Burimet shkarkohen plotësisht (GET) vetëm kur një lidhje kërkon kontrollin. Rezultatet janë në raportet tekst dhe JSON (`sri`). E çaktivizuar si parazgjedhje.

`--check-cert-expiry` / `--cert-warn-days N` (parazgjedhja 14) — lexon certifikatën TLS të gjethes që paraqet çdo host:port `https` gjatë kontrollit dhe raporton, një herë për host:port me numrin e lidhjeve të kontrolluara aty: e skaduar, ende e pavlefshme, skadon për N ditë (pragu; `0` = vetëm e skaduar), e palexueshme, ose një emër që nuk përputhet me asnjë hyrje SAN. Funksionon edhe me `--insecure`. Një proxy që përgjon TLS shfaq certifikatën e vet; një orë sistemi e gabuar nuk mund të zbulohet. Rezultatet janë në raportet tekst dhe JSON (`certs`). E çaktivizuar si parazgjedhje.

## Proxy falas dhe etike

Zgjidhni një paracaktim me `--proxy-preset tor|tor-browser|warp` (listojini me `--list-proxy-presets`), ose në GUI te «Proxy falas etik…». Të gjitha paracaktimet janë pika fundore SOCKS5 lokale (`socks5h://127.0.0.1:…`), pra emrat zgjidhen nga proxy, jo nga sistemi juaj. Tor (vullnetar, jofitimprurës, burim i hapur) është zgjedhja e rekomanduar; kontrolli kufizohet në 4 fije dhe 2 lidhje për server dhe disa faqe bllokojnë daljet e Tor, ndaj prisni «lidhje të prishura» të rreme. Cloudflare WARP është falas, por shërbim tregtar me klient me kod të mbyllur. Listat e proxy-ve publike të hapura nuk përfshihen qëllimisht: shpesh janë të komprometuara ose përgjojnë trafikun. Proxy-n tuaj mund ta përdorni prapë me `--proxy`.

## Raportet

HTML i vetëmjaftueshëm (hapet kudo), CSV, TSV, JSON, tekst, sitemap.xml, një pemë e faqes, një sesion `.veriga`.
**Rikontrolli i lidhjeve të prishura** nga një sesion i ruajtur (`--recheck`, një buton në GUI/web).

**Adresa aliase** (`--report-aliases`): shkrimet e ndryshme të së njëjtës adresë (shkronjat e host-it, porta e parazgjedhur, karaktere të koduara pa nevojë me përqindje, segmente me pika) listohen si grupe informuese në raportet tekst dhe JSON (`aliases`); shkronjat e shtigjeve/query, rendi i parametrave, vija e pjerrët në fund dhe `www.` nuk grupohen kurrë. Ndjekja është e kufizuar në memorie (100 000 adresa, 10 shkrime për adresë, 20 faqe për shkrim). `--canonical-urls` bashkon përveç kësaj shkrime të tilla në një kontroll të vetëm (dhe raporton adresën e normalizuar); si parazgjedhje URL-të kontrollohen dhe raportohen saktësisht siç janë shkruar, si në v1.1.0. Çelësa të tjerë të çaktivizuar si parazgjedhje: `--xml-encoding` (respekto `<?xml encoding=…?>` kur nuk jepet header ose meta charset).

**SARIF 2.1.0** (`-o report.sarif`): lidhjet e prishura bëhen `error`, ridrejtimet / 401-403 / përgjigjet e ngadalta `warning`, elementët e kapërcyer ose jetimë `note`; lidhjet e mira nuk emetohen. Vendndodhja është faqja (ose skedari) që përmban lidhjen, si URI; `region.startLine` shkruhet vetëm kur dihet një rresht (rezultatet e eksplorimit aktualisht nuk mbartin rresht, ndaj lihet jashtë). Dalja është përcaktuese dhe shkruhet në mënyrë atomike.

**JUnit XML** (`-o report.junit`): një `testsuite` për çdo faqe burim, një `testcase` për çdo lidhje të kontrolluar (`name` = objektivi, `classname` = faqja burim). Lidhjet e prishura janë `failure`; skadimet e kohës / mungesa e lidhjes janë `error`; elementët e kapërcyer ose vetëm për shqyrtim janë `skipped`; karakteret e palejuara të XML 1.0 bëhen U+FFFD. Skedarët jetimë nuk janë lidhje dhe lihen jashtë.

## CLI

```bash
veriga https://example.com -o report.html -o broken.csv --only-broken
veriga ./site --orphans ./site --fragments -o report.html          # local folder + orphans
veriga https://example.com --sitemap --stay-in-dir -d 4 -t 50
veriga --recheck session.veriga -o report.html                      # broken links only
veriga https://example.com --ignore-status 999 --exclude '/logout' -o s.veriga
```

Kodi i daljes `2` nëse u gjetën lidhje të prishura (i dobishëm në CI); `--no-fail` e çaktivizon. `veriga --help` liston gjithçka. Kodi i daljes `3` nëse ekzekutimi u anulua ose u cunguar nga `--max-urls` / `--max-per-pattern` (kurthe eksploruesish, parazgjedhje 5000 faqe për shabllon shtegu); `3` ka përparësi mbi `2`. `veriga check URL` është i njëvlershëm me `veriga URL`.

## Ndërtimi

```bash
cargo build --release                 # veriga + veriga-gui
cargo build --release -p veriga-cli   # CLI only
cargo test --workspace
```

Rrjedha e punës `.github/workflows/build.yml` prodhon arkiva për: Windows x64/ARM64, macOS Intel/Apple Silicon,
Linux x64/ARM64 (glibc, me GUI), Linux x64/ARM64 për shpërndarje më të vjetra (`-glibc2.17`: CentOS/RHEL 7+, Debian 8+, Ubuntu 14.04+, me GUI) dhe Linux x64/ARM64 (musl, CLI statik). `Dockerfile` ndërton një imazh minimal me CLI-në.

## Mësime video

Dhjetë mësime të shkurtra, regjistruar në aplikacionin e vërtetë, me titra në 8 gjuhë (ro, en, fr, it, es, pt, de, hu): skanimi i parë, filtrat, detajet e lidhjes, opsionet, eksporti, Guardian (rregullime; domene, hartë, tendenca), linja e komandës, edicioni HTML dhe edicioni portabël. Shikojini në https://veriga.chiuta.ro/#tutoriale ose merrni skedarët nga `assets/tutorials/`: çdo `.mp4` mban të 8 pistat e titrave, dhe skedarët `.vtt` ndodhen pranë tyre. Pa audio; shpjegimet janë te titrat.

## Edicioni portabël (PortableApps.com)

VERIGA vjen edhe si paketë **PortableApps.com Format 3.9**, `VERIGAPortable_<version>_Multilingual.zip` (asetet e publikimit). Çpaketojeni kudo (USB, dosje e sinkronizuar) dhe nisni `VERIGAPortable.exe`.

- Gjithçka që prodhon aplikacioni mbetet në `Data\` (gjendja e Guardian në `Data\.veriga`); asgjë nuk shkruhet në regjistër ose në `%APPDATA%`. Fshirja e `Data\` është e sigurt: rikrijohet.
- Nisësi zgjedh ndërtimin x64 ose ARM64 sipas arkitekturës vendase; `VERIGAPortable.exe session.veriga` hap një sesion të ruajtur (lidhja e skedarit `.veriga`).
- CLI është `App\VERIGA\veriga.exe`. Struktura kontrollohet në CI me `portableapps/validate.py`; kodi burimor i nisësit është `crates/veriga-launcher`.
- Instaluesi zyrtar `.paf.exe` ndërtohet me PortableApps.com Installer (një mjet i Windows); dosja është tashmë në strukturën e kërkuar.

## Paketim për celular dhe server

PWA (e instalueshme, jashtë linje): <https://veriga.chiuta.ro/app/> · Termux: `packaging/termux/install.sh` · Docker: `docker run --rm ghcr.io/chiuta/veriga check https://example.org` · kohëmatës systemd, `.deb`/`.rpm`, Kubernetes CronJob dhe një paketë **YunoHost**: shihni [`packaging/`](packaging/README.md). Nuk ofrohet APK native për Android.

## Edicioni HTML me një skedar të vetëm

`web/veriga.html` funksionon 100% në shfletues, pa server:

- **Dosje lokale** (tërhiqni dosjen e faqes brenda, ose «Zgjidh dosjen»): kontroll i plotë i lidhjeve të brendshme, CSS, spirancave, jetimëve,
  mospërputhjeve të shkronjave, titujve të dyfishuar. Këtu nuk ka kufizim të shfletuesit.
- **Faqe në linjë**: një shfletues nuk mund të lexojë statusin HTTP të domeneve të tjera (CORS). Rezultate të plota kur skedari hapet nga
  e njëjta faqe, ose përmes proxy-t tuaj CORS (shabllon `https://proxy/?u={url}`). Përndryshe lidhjet e jashtme shënohen
  *të paverifikueshme* nëse serveri përgjigjet, ose *pa lidhje* nëse jo — kurrë një «OK» i rremë.
- **Listë URL-sh / HTML i ngjitur**.
- Nuk kontrollon FTP dhe nuk lexon robots.txt (kufizime të shfletuesit). Përdorni CLI/GUI për to.

## Guardian — riparim, histori, përputhshmëri

VERIGA përfshin edhe veçoritë e një «ruajtësi lidhjesh» (frymëzuar nga shtojca e WordPress *Trade-Free Link Guardian*), por si mjet i pavarur që punon mbi **skedarë**: HTML, Markdown, eksport WordPress (WXR `.xml`, menutë përfshirë) dhe sitemap-e.

* **Riparime përcaktuese, të verifikuara drejtpërdrejt** — `scheme_typo` (`htp://`, `https//`), `unmangle` (skemë e dyfishuar, `%20`, pikësim në fund), `missing_scheme` (`www.…`), `tracking` (`utm_*`, `fbclid`, `gclid`…), `protocol` (http→https), `www` (konsistencë), `redirect` (vetëm 301/308). Një riparim zbatohet automatikisht **vetëm nëse URL-ja e re u përgjigj me sukses**; pa verifikim mbetet «propozim».
* **Riparime manuale** — zëvendësim URL-je, «hiq lidhjen» (ruan tekstin), kërkim në Wayback Machine (me zgjedhje, kurrë i thirrur automatikisht).
* **Siguria** — një kopje rezervë për çdo ekzekutim, një ditar ndryshimesh, **zhbërje** individuale ose për ekzekutim (bajt për bajt, `&amp;` përfshirë); shkruhen vetëm baytat e segmentit.
* **401/403 = «ia vlen një vështrim i dytë»**, jo lidhje e prishur (një opsion, i aktivizuar si parazgjedhje).
* **Pamje dhe raporte** — domene, hartë shëndeti për çdo faqe, pamja «libër», ridrejtime (të përhershme/të përkohshme), zhvendosje përmbajtjeje (titulli/H1 kundrejt ekzekutimit të mëparshëm), të reja/të zgjidhura, tendenca nga historia, një **raport përputhshmërie** periodik, një distinktiv ndikimi (në meny ose në ≥ 3 faqe). Eksportet CSV neutralizojnë qelizat me formula.
* **404-t nga regjistrat e qasjes** (Apache/nginx), me sugjerime ridrejtimi dhe eksport `.htaccess`.
* **Planifikimi** — `veriga wizard` (4 hapa) shkruan `veriga-guardian.json`; `veriga watch --config … [--once]` ekzekutohet periodikisht (ose nga cron/Task Scheduler), mban historinë, riparon automatikisht rregullat e zgjedhura dhe njofton me webhook ose `sendmail`.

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

GUI: butoni **🛡 Guardian**. Edicioni HTML: seksioni **Guardian** (ndryshimet bëhen në memorie; shkarkoni skedarët ose i shkruani në një dosje ku e lejon shfletuesi; verifikimi i drejtpërdrejtë kufizohet nga CORS).

**Ç'nuk mund të përsëritet nga një shtojcë WordPress:** kërkimi i `old slug` në bazën e të dhënave, goditja e ruajtjes së redaktuesit, WP-Cron, multisite dhe `wp_mail`. Në vend të tyre: importi WXR, skedarët në disk, `watch`/cron dhe `sendmail`/webhook. Lista e veçorive u rindërtua nga përshkrimi publik dhe nga biseda të mëparshme, jo nga kodi burimor i shtojcës.

Mbështesni projektin: https://www.buymeacoffee.com/echo.of.the.strings

## Kufij të njohur

- **Mbrojtja e rrjetit:** kontrolli i adresave private e zgjidh host-in, pastaj klienti HTTP e zgjidh sërish (ekziston një dritare DNS-rebinding); ekzekutojeni VERIGA në faqe jo të besuara nga një rrjet që nuk arrin diapazonet private.
- **`veriga watch`** lexon si parazgjedhje `./veriga-guardian.json` nga drejtoria aktuale, dhe ai skedar mund të emërtojë një komandë `sendmail` dhe burimet për t'u rishkruar: mos e ekzekutoni brenda një drejtorie që nuk i besoni.
- Nuk dërgon raporte me e-mail (SMTP) dhe nuk zbulon jetimë mbi FTP — vetëm në një drejtori lokale.
- Sitemap-et e kompresuara `.xml.gz` lexohen (gzip zbulohet nga baytat e parë, jo nga prapashtesa); madhësia e dekompresuar kufizohet në 50 MB dhe një sitemap lexohet deri në 50 000 URL-të e para.
- Faqet që ndërtojnë lidhjet me JavaScript nuk renderohen (nuk ka motor shfletuesi); analizohet HTML-ja e shërbyer.
- Ndërfaqja grafike u provua vetëm nën një ekran virtual (Linux/X11): eksplorim, filtra, paneli i detajeve dhe Guardian. Ndërtimet për Windows dhe macOS prodhohen nga CI, por nuk testohen në mënyrë interaktive.

## Rreth etiketës «clean-room»

VERIGA është një **zbatim i pavarur**, jo një i dokumentuar «clean-room». Nuk u zbatua asnjë procedurë formale clean-room me dy ekipe (ekipe të ndara analize dhe
zbatimi, specifikime të rishikuara), dhe historia e depozitës fillon me një commit të vetëm të madh. Kodi u shkrua nga
sjellja e përgjithshme e kontrolluesve të lidhjeve dhe nga specifikime publike (HTML, CSS, HTTP, robots.txt/RFC 9309, FTP, sitemaps.org). Që nuk u përdor kod ose ekzekutues i ndonjë kontrolluesi tjetër lidhjesh është deklarata e autorit; nuk është provuar. Seancat e zhvillimit u rishikuan vetëm pjesërisht, dhe mungesa e një përdorimi të tillë në pjesët e parishikuara nuk mund të tregohet. Regjistri i prejardhjes dhe çështjet e tij të hapura janë te
[docs/clean-room/PROVENANCE.md](docs/clean-room/PROVENANCE.md).

Licenca: MIT.


## Siguria dhe modeli i kërcënimeve

VERIGA përpunon përmbajtje të pabesuar (faqe interneti, skedarë të eksportuar, skedarë konfigurimi). Masat e parazgjedhura:

- **Anti-SSRF:** objektivat private/lokalë (127.0.0.0/8, RFC1918, link-local, `localhost`, `.local`, IPv6 ULA) bllokohen, edhe pas një ridrejtimi. Çaktivizim i shprehur: `--allow-private` (CLI) / kutia e GUI. *Kufi:* DNS rebinding mes kontrollit dhe lidhjes nuk mbyllet plotësisht.
- **Header-at e ndjeshëm** (`Authorization`, `Cookie`, çelësa API) dërgohen vetëm te origjina e brendshme, kurrë te host-e të tjerë ose pas një ridrejtimi të jashtëm.
- **Filtri i injektimit për riparimet:** një URL e re (p.sh. një `Location` armiqësor) që përmban thonjëza, `<`, `>`, hapësira, backtick-e, vija të pjerrëta të kundërta ose kllapa në Markdown refuzohet (`unsafe_url_for` / `gUnsafeUrl`).
- **Shkrime të sigurta:** një kopje rezervë unike, shkrime atomike, bllokim bashkëpunues, rikontroll i përmbajtjes para zbatimit (TOCTOU), ruajtje e lejeve/lidhjeve simbolike; propozimet e vjetruara hidhen tej, nuk zbatohen në pozicione të gabuara.
- **Eksporti CSV** i mbrojtur nga formulat (`=`, `+`, `-`, `@`).
- **Njoftimet:** `sendmail` duhet të jetë shteg absolut; mos përdorni skedarë konfigurimi nga burime të pabesuara (mund të shkaktojnë ekzekutimin e një binari të zgjedhur).
- **Kufij të njohur:** HTML-ja e escape-uar në WXR nuk skanohet (negative të rreme); edicioni web kufizohet nga CORS; `lint` del me kodin 2 kur ka gjetje.

## Standarde dhe përputhshmëri (kontrolluar më 29.10.2026)

| Fusha | Gjendja |
|---|---|
| Rust | edition **2024**, MSRV **1.88** (core + CLI; varësitë e tyre deklarojnë më së shumti 1.88), GUI **1.95** (egui 0.37); `cargo clippy -- -D warnings` dhe `cargo fmt --check` të pastra; `--locked` në CI |
| Varësitë | reqwest 0.13 (rustls + platform verifier, HTTP/2, gzip/brotli/zstd), scraper 0.29, jiff 1.0, eframe/egui 0.37, rfd 0.17; `cargo audit` 0 cenueshmëri; `cargo deny` (këshilla, licenca, burime, ndalime) |
| robots.txt | **RFC 9309**: grupe të bashkuara, përputhje e saktë me tokenin e produktit, normalizim përqindje/UTF-8, `*` dhe `$`, rregulli më i gjatë fiton (Allow në barazim), kufi 500 KiB, 4xx ⇒ lejuar, 5xx/rrjet ⇒ i padisponueshëm, kontrolli vazhdon (një faqe e vdekur shfaqet si e prishur, jo «0 të prishura»); faqja e nisjes nuk bllokohet kurrë nga robots.txt |
| HTTP | RFC 9110: `Retry-After` (sekonda/datë) te 429/503, ridrejtime 301/302/303/307/308, `Location` relative, `HEAD` me kalim në `GET` |
| URL | WHATWG URL / IDNA (UTS 46) përmes crate-it `url` (me `idna`) |
| Sitemap | sitemaps.org 0.9 (indeks + urlset) |
| Web (veriga.html) | **WCAG 2.2 AA** (axe-core 4.14: 0 shkelje, temë e çelët/e errët), skeda WAI-ARIA APG me tastierë, `prefers-reduced-motion`, `forced-colors`, objektiva ≥ 24 px, rajone `status`/`progressbar`; **CSP** me hash (pa `unsafe-inline` për skriptet), `referrer: no-referrer`; raportet e eksportuara mbajnë CSP-në e tyre |
| Zinxhiri i furnizimit | `LICENSE` (MIT), `SECURITY.md`, `deny.toml`, Dependabot, publikime me shuma SHA-256 dhe një vërtetim prejardhjeje (Sigstore/SLSA), pa veprime të palëve të treta në publikim |

Teste web: `cd web/tests && npm install && npx playwright install chromium && npm test`. Pas çdo ndryshimi në `veriga.html`: `python3 web/stamp-csp.py web/veriga.html`.
