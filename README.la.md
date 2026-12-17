# VERIGA — instrumentum nexus examinandi (effectio independens)

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · **Latina**

**Download:** https://veriga.chiuta.ro/#descarca · https://github.com/chiuta/VERIGA/releases/tag/v1.5.1

Versio: 1.5.1 · Ultima renovatio: 2026-11-22 · Situs praesentationis: https://veriga.chiuta.ro

Applicatio Rust 64-bitorum pro Windows, macOS et Linux (x86-64 et ARM64), quae situm interretialem
vel fasciculum localem pervagatur et nexus eius examinat. Tribus formis praebetur, quae unum exitus exemplar communicant:

| Forma | Ubi | Quid faciat |
|---|---|---|
| `veriga` (CLI) | terminale, CI, continentia (binarium musl staticum) | examen plenum, relationes, codex exitus |
| `veriga-gui` | scrinium natale (egui) | tabula ordinabilis/filtrabilis, tabula singularum, intermissio/cessatio, exportatio |
| `web/veriga.html` | quilibet navigator, fasciculus unicus, sine nexu | analysis fasciculi localis, situs interretialis (intra fines CORS), index URL |

Sessiones (`.veriga`, JSON) inter tres formas permutabiles sunt.

## Quid examinet

- **Nexus HTML**: `a`, `area`, `img` (+`srcset`, `data-src`), `source`, `video`/`audio`/`track`, `embed`, `object`/`param`,
  `applet`, `iframe`/`frame`, `script`, `link` (stilus, icones, preload), `form[action]` (optionale), `input[type=image]`,
  `background=`, `meta refresh`, `og:image`/`twitter:image`, `cite`, SVG `image`/`use`, `<base href>`.
- **CSS**: `url(...)` et `@import`, tam ex fasciculis `.css` quam ex `<style>` et attributis `style`.
- **Protocolla**: HTTP/HTTPS (HEAD cum recursu ad GET), `file://` et viae locales, FTP (authentificatio, `SIZE`/`CWD`),
  `mailto:` (syntaxis).
- **Redirectiones**: catena integra cum codicibus status, detectio orbium, terminus configurabilis, optio "redirectiones errores sunt".
- **Ancorae `#fragment`**: in paginis pervagatis examinantur (`id` et `name`).
- **Fasciculi orphani**: fasciculi in directorio situs, ad quos nullus nexus ducit.
- **Discrepantiae litterarum maiorum/minorum** in viis localibus (in Windows/macOS operatur, in Linux frangitur).
- **robots.txt** (greges, `Allow`/`Disallow` cum `*` et `$`, `Crawl-delay`) et serendum ex **sitemap.xml**.
- **Observationes**: tituli duplicati/absentes, responsiones lentae, statistica secundum genus MIME.
- Codificationes characterum (caput, BOM, `<meta charset>`) — etiam paginae Windows-1250 veteres.

## Optiones principales

Fila concurrentia et limes per hospitem, terminus temporis, repetitiones (observando `Retry-After`), profunditas maxima, limes URL,
nexus externi sic/non, "mane in directorio", exclude / ne sequaris / solum-haec (regex), hospites interni additicii,
codices HTTP pro bonis habiti (e.g. 999), User-Agent, procurator (HTTP/SOCKS), authentificatio Basic (solum hospites interni),
capita et crustula, testimonia invalida, mora inter petitiones.

`--honor-nofollow` — nexus notati `rel="nofollow"` adhuc examinantur (status HTTP), sed pagina destinata ad nexus ulteriores non pervagatur; sponte deactivata. Cum `--report-rel`, etiam indicia `rel` cuiusque nexus (sine discrimine litterarum maiorum et minorum, singularia) in JSON (`rel`), CSV/TSV (columna `Rel`) et iuxta nexus fractos in relatione textuali referuntur; sine eo hi exitus prorsus sunt ut in v1.1.0.

`--check-schemes` — syntaxim inscriptionum `tel:`, `geo:` et `data:` comprobat (RFC 3966, RFC 5870, RFC 2397 cum tolerantia base64 secundum Fetch); nulla petitio retis fit. Invalidae ut "URL invalidus" cum causa referuntur; inscriptiones `data:` maiores quam 1 MiB ut non verificatae referuntur. Sponte deactivatum (illa schemata tacite negleguntur).

