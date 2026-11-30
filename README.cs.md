# VERIGA — kontrola odkazů (nezávislá implementace)

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · **Čeština** · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Stažení:** https://veriga.chiuta.ro/#descarca · https://github.com/chiuta/VERIGA/releases/tag/v1.5.1

Verze: 1.5.1 · Poslední aktualizace: 22. 11. 2026 · Prezentační web: https://veriga.chiuta.ro

64bitová aplikace v jazyce Rust pro Windows, macOS a Linux (x86-64 a ARM64), která prochází webovou stránku
nebo místní složku a kontroluje její odkazy. Existuje ve třech podobách, které sdílejí jeden model výsledků:

| Podoba | Kde | Co dělá |
|---|---|---|
| `veriga` (CLI) | terminál, CI, kontejnery (statická binárka musl) | úplná kontrola, reporty, návratový kód |
| `veriga-gui` | nativní desktop (egui) | tabulka s řazením a filtrováním, panel podrobností, pozastavení/zastavení, export |
| `web/veriga.html` | libovolný prohlížeč, jeden soubor, offline | analýza místní složky, online web (v mezích CORS), seznam URL |

Relace (`.veriga`, JSON) jsou mezi těmito třemi podobami zaměnitelné.

## Co kontroluje

- **Odkazy v HTML**: `a`, `area`, `img` (+`srcset`, `data-src`), `source`, `video`/`audio`/`track`, `embed`, `object`/`param`,
  `applet`, `iframe`/`frame`, `script`, `link` (styl, ikony, preload), `form[action]` (volitelně), `input[type=image]`,
  `background=`, `meta refresh`, `og:image`/`twitter:image`, `cite`, SVG `image`/`use`, `<base href>`.
- **CSS**: `url(...)` a `@import` ze souborů `.css` i z elementů `<style>` a atributů `style`.
- **Protokoly**: HTTP/HTTPS (HEAD s přechodem na GET), `file://` a místní cesty, FTP (ověřování, `SIZE`/`CWD`),
  `mailto:` (syntaxe).
- **Přesměrování**: celý řetězec se stavovými kódy, detekce smyček, nastavitelný limit, volba „přesměrování jsou chyby“.
- **Kotvy `#fragment`**: kontrolují se v prošlých stránkách (`id` a `name`).
- **Osiřelé soubory**: soubory v adresáři webu, na které nevede žádný odkaz.
- **Neshody velikosti písmen** v místních cestách (funguje ve Windows/macOS, na Linuxu selže).
- **robots.txt** (skupiny, `Allow`/`Disallow` s `*` a `$`, `Crawl-delay`) a zahájení z **sitemap.xml**.
- **Pozorování**: duplicitní/chybějící titulky, pomalé odezvy, statistiky podle typu MIME.
- Kódování znaků (hlavička, BOM, `<meta charset>`) — včetně starých stránek v kódování Windows-1250.

## Hlavní volby

Souběžná vlákna a limit na hostitele, časový limit, opakování (s ohledem na `Retry-After`), maximální hloubka, limit URL,
externí odkazy ano/ne, „zůstat v adresáři“, vyloučit / nenásledovat / pouze tyto (regex), další interní hostitelé,
kódy HTTP považované za v pořádku (např. 999), User-Agent, proxy (HTTP/SOCKS), základní ověřování Basic (pouze interní hostitelé),
hlavičky a cookies, neplatné certifikáty, prodleva mezi požadavky.

`--honor-nofollow` — odkazy označené `rel="nofollow"` se stále kontrolují (stav HTTP), ale cílová stránka se neprochází kvůli dalším odkazům; ve výchozím stavu vypnuto. S volbou `--report-rel` se tokeny `rel` každého odkazu (bez ohledu na velikost písmen, jedinečné) uvádějí také v JSON (`rel`), CSV/TSV (sloupec `Rel`) a u nefunkčních odkazů v textovém reportu; bez ní jsou tyto výstupy přesně takové jako ve verzi v1.1.0.

`--check-schemes` — ověřuje syntaxi adres `tel:`, `geo:` a `data:` (RFC 3966, RFC 5870, RFC 2397 s tolerancí base64 podle Fetch); neprovádí se žádný síťový požadavek. Neplatné adresy se hlásí jako „Neplatná URL“ s uvedením důvodu; adresy `data:` nad 1 MiB se hlásí jako neověřené. Ve výchozím stavu vypnuto (tato schémata se mlčky ignorují).

