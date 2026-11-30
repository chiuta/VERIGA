# VERIGA — kontrola odkazov (nezávislá implementácia)

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · **Slovenčina** · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Stiahnutie:** https://veriga.chiuta.ro/#descarca · https://github.com/chiuta/VERIGA/releases/tag/v1.5.1

Verzia: 1.5.1 · Posledná aktualizácia: 22. november 2026 · Prezentačný web: https://veriga.chiuta.ro

64-bitová aplikácia v jazyku Rust pre Windows, macOS a Linux (x86-64 a ARM64), ktorá prechádza webovú stránku
alebo lokálny priečinok a kontroluje jeho odkazy. Existuje v troch podobách so spoločným modelom výsledkov:

| Podoba | Kde | Čo robí |
|---|---|---|
| `veriga` (CLI) | terminál, CI, kontajnery (statický binárny súbor musl) | úplná kontrola, správy, návratový kód |
| `veriga-gui` | natívna desktopová aplikácia (egui) | zoraditeľná/filtrovateľná tabuľka, panel s podrobnosťami, pozastavenie/zastavenie, export |
| `web/veriga.html` | akýkoľvek prehliadač, jeden súbor, offline | analýza lokálneho priečinka, online stránka (v medziach CORS), zoznam URL |

Relácie (`.veriga`, JSON) sú medzi týmito tromi podobami zameniteľné.

## Čo kontroluje

- **Odkazy v HTML**: `a`, `area`, `img` (+`srcset`, `data-src`), `source`, `video`/`audio`/`track`, `embed`, `object`/`param`,
  `applet`, `iframe`/`frame`, `script`, `link` (štýly, ikony, preload), `form[action]` (voliteľne), `input[type=image]`,
  `background=`, `meta refresh`, `og:image`/`twitter:image`, `cite`, SVG `image`/`use`, `<base href>`.
- **CSS**: `url(...)` a `@import`, zo súborov `.css`, ako aj z `<style>` a atribútov `style`.
- **Protokoly**: HTTP/HTTPS (HEAD s návratom na GET), `file://` a lokálne cesty, FTP (autentifikácia, `SIZE`/`CWD`),
  `mailto:` (syntax).
- **Presmerovania**: úplný reťazec so stavovými kódmi, detekcia cyklov, nastaviteľný limit, voľba „presmerovania sú chyby“.
- **Kotvy `#fragment`**: kontrolujú sa v prehľadaných stránkach (`id` a `name`).
- **Osirelé súbory**: súbory v adresári stránky, na ktoré nesmeruje žiadny odkaz.
- **Nezhody veľkosti písmen** v lokálnych cestách (na Windows/macOS funguje, na Linuxe nie).
- **robots.txt** (skupiny, `Allow`/`Disallow` s `*` a `$`, `Crawl-delay`) a načítanie východiskových adries zo **sitemap.xml**.
- **Pozorovania**: duplicitné/chýbajúce titulky, pomalé odpovede, štatistiky podľa typu MIME.
- Kódovania znakov (hlavička, BOM, `<meta charset>`) — vrátane starých stránok v kódovaní Windows-1250.

## Hlavné voľby

Súbežné vlákna a limit na hostiteľa, časový limit, opakované pokusy (so zohľadnením `Retry-After`), maximálna hĺbka, limit URL,
externé odkazy áno/nie, „zostať v adresári“, vylúčiť / nenasledovať / iba tieto (regex), ďalší interní hostitelia,
kódy HTTP považované za v poriadku (napr. 999), User-Agent, proxy (HTTP/SOCKS), autentifikácia Basic (iba interní hostitelia),
hlavičky a cookies, neplatné certifikáty, oneskorenie medzi požiadavkami.

