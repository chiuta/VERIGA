# VERIGA — hivatkozásellenőrző (független megvalósítás)

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · **Magyar**

**Letöltés:** https://veriga.chiuta.ro/#descarca · https://github.com/chiuta/VERIGA/releases/tag/v1.5.1

Verzió: 1.5.1 · Utolsó frissítés: 2026-11-22. · Bemutatkozó oldal: https://veriga.chiuta.ro

Egy 64 bites Rust alkalmazás Windowsra, macOS-re és Linuxra (x86-64 és ARM64), amely bejár egy weboldalt
vagy egy helyi mappát, és ellenőrzi a hivatkozásait. Három formában érhető el, amelyek egyetlen közös eredménymodellen osztoznak:

| Form | Hol | Mit csinál |
|---|---|---|
| `veriga` (CLI) | terminál, CI, konténerek (statikus musl bináris) | teljes ellenőrzés, jelentések, kilépési kód |
| `veriga-gui` | natív asztali alkalmazás (egui) | rendezhető/szűrhető táblázat, részletek panel, szünet/leállítás, exportálás |
| `web/veriga.html` | bármely böngésző, egyetlen fájl, offline | helyi mappa elemzése, online oldal (a CORS korlátain belül), URL-lista |

A munkamenetek (`.veriga`, JSON) felcserélhetők a három forma között.

## Mit ellenőriz

- **HTML-hivatkozások**: `a`, `area`, `img` (+`srcset`, `data-src`), `source`, `video`/`audio`/`track`, `embed`, `object`/`param`,
  `applet`, `iframe`/`frame`, `script`, `link` (stílus, ikonok, preload), `form[action]` (opcionális), `input[type=image]`,
  `background=`, `meta refresh`, `og:image`/`twitter:image`, `cite`, SVG `image`/`use`, `<base href>`.
- **CSS**: `url(...)` és `@import`, `.css` fájlokból, valamint `<style>` elemekből és `style` attribútumokból.
- **Protokollok**: HTTP/HTTPS (HEAD, GET-re való visszalépéssel), `file://` és helyi útvonalak, FTP (hitelesítés, `SIZE`/`CWD`),
  `mailto:` (szintaxis).
- **Átirányítások**: teljes lánc állapotkódokkal, hurokészlelés, beállítható korlát, az „átirányítások hibák” opció.
- **`#fragment` horgonyok**: a bejárt oldalakban ellenőrzi (`id` és `name`).
- **Árva fájlok**: az oldal könyvtárában lévő fájlok, amelyekre egyetlen hivatkozás sem mutat.
- **Kis- és nagybetűs eltérések** a helyi útvonalakban (Windowson/macOS-en működik, Linuxon nem).
- **robots.txt** (csoportok, `Allow`/`Disallow` `*` és `$` jelekkel, `Crawl-delay`) és kiindulás a **sitemap.xml** fájlból.
- **Megfigyelések**: ismétlődő/hiányzó címek, lassú válaszok, statisztikák MIME-típus szerint.
- Karakterkódolások (fejléc, BOM, `<meta charset>`) — a régi Windows-1250 oldalakat is beleértve.

## Fő beállítások

Párhuzamos szálak és gazdagépenkénti korlát, időtúllépés, újrapróbálkozások (a `Retry-After` figyelembevételével), maximális mélység, URL-korlát,
külső hivatkozások igen/nem, „maradj a könyvtárban”, kizárás / ne kövesd / csak ezek (regex), további belső gazdagépek,
OK-nak tekintett HTTP-kódok (pl. 999), User-Agent, proxy (HTTP/SOCKS), Basic hitelesítés (csak belső gazdagépekhez),
fejlécek és sütik, érvénytelen tanúsítványok, késleltetés a kérések között.

