# VERIGA — narzędzie do sprawdzania linków (niezależna implementacja)

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · **Polski** · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Pobierz:** https://veriga.chiuta.ro/#descarca · https://github.com/chiuta/VERIGA/releases/tag/v1.5.1

Wersja: 1.5.1 · Ostatnia aktualizacja: 22 listopada 2026 · Strona prezentacyjna: https://veriga.chiuta.ro

64-bitowa aplikacja w Rust dla systemów Windows, macOS i Linux (x86-64 i ARM64), która przeszukuje witrynę internetową
lub folder lokalny i sprawdza jej linki. Występuje w trzech postaciach o wspólnym modelu wyników:

| Postać | Gdzie | Co robi |
|---|---|---|
| `veriga` (CLI) | terminal, CI, kontenery (statyczny plik binarny musl) | pełne sprawdzenie, raporty, kod wyjścia |
| `veriga-gui` | natywny pulpit (egui) | tabela z sortowaniem i filtrowaniem, panel szczegółów, pauza/zatrzymanie, eksport |
| `web/veriga.html` | dowolna przeglądarka, pojedynczy plik, offline | analiza folderu lokalnego, witryna online (w granicach CORS), lista adresów URL |

Sesje (`.veriga`, JSON) są wymienne między trzema postaciami.

## Co sprawdza

- **Linki HTML**: `a`, `area`, `img` (+`srcset`, `data-src`), `source`, `video`/`audio`/`track`, `embed`, `object`/`param`,
  `applet`, `iframe`/`frame`, `script`, `link` (style, ikony, preload), `form[action]` (opcjonalnie), `input[type=image]`,
  `background=`, `meta refresh`, `og:image`/`twitter:image`, `cite`, SVG `image`/`use`, `<base href>`.
- **CSS**: `url(...)` i `@import`, zarówno z plików `.css`, jak i z `<style>` oraz atrybutów `style`.
- **Protokoły**: HTTP/HTTPS (HEAD z awaryjnym przejściem na GET), `file://` i ścieżki lokalne, FTP (uwierzytelnianie, `SIZE`/`CWD`),
  `mailto:` (składnia).
- **Przekierowania**: pełny łańcuch z kodami statusu, wykrywanie pętli, konfigurowalny limit, opcja „przekierowania są błędami”.
- **Kotwice `#fragment`**: sprawdzane w przeszukanych stronach (`id` i `name`).
- **Pliki-sieroty**: pliki w katalogu witryny, na które nie wskazuje żaden link.
- **Niezgodności wielkości liter** w ścieżkach lokalnych (działa w systemach Windows/macOS, nie działa w Linuksie).
- **robots.txt** (grupy, `Allow`/`Disallow` z `*` i `$`, `Crawl-delay`) oraz zasilanie adresami z **sitemap.xml**.
- **Obserwacje**: zduplikowane/brakujące tytuły, wolne odpowiedzi, statystyki według typu MIME.
- Kodowania znaków (nagłówek, BOM, `<meta charset>`) — w tym stare strony w Windows-1250.

## Główne opcje

Równoległe wątki i limit na host, limit czasu, ponowne próby (z uwzględnieniem `Retry-After`), maksymalna głębokość, limit adresów URL,
linki zewnętrzne tak/nie, „pozostań w katalogu”, wykluczanie / nie podążaj / tylko te (wyrażenia regularne), dodatkowe hosty wewnętrzne,
kody HTTP traktowane jako poprawne (np. 999), User-Agent, serwer proxy (HTTP/SOCKS), uwierzytelnianie Basic (tylko hosty wewnętrzne),
nagłówki i ciasteczka, nieprawidłowe certyfikaty, opóźnienie między żądaniami.

`--honor-nofollow` — linki oznaczone `rel="nofollow"` są nadal sprawdzane (status HTTP), ale strona docelowa nie jest przeszukiwana pod kątem dalszych linków; domyślnie wyłączone. Z `--report-rel` tokeny `rel` każdego linku (bez rozróżniania wielkości liter, unikalne) są także raportowane w JSON (`rel`), CSV/TSV (kolumna `Rel`) oraz obok uszkodzonych linków w raporcie tekstowym; bez tej opcji dane wyjściowe są dokładnie takie jak w wersji v1.1.0.