`--honor-nofollow` — odkazy označené `rel="nofollow"` sa stále kontrolujú (stav HTTP), ale cieľová stránka sa neprehľadáva kvôli ďalším odkazom; predvolene vypnuté. S `--report-rel` sa tokeny `rel` každého odkazu (bez rozlišovania veľkosti písmen, jedinečné) uvádzajú aj v JSON (`rel`), CSV/TSV (stĺpec `Rel`) a pri nefunkčných odkazoch v textovej správe; bez tejto voľby sú tieto výstupy presne také ako vo verzii v1.1.0.

`--check-schemes` — overuje syntax adries `tel:`, `geo:` a `data:` (RFC 3966, RFC 5870, RFC 2397 s toleranciou base64 podľa Fetch); nevykonáva sa žiadna sieťová požiadavka. Neplatné sa hlásia ako „Neplatná URL“ s uvedením dôvodu; adresy `data:` nad 1 MiB sa hlásia ako neoverené. Predvolene vypnuté (tieto schémy sa potichu ignorujú).

`--check-link-names` — vypočíta prístupný názov každého `<a href>` (aria-labelledby, aria-label, obsah vrátane `alt` obrázka, potom `title`; skrytý obsah sa ignoruje) a v textovej a JSON správe (`a11y`) hlási odkazy bez názvu alebo len s interpunkciou (WCAG 2.4.4 / 4.1.2). `--check-ambiguous-names` pridáva informatívnu poznámku, keď rovnaké názvy (bez rozlišovania veľkosti písmen) smerujú na jednej stránke na rôzne adresy. Obe sú predvolene vypnuté.

`--check-link-header` — číta polia hlavičky HTTP `Link` (RFC 8288) prehľadaných stránok a kontroluje každý deklarovaný cieľ ako ktorýkoľvek iný odkaz (zdroj = požadovaná stránka, zobrazený ako „Link header: …“; tokeny `rel` sa zachovávajú). Chybne formované hodnoty sa preskočia s upozornením (textová/JSON správa, `warnings`); z jednej odpovede sa číta najviac 100 odkazov. Predvolene vypnuté.

`--check-seo-links` — kontroluje `rel="canonical"` (nefunkčný cieľ, presmerovaný cieľ hlásený osobitne, viacero rôznych canonical na jednej stránke; canonical smerujúci na samotnú stránku je v poriadku, číta sa aj z hlavičky `Link` pri `--check-link-header`) a hodnoty `hreflang` pri `link rel=alternate` / `a` (iba syntax BCP 47, bez registra IANA; `x-default` sa uvádza ako externá konvencia, nie ako chyba). Zistenia sú v textovej a JSON správe (`seo`). Predvolene vypnuté.

`--check-mixed-content` — na stránkach `https:` hlási podzdroje načítané cez `http:` (zmiešaný obsah): obrázky, zvuk a video sú „voliteľne blokovateľné“; skripty, štýly, preloady, iframe, objekty, písma, CSS `@import` a akcie formulárov sú „blokovateľné“. Obyčajné navigačné odkazy nie sú podzdroje; `localhost`, `127.0.0.0/8` a `[::1]` sa nikdy nehlásia; hlavička `Content-Security-Policy: upgrade-insecure-requests` pridá poznámku namiesto zrušenia zistenia; hlási sa aj podzdroj `https:`, ktorý presmeruje na `http:`. Výsledky sú v textovej a JSON správe (`mixed`). Predvolene vypnuté.

`--check-feeds` — číta kanály RSS 2.0 a Atom 1.0 nájdené cez `<link rel="alternate" type="application/rss+xml|application/atom+xml">` (alebo akúkoľvek odpoveď XML pri prehľadávaní) a kontroluje odkazy v nich: `link` kanála/položky, `comments`, `enclosure@url`, `source@url`, `url`/`link` obrázka, trvalý `guid`, Atom `link@href` (chýbajúce `rel` = alternate), `content@src` a odkazy v popisoch HTML s escapovaním/CDATA a v obsahu Atom `html`/`xhtml`. Relatívne adresy sa riadia `xml:base`, potom adresou kanála. Chybne formované XML alebo dokument, ktorý nie je kanálom, vyvolá upozornenie a žiadne odkazy. Predvolene vypnuté.