`--check-link-names` — nomen accessibile cuiusque `<a href>` computat (aria-labelledby, aria-label, contentum incl. `alt` imaginis, deinde `title`; contentum occultum neglegitur) et nexus sine nomine vel solis interpunctionibus (WCAG 2.4.4 / 4.1.2) in relationibus textuali et JSON (`a11y`) refert. `--check-ambiguous-names` notam informativam addit, cum nomina identica (sine discrimine litterarum maiorum et minorum) ad inscriptiones diversas in una pagina ducunt. Utrumque sponte deactivatum.

`--check-link-header` — campos capitis HTTP `Link` (RFC 8288) paginarum pervagatarum legit et quemque terminum declaratum ut quemlibet alium nexum examinat (fons = pagina petita, ostenditur ut "Link header: …"; indicia `rel` servantur). Valores malformati cum monito praetermittuntur (relationes textualis/JSON, `warnings`); ad summum 100 nexus per responsionem leguntur. Sponte deactivatum.

`--check-seo-links` — `rel="canonical"` examinat (terminus fractus, terminus redirectus seorsum relatus, plures canonici diversi in una pagina; canonicus ad ipsam paginam ducens recte se habet, etiam ex capite `Link` cum `--check-link-header` lectus) et valores `hreflang` in `link rel=alternate` / `a` (solum syntaxis BCP 47, sine tabulario IANA; `x-default` ut conventio externa recensetur, non ut error). Inventa in relationibus textuali et JSON (`seo`) sunt. Sponte deactivatum.

`--check-mixed-content` — in paginis `https:` subresursus per `http:` onustos refert (contentum mixtum): imagines, audio et video "optione impedibilia" sunt; scripta, tabulae stili, preloads, iframes, objecta, fontes, CSS `@import` et actiones formarum "impedibilia" sunt. Nexus simplices navigationis subresursus non sunt; `localhost`, `127.0.0.0/8` et `[::1]` numquam referuntur; caput `Content-Security-Policy: upgrade-insecure-requests` notam addit loco inventum tollendi; subresursus `https:` ad `http:` redirectus etiam refertur. Exitus in relationibus textuali et JSON (`mixed`) sunt. Sponte deactivatum.

`--check-feeds` — rivos RSS 2.0 et Atom 1.0 legit, qui per `<link rel="alternate" type="application/rss+xml|application/atom+xml">` inveniuntur (vel quodlibet responsum XML in pervagatione), et nexus intra eos examinat: channel/item `link`, `comments`, `enclosure@url`, `source@url`, imaginis `url`/`link`, `guid` permanens, Atom `link@href` (`rel` absens = alternate), `content@src`, et nexus in descriptionibus HTML escapatis/CDATA et in contento Atom `html`/`xhtml`. Inscriptiones relativae `xml:base`, deinde inscriptionem rivi sequuntur. XML malformatum vel documentum quod rivus non est monitum gignit et nullos nexus. Sponte deactivatum.

`--check-sri` — attributum `integrity` elementorum `<script src>` et `<link rel=stylesheet|preload|modulepreload>` verificat: syntaxim (base64 vulgare, longitudo digesti recta), algorithmos cognitos (sha256/384/512 — fortissimus praesens decidit, quilibet eius valor congruere potest), digestum SHA-2 octetorum depositorum, et CORS pro subsidiis transoriginariis (attributum `crossorigin` et `Access-Control-Allow-Origin` congruens). Iudicia: congruit / non congruit / syntaxis invalida / nullus algorithmus cognitus / nullum CORS / non verificatum; `integrity` in aliis elementis ut inapplicabile notatur. Subsidia tota (GET) deponuntur solum cum nexus examen postulat. Exitus in relationibus textuali et JSON (`sri`) sunt. Sponte deactivatum.

`--check-cert-expiry` / `--cert-warn-days N` (sponte 14) — testimonium TLS folii, quod quisque hospes `https` portu cum suo in examine praebet, legit et semel per hospitem:portum cum numero nexuum ibi examinatorum refert: exspiratum, nondum validum, exspirat intra N dies (limen; `0` = solum exspiratum), illegibile, vel nomen quod nulli ex inscriptionibus SAN congruit. Etiam cum `--insecure` operatur. Procurator TLS intercipiens suum testimonium ostendit; horologium systematis erroneum deprehendi non potest. Exitus in relationibus textuali et JSON (`certs`) sunt. Sponte deactivatum.

