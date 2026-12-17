# VERIGA — provjera poveznica (neovisna implementacija)

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · **Hrvatski** · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Preuzimanje:** https://veriga.chiuta.ro/#descarca · https://github.com/chiuta/VERIGA/releases/tag/v1.5.1

Verzija: 1.5.1 · Zadnje ažuriranje: 22. studenoga 2026. · Prezentacijska stranica: https://veriga.chiuta.ro

64-bitna aplikacija u jeziku Rust za Windows, macOS i Linux (x86-64 i ARM64) koja prolazi kroz web-stranicu
ili lokalnu mapu i provjerava njezine poveznice. Dolazi u tri oblika sa zajedničkim modelom rezultata:

| Oblik | Gdje | Što radi |
|---|---|---|
| `veriga` (CLI) | terminal, CI, kontejneri (statička binarna datoteka musl) | potpuna provjera, izvješća, izlazni kôd |
| `veriga-gui` | izvorna desktop aplikacija (egui) | tablica koju je moguće sortirati/filtrirati, ploča s detaljima, pauza/zaustavljanje, izvoz |
| `web/veriga.html` | bilo koji preglednik, jedna datoteka, izvan mreže | analiza lokalne mape, online stranica (unutar ograničenja CORS-a), popis URL-ova |

Sesije (`.veriga`, JSON) zamjenjive su među ova tri oblika.

## Što provjerava

- **Poveznice u HTML-u**: `a`, `area`, `img` (+`srcset`, `data-src`), `source`, `video`/`audio`/`track`, `embed`, `object`/`param`,
  `applet`, `iframe`/`frame`, `script`, `link` (stilovi, ikone, preload), `form[action]` (neobavezno), `input[type=image]`,
  `background=`, `meta refresh`, `og:image`/`twitter:image`, `cite`, SVG `image`/`use`, `<base href>`.
- **CSS**: `url(...)` i `@import`, iz datoteka `.css` kao i iz `<style>` i atributa `style`.
- **Protokoli**: HTTP/HTTPS (HEAD s povratkom na GET), `file://` i lokalne putanje, FTP (autentifikacija, `SIZE`/`CWD`),
  `mailto:` (sintaksa).
- **Preusmjeravanja**: cijeli lanac sa statusnim kodovima, otkrivanje petlji, podesivo ograničenje, opcija „preusmjeravanja su pogreške”.
- **Sidra `#fragment`**: provjeravaju se u pregledanim stranicama (`id` i `name`).
- **Osirotjele datoteke**: datoteke u direktoriju stranice na koje ne pokazuje nijedna poveznica.
- **Nepodudaranja velikih i malih slova** u lokalnim putanjama (radi na Windowsima/macOS-u, a na Linuxu ne).
- **robots.txt** (skupine, `Allow`/`Disallow` s `*` i `$`, `Crawl-delay`) i početno punjenje iz **sitemap.xml**.
- **Opažanja**: dvostruki/nedostajući naslovi, spori odgovori, statistika po MIME tipu.
- Kodiranja znakova (zaglavlje, BOM, `<meta charset>`) — uključujući stare stranice u kodiranju Windows-1250.

## Glavne opcije

Istodobne dretve i ograničenje po poslužitelju, vremensko ograničenje, ponovni pokušaji (uz poštovanje `Retry-After`), najveća dubina, ograničenje broja URL-ova,
vanjske poveznice da/ne, „ostani u direktoriju”, isključi / ne slijedi / samo ove (regex), dodatni interni poslužitelji,
HTTP kodovi koji se smatraju ispravnima (npr. 999), User-Agent, proxy (HTTP/SOCKS), Basic autentifikacija (samo interni poslužitelji),
zaglavlja i kolačići, nevažeći certifikati, odgoda između zahtjeva.