`--honor-nofollow` — a `rel="nofollow"` jelölésű hivatkozásokat továbbra is ellenőrzi (HTTP-állapot), de a céloldalt nem járja be további hivatkozások után; alapértelmezés szerint ki van kapcsolva. A `--report-rel` kapcsolóval minden hivatkozás `rel` tokenjei (kis- és nagybetűk megkülönböztetése nélkül, egyediek) is megjelennek a JSON-ban (`rel`), a CSV/TSV-ben (`Rel` oszlop) és a szöveges jelentésben a hibás hivatkozások mellett; enélkül ezek a kimenetek pontosan olyanok, mint a v1.1.0-ban.

`--check-schemes` — ellenőrzi a `tel:`, `geo:` és `data:` címek szintaxisát (RFC 3966, RFC 5870, RFC 2397 a Fetch base64-toleranciájával); hálózati kérés nem történik. Az érvénytelenek „Érvénytelen URL” megjelöléssel és az okkal szerepelnek; az 1 MiB-nál nagyobb `data:` címek nem ellenőrzöttként jelennek meg. Alapértelmezés szerint ki van kapcsolva (ezeket a sémákat ilyenkor csendben figyelmen kívül hagyja).

`--check-link-names` — kiszámítja minden `<a href>` hozzáférhető nevét (accessible name: aria-labelledby, aria-label, tartalom a képek `alt` szövegével együtt, majd `title`; a rejtett tartalom figyelmen kívül marad), és jelzi a név nélküli vagy csak írásjelekből álló hivatkozásokat (WCAG 2.4.4 / 4.1.2) a szöveges és JSON jelentésekben (`a11y`). A `--check-ambiguous-names` tájékoztató megjegyzést ad, ha azonos nevek (kis- és nagybetűk megkülönböztetése nélkül) egy oldalon különböző címekre mutatnak. Mindkettő alapértelmezés szerint ki van kapcsolva.

`--check-link-header` — beolvassa a bejárt oldalak HTTP `Link` fejlécmezőit (RFC 8288), és minden megadott célt úgy ellenőriz, mint bármely más hivatkozást (forrás = a kért oldal, „Link header: …” felirattal; a `rel` tokenek megmaradnak). A hibás formátumú értékeket figyelmeztetéssel kihagyja (szöveges/JSON jelentések, `warnings`); válaszonként legfeljebb 100 hivatkozást olvas. Alapértelmezés szerint ki van kapcsolva.

`--check-seo-links` — ellenőrzi a `rel="canonical"` értékeket (hibás cél, átirányított cél külön jelezve, több különböző canonical egy oldalon; az oldalra magára mutató canonical rendben van, a `Link` fejlécből olvasva is, a `--check-link-header` kapcsolóval) és a `hreflang` értékeket a `link rel=alternate` / `a` elemeken (csak BCP 47 szintaxis, IANA-regiszter nélkül; az `x-default` külső konvencióként szerepel, nem hibaként). A találatok a szöveges és JSON jelentésekben vannak (`seo`). Alapértelmezés szerint ki van kapcsolva.

`--check-mixed-content` — `https:` oldalakon jelzi a `http:` felett betöltött alerőforrásokat (vegyes tartalom): a képek, a hang és a videó „opcionálisan blokkolhatók”; a szkriptek, stíluslapok, előtöltések, iframe-ek, objektumok, betűtípusok, a CSS `@import` és az űrlapműveletek „blokkolhatók”. A sima navigációs hivatkozások nem alerőforrások; a `localhost`, a `127.0.0.0/8` és a `[::1]` sosem kerül jelzésre; a `Content-Security-Policy: upgrade-insecure-requests` fejléc megjegyzést ad a találat törlése helyett; az olyan `https:` alerőforrást is jelzi, amely `http:` címre irányít át. Az eredmények a szöveges és JSON jelentésekben vannak (`mixed`). Alapértelmezés szerint ki van kapcsolva.