## Procuratores liberi et ethici

Praeoptionem elige per `--proxy-preset tor|tor-browser|warp` (indicem vide per `--list-proxy-presets`), vel in GUI sub "Procurator liber ethicus…". Omnes praeoptiones sunt termini SOCKS5 locales (`socks5h://127.0.0.1:…`), itaque nomina a procuratore, non a systemate tuo, resolvuntur. Tor (voluntarii, sine quaestu, fons apertus) commendatur; examen ad 4 fila et 2 nexus per servitorem circumscribitur et nonnulli situs exitus Tor prohibent, itaque "nexus fractos" falsos exspecta. Cloudflare WARP gratuitus est, sed servitium commerciale cum clientulo fontis clausi. Indices procuratorum publicorum apertorum consulto non includuntur: saepe corrupti sunt vel commercium intercipiunt. Procurator tuus proprius per `--proxy` adhuc praesto est.

## Relationes

HTML per se constans (ubique aperitur), CSV, TSV, JSON, textus, sitemap.xml, arbor situs, sessio `.veriga`.
**Reexamen nexuum fractorum** ex sessione servata (`--recheck`, bottone in GUI/web).

**Inscriptiones aliae** (`--report-aliases`): diversae scripturae eiusdem inscriptionis (casus hospitis, portus sponte positus, signa sine necessitate percent-codificata, segmenta punctorum) ut greges informativi in relationibus textuali et JSON (`aliases`) enumerantur; casus viae/quaesitionis, ordo parametrorum, obliqua finalis et `www.` numquam in gregem coguntur. Sequela memoria circumscribitur (100 000 inscriptiones, 10 scripturae per inscriptionem, 20 paginae per scripturam). `--canonical-urls` insuper tales scripturas in unum examen coniungit (et inscriptionem normalizatam refert); sponte URL examinantur et referuntur prorsus ut scripti sunt, sicut in v1.1.0. Alia commutatoria sponte deactivata: `--xml-encoding` (observa `<?xml encoding=…?>` cum nullum caput nec meta charset datur).

**SARIF 2.1.0** (`-o report.sarif`): nexus fracti fiunt `error`, redirectiones / 401-403 / responsiones lentae `warning`, res praetermissae vel orphanae `note`; nexus boni non emittuntur. Locus est pagina (vel fasciculus) nexum continens, ut URI; `region.startLine` solum scribitur, cum linea nota est (eventus pervagationis nunc lineam non ferunt, itaque omittitur). Exitus determinatus est et atomice scribitur.

**JUnit XML** (`-o report.junit`): una `testsuite` per paginam fontem, unum `testcase` per nexum examinatum (`name` = terminus, `classname` = pagina fons). Nexus fracti sunt `failure`; exspirationes temporis / nulla coniunctio sunt `error`; res praetermissae vel solum recensendae sunt `skipped`; characteres XML 1.0 illiciti fiunt U+FFFD. Fasciculi orphani nexus non sunt et omittuntur.

## CLI

```bash
veriga https://example.com -o report.html -o broken.csv --only-broken
veriga ./site --orphans ./site --fragments -o report.html          # local folder + orphans
veriga https://example.com --sitemap --stay-in-dir -d 4 -t 50
veriga --recheck session.veriga -o report.html                      # broken links only
veriga https://example.com --ignore-status 999 --exclude '/logout' -o s.veriga
```

Codex exitus `2`, si nexus fracti inventi sunt (utile in CI); `--no-fail` hoc deactivat. `veriga --help` omnia enumerat. Codex exitus `3`, si cursus cancellatus vel per `--max-urls` / `--max-per-pattern` truncatus est (laquei pervagatorum, sponte 5000 paginae per exemplar viae); `3` ante `2` praevalet. `veriga check URL` ipsi `veriga URL` aequivalet.

## Aedificatio

```bash
cargo build --release                 # veriga + veriga-gui
cargo build --release -p veriga-cli   # CLI only
cargo test --workspace
```