`--honor-nofollow` — poveznice označene s `rel="nofollow"` i dalje se provjeravaju (HTTP status), ali se ciljna stranica ne pregledava radi daljnjih poveznica; isključeno prema zadanim postavkama. S `--report-rel` tokeni `rel` svake poveznice (neovisno o velikim i malim slovima, jedinstveni) također se navode u JSON-u (`rel`), CSV/TSV-u (stupac `Rel`) i uz neispravne poveznice u tekstualnom izvješću; bez toga su ti izlazi točno kao u verziji v1.1.0.

`--check-schemes` — provjerava sintaksu adresa `tel:`, `geo:` i `data:` (RFC 3966, RFC 5870, RFC 2397 uz toleranciju base64 prema Fetchu); ne šalje se nikakav mrežni zahtjev. Nevažeće se prijavljuju kao „Nevažeći URL” uz razlog; adrese `data:` veće od 1 MiB prijavljuju se kao neprovjerene. Isključeno prema zadanim postavkama (te se sheme tiho zanemaruju).

`--check-link-names` — izračunava pristupačni naziv svakog `<a href>` (aria-labelledby, aria-label, sadržaj uključujući `alt` slike, zatim `title`; skriveni sadržaj se zanemaruje) i u tekstualnom i JSON izvješću (`a11y`) prijavljuje poveznice bez naziva ili samo s interpunkcijom (WCAG 2.4.4 / 4.1.2). `--check-ambiguous-names` dodaje informativnu napomenu kada isti nazivi (neovisno o velikim i malim slovima) na jednoj stranici pokazuju na različite adrese. Obje su isključene prema zadanim postavkama.

`--check-link-header` — čita polja HTTP zaglavlja `Link` (RFC 8288) pregledanih stranica i provjerava svaki navedeni cilj kao i svaku drugu poveznicu (izvor = tražena stranica, prikazan kao „Link header: …”; tokeni `rel` se zadržavaju). Neispravno oblikovane vrijednosti preskaču se uz upozorenje (tekstualno/JSON izvješće, `warnings`); iz jednog odgovora čita se najviše 100 poveznica. Isključeno prema zadanim postavkama.

`--check-seo-links` — provjerava `rel="canonical"` (neispravan cilj, preusmjereni cilj prijavljen zasebno, više različitih canonical na jednoj stranici; canonical koji pokazuje na samu stranicu je u redu, čita se i iz zaglavlja `Link` uz `--check-link-header`) i vrijednosti `hreflang` na `link rel=alternate` / `a` (samo sintaksa BCP 47, bez registra IANA; `x-default` navodi se kao vanjska konvencija, a ne kao pogreška). Nalazi su u tekstualnom i JSON izvješću (`seo`). Isključeno prema zadanim postavkama.

`--check-mixed-content` — na stranicama `https:` prijavljuje podresurse učitane preko `http:` (miješani sadržaj): slike, zvuk i video su „neobavezno blokirajući”; skripte, stilovi, preloadi, iframeovi, objekti, fontovi, CSS `@import` i akcije obrazaca su „blokirajući”. Obične navigacijske poveznice nisu podresursi; `localhost`, `127.0.0.0/8` i `[::1]` nikada se ne prijavljuju; zaglavlje `Content-Security-Policy: upgrade-insecure-requests` dodaje napomenu umjesto da poništi nalaz; prijavljuje se i podresurs `https:` koji preusmjerava na `http:`. Rezultati su u tekstualnom i JSON izvješću (`mixed`). Isključeno prema zadanim postavkama.

`--check-feeds` — čita izvore RSS 2.0 i Atom 1.0 pronađene preko `<link rel="alternate" type="application/rss+xml|application/atom+xml">` (ili bilo kojeg XML odgovora pri pregledavanju) i provjerava poveznice u njima: `link` kanala/stavke, `comments`, `enclosure@url`, `source@url`, `url`/`link` slike, trajni `guid`, Atom `link@href` (nedostajući `rel` = alternate), `content@src` te poveznice u HTML opisima s escapeanjem/CDATA i u sadržaju Atoma `html`/`xhtml`. Relativne adrese slijede `xml:base`, zatim adresu izvora. Neispravno oblikovan XML ili dokument koji nije izvor daje upozorenje i nijednu poveznicu. Isključeno prema zadanim postavkama.