`--check-schemes` — sprawdza składnię adresów `tel:`, `geo:` i `data:` (RFC 3966, RFC 5870, RFC 2397 z tolerancją base64 według Fetch); nie jest wykonywane żadne żądanie sieciowe. Nieprawidłowe są zgłaszane jako „Nieprawidłowy URL” wraz z przyczyną; adresy `data:` większe niż 1 MiB są zgłaszane jako niezweryfikowane. Domyślnie wyłączone (te schematy są po cichu pomijane).

`--check-link-names` — oblicza dostępną nazwę każdego `<a href>` (aria-labelledby, aria-label, zawartość łącznie z `alt` obrazu, następnie `title`; ukryta zawartość jest pomijana) i zgłasza linki bez nazwy lub z samą interpunkcją (WCAG 2.4.4 / 4.1.2) w raportach tekstowym i JSON (`a11y`). `--check-ambiguous-names` dodaje informacyjną uwagę, gdy identyczne nazwy (bez rozróżniania wielkości liter) wskazują na różne adresy na jednej stronie. Obie opcje są domyślnie wyłączone.

`--check-link-header` — odczytuje pola nagłówka HTTP `Link` (RFC 8288) przeszukanych stron i sprawdza każdy zadeklarowany cel jak każdy inny link (źródło = żądana strona, wyświetlane jako „Link header: …”; tokeny `rel` są zachowywane). Nieprawidłowo sformułowane wartości są pomijane z ostrzeżeniem (raporty tekstowy/JSON, `warnings`); z jednej odpowiedzi odczytywanych jest najwyżej 100 linków. Domyślnie wyłączone.

`--check-seo-links` — sprawdza `rel="canonical"` (uszkodzony cel, przekierowany cel zgłaszany osobno, kilka różnych adresów canonical na jednej stronie; canonical wskazujący na samą stronę jest prawidłowy, odczytywany także z nagłówka `Link` przy `--check-link-header`) oraz wartości `hreflang` w `link rel=alternate` / `a` (tylko składnia BCP 47, bez rejestru IANA; `x-default` jest wymieniany jako konwencja zewnętrzna, a nie jako błąd). Wyniki znajdują się w raportach tekstowym i JSON (`seo`). Domyślnie wyłączone.

`--check-mixed-content` — na stronach `https:` zgłasza podzasoby ładowane przez `http:` (mixed content): obrazy, dźwięk i wideo są „opcjonalnie blokowalne”; skrypty, arkusze stylów, preloady, iframe’y, obiekty, czcionki, CSS `@import` i akcje formularzy są „blokowalne”. Zwykłe linki nawigacyjne nie są podzasobami; `localhost`, `127.0.0.0/8` i `[::1]` nigdy nie są zgłaszane; nagłówek `Content-Security-Policy: upgrade-insecure-requests` dodaje uwagę zamiast anulować ustalenie; podzasób `https:`, który przekierowuje na `http:`, jest również zgłaszany. Wyniki znajdują się w raportach tekstowym i JSON (`mixed`). Domyślnie wyłączone.

`--check-feeds` — odczytuje kanały RSS 2.0 i Atom 1.0 znalezione przez `<link rel="alternate" type="application/rss+xml|application/atom+xml">` (lub dowolną odpowiedź XML podczas przeszukiwania) i sprawdza zawarte w nich linki: channel/item `link`, `comments`, `enclosure@url`, `source@url`, image `url`/`link`, stały `guid`, Atom `link@href` (brak `rel` = alternate), `content@src` oraz linki w opisach HTML w postaci zapisanej znakami ucieczki/CDATA i w treści Atom `html`/`xhtml`. Adresy względne są rozwiązywane według `xml:base`, a następnie według adresu kanału. Nieprawidłowy XML lub dokument niebędący kanałem skutkuje ostrzeżeniem i brakiem linków. Domyślnie wyłączone.

