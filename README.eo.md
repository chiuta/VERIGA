# VERIGA — ligil-kontrolilo (sendependa realigo)

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · **Esperanto** · [Latina](README.la.md)

**Elŝuto:** https://veriga.chiuta.ro/#descarca · https://github.com/chiuta/VERIGA/releases/tag/v1.5.1

Versio: 1.5.1 · Laste ĝisdatigita: 22 novembro 2026 · Prezenta retejo: https://veriga.chiuta.ro

64-bita Rust-aplikaĵo por Windows, macOS kaj Linukso (x86-64 kaj ARM64), kiu rampas tra retejo
aŭ loka dosierujo kaj kontrolas ĝiajn ligilojn. Ĝi ekzistas en tri formoj, kiuj kunhavas unu rezultmodelon:

| Formo | Kie | Kion ĝi faras |
|---|---|---|
| `veriga` (CLI) | terminalo, CI, ujoj (statika musl-programo) | plena kontrolo, raportoj, elirkodo |
| `veriga-gui` | denaska labortablo (egui) | ordigebla/filtrebla tabelo, detala panelo, paŭzo/halto, eksporto |
| `web/veriga.html` | ajna retumilo, unu dosiero, senkonekte | analizo de loka dosierujo, retejo en la reto (ene de la limoj de CORS), listo de URL-oj |

Seancoj (`.veriga`, JSON) estas interŝanĝeblaj inter la tri formoj.

## Kion ĝi kontrolas

- **HTML-ligiloj**: `a`, `area`, `img` (+`srcset`, `data-src`), `source`, `video`/`audio`/`track`, `embed`, `object`/`param`,
  `applet`, `iframe`/`frame`, `script`, `link` (stilfolioj, piktogramoj, preload), `form[action]` (laŭvole), `input[type=image]`,
  `background=`, `meta refresh`, `og:image`/`twitter:image`, `cite`, SVG `image`/`use`, `<base href>`.
- **CSS**: `url(...)` kaj `@import`, el `.css`-dosieroj kaj ankaŭ el `<style>` kaj `style`-atributoj.
- **Protokoloj**: HTTP/HTTPS (HEAD kun reuzo de GET), `file://` kaj lokaj vojoj, FTP (aŭtentigo, `SIZE`/`CWD`),
  `mailto:` (sintakso).
- **Alidirektoj**: plena ĉeno kun statuskodoj, ciklo-detekto, agordebla limo, opcio „alidirektoj estas eraroj“.
- **Ankroj `#fragment`**: kontrolataj en la rampitaj paĝoj (`id` kaj `name`).
- **Orfaj dosieroj**: dosieroj en la dosierujo de la retejo, al kiuj neniu ligilo montras.
- **Misakordoj de usklo/minusklo** en lokaj vojoj (funkcias en Windows/macOS, paneas en Linukso).
- **robots.txt** (grupoj, `Allow`/`Disallow` kun `*` kaj `$`, `Crawl-delay`) kaj startigo el **sitemap.xml**.
- **Observoj**: duobligitaj/mankantaj titoloj, malrapidaj respondoj, statistiko laŭ MIME-tipo.
- Signokodadoj (kapo, BOM, `<meta charset>`) — inkluzive de malnovaj Windows-1250-paĝoj.

## Ĉefaj opcioj

Samtempaj fadenoj kaj limo por gastigo, tempolimo, reprovoj (respektante `Retry-After`), maksimuma profundo, limo de URL-oj,
eksteraj ligiloj jes/ne, „resti en la dosierujo“, ekskludi / ne sekvi / nur ĉi tiujn (regex), pliaj internaj gastigoj,
HTTP-kodoj traktataj kiel bonaj (ekz. 999), User-Agent, prokurilo (HTTP/SOCKS), Basic-aŭtentigo (nur por internaj gastigoj),
kapoj kaj kuketoj, nevalidaj atestiloj, prokrasto inter petoj.