`--check-sri` — provjerava atribut `integrity` na `<script src>` i `<link rel=stylesheet|preload|modulepreload>`: sintaksu (standardni base64, ispravna duljina sažetka), prepoznate algoritme (sha256/384/512 — odlučuje najjači prisutni, može se podudarati bilo koja njegova vrijednost), SHA-2 sažetak preuzetih bajtova i CORS za resurse s drugog podrijetla (atribut `crossorigin` plus odgovarajući `Access-Control-Allow-Origin`). Presude: podudara se / ne podudara se / nevažeća sintaksa / nema prepoznatog algoritma / nema CORS-a / neprovjereno; `integrity` na drugim elementima bilježi se kao neprimjenjiv. Resursi se u cijelosti preuzimaju (GET) samo kada poveznica traži provjeru. Rezultati su u tekstualnom i JSON izvješću (`sri`). Isključeno prema zadanim postavkama.

`--check-cert-expiry` / `--cert-warn-days N` (zadano 14) — čita završni TLS certifikat koji svaki `https` poslužitelj:port predstavlja tijekom provjere i prijavljuje jednom po poslužitelju:portu s brojem tamo provjerenih poveznica: istekao, još nevažeći, ističe za N dana (prag; `0` = samo istekli), nečitljiv ili naziv koji ne odgovara nijednom unosu SAN. Radi i s `--insecure`. Proxy koji presreće TLS prikazuje vlastiti certifikat; neispravan sistemski sat ne može se otkriti. Rezultati su u tekstualnom i JSON izvješću (`certs`). Isključeno prema zadanim postavkama.

## Besplatni, etični proxyji

Odaberite predložak s `--proxy-preset tor|tor-browser|warp` (popis dobivate s `--list-proxy-presets`) ili u GUI-ju pod „Besplatni etični proxy…”. Svi predlošci su lokalne krajnje točke SOCKS5 (`socks5h://127.0.0.1:…`), pa nazive razrješava proxy, a ne vaš sustav. Preporučeni izbor je Tor (dobrovoljački, neprofitni, otvorenog koda); provjera je ograničena na 4 dretve i 2 veze po poslužitelju, a neke stranice blokiraju izlazne čvorove Tora, stoga očekujte lažne „neispravne poveznice”. Cloudflare WARP je besplatan, ali je komercijalna usluga s klijentom zatvorenog koda. Popisi otvorenih javnih proxyja namjerno nisu uključeni: često su kompromitirani ili presreću promet. Vlastiti proxy i dalje je dostupan s `--proxy`.

## Izvješća

Samostalni HTML (otvara se bilo gdje), CSV, TSV, JSON, tekst, sitemap.xml, stablo stranice, sesija `.veriga`.
**Ponovna provjera neispravnih poveznica** iz spremljene sesije (`--recheck`, gumb u GUI-ju/webu).

**Adrese-aliasi** (`--report-aliases`): različiti zapisi iste adrese (velika/mala slova poslužitelja, zadani port, nepotrebno postotno kodirani znakovi, segmenti s točkama) navode se kao informativne skupine u tekstualnom i JSON izvješću (`aliases`); velika/mala slova putanje/upita, redoslijed parametara, završna kosa crta i `www.` nikada se ne grupiraju. Praćenje je ograničeno memorijom (100 000 adresa, 10 zapisa po adresi, 20 stranica po zapisu). `--canonical-urls` dodatno spaja takve zapise u jednu provjeru (i prijavljuje normaliziranu adresu); prema zadanim postavkama URL-ovi se provjeravaju i prijavljuju točno kako su napisani, kao u verziji v1.1.0. Druge sklopke isključene prema zadanim postavkama: `--xml-encoding` (poštuj `<?xml encoding=…?>` kada nije zadano zaglavlje ni meta charset).