`--check-sri` — weryfikuje atrybut `integrity` elementów `<script src>` i `<link rel=stylesheet|preload|modulepreload>`: składnię (standardowy base64, prawidłowa długość skrótu), rozpoznane algorytmy (sha256/384/512 — rozstrzyga najsilniejszy z obecnych, dowolna z jego wartości może pasować), skrót SHA-2 pobranych bajtów oraz CORS dla zasobów z innego źródła (atrybut `crossorigin` oraz pasujący `Access-Control-Allow-Origin`). Werdykty: zgodny / niezgodny / nieprawidłowa składnia / brak rozpoznanego algorytmu / brak CORS / niezweryfikowany; `integrity` na innych elementach jest odnotowywane jako niemające zastosowania. Zasoby są pobierane w całości (GET) tylko wtedy, gdy link wymaga sprawdzenia. Wyniki znajdują się w raportach tekstowym i JSON (`sri`). Domyślnie wyłączone.

`--check-cert-expiry` / `--cert-warn-days N` (domyślnie 14) — odczytuje certyfikat TLS końcowy (leaf), który każdy host:port `https` przedstawia podczas sprawdzania, i zgłasza, raz na host:port wraz z liczbą sprawdzonych tam linków: wygasły, jeszcze nieważny, wygasa za N dni (próg; `0` = tylko wygasłe), nieczytelny lub nazwa, która nie pasuje do żadnego wpisu SAN. Działa także z `--insecure`. Serwer proxy przechwytujący TLS pokazuje własny certyfikat; nieprawidłowego zegara systemowego nie da się wykryć. Wyniki znajdują się w raportach tekstowym i JSON (`certs`). Domyślnie wyłączone.

## Darmowe, etyczne serwery proxy

Wybierz gotowy profil za pomocą `--proxy-preset tor|tor-browser|warp` (lista: `--list-proxy-presets`) lub w GUI w pozycji „Darmowy etyczny proxy…”. Wszystkie profile to lokalne punkty końcowe SOCKS5 (`socks5h://127.0.0.1:…`), więc nazwy są rozwiązywane przez serwer proxy, a nie przez Twój system. Tor (wolontariacki, niedochodowy, o otwartym kodzie źródłowym) jest zalecanym wyborem; sprawdzanie jest ograniczone do 4 wątków i 2 połączeń na serwer, a niektóre witryny blokują węzły wyjściowe Tora, więc należy spodziewać się fałszywych „uszkodzonych linków”. Cloudflare WARP jest darmowy, ale to usługa komercyjna z klientem o zamkniętym kodzie źródłowym. Listy otwartych publicznych serwerów proxy celowo nie zostały uwzględnione: są często przejęte lub przechwytują ruch. Własny serwer proxy nadal możesz podać przez `--proxy`.

## Raporty

Samodzielny HTML (otwiera się wszędzie), CSV, TSV, JSON, tekst, sitemap.xml, drzewo witryny, sesja `.veriga`.
**Ponowne sprawdzenie uszkodzonych linków** z zapisanej sesji (`--recheck`, przycisk w GUI/wersji webowej).

**Adresy-aliasy** (`--report-aliases`): różne zapisy tego samego adresu (wielkość liter w hoście, domyślny port, niepotrzebnie zakodowane procentowo znaki, segmenty z kropkami) są wypisywane jako informacyjne grupy w raportach tekstowym i JSON (`aliases`); wielkość liter w ścieżce/zapytaniu, kolejność parametrów, końcowy ukośnik i `www.` nigdy nie są grupowane. Śledzenie ma limit pamięci (100 000 adresów, 10 zapisów na adres, 20 stron na zapis). `--canonical-urls` dodatkowo scala takie zapisy w jedno sprawdzenie (i raportuje znormalizowany adres); domyślnie adresy URL są sprawdzane i raportowane dokładnie tak, jak zapisano, jak w wersji v1.1.0. Inne przełączniki domyślnie wyłączone: `--xml-encoding` (uwzględnia `<?xml encoding=…?>`, gdy nie podano nagłówka ani meta charset).