`--check-sri` — overuje atribút `integrity` pri `<script src>` a `<link rel=stylesheet|preload|modulepreload>`: syntax (štandardný base64, správna dĺžka hash), rozpoznané algoritmy (sha256/384/512 — rozhoduje najsilnejší prítomný, zhodovať sa môže ktorákoľvek z jeho hodnôt), hash SHA-2 stiahnutých bajtov a CORS pri zdrojoch z iného pôvodu (atribút `crossorigin` plus zodpovedajúce `Access-Control-Allow-Origin`). Výsledky: zhoduje sa / nezhoduje sa / neplatná syntax / žiadny rozpoznaný algoritmus / bez CORS / neoverené; `integrity` pri iných prvkoch sa uvádza ako neuplatniteľné. Zdroje sa sťahujú celé (GET) iba vtedy, keď si to odkaz vyžaduje. Výsledky sú v textovej a JSON správe (`sri`). Predvolene vypnuté.

`--check-cert-expiry` / `--cert-warn-days N` (predvolene 14) — číta koncový certifikát TLS, ktorý každý hostiteľ:port `https` predloží počas kontroly, a hlási raz za hostiteľa:port s počtom tam skontrolovaných odkazov: vypršaný, ešte neplatný, vyprší o N dní (prahová hodnota; `0` = iba vypršané), nečitateľný alebo názov, ktorý nezodpovedá žiadnemu záznamu SAN. Funguje aj s `--insecure`. Proxy, ktorá zachytáva TLS, ukáže svoj vlastný certifikát; nesprávne systémové hodiny nemožno odhaliť. Výsledky sú v textovej a JSON správe (`certs`). Predvolene vypnuté.

## Bezplatné, etické proxy

Vyberte predvoľbu pomocou `--proxy-preset tor|tor-browser|warp` (zoznam získate cez `--list-proxy-presets`) alebo v GUI v časti „Bezplatné etické proxy…“. Všetky predvoľby sú lokálne koncové body SOCKS5 (`socks5h://127.0.0.1:…`), takže mená rieši proxy, nie váš systém. Odporúčanou voľbou je Tor (dobrovoľnícky, neziskový, s otvoreným zdrojovým kódom); kontrola je obmedzená na 4 vlákna a 2 spojenia na server a niektoré weby blokujú výstupné uzly Tor, preto počítajte s falošnými „nefunkčnými odkazmi“. Cloudflare WARP je bezplatný, ale ide o komerčnú službu s klientom s uzavretým zdrojovým kódom. Zoznamy otvorených verejných proxy zámerne nie sú zahrnuté: často sú kompromitované alebo zachytávajú prevádzku. Vlastné proxy je naďalej dostupné cez `--proxy`.

## Správy

Samostatné HTML (otvorí sa kdekoľvek), CSV, TSV, JSON, text, sitemap.xml, strom stránky, relácia `.veriga`.
**Opätovná kontrola nefunkčných odkazov** z uloženej relácie (`--recheck`, tlačidlo v GUI/webe).

**Alias adresy** (`--report-aliases`): rôzne zápisy tej istej adresy (veľkosť písmen v hostiteľovi, predvolený port, zbytočne percentovo zakódované znaky, bodkové segmenty) sa uvádzajú ako informatívne skupiny v textovej a JSON správe (`aliases`); veľkosť písmen v ceste/dotaze, poradie parametrov, koncové lomítko a `www.` sa nikdy nezoskupujú. Sledovanie je obmedzené pamäťou (100 000 adries, 10 zápisov na adresu, 20 stránok na zápis). `--canonical-urls` navyše zlúči takéto zápisy do jednej kontroly (a hlási normalizovanú adresu); predvolene sa URL kontrolujú a hlásia presne tak, ako sú napísané, ako vo verzii v1.1.0. Ďalší prepínač, predvolene vypnutý: `--xml-encoding` (zohľadniť `<?xml encoding=…?>`, keď nie je daná hlavička ani meta charset).