**SARIF 2.1.0** (`-o report.sarif`): neispravne poveznice postaju `error`, preusmjeravanja / 401-403 / spori odgovori `warning`, preskočene ili osirotjele stavke `note`; ispravne poveznice se ne emitiraju. Lokacija je stranica (ili datoteka) koja sadrži poveznicu, kao URI; `region.startLine` upisuje se samo kada je redak poznat (rezultati pregledavanja trenutačno ne nose redak, pa se izostavlja). Izlaz je deterministički i zapisuje se atomarno.

**JUnit XML** (`-o report.junit`): jedan `testsuite` po izvornoj stranici, jedan `testcase` po provjerenoj poveznici (`name` = cilj, `classname` = izvorna stranica). Neispravne poveznice su `failure`; istek vremena / nema veze su `error`; preskočene stavke ili stavke samo za pregled su `skipped`; nedopušteni znakovi XML-a 1.0 postaju U+FFFD. Osirotjele datoteke nisu poveznice i izostavljaju se.

## CLI

```bash
veriga https://example.com -o report.html -o broken.csv --only-broken
veriga ./site --orphans ./site --fragments -o report.html          # local folder + orphans
veriga https://example.com --sitemap --stay-in-dir -d 4 -t 50
veriga --recheck session.veriga -o report.html                      # broken links only
veriga https://example.com --ignore-status 999 --exclude '/logout' -o s.veriga
```

Izlazni kôd `2` ako su pronađene neispravne poveznice (korisno u CI-ju); `--no-fail` to isključuje. `veriga --help` navodi sve. Izlazni kôd `3` ako je izvođenje otkazano ili skraćeno zbog `--max-urls` / `--max-per-pattern` (zamke za pretraživače, zadano 5000 stranica po predlošku putanje); `3` ima prednost pred `2`. `veriga check URL` je istovjetno s `veriga URL`.

## Izgradnja

```bash
cargo build --release                 # veriga + veriga-gui
cargo build --release -p veriga-cli   # CLI only
cargo test --workspace
```

Tijek rada `.github/workflows/build.yml` proizvodi arhive za: Windows x64/ARM64, macOS Intel/Apple Silicon,
Linux x64/ARM64 (glibc, s GUI-jem), Linux x64/ARM64 za starije distribucije (`-glibc2.17`: CentOS/RHEL 7+, Debian 8+, Ubuntu 14.04+, s GUI-jem) i Linux x64/ARM64 (musl, statički CLI). `Dockerfile` gradi minimalnu sliku s CLI-jem.

## Video upute

Deset kratkih uputa snimljenih na stvarnoj aplikaciji, s titlovima na 8 jezika (ro, en, fr, it, es, pt, de, hu): prvo skeniranje, filtri, pojedinosti poveznice, opcije, izvoz, Guardian (popravci; domene, karta, trendovi), naredbeni redak, HTML izdanje i prijenosno izdanje. Pogledajte ih na https://veriga.chiuta.ro/#tutoriale ili uzmite datoteke iz `assets/tutorials/`: svaki `.mp4` nosi svih 8 titlovanih zapisa, a datoteke `.vtt` nalaze se uz njih. Bez zvuka; objašnjenja su u titlovima.

## Prijenosno izdanje (PortableApps.com)

VERIGA se isporučuje i kao paket u **formatu PortableApps.com Format 3.9**, `VERIGAPortable_<version>_Multilingual.zip` (datoteke izdanja). Raspakirajte ga bilo gdje (USB pogon, sinkronizirana mapa) i pokrenite `VERIGAPortable.exe`.