`--check-feeds` — beolvassa a `<link rel="alternate" type="application/rss+xml|application/atom+xml">` elemen át talált (vagy a bejárás közben kapott bármely XML-válaszban szereplő) RSS 2.0 és Atom 1.0 hírcsatornákat, és ellenőrzi a bennük lévő hivatkozásokat: a csatorna és az elemek `link`, `comments`, `enclosure@url`, `source@url` mezőit, a kép `url`/`link` mezőjét, a tartós `guid`-ot, az Atom `link@href` értékét (hiányzó `rel` = alternate), a `content@src` értéket, valamint az escape-elt/CDATA HTML leírásokban és az Atom `html`/`xhtml` tartalomban lévő hivatkozásokat. A relatív címek az `xml:base`, majd a hírcsatorna címe szerint oldódnak fel. A hibás XML vagy a nem hírcsatorna dokumentum figyelmeztetést ad, hivatkozás nélkül. Alapértelmezés szerint ki van kapcsolva.

`--check-sri` — ellenőrzi a `<script src>` és a `<link rel=stylesheet|preload|modulepreload>` `integrity` attribútumát: szintaxis (szabványos base64, helyes kivonathossz), felismert algoritmusok (sha256/384/512 — a jelen lévő legerősebb dönt, bármelyik értéke egyezhet), a letöltött bájtok SHA-2 kivonata, valamint a CORS a más eredetű erőforrásoknál (`crossorigin` attribútum és egyező `Access-Control-Allow-Origin`). Ítéletek: egyezik / nem egyezik / érvénytelen szintaxis / nincs felismert algoritmus / nincs CORS / nem ellenőrzött; más elemeken az `integrity` nem alkalmazhatóként van megjegyezve. Az erőforrásokat csak akkor tölti le teljesen (GET), ha egy hivatkozás kéri az ellenőrzést. Az eredmények a szöveges és JSON jelentésekben vannak (`sri`). Alapértelmezés szerint ki van kapcsolva.

`--check-cert-expiry` / `--cert-warn-days N` (alapértelmezés: 14) — kiolvassa azt a levéltanúsítványt (leaf TLS certificate), amelyet minden `https` gazdagép:port bemutat az ellenőrzés során, és gazdagép:portonként egyszer jelzi, az ott ellenőrzött hivatkozások számával: lejárt, még nem érvényes, N napon belül lejár (küszöb; `0` = csak a lejártak), olvashatatlan, vagy olyan név, amely egyik SAN-bejegyzéssel sem egyezik. A `--insecure` kapcsolóval is működik. A TLS-t lehallgató proxy a saját tanúsítványát mutatja; a hibás rendszerórát nem lehet észlelni. Az eredmények a szöveges és JSON jelentésekben vannak (`certs`). Alapértelmezés szerint ki van kapcsolva.

## Ingyenes, etikus proxyk

Válassz előbeállítást a `--proxy-preset tor|tor-browser|warp` kapcsolóval (lista: `--list-proxy-presets`), vagy a grafikus felületen az „Ingyenes etikus proxy…” menüből. Mind helyi SOCKS5-végpont (`socks5h://127.0.0.1:…`): a neveket a proxy oldja fel, nem a rendszered. Az ajánlott választás a Tor (önkéntesek, nonprofit, nyílt forrás); az ellenőrzés 4 szálra és szerverenként 2 kapcsolatra korlátozott, és egyes oldalak tiltják a Tor kilépőket, ezért téves „törött linkek” előfordulhatnak. A Cloudflare WARP ingyenes, de zárt kliensű kereskedelmi szolgáltatás. A nyílt nyilvános proxylistákat szándékosan nem tartalmazza: gyakran feltörtek, vagy lehallgatják a forgalmat. A saját proxy továbbra is használható a `--proxy` kapcsolóval.

## Jelentések

Önálló HTML (bárhol megnyitható), CSV, TSV, JSON, szöveg, sitemap.xml, oldalfa, egy `.veriga` munkamenet.
**A hibás hivatkozások újraellenőrzése** mentett munkamenetből (`--recheck`, gomb a GUI-ban/weben).