**SARIF 2.1.0** (`-o report.sarif`): nefunkčné odkazy sa stávajú `error`, presmerovania / 401-403 / pomalé odpovede `warning`, preskočené alebo osirelé položky `note`; funkčné odkazy sa nevydávajú. Umiestnenie je stránka (alebo súbor) obsahujúca odkaz, ako URI; `region.startLine` sa zapíše iba vtedy, keď je riadok známy (výsledky prehľadávania zatiaľ riadok neobsahujú, preto sa vynecháva). Výstup je deterministický a zapisuje sa atomicky.

**JUnit XML** (`-o report.junit`): jeden `testsuite` na zdrojovú stránku, jeden `testcase` na skontrolovaný odkaz (`name` = cieľ, `classname` = zdrojová stránka). Nefunkčné odkazy sú `failure`; vypršania časového limitu / žiadne spojenie sú `error`; preskočené alebo iba na posúdenie určené položky sú `skipped`; nepovolené znaky XML 1.0 sa menia na U+FFFD. Osirelé súbory nie sú odkazy a vynechávajú sa.

## CLI

```bash
veriga https://example.com -o report.html -o broken.csv --only-broken
veriga ./site --orphans ./site --fragments -o report.html          # local folder + orphans
veriga https://example.com --sitemap --stay-in-dir -d 4 -t 50
veriga --recheck session.veriga -o report.html                      # broken links only
veriga https://example.com --ignore-status 999 --exclude '/logout' -o s.veriga
```

Návratový kód `2`, ak sa našli nefunkčné odkazy (užitočné v CI); `--no-fail` to vypne. `veriga --help` vypíše všetko. Návratový kód `3`, ak bol beh zrušený alebo skrátený voľbami `--max-urls` / `--max-per-pattern` (pasce pre prehľadávače, predvolene 5000 stránok na šablónu cesty); `3` má prednosť pred `2`. `veriga check URL` je ekvivalentom `veriga URL`.

## Zostavenie

```bash
cargo build --release                 # veriga + veriga-gui
cargo build --release -p veriga-cli   # CLI only
cargo test --workspace
```

Workflow `.github/workflows/build.yml` vytvára archívy pre: Windows x64/ARM64, macOS Intel/Apple Silicon,
Linux x64/ARM64 (glibc, s GUI), Linux x64/ARM64 pre staršie distribúcie (`-glibc2.17`: CentOS/RHEL 7+, Debian 8+, Ubuntu 14.04+, s GUI) a Linux x64/ARM64 (musl, statické CLI). `Dockerfile` zostavuje minimálny obraz s CLI.

## Video návody

Desať krátkych návodov nahratých na skutočnej aplikácii, s titulkami v 8 jazykoch (ro, en, fr, it, es, pt, de, hu): prvé skenovanie, filtre, podrobnosti odkazu, voľby, export, Guardian (opravy; domény, mapa, trendy), príkazový riadok, edícia HTML a prenosná edícia. Pozrite si ich na https://veriga.chiuta.ro/#tutoriale alebo si súbory vezmite z `assets/tutorials/`: každý `.mp4` obsahuje všetkých 8 titulkových stôp a súbory `.vtt` sú vedľa nich. Bez zvuku; vysvetlenia sú v titulkoch.

## Prenosná edícia (PortableApps.com)

VERIGA sa dodáva aj ako balík vo formáte **PortableApps.com Format 3.9**, `VERIGAPortable_<version>_Multilingual.zip` (súčasť vydania). Rozbaľte ho kdekoľvek (USB kľúč, synchronizovaný priečinok) a spustite `VERIGAPortable.exe`.