`--honor-nofollow` — ligiloj markitaj per `rel="nofollow"` ankoraŭ estas kontrolataj (HTTP-statuso), sed la cela paĝo ne estas rampata por pliaj ligiloj; defaŭlte malŝaltita. Kun `--report-rel`, la `rel`-ĵetonoj de ĉiu ligilo (sen distingo de usklo, unikaj) estas raportataj ankaŭ en JSON (`rel`), CSV/TSV (kolumno `Rel`) kaj apud rompitaj ligiloj en la teksta raporto; sen ĝi tiuj eliroj estas ĝuste kiel en v1.1.0.

`--check-schemes` — validigas la sintakson de adresoj `tel:`, `geo:` kaj `data:` (RFC 3966, RFC 5870, RFC 2397 kun la base64-toleremo de Fetch); neniu reta peto estas farata. Nevalidaj estas raportataj kiel „Nevalida URL“ kun la kialo; `data:`-adresoj superantaj 1 MiB estas raportataj kiel nekontrolitaj. Defaŭlte malŝaltita (tiuj skemoj estas silente ignorataj).

`--check-link-names` — komputas la alireblan nomon de ĉiu `<a href>` (aria-labelledby, aria-label, enhavo inkluzive de bilda `alt`, poste `title`; kaŝita enhavo ignorata) kaj raportas ligilojn sen nomo aŭ nur kun interpunkcio (WCAG 2.4.4 / 4.1.2) en la tekstaj kaj JSON-raportoj (`a11y`). `--check-ambiguous-names` aldonas informan notvorton, kiam identaj nomoj (sen distingo de usklo) montras al malsamaj adresoj en unu paĝo. Ambaŭ defaŭlte malŝaltitaj.

`--check-link-header` — legas la HTTP-kampojn `Link` (RFC 8288) de rampitaj paĝoj kaj kontrolas ĉiun deklaritan celon kiel ajnan alian ligilon (fonto = la petita paĝo, montrata kiel „Link header: …“; la `rel`-ĵetonoj estas konservataj). Misformitaj valoroj estas preterlasataj kun averto (tekstaj/JSON-raportoj, `warnings`); maksimume 100 ligiloj por respondo estas legataj. Defaŭlte malŝaltita.

`--check-seo-links` — kontrolas `rel="canonical"` (rompita celo, alidirektita celo raportata aparte, pluraj malsamaj canonical en unu paĝo; canonical montranta al la paĝo mem estas en ordo, legata ankaŭ el la kapo `Link` kun `--check-link-header`) kaj `hreflang`-valorojn ĉe `link rel=alternate` / `a` (nur sintakso BCP 47, sen IANA-registro; `x-default` estas listigita kiel ekstera konvencio, ne kiel eraro). Trovaĵoj estas en la tekstaj kaj JSON-raportoj (`seo`). Defaŭlte malŝaltita.

`--check-mixed-content` — en `https:`-paĝoj, raportas subrimedojn ŝargitajn per `http:` (miksita enhavo): bildoj, sono kaj video estas „laŭvole blokeblaj“; skriptoj, stilfolioj, preload-oj, iframe-oj, objektoj, tiparoj, CSS `@import` kaj formularaj agoj estas „blokeblaj“. Simplaj navigaj ligiloj ne estas subrimedoj; `localhost`, `127.0.0.0/8` kaj `[::1]` neniam estas raportataj; kapo `Content-Security-Policy: upgrade-insecure-requests` aldonas notvorton anstataŭ nuligi la trovaĵon; `https:`-subrimedo alidirektanta al `http:` ankaŭ estas raportata. Rezultoj estas en la tekstaj kaj JSON-raportoj (`mixed`). Defaŭlte malŝaltita.

`--check-feeds` — legas RSS 2.0- kaj Atom 1.0-fluojn trovitajn per `<link rel="alternate" type="application/rss+xml|application/atom+xml">` (aŭ ajna XML-respondo kiam rampata) kaj kontrolas la ligilojn en ili: channel/item `link`, `comments`, `enclosure@url`, `source@url`, image `url`/`link`, daŭra `guid`, Atom `link@href` (mankanta `rel` = alternate), `content@src`, kaj ligiloj en eskapitaj/CDATA HTML-priskriboj kaj en Atom-enhavo `html`/`xhtml`. Relativaj adresoj sekvas `xml:base`, poste la adreson de la fluo. Misformita XML aŭ dokumento kiu ne estas fluo donas averton kaj neniujn ligilojn. Defaŭlte malŝaltita.