**Alias címek** (`--report-aliases`): ugyanannak a címnek a különböző írásmódjai (a gazdagépnév kis-/nagybetűi, az alapértelmezett port, feleslegesen százalékkal kódolt karakterek, pontszegmensek) tájékoztató csoportként jelennek meg a szöveges és JSON jelentésekben (`aliases`); az útvonal/lekérdezés kis-/nagybetűit, a paraméterek sorrendjét, a záró törtvonalat és a `www.` előtagot soha nem vonja össze. A nyilvántartás memóriakorlátos (100 000 cím, címenként 10 írásmód, írásmódonként 20 oldal). A `--canonical-urls` ezenfelül egyetlen ellenőrzéssé vonja össze az ilyen írásmódokat (és a normalizált címet jelzi); alapértelmezés szerint az URL-eket pontosan úgy ellenőrzi és jelenti, ahogy le vannak írva, mint a v1.1.0-ban. További, alapértelmezés szerint kikapcsolt kapcsoló: `--xml-encoding` (az `<?xml encoding=…?>` figyelembe vétele, ha nincs sem fejléc, sem meta charset).

**SARIF 2.1.0** (`-o report.sarif`): a hibás hivatkozások `error`, az átirányítások / 401-403 / lassú válaszok `warning`, a kihagyott vagy árva elemek `note` szintűek lesznek; a jó hivatkozásokat nem bocsátja ki. A hely a hivatkozást tartalmazó oldal (vagy fájl) URI-ként; a `region.startLine` csak akkor íródik ki, ha ismert a sor (a bejárási eredmények jelenleg nem hordoznak sort, ezért elmarad). A kimenet determinisztikus, és atomi módon íródik.

**JUnit XML** (`-o report.junit`): forrásoldalanként egy `testsuite`, ellenőrzött hivatkozásonként egy `testcase` (`name` = cél, `classname` = forrásoldal). A hibás hivatkozások `failure`, az időtúllépések / kapcsolat hiánya `error`, a kihagyott vagy csak átnézendő elemek `skipped` lesznek; az XML 1.0-ban tiltott karakterek U+FFFD-re cserélődnek. Az árva fájlok nem hivatkozások, ezért kimaradnak.

## CLI

```bash
veriga https://example.com -o report.html -o broken.csv --only-broken
veriga ./site --orphans ./site --fragments -o report.html          # helyi mappa + árva fájlok
veriga https://example.com --sitemap --stay-in-dir -d 4 -t 50
veriga --recheck session.veriga -o report.html                      # csak a hibás hivatkozások
veriga https://example.com --ignore-status 999 --exclude '/logout' -o s.veriga
```

A kilépési kód `2`, ha hibás hivatkozásokat találtak (CI-ben hasznos); a `--no-fail` kikapcsolja. A `veriga --help` mindent felsorol. A kilépési kód `3`, ha a futást megszakították vagy a `--max-urls` / `--max-per-pattern` (csapdák, alapértelmezés 5000 oldal útvonalmintánként) megcsonkította; a `3` elsőbbséget élvez a `2`-vel szemben. A `veriga check URL` egyenértékű a `veriga URL` paranccsal.

## Új verzió keresése

```bash
veriga check-update    # csak amikor te futtatod; a --proxy-preset tor a Toron megy át
```

A VERIGA magától soha nem keres frissítést. A `veriga check-update` (vagy a grafikus felület **Check for a new version…** gombja, angolul vagy románul) az `api.github.com` címet hívja, amely látja az IP-címedet (vagy a proxyét), elolvassa a kiadások nyilvános listáját, és megmondja, hogy a legújabb verziód van-e, vagy linket ad a kiadások oldalára. Semmit nem tölt le és nem telepít.

## Fordítás

```bash
cargo build --release                 # veriga + veriga-gui
cargo build --release -p veriga-cli   # csak a CLI
cargo test --workspace
```