- Všetko, čo aplikácia vytvorí, zostáva v `Data\` (stav Guardian v `Data\.veriga`); nič sa nezapisuje do registra ani do `%APPDATA%`. Odstránenie `Data\` je bezpečné: vytvorí sa znova.
- Spúšťač vyberie zostavenie x64 alebo ARM64 podľa natívnej architektúry; `VERIGAPortable.exe session.veriga` otvorí uloženú reláciu (priradenie súborov `.veriga`).
- CLI je `App\VERIGA\veriga.exe`. Rozloženie sa kontroluje v CI pomocou `portableapps/validate.py`; zdrojový kód spúšťača je `crates/veriga-launcher`.
- Oficiálny inštalátor `.paf.exe` sa zostavuje pomocou PortableApps.com Installer (nástroj pre Windows); priečinok je už v požadovanom rozložení.

## Balenie pre mobily a servery

PWA (inštalovateľná, offline): <https://veriga.chiuta.ro/app/> · Termux: `packaging/termux/install.sh` · Docker: `docker run --rm ghcr.io/chiuta/veriga check https://example.org` · časovač systemd, `.deb`/`.rpm`, Kubernetes CronJob a balík pre **YunoHost**: pozri [`packaging/`](packaging/README.md). Natívne APK pre Android sa neposkytuje.

## Jednosúborová edícia HTML

`web/veriga.html` beží 100 % v prehliadači, bez servera:

- **Lokálny priečinok** (presuňte priečinok stránky dovnútra alebo „Vybrať priečinok“): úplná kontrola interných odkazov, CSS, kotiev, osirelých súborov,
  nezhôd veľkosti písmen, duplicitných titulkov. Tu neexistuje žiadne obmedzenie prehliadača.
- **Online stránka**: prehliadač nemôže čítať stav HTTP iných domén (CORS). Úplné výsledky, keď sa súbor otvorí z tej istej
  stránky alebo cez vlastné proxy CORS (šablóna `https://proxy/?u={url}`). Inak sa externé odkazy označia ako
  *neoveriteľné*, ak server odpovie, alebo *bez spojenia*, ak neodpovie — nikdy nie falošné „OK“.
- **Zoznam URL / vložený HTML**.
- Nekontroluje FTP a nečíta robots.txt (obmedzenia prehliadača). Na to použite CLI/GUI.

## Guardian — oprava, história, súlad

VERIGA obsahuje aj funkcie „strážcu odkazov“ (inšpirovaného zásuvným modulom *Trade-Free Link Guardian* pre WordPress), ale ako nezávislý nástroj, ktorý pracuje so **súbormi**: HTML, Markdown, export WordPress (WXR `.xml`, vrátane menu) a mapy stránok.

* **Deterministické opravy, overené naživo** — `scheme_typo` (`htp://`, `https//`), `unmangle` (zdvojená schéma, `%20`, koncová interpunkcia), `missing_scheme` (`www.…`), `tracking` (`utm_*`, `fbclid`, `gclid`…), `protocol` (http→https), `www` (konzistencia), `redirect` (iba 301/308). Oprava sa použije automaticky **iba vtedy, keď nová URL odpovedala úspešne**; bez overenia zostáva „návrhom“.
* **Ručné opravy** — nahradenie URL, „zrušiť odkaz“ (zachová text), vyhľadanie vo Wayback Machine (na požiadanie, nikdy sa nevolá automaticky).
* **Bezpečnosť** — záloha pri každom behu, denník zmien, individuálne alebo hromadné **vrátenie** (bajt po bajte, vrátane `&amp;`); zapisujú sa iba bajty v danom rozsahu.
* **401/403 = „stojí za druhý pohľad“**, nie nefunkčný odkaz (voľba, predvolene zapnutá).
* **Zobrazenia a správy** — domény, mapa stavu po stránkach, zobrazenie „kniha“, presmerovania (trvalé/dočasné), zmena obsahu (title/H1 oproti predchádzajúcemu behu), nové/vyriešené, trendy z histórie, **správa o súlade** za obdobie, odznak vplyvu (v menu alebo na ≥ 3 stránkach). Exporty CSV neutralizujú bunky so vzorcami.
* **Chyby 404 z prístupových logov** (Apache/nginx), s návrhmi presmerovania a exportom `.htaccess`.
* **Plánovanie** — `veriga wizard` (4 kroky) zapíše `veriga-guardian.json`; `veriga watch --config … [--once]` beží periodicky (alebo z cron/Plánovača úloh), uchováva históriu, automaticky opravuje vybrané pravidlá a upozorňuje cez webhook alebo `sendmail`.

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