`--check-link-names` — vypočítá přístupný název každého `<a href>` (aria-labelledby, aria-label, obsah včetně `alt` obrázku, poté `title`; skrytý obsah se ignoruje) a v textovém a JSON reportu (`a11y`) hlásí odkazy bez názvu nebo pouze s interpunkcí (WCAG 2.4.4 / 4.1.2). `--check-ambiguous-names` přidává informativní poznámku, když stejné názvy (bez ohledu na velikost písmen) vedou na jedné stránce na různé adresy. Obojí je ve výchozím stavu vypnuto.

`--check-link-header` — čte pole hlavičky HTTP `Link` (RFC 8288) prošlých stránek a každý deklarovaný cíl kontroluje jako jakýkoli jiný odkaz (zdroj = požadovaná stránka, zobrazen jako „Link header: …“; tokeny `rel` se zachovávají). Chybně utvořené hodnoty se přeskočí s varováním (textový/JSON report, `warnings`); z jedné odpovědi se čte nejvýše 100 odkazů. Ve výchozím stavu vypnuto.

`--check-seo-links` — kontroluje `rel="canonical"` (nefunkční cíl, přesměrovaný cíl hlášený zvlášť, několik různých canonical na jedné stránce; canonical ukazující na samotnou stránku je v pořádku, čte se i z hlavičky `Link` s volbou `--check-link-header`) a hodnoty `hreflang` u `link rel=alternate` / `a` (pouze syntaxe BCP 47, bez registru IANA; `x-default` je uveden jako externí konvence, nikoli jako chyba). Zjištění jsou v textovém a JSON reportu (`seo`). Ve výchozím stavu vypnuto.

`--check-mixed-content` — na stránkách `https:` hlásí podzdroje načítané přes `http:` (smíšený obsah): obrázky, audio a video jsou „volitelně blokovatelné“; skripty, styly, preloady, iframy, objekty, fonty, CSS `@import` a akce formulářů jsou „blokovatelné“. Prosté navigační odkazy nejsou podzdroje; `localhost`, `127.0.0.0/8` a `[::1]` se nikdy nehlásí; hlavička `Content-Security-Policy: upgrade-insecure-requests` přidá poznámku místo zrušení zjištění; hlásí se i podzdroj `https:`, který přesměrovává na `http:`. Výsledky jsou v textovém a JSON reportu (`mixed`). Ve výchozím stavu vypnuto.

`--check-feeds` — čte kanály RSS 2.0 a Atom 1.0 nalezené přes `<link rel="alternate" type="application/rss+xml|application/atom+xml">` (nebo jakoukoli odpověď XML při procházení) a kontroluje odkazy v nich: `link` kanálu/položky, `comments`, `enclosure@url`, `source@url`, `url`/`link` obrázku, trvalý `guid`, Atom `link@href` (chybějící `rel` = alternate), `content@src` a odkazy v escapovaných popisech HTML/CDATA a v obsahu Atom `html`/`xhtml`. Relativní adresy se řídí `xml:base`, poté adresou kanálu. Chybně utvořené XML nebo dokument, který není kanálem, vede k varování a žádným odkazům. Ve výchozím stavu vypnuto.

`--check-sri` — ověřuje atribut `integrity` u `<script src>` a `<link rel=stylesheet|preload|modulepreload>`: syntaxi (standardní base64, správná délka otisku), rozpoznané algoritmy (sha256/384/512 — rozhoduje nejsilnější z přítomných, shodovat se může kterákoli z jeho hodnot), otisk SHA-2 stažených bajtů a CORS u zdrojů z jiného původu (atribut `crossorigin` plus odpovídající `Access-Control-Allow-Origin`). Verdikty: shoduje se / neshoduje se / neplatná syntaxe / žádný rozpoznaný algoritmus / žádné CORS / neověřeno; `integrity` u jiných elementů je zaznamenáno jako nepoužitelné. Zdroje se stahují celé (GET) pouze tehdy, když o kontrolu odkaz žádá. Výsledky jsou v textovém a JSON reportu (`sri`). Ve výchozím stavu vypnuto.