`--check-sri` — kontrolas la atributon `integrity` de `<script src>` kaj `<link rel=stylesheet|preload|modulepreload>`: sintakson (norma base64, ĝusta longo de la kaŝaĵo), rekonitajn algoritmojn (sha256/384/512 — decidas la plej forta ĉeestanta, ĉiu el ĝiaj valoroj povas kongrui), la SHA-2-kaŝaĵon de la elŝutitaj bajtoj, kaj CORS por interoriginaj rimedoj (atributo `crossorigin` plus kongrua `Access-Control-Allow-Origin`). Verdiktoj: kongruas / ne kongruas / nevalida sintakso / neniu rekonita algoritmo / neniu CORS / nekontrolita; `integrity` ĉe aliaj elementoj estas notata kiel neaplikebla. Rimedoj estas plene elŝutataj (GET) nur kiam ligilo postulas la kontrolon. Rezultoj estas en la tekstaj kaj JSON-raportoj (`sri`). Defaŭlte malŝaltita.

`--check-cert-expiry` / `--cert-warn-days N` (defaŭlte 14) — legas la folian TLS-atestilon prezentitan de ĉiu `https`-host:port dum la kontrolo kaj raportas, unufoje por host:port kun la nombro de tie kontrolitaj ligiloj: eksvalidiĝinta, ankoraŭ nevalida, eksvalidiĝas post N tagoj (sojlo; `0` = nur eksvalidiĝinta), nelegebla, aŭ nomo kiu kongruas kun neniu SAN-ero. Funkcias ankaŭ kun `--insecure`. TLS-kaptanta prokurilo montras sian propran atestilon; malĝusta sistema horloĝo ne povas esti detektita. Rezultoj estas en la tekstaj kaj JSON-raportoj (`certs`). Defaŭlte malŝaltita.

## Senpagaj, etikaj prokuriloj

Elektu antaŭagordon per `--proxy-preset tor|tor-browser|warp` (listigu ilin per `--list-proxy-presets`), aŭ en la GUI sub „Senpaga etika prokurilo…“. Ĉiuj antaŭagordoj estas lokaj SOCKS5-finpunktoj (`socks5h://127.0.0.1:…`), do nomojn solvas la prokurilo, ne via sistemo. Tor (volontula, neprofitcela, malfermitkoda) estas la rekomendata elekto; la kontrolo estas limigita al 4 fadenoj kaj 2 konektoj por servilo kaj kelkaj retejoj blokas Tor-elirojn, do atendu falsajn „rompitajn ligilojn“. Cloudflare WARP estas senpaga, sed komerca servo kun fermitkoda kliento. Listoj de malfermaj publikaj prokuriloj estas intence ne inkluzivitaj: ili ofte estas kompromititaj aŭ kaptas trafikon. Via propra prokurilo restas uzebla per `--proxy`.

## Raportoj

Memstara HTML (malfermiĝas ĉie), CSV, TSV, JSON, teksto, sitemap.xml, retejarbo, `.veriga`-seanco.
**Rekontrolo de rompitaj ligiloj** el konservita seanco (`--recheck`, butono en la GUI/reto).

**Alias-adresoj** (`--report-aliases`): malsamaj skribmanieroj de la sama adreso (usklo de la gastigo, defaŭlta pordo, senbezone elcent-kodigitaj signoj, punkto-segmentoj) estas listigataj kiel informaj grupoj en la tekstaj kaj JSON-raportoj (`aliases`); usklo de vojo/query, ordo de parametroj, fina oblikvo kaj `www.` neniam estas grupigataj. La spurado estas limigita laŭ memoro (100 000 adresoj, 10 skribmanieroj por adreso, 20 paĝoj por skribmaniero). `--canonical-urls` krome kunfandas tiajn skribmanierojn en unu kontrolon (kaj raportas la normigitan adreson); defaŭlte URL-oj estas kontrolataj kaj raportataj ĝuste kiel skribitaj, kiel en v1.1.0. Aliaj defaŭlte malŝaltitaj ŝaltiloj: `--xml-encoding` (respekti `<?xml encoding=…?>` kiam neniu kapo aŭ meta charset estas donita).