A `.github/workflows/build.yml` munkafolyamat archívumokat készít a következőkhöz: Windows x64/ARM64, macOS Intel/Apple Silicon,
Linux x64/ARM64 (glibc, GUI-val) és Linux x64/ARM64 (musl, statikus CLI). A `Dockerfile` minimális, CLI-t tartalmazó image-et épít.

## Videóbemutatók

Tíz rövid bemutató a valódi alkalmazáson felvéve, 8 nyelven feliratozva (ro, en, fr, it, es, pt, de, hu): első vizsgálat, szűrők, hivatkozás részletei, beállítások, exportálás, Guardian (javítások; tartományok, térkép, trendek), parancssor, HTML-változat és hordozható kiadás. Megtekinthető: https://veriga.chiuta.ro/#tutoriale vagy `assets/tutorials/`: minden `.mp4` mind a 8 feliratsávot tartalmazza, a `.vtt` fájlok mellette vannak. Hang nélkül; a magyarázat a feliratokban van.

## Hordozható kiadás (PortableApps.com)

A VERIGA **PortableApps.com Format 3.9** csomagként is elérhető: `VERIGAPortable_<verzió>_Multilingual.zip` (a kiadás fájljai). Csomagold ki bárhová (pendrive, szinkronizált mappa), és indítsd el a `VERIGAPortable.exe`-t.

- Minden, amit az alkalmazás létrehoz, a `Data\` mappában marad (a Guardian állapota a `Data\.veriga` mappában); a rendszerleíró adatbázisba és az `%APPDATA%` mappába nem ír semmit. A `Data\` törlése biztonságos: újra létrejön.
- Az indító a natív architektúra szerint az x64-es vagy az ARM64-es változatot választja; a `VERIGAPortable.exe munkamenet.veriga` egy mentett munkamenetet nyit meg (`.veriga` fájltársítás).
- A CLI az `App\VERIGA\veriga.exe`. A szerkezetet a CI a `portableapps/validate.py` szkripttel ellenőrzi; az indító forrása a `crates/veriga-launcher`.
- A hivatalos `.paf.exe` telepítőt a PortableApps.com Installerrel (Windows-eszköz) kell építeni; a mappa már a megkövetelt szerkezetű.

## Csomagolás mobilra és szerverre

PWA (telepíthető, offline): <https://veriga.chiuta.ro/app/> · Termux: `packaging/termux/install.sh` · Docker: `docker run --rm ghcr.io/chiuta/veriga check https://example.org` · systemd időzítő, `.deb`/`.rpm`, Kubernetes CronJob és **YunoHost**-csomag: lásd [`packaging/`](packaging/README.md). Natív Android APK nincs.

## Az egyfájlos HTML-kiadás

A `web/veriga.html` 100%-ban a böngészőben fut, szerver nélkül:

- **Helyi mappa** (húzd be az oldal mappáját, vagy „Mappa kiválasztása”): a belső hivatkozások, a CSS, a horgonyok, az árva fájlok,
  a kis- és nagybetűs eltérések és az ismétlődő címek teljes ellenőrzése. Itt nincs böngészőkorlát.
- **Online oldal**: a böngésző nem olvashatja más domainek HTTP-állapotát (CORS). Teljes eredményt kapsz, ha a fájlt
  ugyanarról az oldalról nyitod meg, vagy saját CORS-proxyn keresztül (sablon: `https://proxy/?u={url}`). Egyébként a külső hivatkozások
  *nem ellenőrizhető* jelölést kapnak, ha a szerver válaszol, illetve *nincs kapcsolat* jelölést, ha nem — soha nem hamis „OK”-t.
- **URL-lista / beillesztett HTML**.
- Nem ellenőriz FTP-t, és nem olvassa a robots.txt fájlt (böngészőkorlátozások). Ezekhez használd a CLI-t/GUI-t.

## Guardian — javítás, előzmények, megfelelőség

A VERIGA egy „link guardian” funkcióit is tartalmazza (a *Trade-Free Link Guardian* WordPress-bővítmény ihlette), de önálló eszközként, amely **fájlokon** dolgozik: HTML, Markdown, WordPress-export (WXR `.xml`, menükkel együtt) és webhelytérképek.