`--check-cert-expiry` / `--cert-warn-days N` (výchozí 14) — čte koncový certifikát TLS, který každý `https` host:port předloží během kontroly, a hlásí jednou za host:port s počtem tam zkontrolovaných odkazů: vypršel, ještě není platný, vyprší za N dnů (práh; `0` = pouze vypršelé), nečitelný, nebo jméno, které neodpovídá žádné položce SAN. Funguje i s `--insecure`. Proxy provádějící zachytávání TLS ukazuje vlastní certifikát; chybné systémové hodiny nelze zjistit. Výsledky jsou v textovém a JSON reportu (`certs`). Ve výchozím stavu vypnuto.

## Bezplatné, etické proxy

Předvolbu zvolíte pomocí `--proxy-preset tor|tor-browser|warp` (seznam získáte pomocí `--list-proxy-presets`), nebo v GUI pod „Bezplatná etická proxy…“. Všechny předvolby jsou místní koncové body SOCKS5 (`socks5h://127.0.0.1:…`), takže jména překládá proxy, nikoli váš systém. Doporučenou volbou je Tor (dobrovolnický, neziskový, open source); kontrola je omezena na 4 vlákna a 2 spojení na server a některé weby blokují výstupní uzly Tor, proto počítejte s falešnými „nefunkčními odkazy“. Cloudflare WARP je zdarma, ale jde o komerční službu s klientem s uzavřeným zdrojovým kódem. Seznamy otevřených veřejných proxy zde záměrně nejsou: bývají napadené nebo provoz zachytávají. Vlastní proxy je stále dostupná přes `--proxy`.

## Reporty

Samostatné HTML (otevře se kdekoli), CSV, TSV, JSON, text, sitemap.xml, strom webu, relace `.veriga`.
**Opětovná kontrola nefunkčních odkazů** z uložené relace (`--recheck`, tlačítko v GUI/webu).

**Aliasové adresy** (`--report-aliases`): různé zápisy téže adresy (velikost písmen v hostiteli, výchozí port, zbytečně procentově zakódované znaky, tečkové segmenty) jsou v textovém a JSON reportu (`aliases`) uvedeny jako informativní skupiny; velikost písmen v cestě/dotazu, pořadí parametrů, koncové lomítko a `www.` se nikdy neseskupují. Sledování je omezeno pamětí (100 000 adres, 10 zápisů na adresu, 20 stránek na zápis). `--canonical-urls` navíc sloučí takové zápisy do jedné kontroly (a hlásí normalizovanou adresu); ve výchozím stavu se URL kontrolují a hlásí přesně tak, jak jsou napsány, stejně jako ve verzi v1.1.0. Další ve výchozím stavu vypnuté přepínače: `--xml-encoding` (respektovat `<?xml encoding=…?>`, pokud není uvedena hlavička ani meta charset).

**SARIF 2.1.0** (`-o report.sarif`): nefunkční odkazy se stávají `error`, přesměrování / 401-403 / pomalé odezvy `warning`, přeskočené nebo osiřelé položky `note`; funkční odkazy se nevypisují. Umístěním je stránka (nebo soubor) obsahující odkaz, jako URI; `region.startLine` se zapisuje pouze tehdy, když je řádek znám (výsledky procházení zatím řádek nenesou, proto se vynechává). Výstup je deterministický a zapisuje se atomicky.

**JUnit XML** (`-o report.junit`): jeden `testsuite` na každou zdrojovou stránku, jeden `testcase` na každý zkontrolovaný odkaz (`name` = cíl, `classname` = zdrojová stránka). Nefunkční odkazy jsou `failure`; vypršení časového limitu / žádné spojení jsou `error`; přeskočené nebo pouze ke kontrole určené položky jsou `skipped`; nepřípustné znaky XML 1.0 se mění na U+FFFD. Osiřelé soubory nejsou odkazy a vynechávají se.

## CLI

```bash
veriga https://example.com -o report.html -o broken.csv --only-broken
veriga ./site --orphans ./site --fragments -o report.html          # local folder + orphans
veriga https://example.com --sitemap --stay-in-dir -d 4 -t 50
veriga --recheck session.veriga -o report.html                      # broken links only
veriga https://example.com --ignore-status 999 --exclude '/logout' -o s.veriga
```

Návratový kód `2`, pokud byly nalezeny nefunkční odkazy (užitečné v CI); `--no-fail` jej vypne. `veriga --help` vypíše vše. Návratový kód `3`, pokud byl běh zrušen nebo zkrácen volbou `--max-urls` / `--max-per-pattern` (pasti pro crawlery, výchozí 5000 stránek na šablonu cesty); `3` má přednost před `2`. `veriga check URL` je ekvivalentní `veriga URL`.