**SARIF 2.1.0** (`-o report.sarif`): uszkodzone linki stają się `error`, przekierowania / 401-403 / wolne odpowiedzi `warning`, pominięte lub osierocone elementy `note`; dobre linki nie są emitowane. Lokalizacją jest strona (lub plik) zawierająca link, jako URI; `region.startLine` jest zapisywany tylko wtedy, gdy znany jest wiersz (wyniki przeszukiwania obecnie nie zawierają wiersza, więc jest pomijany). Wynik jest deterministyczny i zapisywany atomowo.

**JUnit XML** (`-o report.junit`): jeden `testsuite` na stronę źródłową, jeden `testcase` na sprawdzony link (`name` = cel, `classname` = strona źródłowa). Uszkodzone linki to `failure`; przekroczenia czasu / brak połączenia to `error`; elementy pominięte lub tylko do przeglądu to `skipped`; niedozwolone znaki XML 1.0 zamieniane są na U+FFFD. Pliki-sieroty nie są linkami i są pomijane.

## CLI

```bash
veriga https://example.com -o report.html -o broken.csv --only-broken
veriga ./site --orphans ./site --fragments -o report.html          # local folder + orphans
veriga https://example.com --sitemap --stay-in-dir -d 4 -t 50
veriga --recheck session.veriga -o report.html                      # broken links only
veriga https://example.com --ignore-status 999 --exclude '/logout' -o s.veriga
```

Kod wyjścia `2`, jeśli znaleziono uszkodzone linki (przydatne w CI); `--no-fail` to wyłącza. `veriga --help` wyświetla wszystko. Kod wyjścia `3`, jeśli uruchomienie zostało anulowane lub obcięte przez `--max-urls` / `--max-per-pattern` (pułapki dla robotów, domyślnie 5000 stron na szablon ścieżki); `3` ma pierwszeństwo przed `2`. `veriga check URL` jest równoważne `veriga URL`.

## Budowanie

```bash
cargo build --release                 # veriga + veriga-gui
cargo build --release -p veriga-cli   # CLI only
cargo test --workspace
```

Przepływ pracy `.github/workflows/build.yml` tworzy archiwa dla: Windows x64/ARM64, macOS Intel/Apple Silicon,
Linux x64/ARM64 (glibc, z GUI), Linux x64/ARM64 dla starszych dystrybucji (`-glibc2.17`: CentOS/RHEL 7+, Debian 8+, Ubuntu 14.04+, z GUI) oraz Linux x64/ARM64 (musl, statyczne CLI). `Dockerfile` buduje minimalny obraz z CLI.

## Samouczki wideo

Dziesięć krótkich samouczków, nagranych na prawdziwej aplikacji, z napisami w 8 językach (ro, en, fr, it, es, pt, de, hu): pierwsze skanowanie, filtry, szczegóły linku, opcje, eksport, Guardian (poprawki; domeny, mapa, trendy), wiersz poleceń, wersja HTML i wersja przenośna. Obejrzyj je na https://veriga.chiuta.ro/#tutoriale lub pobierz pliki z `assets/tutorials/`: każdy `.mp4` zawiera wszystkie 8 ścieżek napisów, a pliki `.vtt` znajdują się obok. Bez dźwięku; wyjaśnienia są w napisach.

## Wersja przenośna (PortableApps.com)

VERIGA jest też dostarczana jako pakiet **PortableApps.com Format 3.9**, `VERIGAPortable_<version>_Multilingual.zip` (zasoby wydania). Rozpakuj go w dowolnym miejscu (pamięć USB, folder synchronizowany) i uruchom `VERIGAPortable.exe`.