* **Determinisztikus javítások, élőben ellenőrizve** — `scheme_typo` (`htp://`, `https//`), `unmangle` (duplázott séma, `%20`, záró írásjelek), `missing_scheme` (`www.…`), `tracking` (`utm_*`, `fbclid`, `gclid`…), `protocol` (http→https), `www` (egységesség), `redirect` (csak 301/308). A javítást csak akkor alkalmazza automatikusan, **ha az új URL sikeresen válaszolt**; ellenőrzés nélkül „javaslat” marad.
* **Kézi javítások** — URL cseréje, „hivatkozás eltávolítása” (a szöveg megmarad), Wayback Machine-keresés (opt-in, soha nem hívódik automatikusan).
* **Biztonság** — futásonkénti biztonsági mentés, módosítási napló, egyéni vagy futásonkénti **visszavonás** (bájtra pontosan, az `&amp;` is); csak a tartományban lévő bájtok íródnak.
* **401/403 = „érdemes újra megnézni”**, nem hibás hivatkozás (opció, alapból bekapcsolva).
* **Nézetek és jelentések** — domainek, oldalankénti állapottérkép, „könyv” nézet, átirányítások (végleges/ideiglenes), tartalmi eltérés (cím/H1 az előző futáshoz képest), új/megoldott, trendek az előzményekből, időszaki **megfelelőségi jelentés**, hatásjelvény (a menüben vagy ≥ 3 oldalon). A CSV-exportok semlegesítik a képletcellákat.
* **404-esek a hozzáférési naplókból** (Apache/nginx), átirányítási javaslatokkal és `.htaccess` exporttal.
* **Ütemezés** — a `veriga wizard` (4 lépés) megírja a `veriga-guardian.json` fájlt; a `veriga watch --config … [--once]` rendszeresen fut (vagy cronból/Feladatütemezőből), vezeti az előzményeket, a kiválasztott szabályokat automatikusan javítja, és webhookon vagy `sendmail`-en értesít.

```
veriga lint ./site                       # offline elemzés
veriga fix ./site --session s.veriga     # javaslat + élő ellenőrzés (próbafuttatás)
veriga fix ./site --apply                # írás, biztonsági mentéssel és naplóval
veriga fix ./site --unlink https://dead.example/x --apply
veriga undo --list ; veriga undo --run 20261027-173720
veriga log404 access.log --known s.veriga -o redirect.htaccess
veriga guardian s.veriga --prev old.veriga --record -o guardian.html
veriga compliance s.veriga --days 30 -o compliance.html
```

GUI: a **🛡 Guardian** gomb. HTML-kiadás: a **Guardian** szakasz (a módosítások a memóriában történnek; letöltöd a fájlokat, vagy egy mappába írod őket, ha a böngésző engedi; az élő ellenőrzést a CORS korlátozza).

**Ami nem replikálható egy WordPress-bővítményből:** az adatbázisban az `old slug` keresés, a szerkesztő mentési hookja, a WP-Cron, a multisite és a `wp_mail`. Helyettük: WXR-import, lemezen lévő fájlok, `watch`/cron és `sendmail`/webhook. A funkciólista a nyilvános leírásból és korábbi beszélgetésekből lett rekonstruálva, nem a bővítmény forráskódjából.

A projekt támogatása: https://www.buymeacoffee.com/echo.of.the.strings

## Ismert korlátok