## Sestavení

```bash
cargo build --release                 # veriga + veriga-gui
cargo build --release -p veriga-cli   # CLI only
cargo test --workspace
```

Workflow `.github/workflows/build.yml` vytváří archivy pro: Windows x64/ARM64, macOS Intel/Apple Silicon,
Linux x64/ARM64 (glibc, s GUI), Linux x64/ARM64 pro starší distribuce (`-glibc2.17`: CentOS/RHEL 7+, Debian 8+, Ubuntu 14.04+, s GUI) a Linux x64/ARM64 (musl, statické CLI). `Dockerfile` sestavuje minimální image s CLI.

## Video návody

Deset krátkých návodů natočených na skutečné aplikaci, s titulky v 8 jazycích (ro, en, fr, it, es, pt, de, hu): první skenování, filtry, podrobnosti odkazu, volby, export, Guardian (opravy; domény, mapa, trendy), příkazový řádek, edice HTML a přenosná edice. Podívejte se na ně na https://veriga.chiuta.ro/#tutoriale nebo si vezměte soubory z `assets/tutorials/`: každý `.mp4` nese všech 8 stop titulků a soubory `.vtt` leží vedle něj. Bez zvuku; vysvětlení jsou v titulcích.

## Přenosná edice (PortableApps.com)

VERIGA je dodávána také jako balíček **PortableApps.com Format 3.9**, `VERIGAPortable_<version>_Multilingual.zip` (přílohy vydání). Rozbalte jej kamkoli (USB disk, synchronizovaná složka) a spusťte `VERIGAPortable.exe`.

- Vše, co aplikace vytvoří, zůstává v `Data\` (stav Guardian v `Data\.veriga`); nic se nezapisuje do registru ani do `%APPDATA%`. Smazání `Data\` je bezpečné: znovu se vytvoří.
- Spouštěč vybere sestavení x64 nebo ARM64 podle nativní architektury; `VERIGAPortable.exe session.veriga` otevře uloženou relaci (přidružení souborů `.veriga`).
- CLI je `App\VERIGA\veriga.exe`. Rozložení se kontroluje v CI pomocí `portableapps/validate.py`; zdrojový kód spouštěče je `crates/veriga-launcher`.
- Oficiální instalátor `.paf.exe` se sestavuje pomocí PortableApps.com Installer (nástroj pro Windows); složka je již v požadovaném rozložení.

## Balení pro mobily a servery

PWA (instalovatelná, offline): <https://veriga.chiuta.ro/app/> · Termux: `packaging/termux/install.sh` · Docker: `docker run --rm ghcr.io/chiuta/veriga check https://example.org` · časovač systemd, `.deb`/`.rpm`, Kubernetes CronJob a balíček pro **YunoHost**: viz [`packaging/`](packaging/README.md). Nativní APK pro Android není poskytováno.

## Edice HTML v jednom souboru

`web/veriga.html` běží 100 % v prohlížeči, bez serveru:

- **Místní složka** (přetáhněte do ní složku webu, nebo „Vybrat složku“): úplná kontrola interních odkazů, CSS, kotev, osiřelých souborů,
  neshod velikosti písmen, duplicitních titulků. Žádné omezení prohlížeče zde neplatí.
- **Online web**: prohlížeč nemůže číst stav HTTP jiných domén (CORS). Úplné výsledky, když se soubor otevře z téhož
  webu, nebo přes vlastní proxy CORS (šablona `https://proxy/?u={url}`). Jinak se externí odkazy označí jako
  *neověřitelné*, pokud server odpoví, nebo *žádné spojení*, pokud neodpoví — nikdy falešné „OK“.
- **Seznam URL / vložené HTML**.
- Nekontroluje FTP a nečte robots.txt (omezení prohlížeče). Pro ně použijte CLI/GUI.

## Guardian — oprava, historie, soulad

VERIGA obsahuje také funkce „strážce odkazů“ (inspirované zásuvným modulem *Trade-Free Link Guardian* pro WordPress), ale jako nezávislý nástroj, který pracuje se **soubory**: HTML, Markdown, export WordPressu (WXR `.xml`, včetně menu) a sitemapy.