GUI: tlačidlo **🛡 Guardian**. Edícia HTML: sekcia **Guardian** (zmeny sa vykonávajú v pamäti; súbory si stiahnete alebo zapíšete do priečinka tam, kde to prehliadač dovoľuje; živé overovanie je obmedzené CORS).

**Čo sa z modulu WordPress nedá replikovať:** vyhľadávanie `old slug` v databáze, háčik uloženia v editore, WP-Cron, multisite a `wp_mail`. Namiesto nich: import WXR, súbory na disku, `watch`/cron a `sendmail`/webhook. Zoznam funkcií bol zrekonštruovaný z verejného popisu a z predchádzajúcich konverzácií, nie zo zdrojového kódu modulu.

Podporte projekt: https://www.buymeacoffee.com/echo.of.the.strings

## Známe obmedzenia

- **Sieťová ochrana:** kontrola privátnych adries preloží hostiteľa a potom ho HTTP klient preloží znova (existuje okno pre DNS rebinding); VERIGA spúšťajte na nedôveryhodných weboch zo siete, ktorá nedosiahne na privátne rozsahy.
- **`veriga watch`** predvolene číta `./veriga-guardian.json` z aktuálneho adresára a tento súbor môže pomenovať príkaz `sendmail` a zdroje na prepísanie: nespúšťajte ho v adresári, ktorému nedôverujete.
- Neodosiela správy e-mailom (SMTP) a nezisťuje osirelé súbory cez FTP — iba v lokálnom adresári.
- Komprimované mapy stránok `.xml.gz` sa čítajú (gzip sa rozpozná z prvých bajtov, nie z prípony); veľkosť po dekompresii je obmedzená na 50 MB a mapa stránok sa číta po prvých 50 000 URL.
- Stránky, ktoré vytvárajú odkazy pomocou JavaScriptu, sa nevykresľujú (neexistuje engine prehliadača); analyzuje sa poskytnutý HTML.
- Grafické rozhranie bolo vyskúšané iba pod virtuálnym displejom (Linux/X11): prehľadávanie, filtre, panel s podrobnosťami a Guardian. Zostavenia pre Windows a macOS vytvára CI, ale neboli interaktívne testované.

## O označení „clean-room“

VERIGA je **nezávislá implementácia**, nie zdokumentovaná clean-room. Nebol uplatnený žiadny formálny postup clean-room s dvoma tímami (oddelené tímy analýzy a
implementácie, preskúmané špecifikácie) a história repozitára začína jediným veľkým commitom. Kód bol napísaný na základe
všeobecného správania kontrol odkazov a verejných špecifikácií (HTML, CSS, HTTP, robots.txt/RFC 9309, FTP, sitemaps.org). Že sa nepoužil žiadny kód ani spustiteľný súbor inej kontroly odkazov, je vyhlásenie autora; nie je to dokázané. Vývojové relácie boli preskúmané iba čiastočne a neprítomnosť takého použitia v nepreskúmaných častiach sa nedá preukázať. Záznam o pôvode a jeho otvorené body sú v
[docs/clean-room/PROVENANCE.md](docs/clean-room/PROVENANCE.md).

Licencia: MIT.


## Bezpečnosť a model hrozieb

VERIGA spracúva nedôveryhodný obsah (webové stránky, exportované súbory, konfiguračné súbory). Predvolené opatrenia:

- **Anti-SSRF:** privátne/lokálne ciele (127.0.0.0/8, RFC1918, link-local, `localhost`, `.local`, IPv6 ULA) sú blokované, aj po presmerovaní. Výslovné vypnutie: `--allow-private` (CLI) / začiarkavacie políčko v GUI. *Obmedzenie:* DNS rebinding medzi kontrolou a pripojením nie je úplne uzavretý.
- **Citlivé hlavičky** (`Authorization`, `Cookie`, kľúče API) sa posielajú iba internému pôvodu, nikdy iným hostiteľom ani po externom presmerovaní.
- **Filter injekcií pre opravy:** nová URL (napr. nepriateľská `Location`) obsahujúca úvodzovky, `<`, `>`, medzery, spätné apostrofy, spätné lomky alebo hranaté zátvorky v Markdown sa odmietne (`unsafe_url_for` / `gUnsafeUrl`).
- **Bezpečné zápisy:** jedinečná záloha, atomické zápisy, kooperatívne zamykanie, opätovná kontrola obsahu pred použitím (TOCTOU), zachovanie oprávnení/symbolických odkazov; zastarané návrhy sa zahodia, nepoužijú sa na nesprávnych pozíciách.
- **Export CSV** chránený proti vzorcom (`=`, `+`, `-`, `@`).
- **Upozornenia:** `sendmail` musí byť absolútna cesta; nepoužívajte konfiguračné súbory z nedôveryhodných zdrojov (mohli by vyvolať spustenie zvoleného binárneho súboru).
- **Známe obmedzenia:** escapovaný HTML vo WXR sa neskenuje (falošne negatívne výsledky); webová edícia je obmedzená CORS; `lint` skončí s kódom 2, keď má zistenia.

## Štandardy a súlad (skontrolované 29. 10. 2026)

| Oblasť | Stav |
|---|---|
| Rust | edícia **2024**, MSRV **1.88** (jadro + CLI; ich závislosti deklarujú najviac 1.88), GUI **1.95** (egui 0.37); `cargo clippy -- -D warnings` a `cargo fmt --check` bez chýb; `--locked` v CI |
| Závislosti | reqwest 0.13 (rustls + platform verifier, HTTP/2, gzip/brotli/zstd), scraper 0.29, jiff 1.0, eframe/egui 0.37, rfd 0.17; `cargo audit` 0 zraniteľností; `cargo deny` (advisories, licenses, sources, bans) |
| robots.txt | **RFC 9309**: zlúčené skupiny, presná zhoda na tokene produktu, normalizácia percent/UTF-8, `*` a `$`, víťazí najdlhšie pravidlo (pri rovnosti Allow), limit 500 KiB, 4xx ⇒ povolené, 5xx/sieť ⇒ nedostupné, kontrola pokračuje (nefunkčná stránka sa ukáže ako nefunkčná, nie „0 nefunkčných“); úvodná stránka nie je nikdy blokovaná súborom robots.txt |
| HTTP | RFC 9110: `Retry-After` (sekundy/dátum) pri 429/503, presmerovania 301/302/303/307/308, relatívne `Location`, `HEAD` s návratom na `GET` |
| URL | WHATWG URL / IDNA (UTS 46) cez knižnicu `url` (s `idna`) |
| Sitemap | sitemaps.org 0.9 (index + urlset) |
| Web (veriga.html) | **WCAG 2.2 AA** (axe-core 4.14: 0 porušení, svetlá/tmavá téma), karty WAI-ARIA APG s ovládaním klávesnicou, `prefers-reduced-motion`, `forced-colors`, ciele ≥ 24 px, oblasti `status`/`progressbar`; **CSP** s hashmi (bez `unsafe-inline` pre skripty), `referrer: no-referrer`; exportované správy majú vlastné CSP |
| Dodávateľský reťazec | `LICENSE` (MIT), `SECURITY.md`, `deny.toml`, Dependabot, vydania so súčtami SHA-256 a atestáciou pôvodu (Sigstore/SLSA), bez akcií tretích strán pri publikovaní |

Webové testy: `cd web/tests && npm install && npx playwright install chromium && npm test`. Po akejkoľvek zmene `veriga.html`: `python3 web/stamp-csp.py web/veriga.html`.