- Wszystko, co tworzy aplikacja, pozostaje w `Data\` (stan Guardiana w `Data\.veriga`); nic nie jest zapisywane w rejestrze ani w `%APPDATA%`. Usunięcie `Data\` jest bezpieczne: folder zostanie utworzony ponownie.
- Program uruchamiający wybiera kompilację x64 lub ARM64 według natywnej architektury; `VERIGAPortable.exe session.veriga` otwiera zapisaną sesję (skojarzenie plików `.veriga`).
- CLI to `App\VERIGA\veriga.exe`. Układ katalogów jest sprawdzany w CI za pomocą `portableapps/validate.py`; kod źródłowy programu uruchamiającego to `crates/veriga-launcher`.
- Oficjalny instalator `.paf.exe` jest budowany za pomocą PortableApps.com Installer (narzędzia dla Windows); folder ma już wymagany układ.

## Pakowanie dla urządzeń mobilnych i serwerów

PWA (instalowalna, offline): <https://veriga.chiuta.ro/app/> · Termux: `packaging/termux/install.sh` · Docker: `docker run --rm ghcr.io/chiuta/veriga check https://example.org` · timer systemd, `.deb`/`.rpm`, Kubernetes CronJob i pakiet **YunoHost**: zob. [`packaging/`](packaging/README.md). Natywny plik APK dla Androida nie jest udostępniany.

## Edycja HTML w jednym pliku

`web/veriga.html` działa w 100% w przeglądarce, bez serwera:

- **Folder lokalny** (przeciągnij folder witryny lub „Wybierz folder”): pełne sprawdzenie linków wewnętrznych, CSS, kotwic, plików-sierot,
  niezgodności wielkości liter, zduplikowanych tytułów. Nie ma tu żadnego ograniczenia przeglądarki.
- **Witryna online**: przeglądarka nie może odczytać statusu HTTP innych domen (CORS). Pełne wyniki, gdy plik jest otwierany z
  tej samej witryny lub przez własny serwer proxy CORS (szablon `https://proxy/?u={url}`). W przeciwnym razie linki zewnętrzne są oznaczane
  jako *niemożliwe do zweryfikowania*, jeśli serwer odpowiada, lub *brak połączenia*, jeśli nie odpowiada — nigdy fałszywe „OK”.
- **Lista adresów URL / wklejony HTML**.
- Nie sprawdza FTP i nie odczytuje robots.txt (ograniczenia przeglądarki). Do tego użyj CLI/GUI.

## Guardian — naprawa, historia, zgodność

VERIGA zawiera także funkcje „strażnika linków” (zainspirowane wtyczką WordPress *Trade-Free Link Guardian*), ale jako niezależne narzędzie działające na **plikach**: HTML, Markdown, eksport WordPress (WXR `.xml`, wraz z menu) i mapy witryn.

* **Deterministyczne naprawy, weryfikowane na żywo** — `scheme_typo` (`htp://`, `https//`), `unmangle` (podwojony schemat, `%20`, końcowa interpunkcja), `missing_scheme` (`www.…`), `tracking` (`utm_*`, `fbclid`, `gclid`…), `protocol` (http→https), `www` (spójność), `redirect` (tylko 301/308). Naprawa jest stosowana automatycznie **tylko wtedy, gdy nowy adres odpowiedział pomyślnie**; bez weryfikacji pozostaje „propozycją”.
* **Naprawy ręczne** — zastąpienie adresu URL, „usunięcie linku” (zachowuje tekst), wyszukiwanie w Wayback Machine (na życzenie, nigdy wywoływane automatycznie).
* **Bezpieczeństwo** — kopia zapasowa na każde uruchomienie, dziennik zmian, indywidualne lub dla całego uruchomienia **cofanie** (bajt w bajt, wraz z `&amp;`); zapisywane są tylko bajty w danym zakresie.
* **401/403 = „warto przyjrzeć się ponownie”**, a nie uszkodzony link (opcja, domyślnie włączona).
* **Widoki i raporty** — domeny, mapa kondycji na stronę, widok „książkowy”, przekierowania (stałe/tymczasowe), dryf treści (tytuł/H1 w porównaniu z poprzednim uruchomieniem), nowe/rozwiązane, trendy z historii, okresowy **raport zgodności**, plakietka wpływu (w menu lub na ≥ 3 stronach). Eksporty CSV neutralizują komórki z formułami.
* **Błędy 404 z logów dostępu** (Apache/nginx), z sugestiami przekierowań i eksportem `.htaccess`.
* **Harmonogram** — `veriga wizard` (4 kroki) zapisuje `veriga-guardian.json`; `veriga watch --config … [--once]` działa okresowo (lub z cron/Harmonogramu zadań), przechowuje historię, automatycznie naprawia wybrane reguły i powiadamia przez webhook lub `sendmail`.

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