* **Deterministické opravy, ověřené naživo** — `scheme_typo` (`htp://`, `https//`), `unmangle` (zdvojené schéma, `%20`, koncová interpunkce), `missing_scheme` (`www.…`), `tracking` (`utm_*`, `fbclid`, `gclid`…), `protocol` (http→https), `www` (konzistence), `redirect` (pouze 301/308). Oprava se použije automaticky **pouze tehdy, když nová URL odpověděla úspěšně**; bez ověření zůstává „návrhem“.
* **Ruční opravy** — nahrazení URL, „odstranění odkazu“ (text se zachová), vyhledání ve Wayback Machine (na přání, nikdy se nevolá automaticky).
* **Bezpečnost** — záloha při každém běhu, deník změn, jednotlivé nebo celého běhu **vrácení** (bajt po bajtu, včetně `&amp;`); zapisují se pouze bajty v daném rozsahu.
* **401/403 = „stojí za druhý pohled“**, nikoli nefunkční odkaz (volba, ve výchozím stavu zapnuta).
* **Pohledy a reporty** — domény, mapa stavu po stránkách, pohled „kniha“, přesměrování (trvalá/dočasná), posun obsahu (titulek/H1 oproti předchozímu běhu), nové/vyřešené, trendy z historie, periodický **report souladu**, odznak dopadu (v menu nebo na ≥ 3 stránkách). Exporty CSV neutralizují buňky se vzorci.
* **Chyby 404 z přístupových logů** (Apache/nginx), s návrhy přesměrování a exportem `.htaccess`.
* **Plánování** — `veriga wizard` (4 kroky) zapíše `veriga-guardian.json`; `veriga watch --config … [--once]` běží periodicky (nebo z cronu/Plánovače úloh), uchovává historii, automaticky opravuje zvolená pravidla a oznamuje pomocí webhooku nebo `sendmail`.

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

GUI: tlačítko **🛡 Guardian**. Edice HTML: sekce **Guardian** (změny se provádějí v paměti; soubory si stáhnete nebo je zapíšete do složky tam, kde to prohlížeč dovolí; živé ověření je omezeno CORS).

**Co z modulu pro WordPress nelze replikovat:** vyhledávání `old slug` v databázi, háček uložení editoru, WP-Cron, multisite a `wp_mail`. Místo nich: import WXR, soubory na disku, `watch`/cron a `sendmail`/webhook. Seznam funkcí byl rekonstruován z veřejného popisu a z dřívějších konverzací, nikoli ze zdrojového kódu modulu.

Podpořte projekt: https://www.buymeacoffee.com/echo.of.the.strings

## Známá omezení

- **Síťová ochrana:** kontrola privátních adres přeloží hostitele a poté jej HTTP klient přeloží znovu (existuje okno pro DNS rebinding); VERIGU na nedůvěryhodných webech spouštějte ze sítě, která nedosáhne na privátní rozsahy.
- **`veriga watch`** čte ve výchozím stavu `./veriga-guardian.json` z aktuálního adresáře a tento soubor může pojmenovat příkaz `sendmail` a zdroje k přepsání: nespouštějte jej v adresáři, kterému nedůvěřujete.
- Neodesílá reporty e-mailem (SMTP) a nedetekuje osiřelé soubory přes FTP — pouze v místním adresáři.
- Komprimované sitemapy `.xml.gz` se čtou (gzip se pozná z prvních bajtů, nikoli z přípony); rozbalená velikost je omezena na 50 MB a sitemapa se čte nejvýše do prvních 50 000 URL.
- Stránky, které své odkazy vytvářejí pomocí JavaScriptu, se nevykreslují (není zde žádné jádro prohlížeče); analyzuje se doručené HTML.
- Grafické rozhraní bylo vyzkoušeno pouze na virtuálním displeji (Linux/X11): procházení, filtry, panel podrobností a Guardian. Sestavení pro Windows a macOS vytváří CI, ale interaktivně se netestují.

## O označení „clean-room“

VERIGA je **nezávislá implementace**, nikoli zdokumentovaná clean-room implementace. Nebyl uplatněn žádný formální postup clean-room se dvěma týmy (oddělené týmy pro analýzu a
implementaci, revidované specifikace) a historie repozitáře začíná jediným velkým commitem. Kód byl napsán na základě
obecného chování kontrol odkazů a veřejných specifikací (HTML, CSS, HTTP, robots.txt/RFC 9309, FTP, sitemaps.org). Že nebyl použit žádný kód ani spustitelný soubor jiné kontroly odkazů, je prohlášení autora; není to prokázáno. Vývojové relace byly revidovány pouze zčásti a absenci takového použití v nerevidovaných částech nelze doložit. Záznam o původu a jeho otevřené body jsou v
[docs/clean-room/PROVENANCE.md](docs/clean-room/PROVENANCE.md).