Ordo operis `.github/workflows/build.yml` archiva producit pro: Windows x64/ARM64, macOS Intel/Apple Silicon,
Linux x64/ARM64 (glibc, cum GUI), Linux x64/ARM64 pro distributionibus vetustioribus (`-glibc2.17`: CentOS/RHEL 7+, Debian 8+, Ubuntu 14.04+, cum GUI) et Linux x64/ARM64 (musl, CLI staticum). `Dockerfile` imaginem minimam cum CLI aedificat.

## Tutoria video

Decem tutoria brevia, in applicatione vera registrata, subtitulis in 8 linguis instructa (ro, en, fr, it, es, pt, de, hu): primum scrutinium, filtra, singula nexus, optiones, exportatio, Guardian (correctiones; domicilia, tabula, tendentiae), linea mandatorum, editio HTML et editio portabilis. Specta ea in https://veriga.chiuta.ro/#tutoriale vel fasciculos cape ex `assets/tutorials/`: quodque `.mp4` omnes 8 semitas subtitulorum fert, et fasciculi `.vtt` iuxta iacent. Sine sono; explicationes in subtitulis sunt.

## Editio portabilis (PortableApps.com)

VERIGA etiam ut fasciculum **PortableApps.com Format 3.9** praebetur, `VERIGAPortable_<version>_Multilingual.zip` (res editionis). Expande eum ubivis (clavis USB, directorium synchronizatum) et incipe `VERIGAPortable.exe`.

- Quidquid applicatio producit in `Data\` manet (status Guardian in `Data\.veriga`); nihil in registrum vel `%APPDATA%` scribitur. `Data\` delere tutum est: recreatur.
- Initiator architecturam x64 vel ARM64 secundum architecturam nativam eligit; `VERIGAPortable.exe session.veriga` sessionem servatam aperit (consociatio fasciculorum `.veriga`).
- CLI est `App\VERIGA\veriga.exe`. Dispositio in CI per `portableapps/validate.py` comprobatur; fons initiatoris est `crates/veriga-launcher`.
- Installator officialis `.paf.exe` per PortableApps.com Installer (instrumentum Windows) aedificatur; directorium iam in dispositione requisita est.

## Impacatio pro mobilibus et servitoribus

PWA (installabilis, sine nexu): <https://veriga.chiuta.ro/app/> · Termux: `packaging/termux/install.sh` · Docker: `docker run --rm ghcr.io/chiuta/veriga check https://example.org` · timer systemd, `.deb`/`.rpm`, Kubernetes CronJob et fasciculum **YunoHost**: vide [`packaging/`](packaging/README.md). APK Android natale non praebetur.

## Editio HTML fasciculi unici

`web/veriga.html` 100% in navigatore operatur, sine servitore:

- **Fasciculus localis** (trahe directorium situs, vel "Elige directorium"): examen plenum nexuum internorum, CSS, ancorarum, orphanorum,
  discrepantiarum litterarum, titulorum duplicatorum. Hic nulla limitatio navigatoris est.
- **Situs interretialis**: navigator statum HTTP aliorum dominiorum legere non potest (CORS). Exitus pleni, cum fasciculus ex
  eodem situ aperitur, vel per procuratorem CORS tuum (exemplar `https://proxy/?u={url}`). Alioquin nexus externi
  *non verificabiles* notantur, si servitor respondet, vel *nulla coniunctio*, si non respondet — numquam falsum "OK".
- **Index URL / HTML insertum**.
- FTP non examinat et robots.txt non legit (restrictiones navigatoris). Pro his CLI/GUI utere.

## Guardian — reparatio, historia, conformitas

VERIGA etiam facultates "custodis nexuum" includit (inspiratas ab extensione WordPress *Trade-Free Link Guardian*), sed ut instrumentum independens, quod in **fasciculis** operatur: HTML, Markdown, exportatio WordPress (WXR `.xml`, menus incluis) et sitemaps.