**SARIF 2.1.0** (`-o report.sarif`): rompitaj ligiloj fariĝas `error`, alidirektoj / 401-403 / malrapidaj respondoj `warning`, preterlasitaj aŭ orfaj eroj `note`; bonaj ligiloj ne estas eligataj. La loko estas la paĝo (aŭ dosiero) enhavanta la ligilon, kiel URI; `region.startLine` estas skribata nur kiam linio estas konata (rampaj rezultoj nuntempe ne portas linion, do ĝi estas preterlasata). La eligo estas determinisma kaj skribata atome.

**JUnit XML** (`-o report.junit`): unu `testsuite` por ĉiu fontopaĝo, unu `testcase` por ĉiu kontrolita ligilo (`name` = celo, `classname` = fontopaĝo). Rompitaj ligiloj estas `failure`; tempolimoj / neniu konekto estas `error`; preterlasitaj aŭ nur-reviziaj eroj estas `skipped`; nelegitimaj XML 1.0-signoj fariĝas U+FFFD. Orfaj dosieroj ne estas ligiloj kaj estas ellasataj.

## CLI

```bash
veriga https://example.com -o report.html -o broken.csv --only-broken
veriga ./site --orphans ./site --fragments -o report.html          # local folder + orphans
veriga https://example.com --sitemap --stay-in-dir -d 4 -t 50
veriga --recheck session.veriga -o report.html                      # broken links only
veriga https://example.com --ignore-status 999 --exclude '/logout' -o s.veriga
```

Elirkodo `2` se rompitaj ligiloj estis trovitaj (utila en CI); `--no-fail` malŝaltas ĝin. `veriga --help` listigas ĉion. Elirkodo `3` se la ruliĝo estis nuligita aŭ detranĉita per `--max-urls` / `--max-per-pattern` (rampaj kaptiloj, defaŭlte 5000 paĝoj por vojŝablono); `3` havas prioritaton super `2`. `veriga check URL` ekvivalentas al `veriga URL`.

## Konstruado

```bash
cargo build --release                 # veriga + veriga-gui
cargo build --release -p veriga-cli   # CLI only
cargo test --workspace
```

La laborfluo `.github/workflows/build.yml` produktas arkivojn por: Windows x64/ARM64, macOS Intel/Apple Silicon,
Linux x64/ARM64 (glibc, kun GUI), Linux x64/ARM64 por pli malnovaj distribuoj (`-glibc2.17`: CentOS/RHEL 7+, Debian 8+, Ubuntu 14.04+, kun GUI) kaj Linux x64/ARM64 (musl, statika CLI). La `Dockerfile` konstruas minimuman bildon kun la CLI.

## Videaj lernilaroj

Dek mallongaj lernilaroj, registritaj per la vera aplikaĵo, kun subtekstoj en 8 lingvoj (ro, en, fr, it, es, pt, de, hu): unua skano, filtriloj, ligilaj detaloj, opcioj, eksporto, Guardian (riparoj; domajnoj, mapo, tendencoj), komandlinio, la HTML-eldono kaj la portebla eldono. Spektu ilin ĉe https://veriga.chiuta.ro/#tutoriale aŭ prenu la dosierojn el `assets/tutorials/`: ĉiu `.mp4` portas ĉiujn 8 subtekstajn trakojn, kaj la `.vtt`-dosieroj troviĝas apude. Sen sono; la klarigoj estas en la subtekstoj.

## Portebla eldono (PortableApps.com)

VERIGA estas liverata ankaŭ kiel pakaĵo **PortableApps.com Format 3.9**, `VERIGAPortable_<version>_Multilingual.zip` (eldonaj aktivoj). Malpaku ĝin ie ajn (USB-disko, sinkronigita dosierujo) kaj startu `VERIGAPortable.exe`.