Licence: MIT.


## Bezpečnost a model hrozeb

VERIGA zpracovává nedůvěryhodný obsah (webové stránky, exportované soubory, konfigurační soubory). Výchozí opatření:

- **Anti-SSRF:** privátní/místní cíle (127.0.0.0/8, RFC1918, link-local, `localhost`, `.local`, IPv6 ULA) jsou blokovány, i po přesměrování. Výslovné vypnutí: `--allow-private` (CLI) / zaškrtávací pole v GUI. *Omezení:* DNS rebinding mezi kontrolou a připojením není zcela uzavřen.
- **Citlivé hlavičky** (`Authorization`, `Cookie`, klíče API) se posílají pouze internímu původu, nikdy jiným hostitelům ani po externím přesměrování.
- **Filtr injekce pro opravy:** nová URL (např. nepřátelská `Location`) obsahující uvozovky, `<`, `>`, mezery, zpětné apostrofy, zpětná lomítka nebo závorky v Markdownu je odmítnuta (`unsafe_url_for` / `gUnsafeUrl`).
- **Bezpečné zápisy:** jedinečná záloha, atomické zápisy, kooperativní zamykání, opětovná kontrola obsahu před použitím (TOCTOU), zachování oprávnění/symbolických odkazů; zastaralé návrhy se zahazují, nepoužívají se na chybných pozicích.
- **Export CSV** chráněný proti vzorcům (`=`, `+`, `-`, `@`).
- **Oznámení:** `sendmail` musí být absolutní cesta; nepoužívejte konfigurační soubory z nedůvěryhodných zdrojů (mohly by vyvolat spuštění zvoleného binárního souboru).
- **Známá omezení:** escapované HTML ve WXR se neskenuje (falešně negativní výsledky); webová edice je omezena CORS; `lint` končí s kódem 2, když má zjištění.

## Normy a soulad (zkontrolováno 29. 10. 2026)

| Oblast | Stav |
|---|---|
| Rust | edice **2024**, MSRV **1.88** (jádro + CLI; jejich závislosti deklarují nejvýše 1.88), GUI **1.95** (egui 0.37); `cargo clippy -- -D warnings` a `cargo fmt --check` bez nálezů; `--locked` v CI |
| Závislosti | reqwest 0.13 (rustls + platform verifier, HTTP/2, gzip/brotli/zstd), scraper 0.29, jiff 1.0, eframe/egui 0.37, rfd 0.17; `cargo audit` 0 zranitelností; `cargo deny` (advisories, licenses, sources, bans) |
| robots.txt | **RFC 9309**: sloučené skupiny, přesná shoda na produktovém tokenu, normalizace procent/UTF-8, `*` a `$`, vítězí nejdelší pravidlo (při shodě Allow), limit 500 KiB, 4xx ⇒ povoleno, 5xx/síť ⇒ nedostupné, kontrola pokračuje (mrtvý web se ukáže jako nefunkční, nikoli „0 nefunkčních“); úvodní stránka není nikdy blokována souborem robots.txt |
| HTTP | RFC 9110: `Retry-After` (sekundy/datum) u 429/503, přesměrování 301/302/303/307/308, relativní `Location`, `HEAD` s přechodem na `GET` |
| URL | WHATWG URL / IDNA (UTS 46) přes crate `url` (s `idna`) |
| Sitemap | sitemaps.org 0.9 (index + urlset) |
| Web (veriga.html) | **WCAG 2.2 AA** (axe-core 4.14: 0 porušení, světlé/tmavé téma), WAI-ARIA APG záložky s klávesnicí, `prefers-reduced-motion`, `forced-colors`, cíle ≥ 24 px, oblasti `status`/`progressbar`; **CSP** s hashi (bez `unsafe-inline` pro skripty), `referrer: no-referrer`; exportované reporty nesou vlastní CSP |
| Dodavatelský řetězec | `LICENSE` (MIT), `SECURITY.md`, `deny.toml`, Dependabot, vydání se součty SHA-256 a atestací původu (Sigstore/SLSA), žádné akce třetích stran při publikování |

Webové testy: `cd web/tests && npm install && npx playwright install chromium && npm test`. Po jakékoli změně `veriga.html`: `python3 web/stamp-csp.py web/veriga.html`.