- **Hálózati védelem:** a privát címek ellenőrzése feloldja a gazdagépet, majd a HTTP-kliens újra feloldja (létezik egy DNS-rebinding ablak); nem megbízható oldalakon a VERIGA-t olyan hálózatról futtassa, amely nem éri el a privát tartományokat.
- A **`veriga watch`** alapértelmezés szerint az aktuális mappából olvassa a `./veriga-guardian.json` fájlt, és ez a fájl megnevezhet egy `sendmail` parancsot és az átírandó forrásokat: ne futtassa olyan mappában, amelyben nem bízik.
- Nem küld jelentéseket e-mailben (SMTP), és nem észleli az árva fájlokat FTP-n — csak helyi könyvtárban.
- A tömörített `.xml.gz` sitemapokat beolvassa (a gzip-et az első bájtokból ismeri fel, nem a kiterjesztésből); a kicsomagolt méret 50 MB-ra korlátozott, és egy sitemapból az első 50 000 URL-t olvassa.
- A JavaScripttel felépített hivatkozású oldalakat nem rendereli (nincs böngészőmotor); a kiszolgált HTML-t elemzi.
- A grafikus felületet csak virtuális kijelzőn (Linux/X11) próbáltuk ki: bejárás, szűrők, részletek panel és Guardian. A Windows és macOS buildeket a CI állítja elő, de interaktívan nem teszteltük őket.

## A „clean-room” jelentéséről

A VERIGA **független megvalósítás**, nem dokumentált clean-room projekt. Nem alkalmaztak formális eljárást (külön elemző és megvalósító csapat, ellenőrzött specifikációk), és a tároló története egyetlen nagy commit-tal kezdődik. A kód a hivatkozás-ellenőrzők általános viselkedéséből és nyilvános specifikációkból (HTML, CSS, HTTP, robots.txt/RFC 9309, FTP, sitemaps.org) készült. Az, hogy más hivatkozás-ellenőrző kódját vagy futtatható állományát nem használták, a szerző nyilatkozata, és nem bizonyított: a fejlesztési munkameneteket csak részben vizsgálták át, a nem vizsgált részekben az ilyen használat hiánya nem igazolható. A származási nyilvántartás és a nyitott pontok:
[docs/clean-room/PROVENANCE.md](docs/clean-room/PROVENANCE.md).

Licenc: Apache-2.0.

## Biztonság és fenyegetésmodell

A VERIGA nem megbízható tartalmat dolgoz fel (weboldalak, exportált fájlok, konfigurációs fájlok). Alapértelmezett védelmek:

- **Anti-SSRF:** a privát/helyi célpontok (127.0.0.0/8, RFC1918, link-local, `localhost`, `.local`, IPv6 ULA) tiltottak, átirányítás után is. Kifejezett kikapcsolás: `--allow-private` (CLI) / a GUI jelölőnégyzete. *Korlát:* a DNS rebinding az ellenőrzés és a kapcsolódás között nincs teljesen lezárva.
- **Érzékeny fejlécek** (`Authorization`, `Cookie`, API-kulcsok) csak a belső origin felé kerülnek elküldésre, soha más gazdagépeknek vagy külső átirányítás után.
- **Injekciószűrő a javításokhoz:** az idézőjelet, `<`, `>` jelet, szóközt, backtick-et, visszaperjelet vagy Markdownban zárójelet tartalmazó új URL-t (pl. egy rosszindulatú `Location`) elutasítja (`unsafe_url_for` / `gUnsafeUrl`).
- **Biztonságos írás:** egyedi biztonsági mentés, atomi írás, kooperatív zárolás, a tartalom újraellenőrzése alkalmazás előtt (TOCTOU), jogosultságok/szimbolikus linkek megőrzése; az elavult javaslatok eldobásra kerülnek, nem alkalmazódnak rossz pozíciókon.
- **CSV-export** képletek ellen védve (`=`, `+`, `-`, `@`).
- **Értesítések:** a `sendmail` értékének abszolút útvonalnak kell lennie; ne használj nem megbízható forrásból származó konfigurációs fájlokat (egy választott bináris futtatását válthatják ki).
- **Ismert korlátok:** a WXR-ben escape-elt HTML nincs átvizsgálva (hamis negatívok); a webes kiadást a CORS korlátozza; a `lint` 2-es kóddal lép ki, ha vannak találatai.

## Szabványok és megfelelőség (ellenőrizve: 2026.10.29.)