- Sve što aplikacija proizvede ostaje u `Data\` (stanje Guardiana u `Data\.veriga`); ništa se ne upisuje u registar ni u `%APPDATA%`. Brisanje `Data\` je sigurno: ponovno se stvara.
- Pokretač bira inačicu x64 ili ARM64 prema izvornoj arhitekturi; `VERIGAPortable.exe session.veriga` otvara spremljenu sesiju (pridruživanje datoteka `.veriga`).
- CLI je `App\VERIGA\veriga.exe`. Raspored se provjerava u CI-ju s `portableapps/validate.py`; izvorni kôd pokretača je `crates/veriga-launcher`.
- Službeni instalacijski program `.paf.exe` gradi se pomoću PortableApps.com Installera (alat za Windows); mapa je već u traženom rasporedu.

## Pakiranje za mobilne uređaje i poslužitelje

PWA (moguće instalirati, izvan mreže): <https://veriga.chiuta.ro/app/> · Termux: `packaging/termux/install.sh` · Docker: `docker run --rm ghcr.io/chiuta/veriga check https://example.org` · systemd timer, `.deb`/`.rpm`, Kubernetes CronJob i paket za **YunoHost**: vidi [`packaging/`](packaging/README.md). Izvorni Android APK nije osiguran.

## Izdanje u jednoj HTML datoteci

`web/veriga.html` radi 100 % u pregledniku, bez poslužitelja:

- **Lokalna mapa** (povucite mapu stranice unutra ili „Odaberi mapu”): potpuna provjera internih poveznica, CSS-a, sidara, osirotjelih datoteka,
  nepodudaranja velikih i malih slova, dvostrukih naslova. Ovdje nema ograničenja preglednika.
- **Online stranica**: preglednik ne može čitati HTTP status drugih domena (CORS). Potpuni rezultati kada se datoteka otvori s
  iste stranice ili preko vlastitog CORS proxyja (predložak `https://proxy/?u={url}`). Inače se vanjske poveznice označavaju kao
  *neprovjerljive* ako poslužitelj odgovori, ili *nema veze* ako ne odgovori — nikada lažno „OK”.
- **Popis URL-ova / zalijepljeni HTML**.
- Ne provjerava FTP i ne čita robots.txt (ograničenja preglednika). Za to koristite CLI/GUI.

## Guardian — popravak, povijest, usklađenost

VERIGA uključuje i značajke „čuvara poveznica” (nadahnute dodatkom *Trade-Free Link Guardian* za WordPress), ali kao neovisan alat koji radi na **datotekama**: HTML, Markdown, WordPress izvoz (WXR `.xml`, uključujući izbornike) i karte stranice.

* **Deterministički popravci, provjereni uživo** — `scheme_typo` (`htp://`, `https//`), `unmangle` (udvostručena shema, `%20`, završna interpunkcija), `missing_scheme` (`www.…`), `tracking` (`utm_*`, `fbclid`, `gclid`…), `protocol` (http→https), `www` (dosljednost), `redirect` (samo 301/308). Popravak se primjenjuje automatski **samo ako je novi URL uspješno odgovorio**; bez provjere ostaje „prijedlog”.
* **Ručni popravci** — zamjena URL-a, „ukloni poveznicu” (zadržava tekst), pretraga u Wayback Machineu (po izboru, nikada se ne poziva automatski).
* **Sigurnost** — sigurnosna kopija po izvođenju, dnevnik promjena, pojedinačno ili po izvođenju **poništavanje** (bajt po bajt, uključujući `&amp;`); upisuju se samo bajtovi u rasponu.
* **401/403 = „vrijedi pogledati još jednom”**, a ne neispravna poveznica (opcija, uključena prema zadanim postavkama).
* **Prikazi i izvješća** — domene, karta zdravlja po stranicama, prikaz „knjiga”, preusmjeravanja (trajna/privremena), promjena sadržaja (title/H1 u odnosu na prethodno izvođenje), nove/riješene, trendovi iz povijesti, **izvješće o usklađenosti** za razdoblje, značka utjecaja (u izborniku ili na ≥ 3 stranice). CSV izvozi neutraliziraju ćelije s formulama.
* **404 iz pristupnih zapisnika** (Apache/nginx), s prijedlozima preusmjeravanja i izvozom `.htaccess`.
* **Zakazivanje** — `veriga wizard` (4 koraka) piše `veriga-guardian.json`; `veriga watch --config … [--once]` radi periodično (ili iz crona/Task Schedulera), čuva povijest, automatski popravlja odabrana pravila i obavještava preko webhooka ili `sendmaila`.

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