- Ĉio, kion la aplikaĵo produktas, restas en `Data\` (stato de Guardian en `Data\.veriga`); nenio estas skribata en la registron aŭ en `%APPDATA%`. Forigo de `Data\` estas sekura: ĝi estas rekreata.
- La lanĉilo elektas la x64- aŭ ARM64-konstruon laŭ la denaska arkitekturo; `VERIGAPortable.exe session.veriga` malfermas konservitan seancon (dosiera asocio `.veriga`).
- La CLI estas `App\VERIGA\veriga.exe`. La strukturo estas kontrolata en CI per `portableapps/validate.py`; la fontkodo de la lanĉilo estas `crates/veriga-launcher`.
- La oficiala instalilo `.paf.exe` estas konstruata per PortableApps.com Installer (Windows-ilo); la dosierujo jam havas la postulatan strukturon.

## Pakado por porteblaj aparatoj kaj serviloj

PWA (instalebla, senkonekta): <https://veriga.chiuta.ro/app/> · Termux: `packaging/termux/install.sh` · Docker: `docker run --rm ghcr.io/chiuta/veriga check https://example.org` · systemd-tempigilo, `.deb`/`.rpm`, Kubernetes CronJob kaj **YunoHost**-pakaĵo: vidu [`packaging/`](packaging/README.md). Denaska Android-APK ne estas ofertata.

## La unudosiera HTML-eldono

`web/veriga.html` funkcias 100% en la retumilo, sen servilo:

- **Loka dosierujo** (treni la retejan dosierujon, aŭ „Elekti dosierujon“): plena kontrolo de internaj ligiloj, CSS, ankroj, orfoj,
  misakordoj de usklo, duobligitaj titoloj. Ĉi tie ne ekzistas retumila limigo.
- **Retejo en la reto**: retumilo ne povas legi la HTTP-statuson de aliaj domajnoj (CORS). Plenaj rezultoj kiam la dosiero estas malfermita de
  la sama retejo, aŭ per via propra CORS-prokurilo (ŝablono `https://proxy/?u={url}`). Alie eksteraj ligiloj estas markataj
  *nekontroleblaj* se la servilo respondas, aŭ *neniu konekto* se ne — neniam falsa „OK“.
- **Listo de URL-oj / algluita HTML**.
- Ĝi ne kontrolas FTP kaj ne legas robots.txt (retumilaj limigoj). Uzu la CLI/GUI por tiuj.

## Guardian — riparo, historio, konformeco

VERIGA ankaŭ inkluzivas la funkciojn de „ligil-gardisto“ (inspirita de la WordPress-kromaĵo *Trade-Free Link Guardian*), sed kiel sendependa ilo, kiu laboras sur **dosieroj**: HTML, Markdown, WordPress-eksporto (WXR `.xml`, inkluzive de menuoj) kaj sitemap-oj.

* **Determinismaj riparoj, kontrolitaj rekte** — `scheme_typo` (`htp://`, `https//`), `unmangle` (duobligita skemo, `%20`, fina interpunkcio), `missing_scheme` (`www.…`), `tracking` (`utm_*`, `fbclid`, `gclid`…), `protocol` (http→https), `www` (konsekvenco), `redirect` (nur 301/308). Riparo estas aplikata aŭtomate **nur se la nova URL respondis sukcese**; sen kontrolo ĝi restas „propono“.
* **Manaj riparoj** — URL-anstataŭigo, „malligi“ (konservas la tekston), Wayback Machine-serĉo (laŭvola, neniam vokata aŭtomate).
* **Sekureco** — rezerva kopio por ĉiu ruliĝo, ŝanĝa taglibro, individua aŭ po-ruliĝa **malfaro** (bajto post bajto, inkluzive de `&amp;`); nur la bajtoj en la intervalo estas skribataj.
* **401/403 = „indas dua rigardo“**, ne rompita ligilo (opcio, defaŭlte ŝaltita).
* **Vidoj kaj raportoj** — domajnoj, paĝa sanmapo, „libro“-vido, alidirektoj (daŭraj/provizoraj), enhava drivo (titolo/H1 kompare kun la antaŭa ruliĝo), novaj/solvitaj, tendencoj el la historio, perioda **konformeca raporto**, efika insigno (en la menuo aŭ en ≥ 3 paĝoj). CSV-eksportoj neŭtraligas formulajn ĉelojn.
* **404-oj el alirtaglibroj** (Apache/nginx), kun alidirektaj sugestoj kaj `.htaccess`-eksporto.
* **Tempigo** — `veriga wizard` (4 paŝoj) skribas `veriga-guardian.json`; `veriga watch --config … [--once]` ruliĝas periode (aŭ el cron/Task Scheduler), tenas la historion, aŭtomate riparas la elektitajn regulojn kaj sciigas per webhook aŭ `sendmail`.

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