* **Reparationes determinatae, in vivo verificatae** — `scheme_typo` (`htp://`, `https//`), `unmangle` (schema duplicatum, `%20`, interpunctio finalis), `missing_scheme` (`www.…`), `tracking` (`utm_*`, `fbclid`, `gclid`…), `protocol` (http→https), `www` (constantia), `redirect` (solum 301/308). Reparatio sponte applicatur **solum si URL novus feliciter respondit**; sine verificatione "propositio" manet.
* **Reparationes manuales** — substitutio URL, "dissolutio nexus" (textus servatur), quaesitio in Wayback Machine (ex voluntate, numquam sponte vocata).
* **Securitas** — salvum exemplar per cursum, diarium mutationum, **revocatio** singularis vel per cursum (octetus ad octetum, `&amp;` incluso); solum octeti in spatio scribuntur.
* **401/403 = "dignum altero aspectu"**, non nexus fractus (optio, sponte activata).
* **Aspectus et relationes** — domicilia, tabula sanitatis per paginam, aspectus "libri", redirectiones (perpetuae/temporariae), derivatio contenti (titulus/H1 comparatus cum cursu priore), nova/soluta, tendentiae ex historia, **relatio conformitatis** periodi, insigne momenti (in menu vel in ≥ 3 paginis). Exportationes CSV cellas formularum neutralizant.
* **404 ex diariis accessus** (Apache/nginx), cum suggestionibus redirectionis et exportatione `.htaccess`.
* **Horarium** — `veriga wizard` (4 gradus) `veriga-guardian.json` scribit; `veriga watch --config … [--once]` periodice currit (vel ex cron/Task Scheduler), historiam servat, regulas electas sponte reparat et per webhook vel `sendmail` notificat.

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

GUI: bottone **🛡 Guardian**. Editio HTML: sectio **Guardian** (mutationes in memoria fiunt; fasciculos deponis vel in directorium scribis, ubi navigator permittit; verificatio in vivo per CORS limitatur).

**Quae ex extensione WordPress replicari non possunt:** quaesitio `old slug` in base datorum, hamus servationis editoris, WP-Cron, multisite et `wp_mail`. Eorum loco: importatio WXR, fasciculi in disco, `watch`/cron et `sendmail`/webhook. Index facultatum ex descriptione publica et ex colloquiis prioribus reconstructus est, non ex codice fontis extensionis.

Fove inceptum: https://www.buymeacoffee.com/echo.of.the.strings

## Limites noti

- **Custodia retis:** examen inscriptionum privatarum hospitem resolvit, deinde clientulus HTTP eum iterum resolvit (fenestra DNS-rebinding exstat); VERIGA in situs non fidos ex rete curre, quod ad ambitus privatos pervenire non potest.
- **`veriga watch`** sponte `./veriga-guardian.json` ex directorio currenti legit, et ille fasciculus mandatum `sendmail` et fontes rescribendos nominare potest: ne in directorio, cui non fidis, curras.
- Relationes per e-mail (SMTP) non mittit et orphanos per FTP non detegit — solum in directorio locali.
- Sitemaps compressae `.xml.gz` leguntur (gzip ex primis octetis deprehenditur, non ex extensione); magnitudo decompressa ad 50 MB circumscribitur et sitemap usque ad primos 50 000 URL legitur.
- Paginae, quae nexus suos per JavaScript construunt, non redduntur (nullum motorem navigatoris habet); HTML expositum analyzatur.
- Interfacies graphica solum sub scrinio virtuali (Linux/X11) exercita est: pervagatio, filtra, tabula singularum et Guardian. Aedificationes Windows et macOS per CI producuntur, sed interactive non probatae sunt.

## De titulo "clean-room"

VERIGA est **effectio independens**, non documentata "clean-room". Nulla formalis ratio duarum aequipararum "clean-room" (aequipae analysis et effectionis separatae, specificationes recognitae) adhibita est, et historia repositorii uno magno commisso incipit. Codex ex
comportamento generali instrumentorum examinandi nexus et ex specificationibus publicis (HTML, CSS, HTTP, robots.txt/RFC 9309, FTP, sitemaps.org) scriptus est.
Nullum codicem vel exsecutabile alius instrumenti examinandi nexus adhibitum esse declaratio auctoris est; probata non est. Sessiones evolutionis solum ex parte recognitae sunt, et absentia talis usus in partibus non recognitis demonstrari non potest. Tabula originis et res eius apertae sunt in
[docs/clean-room/PROVENANCE.md](docs/clean-room/PROVENANCE.md).

