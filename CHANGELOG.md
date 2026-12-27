# Changelog

Format: [Keep a Changelog](https://keepachangelog.com/ro/1.1.0/) · versionare [SemVer](https://semver.org/lang/ro/).

## [Nepublicat / Unreleased]

## [1.6.0] — 2026-12-26

### Adăugat
- **Verificare de versiune nouă, numai la cerere:** `veriga check-update` (opțional `--proxy` / `--proxy-preset`) și butonul „Caută versiune nouă…” din interfața nativă, care folosește proxy-ul ales în opțiuni. Înainte de cerere se afișează ce gazdă este contactată (`api.github.com`) și că aceasta vede adresa IP. Programul citește lista de release-uri (pre-versiunile intră, ciornele nu; în lipsa lor, etichetele), compară versiunile după SemVer și arată legătura spre pagina versiunilor. Nu descarcă și nu instalează nimic; nu există verificare automată.

### Securitate
- DNS rebinding închis la conectare: un nume verificat ca public și apoi re-rezolvat de clientul HTTP la o adresă privată (ex. 203.0.113.9 apoi 127.0.0.1) este refuzat la conectare (`GuardedResolver`, `Skipped`). PoC local înainte: serviciul intern a primit cererea; după: nicio cerere. Test: `netguard::tests::a_name_checked_as_public_may_not_connect_to_a_private_address`. Aceeași protecție acoperă numele a căror primă rezolvare eșuează (ex. SERVFAIL, apoi 127.0.0.1) și legăturile FTP; `robots.txt` nu mai este cerut de la o țintă blocată. Limită: cu proxy HTTP sau `socks5h://`, numele sunt rezolvate de proxy, deci această verificare nu se aplică la el.

### Reparat
- Site-ul (`index.html` și paginile `en`, `fr`, `it`, `es`, `pt`, `de`, `hu`) apărea în browsere fără stil, la fel în `v1.5.0` și `v1.5.1`: `web/stamp-site-csp.py` căuta elementele `<style>` în tot documentul, iar un comentariu din codul inclus, care conținea textul „<style>”, era luat drept început de bloc; hash-ul din CSP ieșea pentru un text greșit, iar browserul bloca stilul real al paginii (pe telefon, derulare orizontală de ~3200 px). Ștampilatorul ignoră acum corpul scripturilor, iar paginile sunt re-ștampilate.
- `web/tests/site-csp.test.js` (rulează în `npm test`) pică dacă un bloc `<style>` al paginilor site-ului nu are hash în CSP, dacă browserul raportează o încălcare CSP de stil sau de script, sau dacă pagina derulează orizontal pe 360 px; verificarea `--check` nu prindea defectul, fiindcă folosea același regex.

## [1.5.1] — 2026-11-19

### Schimbat
- Versiune de corecție fără modificări de cod: eticheta `v1.5.0` fusese creată pe un commit anterior pachetelor YunoHost/Termux și paginii de descărcări; `v1.5.1` e etichetat pe commitul care le conține. Binarele sunt cele ale aceluiași cod ca la 1.5.0.

## [1.5.0] — 2026-11-18

### Schimbat
- Aplicația HTML (`web/veriga.html`, varianta PWA din `app/`, extensia WordPress) și pagina site-ului rulează în browsere mai vechi (Chrome/Edge 55+, Firefox 52+, Safari 10.1+/iOS 10.3+): sintaxă JavaScript ES2017, rezerve pentru API-urile care lipsesc în motoarele vechi (kit 1.8.0), iar pozițiile grupurilor de captură (`m.indices`) se deduc din textul potrivit acolo unde motorul nu le oferă — verificat pe zeci de mii de intrări aleatoare în `web/tests/indices.test.js`. Fără modificări de funcționalitate intenționate.
- `web/stamp-csp.py` și `web/stamp-site-csp.py` calculează hash-urile CSP pentru toate scripturile inline executabile (inclusiv stratul de compatibilitate și modulele), nu doar pentru cele fără `type`.
- **Dată și oră:** `jiff` înlocuiește `chrono`, declarat nemenținut de RustSec (RUSTSEC-2026-0543); din cauza lui pica jobul `supply-chain` (`cargo deny check`). Formatele scrise rămân aceleași (RFC 3339 cu `+00:00`, RFC 2822, ora locală cu decalaj), iar valorile scrise de versiunile anterioare se citesc în continuare. Modul nou `veriga-core::clock` (9 teste), singurul loc care atinge biblioteca de dată/oră.
- Paginile pe limbă ale site-ului (`en`, `de`, `es`, `fr`, `hu`, `it`, `pt`) sunt regenerate din `index.html` cu `web/build-i18n.py`; ajunseseră în urma paginii principale.
- Dependența directă `thiserror`, nefolosită, este scoasă din `veriga-core`; `THIRD-PARTY-NOTICES.md` este regenerat din `cargo metadata` (−`chrono` și ce aducea doar el, +`jiff`).

### Reparat
- Interfața nativă: ferestrele nu mai depășesc ecranul; conținutul derulează, iar bara de titlu și butonul de închidere rămân la îndemână (verificat de la 1920×1080 până la 390×740).
- `veriga compliance --days 4294967295` (și alte valori uriașe) intra în panic; acum înseamnă tot istoricul.
- `cargo clippy -- -D warnings` pica pe un `use egui;` redundant din `veriga-gui/src/bounded.rs`.

### Neverificat
- Browserele vechi nu au fost încercate pe dispozitive reale; verificare cu parser ES2017 și într-un motor vechi simulat.
- Jobul `lint` din CI folosește Rust 1.100, iar local am avut doar 1.97: ce lint-uri noi are 1.100 se vede abia în CI.

## [1.4.1] — 2026-11-17

### Reparat
- Aplicația HTML: „1 orfan / 2 orfani” (singular/plural) în banda-rezumat; numele accesibil al tabelului de rezultate urmează limba aleasă.
- Site: mărimile reale ale arhivelor și sumele YunoHost pentru 1.4.0.
- Verificator: o redirecționare care revine la aceeași adresă după ce a setat un cookie (consimțământ/sesiune) nu mai este raportată drept „buclă de redirecționări” (până la 2 reveniri tolerate, doar cu cookie-uri active).
- Verificator: un răspuns închis de server înainte de sfârșit (mai puțini octeți decât `Content-Length`) este raportat ca eroare de conexiune (reîncercabilă), nu ca „OK”.
- Extragere: `xlink:href` din SVG (`<image>`, `<use>`, `<a>`) era ignorat; acum este verificat.

## [1.4.0] — 2026-11-17

### Adăugat
- **Linux mai vechi:** arhive suplimentare `veriga-x86_64-unknown-linux-gnu-glibc2.17.tar.gz` și `veriga-aarch64-unknown-linux-gnu-glibc2.17.tar.gz` (GUI + CLI), legate față de glibc 2.17 — rulează pe CentOS/RHEL 7+, Debian 8+, Ubuntu 14.04+ și mai noi. CI verifică în plus că binarele nu cer o glibc mai nouă.

### Schimbat
- CI rulează pe Ubuntu 26.04 și pe cel mai recent Node.js. Arhivele `…-unknown-linux-gnu` obișnuite cer acum glibc-ul din Ubuntu 26.04; pe sisteme mai vechi se folosesc cele `-glibc2.17` (sau cele statice `musl`).

### Adăugat (experiența de utilizare)
- **Interfața nativă:** ecran de început cu pașii de urmat și butoane „Alege folder…” / „Deschide sesiune”; buton „Alege folder…” lângă câmpul de start; bandă-rezumat colorată („✖ 4 linkuri rupte în 1 pagină” / „✔ Niciun link rupt”); după verificare se afișează automat filtrul „Rupte”; coloană nouă „Găsit pe”; scurtături (Ctrl+Enter pornește, Ctrl+F caută, Esc golește căutarea, ↑/↓ aleg rândul); titlul ferestrei arată progresul/rezultatul; erorile de intrare apar evidențiat în bara de jos; `veriga-gui <folder|adresă> [--start]` completează (și pornește) verificarea.
- **Aplicația HTML / PWA / plugin WordPress:** bandă-rezumat, filtru automat „Rupte” la final, derulare automată la progres/rezultate, coloană „Găsit pe”, navigare cu săgeți în tabel, Ctrl+Enter / „/” / Esc, titlul filei cu progres (⏳ 45 % → ✖ 4), panou de detalii evidențiat, tabel simplificat pe ecran îngust; linkurile `mailto:`/`ftp:` apar ca „E-mail”/„FTP”.
- **CLI:** ultima linie rezumă rezultatul („✖ 4 linkuri rupte pe 1 pagină · 6 URL-uri verificate în 2,5 s”), colorată în terminal (respectă `NO_COLOR`).

### Reparat
- Aplicația HTML: mesajele de validare (de ex. „Alege mai întâi un folder”) erau în secțiunea ascunsă și nu se vedeau; acum apar sub butoane.
- Mesaj clar pentru fișier local lipsă („fișierul nu există: …”), în loc de eroarea brută a sistemului de operare.

## [1.3.2] — 2026-11-11

### Reparat
- **Interfața nativă (Windows 11 / ecrane cu scalare DPI): zoomul automat pâlpâia mărind și micșorând continuu.** Dimensiunea ferestrei raportată de egui rămâne în urmă cu 1–2 cadre după o schimbare de zoom, iar conversia ei cu factorul nou dădea o valoare greșită și o buclă fără sfârșit (reprodus sub Xvfb cu scalare simulată: ciclu 100 % → 105 % → 115 % → 100 %). Acum: așteptare de 4 cadre după fiecare schimbare, histerezis de 0,1, fără revenire la 100 % când dimensiunea lipsește și un întrerupător de siguranță (peste 4 schimbări în 5 s zoomul automat se oprește și rămâne pe valoarea curentă). Teste: model al întârzierii care reproduce ciclarea fără corecție și converge cu ea. `VERIGA_ZOOM_DEBUG=1` afișează schimbările de zoom.
- **Aplicația HTML / PWA / plugin WordPress:** același zoom automat primește histerezis (≥ 0,1) și întrerupător (peste 4 schimbări în 5 s se îngheață factorul curent), ca la interfața nativă.

## [1.3.1] — 2026-11-10

### Adăugat
- **Plugin WordPress „VERIGA Link Checker”** (`packaging/wordpress/`, WordPress ≥ 6.2, testat pentru 7.1.4, PHP ≥ 7.4): Unelte → VERIGA încorporează aplicația HTML (aceeași origine cu administrarea), iar fila „Verificare programată” rulează opțional binarul VERIGA (zilnic/săptămânal sau la cerere), păstrează rapoarte HTML/JSON protejate și trimite rezumat prin `wp_mail`. Fără shell (argumente ca vector), cale validată, fără drepturi de scriere pentru toți, rapoarte servite doar administratorilor cu CSP `sandbox`. Traducere română inclusă. ZIP-ul se construiește cu `python3 packaging/wordpress/build.py` și se atașează la release.

### Securitate (audit adversarial al suprafeței adăugate în 1.3.0)
- **Plugin WordPress:** citirea ieșirii programului nu mai e încetinită de somn între citiri (o ieșire de 400 MB se consumă într-o secundă, cu memorie constantă, în loc să țină rularea până la timeout); rapoartele JSON peste 32 MB nu se mai încarcă în memorie (rezumat „nerezumat”, e-mail trimis oricum); valorile din site-ul verificat (URL-uri, pagini, nume de site) sunt curățate de caractere de control înainte de e-mail și afișare (fără injecție de antete); toate câmpurile de setări se citesc ca șiruri (intrările de tip matrice nu mai produc avertismente); jurnalul programului nu mai poate conține secvențe escape.
- **Aplicație HTML:** verificat adversarial că un site ostil (titluri, linkuri, redirectări, antete, `<base>`, `javascript:`/`data:`) și o sesiune importată ostilă nu execută cod nici în aplicație, nici în raportul exportat, inclusiv în context same-origin (cum rulează în WordPress); test de regresie `web/tests/xss.test.js`.
- Neschimbat: nucleul și CLI-ul (identice cu 1.2.1 la nivel de cod).

## [1.3.0] — 2026-11-10

### Adăugat
- **Zoom pe bara de jos** (varianta HTML și interfața nativă): butoane cu pictograme lupă −/+, procentul curent și „Auto”. În HTML alegerea se păstrează în `localStorage`; în interfața nativă merge și Ctrl +/−.
- **Zoom automat la pornire**: textul se mărește ca să umple ecranul (factor 100–220 %, calculat din dimensiunea ferestrei și recalculat la redimensionare); interfața nativă pornește maximizată.
- **Antete de tabel fixe** la derulare: în HTML pentru toate tabelele (rezultate, Guardian, rapoartele exportate); în interfața nativă tabelele Guardian (propuneri, jurnal, domenii) au antet, iar tabelul principal îl avea deja.

## [1.2.1] — 2026-11-10

Remedieri din auditul adversarial al versiunii 1.2.0 (server HTTP ostil cu socket brut, sitemap-uri și fluxuri cu entități, plicuri FFF ostile, sesiuni `.veriga` modificate, certificate TLS, symlink-uri și FIFO, reparator pe redirecționări ostile, injecție în rapoarte). / Fixes from an adversarial audit of 1.2.0.

### Securitate
- `--fff-in`: URL-urile către gazde private sau locale din plic (127.x, 10.x, 169.254.x, `localhost`, IPv6 local, forme zecimale/hex) nu mai devin puncte de start, deci nu mai ocolesc protecția anti-SSRF; se ignoră cu un avertisment, iar `--allow-private` le permite explicit. Plicul vine dintr-un lanț care procesează documente necontrolate. / FFF links to private/local hosts no longer become start points (which exempted them from the anti-SSRF guard); they are ignored with a warning unless `--allow-private` is given.
- Rapoartele CSV, TSV și HTML nu mai conțin caractere de control (ESC, BEL, C1) din titluri și adrese: un titlu ostil putea scrie în clipboard sau schimba titlul terminalului (OSC 52 / OSC 0) când raportul era afișat cu `cat`. Se înlocuiesc cu U+FFFD. / Control characters from page titles and URLs are replaced in CSV/TSV/HTML reports (terminal escape injection).

### Reparat
- Epuizare de memorie la parsarea HTML: o pagină de 7 MB doar din octeți NUL sau din semne `<` ocupa 560–710 MB (amplificare ≈100×), iar 40 de asemenea pagini în paralel ajungeau la ≈1,5 GB. Parsarea are acum un buget de 200.000 de semne `<`/NUL pe pagină; peste buget se analizează doar începutul paginii și sesiunea primește un avertisment. Aceleași pagini ocupă acum 38–122 MB. / HTML parse budget of 200,000 `<`/NUL bytes per page bounds memory (was ≈100× amplification).
- `--fff-in`: un element al plicului care nu e obiect (șir, număr, `null`, listă) oprea programul cu `panic` (cod 101); acum rămâne neatins în plicul de ieșire. / A non-object envelope item crashed with a panic (exit 101); it is now passed through unchanged.

### Verificat fără defecte
- Anti-SSRF: 19 forme de adresă privată în redirecționări și legături (zecimal, hex, octal, IPv6 mapat, `localhost.`, userinfo, Unicode, `0.0.0.0`) — niciuna nu a ajuns la o altă gazdă. Redirecționări în buclă și lanțuri de 500, scheme `file:`/`gopher:`/`javascript:` în `Location`.
- Plafoane: corp infinit (chunked), bombă gzip de 1 GB și de 300 MB în sitemap, sitemap cu 1.000.000 de adrese (50.000 maxim), entități XML recursive și externe (nu se expandează), antete de 10 MB și 200.000 de antete, răspunsuri care picură sau nu răspund niciodată (limitate de `--timeout`).
- Credențialele (`--auth`, antete personalizate) nu se trimit la altă origine; parolele din proxy și din URL nu apar în rapoarte; formulele CSV sunt neutralizate; JSON, SARIF și JUnit rămân valide; reparatorul nu a aplicat nicio redirecționare ostilă; directoarele locale nu citesc în afara rădăcinii și sar peste FIFO, `/dev/zero` și bucle de symlink.

## [1.2.0] — 2026-11-09

### Adăugat
- Funcții noi, **toate aditive și dezactivate implicit** (fără ele rapoartele CSV/TSV/JSON/text/HTML/XML/arbore, codurile de ieșire sunt identice cu cele din 1.1.0; sesiunile `.veriga` au același format, dar conțin și `config.user_agent`, iar o sesiune scrisă cu `--check-feeds` nu poate fi deschisă de 1.1.0): `--honor-nofollow`, `--check-schemes` (tel:/geo:/data:), `--check-link-names` / `--check-ambiguous-names`, `--check-link-header`, `--check-seo-links` (canonical, hreflang), `--check-mixed-content`, `--check-feeds` (RSS/Atom), `--check-sri`, `--check-cert-expiry` / `--cert-warn-days`, plus ieșirile `-o x.sarif` (SARIF 2.1.0) și `-o x.junit` (JUnit XML), și citirea hărților de site `.xml.gz` cu `--sitemap`. / New features, all additive and off by default.
- Comutatoare pentru comportamente care înainte nu existau: `--report-rel` (coloana `Rel`, cheia JSON `rel`, linia `rel:`), `--report-aliases` (grupuri de adrese echivalente; memorie plafonată), `--canonical-urls` (unifică `%7e` cu `~`), `--xml-encoding` (codificarea din declarația `<?xml?>`). / Opt-in switches for the rest of the new behaviour.
- Lanțul de surse „fără frontiere” (plic FFF): `--fff-in FISIER` citește un plic `citation/csl` (de ex. din `tezaur bib --fff-out`), iar URL-urile și DOI-urile (`https://doi.org/…`) devin puncte de start cu adâncime 0; `--fff-out FISIER` scrie plicul cu fiecare referință adnotată în `custom.veriga` (`status`: `ok`, `redirected`, `broken`, `unreachable`, `unchecked`, `no-link`, `bad-doi`; `checked`; `http`; `doi_syntax`). Fără legături de verificat nu se face nicio cerere de rețea (referințele rămân `no-link`); lipsa rețelei dă `unreachable`, nu „rupt”. / FFF envelope support for the offline source chain LegatorOCR -> TEZAUR -> VERIGA -> AcademiSearch.

### Schimbat
- Textul „clean-room” a fost înlocuit cu „implementare independentă”; `User-Agent` implicit este acum `Veriga/<versiune> (+link-checker)` (fără „; clean-room”). `--sitemap` citește hărțile cu un cititor XML, are plafoane (50 MB decomprimat, 50.000 de adrese) și afișează pe stderr hărțile ilizibile. / Wording and default User-Agent changed; `--sitemap` parsing hardened.

### Reparat
- Extensiile de ieșire `.sarif` și `.junit` erau respinse de CLI. / `-o x.sarif` and `-o x.junit` were rejected.
- Paginile site-ului nu mai încalcă CSP (hash-ul scriptului inline a fost re-stampilat cu `web/build-i18n.py`). / Website inline-script CSP hash re-stamped.
- O hartă de site cu textul `<urlset` într-un comentariu nu mai este respinsă ca „mai multe documente”. / Sitemap with `<urlset` in a comment is accepted again.
- Fișierele `.pyc` nu mai sunt în depozit; `THIRD-PARTY-NOTICES.md` și secțiunea „clean-room” din README-uri sunt corectate; linia „License: MIT” este restabilită.

## [1.1.0] — 2026-10-30

### Adăugat
- CLI, GUI și ghidul `guardian` bilingve (ro/en): limba se alege cu `--lang`, apoi `VERIGA_LANG`, apoi `LC_ALL`/`LC_MESSAGES`/`LANG` (`ro*` → română, orice altceva → engleză; fără nimic setat rămâne româna). Textele `--help` sunt traduse. / CLI, GUI and the `guardian` wizard are now bilingual.
- Pagini statice per limbă (`/en/`, `/fr/`, `/it/`, `/es/`, `/pt/`, `/de/`, `/hu/`) cu `hreflang` pe toate paginile și alternate în `sitemap.xml`; generate de `web/build-i18n.py` (CI verifică cu `--check`).
- `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, `.editorconfig`, `.gitattributes` și formular de raportare a erorilor.

### Schimbat
- Limba implicită a CLI depinde acum de setările regionale ale sistemului (înainte era mereu româna).

### Reparat
- Legăturile `mailto:` apar ca „E-mail”, iar `ftp(s):` ca „FTP”, nu ca „Pagină”.
- Directive `shellcheck` pentru scripturile YunoHost.

## [1.0.3] — 2026-10-30

Remedieri din auditul adversarial al versiunii 1.0.2 (recenzie cu reproduceri video) și proxy-uri etice.

### Adăugat
- Proxy gratuite și etice ca opțiuni: `--proxy-preset tor|tor-browser|warp`, `--list-proxy-presets` și o listă în GUI. Toate sunt `socks5h://` locale; Tor și Tor Browser coboară verificarea la 4 fire și 2 conexiuni per server. Listele de proxy-uri publice deschise sunt excluse intenționat.

### Securitate
- Cu un proxy `socks5h://`, verificarea anti-SSRF nu mai rezolvă numele local (scurgere DNS); rămâne verificarea literalelor și a numelor locale.
- Anti-SSRF: un punct de start local (`file://`) sau privat nu mai dezactivează protecția; se exceptează doar gazda privată dată explicit ca start.

### Reparat
- `veriga watch --once` iese cu cod ≠ 0 când rularea eșuează (systemd, CronJob, cron văd eșecul); un start gol este respins.
- Răspunsurile HTTP trunchiate sunt semnalate (mărime primită, nu cea declarată); erorile de conexiune apar în română.
- Linkurile din `<noscript>` sunt acum parcurse; paginile UTF-16 (cu BOM) sunt decodate corect; corpul mai scurt decât `Content-Length` este semnalat.
- K8s: starea Guardian pe un PVC, nu pe `emptyDir`.
- Site: titlul și meta description urmează limba aleasă; insigna de teste actualizată; abaterea de la RFC 9309 (robots.txt cu 5xx) este menționată.
- GUI: `--help`/`--version`, mesaj curat fără afișaj, repaint mai rar în timpul scanării.
- Ambalare: serviciul `guardian` din compose pornește numai cu profil și cu config de exemplu; YunoHost (`ProtectHome=read-only`, binarul aparține root, instrucțiuni de instalare corecte); deb cu prerm/postrm și rpm cu scriptlet-uri; PWA reîncarcă shell-ul ocolind cache-ul HTTP și șterge doar propriile cache-uri; GHCR verifică eticheta față de Cargo.toml înainte de publicare; Termux cu autotest de rețea.

## [1.0.2] — 2026-10-29

Remedieri din recenzia adversarială a versiunii 1.0.0/1.0.1. Toate au teste de regresie (`crates/veriga-core/tests/regressions_102.rs`, `web/tests/core.test.js`).

### Fals succes / False success
- **robots.txt indisponibil (5xx, DNS, port închis) nu mai blochează verificarea.** Înainte, un site căzut ieșea „0 rupte”, cod 0 (verde în CI). Acum cererea reală raportează `DnsFailure` / `NoConnection` / `ServerError`, cod 2.
- **Pagina de start nu mai poate fi exclusă de robots.txt**: a fost cerută explicit.
- **Scheme greșite** (`htp:`, `htps:`, `hxxp:`, `mialto:`…) apar ca **URL invalid** (rupte), cu sugestia schemei corecte, în CLI, GUI și varianta web. Schemele non-web legitime (`tel:`, `sms:`, `skype:`, `geo:`…) se ignoră; orice altă schemă necunoscută apare ca „omisă”, nu dispare.
- **Intrare de start inexistentă**: `veriga ./sitee` sau `veriga check` (fără URL) dau eroare clară, nu `https://./sitee`.

### CLI
- Subcomanda **`veriga check URL`** (echivalentă cu `veriga URL`), folosită în Docker, docker-compose, YunoHost și documentație.
- Cod de ieșire **3 (incomplet) are prioritate față de 2** — o rulare tăiată nu se mai prezintă drept „doar linkuri rupte”.
- `--max-per-pattern N` (implicit 5000, 0 = dezactivat): protecție la capcane fără fund (paginări/calendare `/x/N`, segmente repetate `/a/a/a/a`). La atingerea limitei, linkurile se verifică dar nu se mai parcurg, iar rularea e marcată incompletă (cod 3).

### Guardian
- `fix` **refuză fișierele doar-citire** (read-only): sunt raportate „neatinse”, nu rescrise.
- Fișierele **non-UTF-8 (Windows-1250 / ISO-8859-2 / declarate prin `<meta charset>`)** sunt scanate de `lint`, reparate și re-scrise în **aceeași codificare**; decodarea trebuie să fie reversibilă, iar caracterele nereprezentabile duc la refuz (fișier neatins). `undo` folosește aceeași logică; o scriere eșuată la `undo` nu mai e raportată drept anulare reușită.

### GUI / Web
- GUI: filtrele „OK” și „Omise” afișează contorul.
- PWA (`/app/`): subtitlul descrie aplicația instalabilă, nu „single-file HTML”.

## [1.0.1] — 2026-10-29

Prima versiune cu pachetele `.deb`/`.rpm` și imaginea `ghcr.io/chiuta/veriga`; vezi „Împachetare” mai jos.

### Împachetare mobil și server / Mobile & server packaging
- PWA instalabilă offline (`app/`, generată de `web/build-pwa.py`, verificată în CI) și script Termux cu verificare SHA-256.
- Docker: imagine non-root (65532) cu volum `/data`, multi-arch (amd64+arm64) publicată pe GHCR la lansări; `docker-compose.yml`; CronJob Kubernetes.
- systemd: `veriga-watch.service` (oneshot, `DynamicUser`, consolidat) + `.timer`; pachete `.deb` și `.rpm` (amd64/arm64) construite în CI.
- Pachet **YunoHost** (format v2) în `packaging/yunohost/`: ediția HTML la un URL ales, CLI și Link Guardian opțional. Verificat static; încă nerulat prin `package_check` pe o instanță YunoHost.

## [1.0.0] — 2026-10-29

### Pagina web / Website
- Secțiune nouă „Descarcă” cu linkuri directe către toate fișierele release-ului v1.0.0 (Windows/macOS/Linux x64 și ARM64, CLI static musl, ediția portabilă, varianta HTML, SHA256SUMS), traduse în 8 limbi; JSON-LD cu `softwareVersion`.

### Remedieri din revizuirea independentă pre-lansare / Independent pre-release review fixes
- `undo` nu mai caută textul nou „la nimereală”: după o editare manuală a fișierului raportează conflict în loc să atingă un alt link (regresie testată).
- `fix --unlink` tratează corect `>` în valorile de atribute (`title="a > b"`).
- Atributul `lang` din rapoarte/pagini Guardian provine dintr-o listă închisă (`ro`/`en`): o sesiune `.veriga` modificată nu mai poate injecta HTML; link-urile „părinte” din raport sunt active doar pentru http/https/file/ftp.
- Credențialele din URL (`user:parolă@`) sunt scoase din toate rapoartele (HTML/CSV/TSV/TXT/JSON/sitemap/arbore), din sesiuni, din URL-urile de start și din mesajele de eroare.
- `log404 -o .htaccess` scrie reguli Apache (nu CSV).
- Ancorele cu directivă de text (`#:~:text=`) și rutele SPA (`#!/…`, `#/…`) nu mai sunt raportate drept „ancoră lipsă”.
- CI: eticheta de release trebuie să corespundă versiunii din `Cargo.toml`; rularea de release nu mai este anulată de un push ulterior.
- Limite cunoscute documentate: fereastra DNS (rebinding) între verificare și conectare; `veriga watch` citește `veriga-guardian.json` din directorul curent (nu-l rula în directoare necunoscute).

### Tutoriale video / Video tutorials
- 10 tutoriale video (GUI în RO și EN, CLI, varianta HTML, ediția portabilă), subtitrate în 8 limbi: `.mp4` cu 8 piste de subtitrare + `.vtt`, în `assets/tutorials/`; secțiune nouă pe site (subtitrarea urmează limba paginii; CSP cu `media-src 'self'`).

### Remedieri după revizuirea de securitate / Security review fixes
- FTP: URL-urile cu CR/LF/NUL codificate (`%0D%0A`) în cale/utilizator/parolă sunt refuzate (injecție de comenzi); FTP respectă acum protecția anti-SSRF; răspunsurile FTP au lungime plafonată.
- O pagină la distanță (http/https) care trimite spre `file://` nu mai poate face programul să citească fișiere locale: linkul este raportat ca „Omis”.
- Sitemap-urile trec prin protecția anti-SSRF și sunt citite cu plafonul `max_body_bytes`.
- Fișierele locale se citesc doar dacă sunt fișiere obișnuite, cel mult `max_body_bytes`.
- Antete sensibile: orice antet al cărui nume conține auth/token/key/secret/cookie/password/session (plus Proxy-Authorization); antetele și autentificarea Basic pleacă doar spre aceeași schemă și gazdă (fără coborâre https → http).
- Sesiunile `.veriga` și raportul JSON nu mai salvează antete sensibile, autentificare sau `user:parolă` din proxy.
- Deschiderea unei sesiuni (GUI) și `--recheck` (CLI) nu mai preiau din fișier proxy, TLS nesigur, anti-SSRF, User-Agent sau antete: se folosesc valorile curente.
- Anti-SSRF: blocate și `::a.b.c.d` (IPv4-compatibil), NAT64 `64:ff9b::/96`, 6to4 `2002::/16` și `::ffff:0:a.b.c.d` cu IPv4 privat încorporat, `fec0::/10`.
- GUI (Windows): deschiderea linkurilor nu mai trece prin `cmd /C start` (injectabil); se deschid doar URL-uri http/https/file.
- `undo` nu mai golește un fișier care nu poate fi citit (ex. salvat între timp în CP1250); se rescriu doar fișierele în care s-a anulat efectiv ceva.
- Copiile de siguranță nu se mai suprascriu când două aplicări au același ID de rulare; ID-urile de rulare sunt unice (milisecunde + contor).
- Panici eliminate: URL-uri/texte cu diacritice în `fix`, `unlink` Markdown, scanarea surselor, extragerea CSS; `Crawl-delay` NaN/infinit/negativ ignorat; `--retries` plafonat la 10.
- `log404`: protecție CPU (căi > 512 caractere ignorate, prefiltru pe lungime, maximum 20 000 de căi distincte).
- GUI Guardian: statisticile (domenii, hartă, redirecționări, istoric) sunt calculate o singură dată, nu la fiecare cadru; propunerile manuale se calculează pe un fir separat.
### CLI
- Cod de ieșire **3** când verificarea a fost oprită sau trunchiată (`--max-urls`), chiar fără linkuri rupte (și chiar cu `--no-fail`). / Exit code 3 when the run was cancelled or truncated.
- `veriga --help` listează subcomenzile; un director numit ca o subcomandă se verifică prin `veriga ./lint` sau `veriga -- lint`.
- `veriga lint` fără căi dă eroare (ca `fix`).
### Limitări cunoscute / Known limitations
- Mesajele de stare produse de motor (coloana „Mesaj”) sunt încă doar în română; textul de stare din GUI nu se retraduce la schimbarea limbii.

### Securitate
- Anti-SSRF implicit (`--allow-private`), antete sensibile limitate la originea internă, filtru de injecție pentru URL-uri inserate, CSV fără injecție de formule, CSP cu hash în varianta web și în rapoartele HTML.
### Portabil (PortableApps.com Format 3.9)
- Pachet `VERIGAPortable_<versiune>_Multilingual.zip` în release: lansator Rust (`crates/veriga-launcher`) care păstrează totul în `Data\`, alege x64/ARM64 după arhitectura nativă și nu atinge registrul; `appinfo.ini`, pictograme (ico + png), `help.html` în 8 limbi, `installer.ini`.
- GUI: primul argument din linia de comandă deschide o sesiune `.veriga` (asociere de fișiere).
- CI: jobul `portable` asamblează și validează pachetul (`portableapps/validate.py`).
### Remedieri GUI
- Pictogramele din butoane apăreau ca pătrățele după portarea la egui 0.37 (fonturile de emoji sunt acum activate, iar săgețile → ↶ ↳ au font de rezervă).
- Clicul pe un rând din tabel nu selecta rândul (etichetele selectabile interceptau clicul): selecția și panoul de detalii funcționează din nou.
### Pagina de prezentare
- Capturi de ecran ale aplicației native (RO/EN), bară de meniu compactă și lipicioasă pe telefon, 0 încălcări axe-core.
### Standarde
- Rust edition 2024, MSRV 1.88 (GUI 1.95); `clippy -D warnings` curat.
- robots.txt conform RFC 9309 (grupuri îmbinate, normalizare procentuală, plafon 500 KiB, 5xx ⇒ interdicție totală).
- Dependențe actualizate: reqwest 0.13, scraper 0.29, thiserror 2, egui/eframe 0.37, rfd 0.17.
- Web: WCAG 2.2 AA (axe-core: 0 încălcări), tab-uri WAI-ARIA cu tastatură, `prefers-reduced-motion`, `forced-colors`.
- Lanț de aprovizionare: `cargo-audit` + `cargo-deny` (`deny.toml`), `LICENSE` (Apache-2.0), `SECURITY.md`, Dependabot.