GUI: la butono **🛡 Guardian**. HTML-eldono: la sekcio **Guardian** (ŝanĝoj estas faritaj en memoro; vi elŝutas la dosierojn aŭ skribas ilin en dosierujon, kie la retumilo permesas; la viva kontrolo estas limigita de CORS).

**Kio ne povas esti replikita el WordPress-kromaĵo:** la serĉo de `old slug` en la datumbazo, la konserva hoko de la redaktilo, WP-Cron, multisite kaj `wp_mail`. Anstataŭ ili: WXR-importo, dosieroj sur disko, `watch`/cron kaj `sendmail`/webhook. La funkcia listo estis rekonstruita laŭ la publika priskribo kaj laŭ pli fruaj konversacioj, ne laŭ la fontkodo de la kromaĵo.

Subtenu la projekton: https://www.buymeacoffee.com/echo.of.the.strings

## Konataj limoj

- **Reta gardo:** la kontrolo de privataj adresoj solvas la gastigon, poste la HTTP-kliento solvas ĝin denove (ekzistas DNS-rebinding-fenestro); rulu VERIGA sur nefidindaj retejoj el reto, kiu ne povas atingi privatajn intervalojn.
- **`veriga watch`** defaŭlte legas `./veriga-guardian.json` el la nuna dosierujo, kaj tiu dosiero povas nomi komandon `sendmail` kaj la fontojn por reskribi: ne rulu ĝin en dosierujo, kiun vi ne fidas.
- Ĝi ne sendas raportojn per retpoŝto (SMTP) kaj ne detektas orfojn per FTP — nur en loka dosierujo.
- Densigitaj `.xml.gz`-sitemap-oj estas legataj (gzip estas detektata el la unuaj bajtoj, ne el la finaĵo); malpakita grandeco estas limigita al 50 MB kaj sitemap estas legata ĝis siaj unuaj 50 000 URL-oj.
- Paĝoj, kiuj konstruas siajn ligilojn per JavaScript, ne estas bildigataj (ne ekzistas retumila motoro); la servita HTML estas analizata.
- La grafika interfaco estis provita nur sub virtuala ekrano (Linux/X11): rampado, filtriloj, detala panelo kaj Guardian. La Windows- kaj macOS-konstruoj estas produktataj de CI, sed ne testataj interage.

## Pri la etikedo „clean-room“

VERIGA estas **sendependa realigo**, ne dokumentita „clean-room“-a. Neniu formala du-teama clean-room-procedo (apartaj analiza kaj
realiga teamoj, reviziitaj specifoj) estis aplikita, kaj la historio de la deponejo komenciĝas per unu granda commit. La kodo estis verkita laŭ la
ĝenerala konduto de ligil-kontroliloj kaj laŭ publikaj specifoj (HTML, CSS, HTTP, robots.txt/RFC 9309, FTP, sitemaps.org). Ke neniu kodo aŭ plenumebla dosiero de alia ligil-kontrolilo estis uzata, estas la deklaro de la aŭtoro; ĝi ne estas pruvita. La disvolvaj seancoj estis reviziitaj nur parte, kaj la foresto de tia uzo en la nereviziitaj partoj ne povas esti montrata. La deven-registro kaj ĝiaj malfermitaj punktoj estas en
[docs/clean-room/PROVENANCE.md](docs/clean-room/PROVENANCE.md).

Licenco: MIT.


## Sekureco kaj minacmodelo

VERIGA prilaboras nefidindan enhavon (retpaĝoj, eksportitaj dosieroj, agordaj dosieroj). Defaŭltaj rimedoj:

- **Kontraŭ-SSRF:** privataj/lokaj celoj (127.0.0.0/8, RFC1918, link-local, `localhost`, `.local`, IPv6 ULA) estas blokataj, ankaŭ post alidirekto. Eksplicita malŝalto: `--allow-private` (CLI) / la GUI-markobokso. *Limo:* DNS-rebinding inter la kontrolo kaj la konekto ne estas plene fermita.
- **Sentemaj kapoj** (`Authorization`, `Cookie`, API-ŝlosiloj) estas senditaj nur al la interna origino, neniam al aliaj gastigoj aŭ post ekstera alidirekto.
- **Injekta filtrilo por riparoj:** nova URL (ekz. malamika `Location`) enhavanta citilojn, `<`, `>`, spacojn, malantaŭajn citilojn, retroklinojn aŭ krampojn en Markdown estas rifuzata (`unsafe_url_for` / `gUnsafeUrl`).
- **Sekuraj skribadoj:** unika rezerva kopio, atomaj skribadoj, kooperativa ŝlosado, rekontrolo de la enhavo antaŭ apliko (TOCTOU), konservo de permesoj/simbolaj ligiloj; malfreŝaj proponoj estas forĵetataj, ne aplikataj en malĝustaj pozicioj.
- **CSV-eksporto** protektita kontraŭ formuloj (`=`, `+`, `-`, `@`).
- **Sciigoj:** `sendmail` devas esti absoluta vojo; ne uzu agordajn dosierojn el nefidindaj fontoj (ili povus ekigi plenumon de elektita programo).
- **Konataj limoj:** eskapita HTML en WXR ne estas skanata (falsaj negativoj); la reta eldono estas limigita de CORS; `lint` eliras kun kodo 2 kiam ĝi havas trovaĵojn.

## Normoj kaj konformeco (kontrolite 29.10.2026)

| Areo | Stato |
|---|---|
| Rust | edition **2024**, MSRV **1.88** (kerno + CLI; iliaj dependaĵoj deklaras maksimume 1.88), GUI **1.95** (egui 0.37); `cargo clippy -- -D warnings` kaj `cargo fmt --check` puraj; `--locked` en CI |
| Dependaĵoj | reqwest 0.13 (rustls + platform verifier, HTTP/2, gzip/brotli/zstd), scraper 0.29, jiff 1.0, eframe/egui 0.37, rfd 0.17; `cargo audit` 0 vundeblecoj; `cargo deny` (advisories, licenses, sources, bans) |
| robots.txt | **RFC 9309**: kunfanditaj grupoj, preciza kongruo laŭ la produkta ĵetono, elcent/UTF-8-normigo, `*` kaj `$`, la plej longa regulo venkas (Allow ĉe egaleco), limo de 500 KiB, 4xx ⇒ permesite, 5xx/reto ⇒ nedisponebla, la kontrolo daŭras (morta retejo montriĝas kiel rompita, ne „0 rompitaj“); la startpaĝo neniam estas blokata de robots.txt |
| HTTP | RFC 9110: `Retry-After` (sekundoj/dato) ĉe 429/503, alidirektoj 301/302/303/307/308, relativa `Location`, `HEAD` kun reuzo de `GET` |
| URL | WHATWG URL / IDNA (UTS 46) per la crate `url` (kun `idna`) |
| Sitemap | sitemaps.org 0.9 (indekso + urlset) |
| Reto (veriga.html) | **WCAG 2.2 AA** (axe-core 4.14: 0 malobservoj, hela/malhela etoso), WAI-ARIA APG-langetoj kun klavaro, `prefers-reduced-motion`, `forced-colors`, celoj ≥ 24 px, regionoj `status`/`progressbar`; **CSP** kun haŝoj (sen `unsafe-inline` por skriptoj), `referrer: no-referrer`; eksportitaj raportoj portas sian propran CSP |
| Provizoĉeno | `LICENSE` (MIT), `SECURITY.md`, `deny.toml`, Dependabot, eldonoj kun SHA-256-sumoj kaj deven-atesto (Sigstore/SLSA), neniuj triaj agoj en la publikigo |

Retaj testoj: `cd web/tests && npm install && npx playwright install chromium && npm test`. Post ĉiu ŝanĝo de `veriga.html`: `python3 web/stamp-csp.py web/veriga.html`.