Licentia: MIT.


## Securitas et exemplar minarum

VERIGA contentum non fidum processat (paginas interretiales, fasciculos exportatos, fasciculos configurationis). Mensurae sponte positae:

- **Anti-SSRF:** fines privati/locales (127.0.0.0/8, RFC1918, link-local, `localhost`, `.local`, IPv6 ULA) impediuntur, etiam post redirectionem. Exitus expressus: `--allow-private` (CLI) / capsula selectionis in GUI. *Limes:* DNS rebinding inter examen et coniunctionem non plene clausum est.
- **Capita sensitiva** (`Authorization`, `Cookie`, claves API) solum ad originem internam mittuntur, numquam ad alios hospites nec post redirectionem externam.
- **Filtrum iniectionis pro reparationibus:** URL novus (e.g. `Location` hostile) citationes, `<`, `>`, spatia, accentus gravis, obliquas inversas vel uncinos in Markdown continens recusatur (`unsafe_url_for` / `gUnsafeUrl`).
- **Scriptiones tutae:** exemplar servatum unicum, scriptiones atomicae, obserratio cooperativa, contenti recognitio ante applicationem (TOCTOU), servatio permissionum/nexuum symbolicorum; propositiones obsoletae omittuntur, non in locis erroneis applicantur.
- **Exportatio CSV** contra formulas protecta (`=`, `+`, `-`, `@`).
- **Notificationes:** `sendmail` via absoluta esse debet; fasciculis configurationis ex fontibus non fidis ne utaris (exsecutionem binarii electi excitare possunt).
- **Limites noti:** HTML escapatum in WXR non scrutatur (falsa negativa); editio web per CORS limitatur; `lint` cum codice 2 exit, cum inventa habet.

## Norma et conformitas (comprobatum 29.10.2026)

| Ambitus | Status |
|---|---|
| Rust | edition **2024**, MSRV **1.88** (nucleus + CLI; dependentiae eorum ad summum 1.88 declarant), GUI **1.95** (egui 0.37); `cargo clippy -- -D warnings` et `cargo fmt --check` puri; `--locked` in CI |
| Dependentiae | reqwest 0.13 (rustls + verificator platformae, HTTP/2, gzip/brotli/zstd), scraper 0.29, jiff 1.0, eframe/egui 0.37, rfd 0.17; `cargo audit` 0 vulnerabilitates; `cargo deny` (monita, licentiae, fontes, interdicta) |
| robots.txt | **RFC 9309**: greges coniuncti, congruentia exacta in indicio producti, normalizatio percent/UTF-8, `*` et `$`, regula longissima vincit (Allow in aequalitate), limes 500 KiB, 4xx ⇒ permissum, 5xx/rete ⇒ non praesto, examen pergit (situs mortuus ut fractus ostenditur, non ut “0 fracti”); pagina initialis a robots.txt numquam impeditur |
| HTTP | RFC 9110: `Retry-After` (secundae/dies) in 429/503, redirectiones 301/302/303/307/308, `Location` relativus, `HEAD` cum recursu ad `GET` |
| URL | WHATWG URL / IDNA (UTS 46) per cratem `url` (cum `idna`) |
| Sitemap | sitemaps.org 0.9 (index + urlset) |
| Web (veriga.html) | **WCAG 2.2 AA** (axe-core 4.14: 0 violationes, thema clarum/obscurum), tabs WAI-ARIA APG cum claviatura, `prefers-reduced-motion`, `forced-colors`, termini ≥ 24 px, regiones `status`/`progressbar`; **CSP** cum hashibus (sine `unsafe-inline` pro scriptis), `referrer: no-referrer`; relationes exportatae CSP suam ferunt |
| Catena subsidii | `LICENSE` (MIT), `SECURITY.md`, `deny.toml`, Dependabot, editiones cum summis SHA-256 et attestatione originis (Sigstore/SLSA), nullae actiones tertiarum partium in publicatione |

Probationes web: `cd web/tests && npm install && npx playwright install chromium && npm test`. Post quamlibet mutationem `veriga.html`: `python3 web/stamp-csp.py web/veriga.html`.