GUI: przycisk **🛡 Guardian**. Edycja HTML: sekcja **Guardian** (zmiany są wprowadzane w pamięci; pliki pobierasz lub zapisujesz do folderu tam, gdzie przeglądarka na to pozwala; weryfikacja na żywo jest ograniczona przez CORS).

**Czego nie da się odtworzyć z wtyczki WordPress:** wyszukiwania `old slug` w bazie danych, haka zapisu edytora, WP-Cron, multisite i `wp_mail`. W ich miejsce: import WXR, pliki na dysku, `watch`/cron oraz `sendmail`/webhook. Listę funkcji odtworzono na podstawie publicznego opisu i wcześniejszych rozmów, a nie z kodu źródłowego wtyczki.

Wesprzyj projekt: https://www.buymeacoffee.com/echo.of.the.strings

## Znane ograniczenia

- **Ochrona sieci:** sprawdzenie adresów prywatnych rozwiązuje nazwę hosta, a następnie klient HTTP rozwiązuje ją ponownie (istnieje okno dla DNS rebinding); uruchamiaj VERIGA na niezaufanych witrynach z sieci, która nie ma dostępu do zakresów prywatnych.
- **`veriga watch`** domyślnie odczytuje `./veriga-guardian.json` z bieżącego katalogu, a ten plik może wskazywać polecenie `sendmail` i źródła do przepisania: nie uruchamiaj go w katalogu, któremu nie ufasz.
- Nie wysyła raportów pocztą e-mail (SMTP) i nie wykrywa plików-sierot przez FTP — tylko w katalogu lokalnym.
- Skompresowane mapy witryn `.xml.gz` są odczytywane (gzip jest wykrywany po pierwszych bajtach, a nie po rozszerzeniu); rozmiar po dekompresji jest ograniczony do 50 MB, a mapa witryny jest odczytywana do pierwszych 50 000 adresów URL.
- Strony, które budują linki za pomocą JavaScriptu, nie są renderowane (brak silnika przeglądarki); analizowany jest dostarczony kod HTML.
- Interfejs graficzny był testowany wyłącznie na wyświetlaczu wirtualnym (Linux/X11): przeszukiwanie, filtry, panel szczegółów i Guardian. Kompilacje dla Windows i macOS są tworzone w CI, ale nie były testowane interaktywnie.

## O etykiecie „clean-room”

VERIGA jest **niezależną implementacją**, a nie udokumentowaną implementacją typu clean-room. Nie zastosowano formalnej procedury clean-room z dwoma zespołami (oddzielne zespoły analizy i
implementacji, recenzowane specyfikacje), a historia repozytorium zaczyna się od jednego dużego commita. Kod napisano na podstawie
ogólnego zachowania programów do sprawdzania linków oraz publicznych specyfikacji (HTML, CSS, HTTP, robots.txt/RFC 9309, FTP, sitemaps.org). Że nie użyto kodu ani pliku wykonywalnego żadnego innego programu do sprawdzania linków, to deklaracja autora; nie jest to udowodnione. Sesje programistyczne zostały zrecenzowane tylko częściowo, a braku takiego użycia w częściach niezrecenzowanych nie da się wykazać. Rejestr pochodzenia i jego otwarte kwestie znajdują się w
[docs/clean-room/PROVENANCE.md](docs/clean-room/PROVENANCE.md).

Licencja: MIT.


## Bezpieczeństwo i model zagrożeń

VERIGA przetwarza niezaufane treści (strony internetowe, wyeksportowane pliki, pliki konfiguracyjne). Domyślne środki:

- **Anti-SSRF:** cele prywatne/lokalne (127.0.0.0/8, RFC1918, link-local, `localhost`, `.local`, IPv6 ULA) są blokowane, także po przekierowaniu. Jawna rezygnacja: `--allow-private` (CLI) / pole wyboru w GUI. *Ograniczenie:* DNS rebinding między sprawdzeniem a połączeniem nie jest w pełni zamknięty.
- **Nagłówki wrażliwe** (`Authorization`, `Cookie`, klucze API) są wysyłane tylko do źródła wewnętrznego, nigdy do innych hostów ani po zewnętrznym przekierowaniu.
- **Filtr wstrzyknięć dla napraw:** nowy adres URL (np. wrogi `Location`) zawierający cudzysłowy, `<`, `>`, spacje, odwrotne apostrofy, ukośniki odwrotne lub nawiasy w Markdown jest odrzucany (`unsafe_url_for` / `gUnsafeUrl`).
- **Bezpieczne zapisy:** unikalna kopia zapasowa, zapisy atomowe, blokowanie kooperacyjne, ponowne sprawdzenie zawartości przed zastosowaniem (TOCTOU), zachowanie uprawnień/dowiązań symbolicznych; nieaktualne propozycje są odrzucane, a nie stosowane w złych miejscach.
- **Eksport CSV** zabezpieczony przed formułami (`=`, `+`, `-`, `@`).
- **Powiadomienia:** `sendmail` musi być ścieżką bezwzględną; nie używaj plików konfiguracyjnych z niezaufanych źródeł (mogłyby wywołać uruchomienie wybranego pliku binarnego).
- **Znane ograniczenia:** HTML zapisany znakami ucieczki w WXR nie jest skanowany (wyniki fałszywie negatywne); edycja webowa jest ograniczona przez CORS; `lint` kończy działanie z kodem 2, gdy ma ustalenia.

## Standardy i zgodność (sprawdzono 29.10.2026)

| Obszar | Stan |
|---|---|
| Rust | edycja **2024**, MSRV **1.88** (rdzeń + CLI; ich zależności deklarują najwyżej 1.88), GUI **1.95** (egui 0.37); `cargo clippy -- -D warnings` i `cargo fmt --check` bez uwag; `--locked` w CI |
| Zależności | reqwest 0.13 (rustls + weryfikator platformy, HTTP/2, gzip/brotli/zstd), scraper 0.29, jiff 1.0, eframe/egui 0.37, rfd 0.17; `cargo audit` 0 podatności; `cargo deny` (advisories, licenses, sources, bans) |
| robots.txt | **RFC 9309**: scalone grupy, dokładne dopasowanie tokenu produktu, normalizacja procentowa/UTF-8, `*` i `$`, wygrywa najdłuższa reguła (Allow przy remisie), limit 500 KiB, 4xx ⇒ dozwolone, 5xx/błąd sieci ⇒ niedostępne, sprawdzanie jest kontynuowane (martwa witryna jest pokazywana jako uszkodzona, a nie „0 uszkodzonych”); strona startowa nigdy nie jest blokowana przez robots.txt |
| HTTP | RFC 9110: `Retry-After` (sekundy/data) przy 429/503, przekierowania 301/302/303/307/308, względny `Location`, `HEAD` z awaryjnym przejściem na `GET` |
| URL | WHATWG URL / IDNA (UTS 46) przez crate `url` (z `idna`) |
| Sitemap | sitemaps.org 0.9 (indeks + urlset) |
| Web (veriga.html) | **WCAG 2.2 AA** (axe-core 4.14: 0 naruszeń, motyw jasny/ciemny), zakładki WAI-ARIA APG z obsługą klawiatury, `prefers-reduced-motion`, `forced-colors`, cele ≥ 24 px, regiony `status`/`progressbar`; **CSP** z haszami (bez `unsafe-inline` dla skryptów), `referrer: no-referrer`; wyeksportowane raporty mają własne CSP |
| Łańcuch dostaw | `LICENSE` (MIT), `SECURITY.md`, `deny.toml`, Dependabot, wydania z sumami SHA-256 i poświadczeniem pochodzenia (Sigstore/SLSA), brak akcji firm trzecich w publikowaniu |

Testy webowe: `cd web/tests && npm install && npx playwright install chromium && npm test`. Po każdej zmianie `veriga.html`: `python3 web/stamp-csp.py web/veriga.html`.