| Terület | Állapot |
|---|---|
| Rust | edition **2024**, MSRV **1.88** (mag + CLI; függőségeik legfeljebb 1.88-at deklarálnak), GUI **1.95** (egui 0.37); a `cargo clippy -- -D warnings` és a `cargo fmt --check` tiszta; `--locked` a CI-ben |
| Függőségek | reqwest 0.13 (rustls + platform verifier, HTTP/2, gzip/brotli/zstd), scraper 0.29, jiff 1.0, eframe/egui 0.37, rfd 0.17; `cargo audit` 0 sebezhetőség; `cargo deny` (advisories, licenses, sources, bans) |
| robots.txt | **RFC 9309**: összevont csoportok, pontos egyezés a termék-tokenre, százalék/UTF-8 normalizálás, `*` és `$`, a leghosszabb szabály nyer (egyenlőségnél Allow), 500 KiB korlát, 4xx ⇒ engedélyezett, 5xx/hálózati hiba ⇒ nem elérhető, az ellenőrzés folytatódik (egy halott oldal hibásként jelenik meg, nem „0 hibás”-ként); a kezdőoldalt a robots.txt soha nem blokkolja |
| HTTP | RFC 9110: `Retry-After` (másodperc/dátum) 429/503 esetén, 301/302/303/307/308 átirányítások, relatív `Location`, `HEAD` `GET`-re való visszalépéssel |
| URL | WHATWG URL / IDNA (UTS 46) az `url` crate-en keresztül (az `idna`-val) |
| Sitemap | sitemaps.org 0.9 (index + urlset) |
| Web (veriga.html) | **WCAG 2.2 AA** (axe-core 4.14: 0 szabálysértés, világos/sötét téma), WAI-ARIA APG fülek billentyűzettel, `prefers-reduced-motion`, `forced-colors`, célméret ≥ 24 px, `status`/`progressbar` régiók; **CSP** hash-ekkel (szkriptekhez nincs `unsafe-inline`), `referrer: no-referrer`; az exportált jelentések saját CSP-t hordoznak |
| Ellátási lánc | `LICENSE` (Apache-2.0), `SECURITY.md`, `deny.toml`, Dependabot, kiadások SHA-256 összegekkel és származási igazolással (Sigstore/SLSA), harmadik féltől származó akciók nélkül a publikálásban |

Webes tesztek: `cd web/tests && npm install && npx playwright install chromium && npm test`. A `veriga.html` bármilyen módosítása után: `python3 web/stamp-csp.py web/veriga.html`.

<!-- fff:quality:start -->
## Minőség és biztonság

**Lighthouse** (2026-12-18; v12.8.2; mobil emuláció, tömörítés nélküli helyi szerver): teljesítmény 72 · akadálymentesség 100 · ajánlott eljárások 100 · SEO 92.

A pontszámokat tömörítés nélküli helyi szerveren mértük; más szervereken az eredmények eltérhetnek.

**Élő minőségoldal:** adja hozzá az oldal címéhez a `?calitate` részt (vagy utána a `#calitate` részt), hogy lássa a pontszámgyűrűket, a saját böngészőjében mért teljesítményellenőrzéseket és a biztonsági ellenőrzéseket (HTTPS, Content-Security-Policy, sütik, harmadik felek szerverei és más).

- **Content-Security-Policy:** az oldal szigorú szabályzatot deklarál a szkriptekre, amely sem az `unsafe-inline`, sem az `unsafe-eval` használatát nem engedi.
- **Nincs deklarált külső kapcsolat:** az oldal nem deklarál kimenő szervereket (egress: none).
- **Sebezhetőségek jelentése:** lásd a `SECURITY.md` fájlt.
- **Függőségfrissítések:** a Dependabot be van kapcsolva (`.github/dependabot.yml`).

A legutóbbi ellenőrzések (formázás, linting, tesztek, függőségi audit) részletei a fő README-ben találhatók.
<!-- fff:quality:end -->