GUI: gumb **🛡 Guardian**. HTML izdanje: odjeljak **Guardian** (promjene se rade u memoriji; datoteke preuzimate ili upisujete u mapu gdje to preglednik dopušta; provjera uživo ograničena je CORS-om).

**Što se ne može replicirati iz dodatka za WordPress:** pretraga `old slug` u bazi podataka, kuka za spremanje u uređivaču, WP-Cron, multisite i `wp_mail`. Umjesto njih: WXR uvoz, datoteke na disku, `watch`/cron i `sendmail`/webhook. Popis značajki rekonstruiran je iz javnog opisa i iz ranijih razgovora, a ne iz izvornog koda dodatka.

Podržite projekt: https://www.buymeacoffee.com/echo.of.the.strings

## Poznata ograničenja

- **Mrežna zaštita:** provjera privatnih adresa razrješava poslužitelj, a zatim ga HTTP klijent razrješava ponovno (postoji prozor za DNS rebinding); VERIGU na nepouzdanim stranicama pokrećite iz mreže koja ne može doseći privatne raspone.
- **`veriga watch`** prema zadanim postavkama čita `./veriga-guardian.json` iz trenutačnog direktorija, a ta datoteka može navesti naredbu `sendmail` i izvore za prepisivanje: ne pokrećite ga u direktoriju kojem ne vjerujete.
- Ne šalje izvješća e-poštom (SMTP) i ne otkriva osirotjele datoteke preko FTP-a — samo u lokalnom direktoriju.
- Komprimirane karte stranice `.xml.gz` se čitaju (gzip se prepoznaje po prvim bajtovima, a ne po nastavku); veličina nakon dekompresije ograničena je na 50 MB, a karta stranice čita se do prvih 50 000 URL-ova.
- Stranice koje svoje poveznice grade pomoću JavaScripta ne iscrtavaju se (nema mehanizma preglednika); analizira se poslužen HTML.
- Grafičko sučelje isprobano je samo pod virtualnim zaslonom (Linux/X11): pregledavanje, filtri, ploča s detaljima i Guardian. Inačice za Windows i macOS proizvodi CI, ali nisu interaktivno testirane.

## O oznaci „clean-room”

VERIGA je **neovisna implementacija**, a ne dokumentirana clean-room implementacija. Nije primijenjen nikakav formalni clean-room postupak s dva tima (odvojeni timovi za analizu i
implementaciju, pregledane specifikacije), a povijest repozitorija počinje jednim velikim commitom. Kôd je napisan na temelju
općeg ponašanja alata za provjeru poveznica i javnih specifikacija (HTML, CSS, HTTP, robots.txt/RFC 9309, FTP, sitemaps.org). Da nije korišten kôd ni izvršna datoteka nijednog drugog alata za provjeru poveznica, izjava je autora; nije dokazano. Razvojne sesije pregledane su samo djelomično, a izostanak takve uporabe u nepregledanim dijelovima ne može se pokazati. Zapis o podrijetlu i njegove otvorene stavke nalaze se u
[docs/clean-room/PROVENANCE.md](docs/clean-room/PROVENANCE.md).

Licencija: MIT.


## Sigurnost i model prijetnji

VERIGA obrađuje nepouzdan sadržaj (web-stranice, izvezene datoteke, konfiguracijske datoteke). Zadane mjere:

- **Anti-SSRF:** privatni/lokalni ciljevi (127.0.0.0/8, RFC1918, link-local, `localhost`, `.local`, IPv6 ULA) blokirani su, uključujući nakon preusmjeravanja. Izričito isključivanje: `--allow-private` (CLI) / potvrdni okvir u GUI-ju. *Ograničenje:* DNS rebinding između provjere i povezivanja nije posve zatvoren.
- **Osjetljiva zaglavlja** (`Authorization`, `Cookie`, API ključevi) šalju se samo internom podrijetlu, nikada drugim poslužiteljima niti nakon vanjskog preusmjeravanja.
- **Filtar injekcija za popravke:** novi URL (npr. neprijateljski `Location`) koji sadrži navodnike, `<`, `>`, razmake, obrnute jednostruke navodnike, obrnute kose crte ili uglate zagrade u Markdownu odbija se (`unsafe_url_for` / `gUnsafeUrl`).
- **Sigurni zapisi:** jedinstvena sigurnosna kopija, atomarni zapisi, kooperativno zaključavanje, ponovna provjera sadržaja prije primjene (TOCTOU), čuvanje dopuštenja/simboličkih veza; zastarjeli prijedlozi se odbacuju, a ne primjenjuju na pogrešnim položajima.
- **CSV izvoz** zaštićen od formula (`=`, `+`, `-`, `@`).
- **Obavijesti:** `sendmail` mora biti apsolutna putanja; ne koristite konfiguracijske datoteke iz nepouzdanih izvora (mogle bi pokrenuti izvršavanje odabrane binarne datoteke).
- **Poznata ograničenja:** HTML s escapeanjem u WXR-u se ne skenira (lažno negativni nalazi); web izdanje ograničeno je CORS-om; `lint` završava s kodom 2 kada ima nalaza.

## Standardi i usklađenost (provjereno 29. 10. 2026.)

| Područje | Stanje |
|---|---|
| Rust | izdanje **2024**, MSRV **1.88** (jezgra + CLI; njihove ovisnosti deklariraju najviše 1.88), GUI **1.95** (egui 0.37); `cargo clippy -- -D warnings` i `cargo fmt --check` bez primjedbi; `--locked` u CI-ju |
| Ovisnosti | reqwest 0.13 (rustls + platform verifier, HTTP/2, gzip/brotli/zstd), scraper 0.29, jiff 1.0, eframe/egui 0.37, rfd 0.17; `cargo audit` 0 ranjivosti; `cargo deny` (advisories, licenses, sources, bans) |
| robots.txt | **RFC 9309**: spojene skupine, točno podudaranje na tokenu proizvoda, normalizacija postotaka/UTF-8, `*` i `$`, pobjeđuje najdulje pravilo (Allow pri izjednačenju), ograničenje 500 KiB, 4xx ⇒ dopušteno, 5xx/mreža ⇒ nedostupno, provjera se nastavlja (mrtva stranica prikazuje se kao neispravna, a ne „0 neispravnih”); početna stranica nikada nije blokirana datotekom robots.txt |
| HTTP | RFC 9110: `Retry-After` (sekunde/datum) na 429/503, preusmjeravanja 301/302/303/307/308, relativni `Location`, `HEAD` s povratkom na `GET` |
| URL | WHATWG URL / IDNA (UTS 46) preko biblioteke `url` (s `idna`) |
| Sitemap | sitemaps.org 0.9 (indeks + urlset) |
| Web (veriga.html) | **WCAG 2.2 AA** (axe-core 4.14: 0 povreda, svijetla/tamna tema), WAI-ARIA APG kartice s tipkovnicom, `prefers-reduced-motion`, `forced-colors`, ciljevi ≥ 24 px, regije `status`/`progressbar`; **CSP** s hashevima (bez `unsafe-inline` za skripte), `referrer: no-referrer`; izvezena izvješća nose vlastiti CSP |
| Opskrbni lanac | `LICENSE` (MIT), `SECURITY.md`, `deny.toml`, Dependabot, izdanja sa SHA-256 zbrojevima i atestacijom podrijetla (Sigstore/SLSA), bez radnji trećih strana pri objavljivanju |

Web testovi: `cd web/tests && npm install && npx playwright install chromium && npm test`. Nakon svake promjene `veriga.html`: `python3 web/stamp-csp.py web/veriga.html`.
