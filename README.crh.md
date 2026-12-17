# VERIGA — bağlantı teşkerüvçisi (musteqil icra)

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · **Qırımtatarca** · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Celayüv:** https://veriga.chiuta.ro/#descarca · https://github.com/chiuta/VERIGA/releases/tag/v1.5.1

Nusha: 1.5.1 · Soñki yañartma: 2026-11-22 · Taqdimat saytı: https://veriga.chiuta.ro

Windows, macOS ve Linux (x86-64 ve ARM64) içün 64 bitlik Rust ilovesi; bir veb-saytnı
yaki mahalliy bir klasörni gezip, onıñ bağlantılarını teşkerir. Ortaq bir netice modelini paylaşqan üç şekilde keler:

| Şekil | Neredir | Ne yapa |
|---|---|---|
| `veriga` (CLI) | terminal, CI, konteynerler (statik musl ikilik faylı) | tam teşkerüv, raporlar, çıqış kodu |
| `veriga-gui` | yerli masaüstü (egui) | tizilebilgen/süzülebilgen cedvel, tafsilât paneli, toqtatuv/toqtav, ihraç |
| `web/veriga.html` | her angi bir brauzer, bir fayl, oflayn | mahalliy klasör tahlili, onlayn sayt (CORS çeklerinde), URL cedveli |

Seanslar (`.veriga`, JSON) üç şekil arasında deñiştirilebilir.

## Ne teşkerile

- **HTML bağlantıları**: `a`, `area`, `img` (+`srcset`, `data-src`), `source`, `video`/`audio`/`track`, `embed`, `object`/`param`,
  `applet`, `iframe`/`frame`, `script`, `link` (stiller, simgeler, preload), `form[action]` (ihtiyariy), `input[type=image]`,
  `background=`, `meta refresh`, `og:image`/`twitter:image`, `cite`, SVG `image`/`use`, `<base href>`.
- **CSS**: `url(...)` ve `@import`, `.css` fayllarından da, `<style>` ve `style` atributlarından da.
- **Protokollar**: HTTP/HTTPS (HEAD, GET'ke qaytuv ile), `file://` ve mahalliy yollar, FTP (tasdiqlav, `SIZE`/`CWD`),
  `mailto:` (sintaksis).
- **Yönelmeler**: vaziyet kodları ile tam zincir, döñgü añlav, sazlanabilir çek, "yönelmeler hatadır" tercihi.
- **`#fragment` lenger**: gezilgen sayfalarda teşkerile (`id` ve `name`).
- **Yetim fayllar**: sayt qatalogındaki, eşbir bağlantı kösterilmegen fayllar.
- Mahalliy yollarda **büyük-kiçik arıf uyuşmazlıqları** (Windows/macOS'ta çalışa, Linux'ta bozula).
- **robots.txt** (toparlar, `*` ve `$` ile `Allow`/`Disallow`, `Crawl-delay`) ve **sitemap.xml** ile başlanğıç tolduruv.
- **Közetüvler**: tekrarlanğan/yoq başlıqlar, yavaş cevaplar, MIME türü boyunca istatistika.
- Arıf kodlamaları (başlıq, BOM, `<meta charset>`) — eski Windows-1250 sayfaları da dahil.

## Esas tercihler

Aynı vaqıtta çalışqan ipler ve ev sahibi başına çek, vaqıt çegi, tekrar denemeler (`Retry-After`ni ihmal etip), azamiy derinlik, URL çegi,
tış bağlantılar bar/yoq, "qatalogta qal", çıqar / ardından barma / yalıñız bular (muntazam ifadeler), qoşma ich ev sahipleri,
daa yahşı sayılğan HTTP kodları (meselâ 999), User-Agent, proksi (HTTP/SOCKS), Basic tasdiqlav (yalıñız ich ev sahipleri içün),
başlıqlar ve cookie'ler, yaramaz şahadetnameler, istekler arasında keçiktirüv.

`--honor-nofollow` — `rel="nofollow"` ile işaretlengen bağlantılar yine teşkerile (HTTP vaziyeti), amma maqsat sayfa kelecek bağlantılar içün gezilmey; kendiliginden — qapalı. `--report-rel` ile her bağlantınıñ `rel` belgileri (büyük-kiçik arıfke baqmadan, tekrarsız) JSON'da (`rel`), CSV/TSV'de (`Rel` sütunı) ve metin raportında bozuq bağlantılarnıñ yanında da bildirile; onsuz bu çıqışlar v1.1.0'daki kibi tam şekilde qala.

`--check-schemes` — `tel:`, `geo:` ve `data:` adreslerniñ sintaksisini teşkerir (RFC 3966, RFC 5870, RFC 2397, Fetch base64 müsamaası ile); eşbir şebeke isteği yapılmay. Yaramazları sebep ile birlikte "Yaramaz URL" olaraq bildirile; 1 MiB'den büyük `data:` adresleri teşkerilmegen olaraq bildirile. Kendiliginden — qapalı (bu şemalar sessizce ihmal etilmey).

`--check-link-names` — her `<a href>` içün qullanılışlı adnı esaplay (aria-labelledby, aria-label, `alt` resim metni dahil mündericesi, soñra `title`; yaşırılğan münderice ihmal etilmey) ve adsız yaki yalıñız noqtalama işaretli bağlantılarnı (WCAG 2.4.4 / 4.1.2) metin ve JSON raportlarında (`a11y`) bildirir. `--check-ambiguous-names` bir sayfada aynı adlar (büyük-kiçik arıfke baqmadan) farqlı adreslerge kösterse, malümat beyanı qoşa. İkisi de kendiliginden — qapalı.

`--check-link-header` — gezilgen sayfalarnıñ HTTP `Link` başlıq saalarını (RFC 8288) oqup, bildirilgen her maqsadnı başqa her bağlantı kibi teşkerir (menba = soralğan sayfa, "Link header: …" olaraq kösterile; `rel` belgileri saqlana). Yaramaz deñerler tenbi ile atlana (metin/JSON raportları, `warnings`); bir cevaptan en çoq 100 bağlantı oqula. Kendiliginden — qapalı.

`--check-seo-links` — `rel="canonical"`ni (bozuq maqsat, yönelgen maqsat ayrıca bildirile, bir sayfada birkaç farqlı canonical; sayfanıñ özüne kösterken canonical yaramaz degil, `--check-link-header` ile `Link` başlığından da oqula) ve `link rel=alternate` / `a` üzerindeki `hreflang` deñerlerini (yalıñız BCP 47 sintaksisi, IANA reyestri yoq; `x-default` hata degil, tış rasm olaraq saralana) teşkerir. Bulğular metin ve JSON raportlarında (`seo`). Kendiliginden — qapalı.

`--check-mixed-content` — `https:` sayfalarında `http:` üzerinden yüklengen alt resurslarnı (qarışıq münderice) bildirir: resimler, audio ve video "ihtiyariy ençelenebilir"; skriptler, stil cedvelleri, preload'lar, iframe'ler, obyektler, şriftler, CSS `@import` ve forma areketleri "ençelenebilir". Adiy yolbaşçı bağlantılar alt resurs degil; `localhost`, `127.0.0.0/8` ve `[::1]` asla bildirilmey; `Content-Security-Policy: upgrade-insecure-requests` başlığı bulğunı ilğa etmek yerine not qoşa; `http:`ge yönelgen `https:` alt resurs da bildirile. Neticeler metin ve JSON raportlarında (`mixed`). Kendiliginden — qapalı.

`--check-feeds` — `<link rel="alternate" type="application/rss+xml|application/atom+xml">` vastasınen tapılğan (yaki gezgende her angi bir XML cevabı) RSS 2.0 ve Atom 1.0 lentalarını oqup, olarnıñ içindeki bağlantılarnı teşkerir: channel/item `link`, `comments`, `enclosure@url`, `source@url`, image `url`/`link`, daimiy `guid`, Atom `link@href` (`rel` yoqsa = alternate), `content@src` ve ekran qılınğan/CDATA HTML tarifleri ile Atom `html`/`xhtml` mündericesindeki bağlantılar. Nisbiy adreslerni `xml:base`, soñra lentanıñ adresi belgiley. Bozuq XML yaki lenta olmağan vesiqa tenbi beredi ve bağlantı bermey. Kendiliginden — qapalı.

`--check-sri` — `<script src>` ve `<link rel=stylesheet|preload|modulepreload>`niñ `integrity` atributını teşkerir: sintaksis (standart base64, doğru digest uzunlığı), tanılğan algoritmler (sha256/384/512 — bar olğanlarnıñ eñ küçlüsi qarar bere, onıñ deñerlerinden herhangisi uyuşabilir), yüklengen baytlarnıñ SHA-2 digest'i ve tış menbalı resurslar içün CORS (`crossorigin` atributı ve uyğun `Access-Control-Allow-Origin`). Qararlar: uyuşa / uyuşmay / yaramaz sintaksis / tanılğan algoritm yoq / CORS yoq / teşkerilmedi; başqa elementlerdeki `integrity` tatbiq etilmegen olaraq qayd etile. Resurslar yalıñız bağlantı teşkerüv talap etkende tolu (GET) yüklene. Neticeler metin ve JSON raportlarında (`sri`). Kendiliginden — qapalı.

`--check-cert-expiry` / `--cert-warn-days N` (kendiliginden 14) — her `https` host:port teşkerüv sırasında kösterken yapraq TLS şahadetnamesini oqup, her host:port içün bir kere, orada teşkerilgen bağlantılar sayısı ile bildirir: vaqtı keçken, daa yaramaz, N künden soñ bite (eşik; `0` = yalıñız vaqtı keçkenler), oqulmay yaki ad SAN yazmalarınıñ eşbirine uyuşmay. `--insecure` ile de çalışa. TLS'ni tutqan proksi öz şahadetnamesini kösterir; yañlış sistema saatı añlanamaz. Neticeler metin ve JSON raportlarında (`certs`). Kendiliginden — qapalı.

## Bedava, ahlâqiy proksiler

`--proxy-preset tor|tor-browser|warp` ile hazır sazlama saylañız (cedvel: `--list-proxy-presets`) yaki GUI'de "Bedava ahlâqiy proksi…" bölüginde. Barı hazır sazlamalar mahalliy SOCKS5 soñ noqtalarıdır (`socks5h://127.0.0.1:…`), onıñ içün adlarnı sizniñ sistemañız degil, proksi çezä. Tor (könüllü, qazançsız, açıq kodlı) tavsiye etilgen saylavdır; teşkerüv her server içün 4 ip ve 2 bağlantı ile çeklengen ve bazı saytlar Tor çıqış noqtalarını ençeley, onıñ içün yañlış "bozuq bağlantılar" beklenñiz. Cloudflare WARP bedava, amma qapalı kodlı müşterili ticaret hızmetidir. Açıq ğumumiy proksiler cedvelleri qastan qoşulmağan: olar çoq vaqıt ğalat yolğa tüşken yaki trafikni tutqan olalar. Öz proksiñiz yine `--proxy` ile mevcuttır.

## Raportlar

Müstaqil HTML (her yerde açıla), CSV, TSV, JSON, metin, sitemap.xml, sayt ağacı, `.veriga` seansı.
Saqlanğan seansten **bozuq bağlantılarnıñ tekrar teşkerüvi** (`--recheck`, GUI/veb'de bir tüymecik).

**Lâqap adresler** (`--report-aliases`): aynı adresniñ farqlı yazılışları (host arıfleri, kendiliginden port, kereksiz yüzde-kodlanğan arıfler, noqta segmentleri) metin ve JSON raportlarında (`aliases`) malümat toparları olaraq cedvelge kirsetile; yol/sorğu arıfleri, parametr tertibi, soñki egri çizgi ve `www.` asla toparlanmay. Taqip ğafıza ile çeklengen (100 000 adres, adres başına 10 yazılış, yazılış başına 20 sayfa). `--canonical-urls` bundan ğayrı bu yazılışlarnı bir teşkerüvge birleştirir (ve normallaştırılğan adresni bildirir); kendiliginden URL'ler tam yazılğanı kibi teşkerile ve bildirile, v1.1.0'daki kibi. Kendiliginden qapalı başqa añahtarlar: `--xml-encoding` (başlıq yaki meta charset berilmegende `<?xml encoding=…?>`ni ihmal et).

**SARIF 2.1.0** (`-o report.sarif`): bozuq bağlantılar `error`, yönelmeler / 401-403 / yavaş cevaplar `warning`, atlanğan yaki yetim ögeler `note` ola; sağlam bağlantılar çıqarılmay. Yer — bağlantını ihtiva etken sayfa (yaki fayl), URI olaraq; `region.startLine` yalıñız satır belli olğanda yazıla (gezüv neticeleri şimdilik satır tutmay, onıñ içün atlana). Çıqış muayyen ve atomik yazıla.

**JUnit XML** (`-o report.junit`): menba sayfa başına bir `testsuite`, teşkerilgen bağlantı başına bir `testcase` (`name` = maqsat, `classname` = menba sayfa). Bozuq bağlantılar `failure`; vaqıt aşuvı / bağlantı yoq `error`; atlanğan yaki yalıñız közden keçirüv ögeleri `skipped`; XML 1.0 içün yaramaz arıfler U+FFFD'ge çevrile. Yetim fayllar bağlantı degil ve çıqarıla.

## CLI

```bash
veriga https://example.com -o report.html -o broken.csv --only-broken
veriga ./site --orphans ./site --fragments -o report.html          # local folder + orphans
veriga https://example.com --sitemap --stay-in-dir -d 4 -t 50
veriga --recheck session.veriga -o report.html                      # broken links only
veriga https://example.com --ignore-status 999 --exclude '/logout' -o s.veriga
```

Bozuq bağlantılar tapılsa `2` çıqış kodu (CI içün faydalı); `--no-fail` onı qapatır. `veriga --help` barısını sayar. Çalışuv ilğa etilse yaki `--max-urls` / `--max-per-pattern` (gezgin tuzaqları, kendiliginden yol şablonı başına 5000 sayfa) ile kesilse `3` çıqış kodu; `3`, `2`den üstün. `veriga check URL`, `veriga URL`ge denktir.

## Quruv

```bash
cargo build --release                 # veriga + veriga-gui
cargo build --release -p veriga-cli   # CLI only
cargo test --workspace
```

`.github/workflows/build.yml` iş aqımı şularnıñ arhivlerini yaratır: Windows x64/ARM64, macOS Intel/Apple Silicon,
Linux x64/ARM64 (glibc, GUI ile), eski dağıtımlar içün Linux x64/ARM64 (`-glibc2.17`: CentOS/RHEL 7+, Debian 8+, Ubuntu 14.04+, GUI ile) ve Linux x64/ARM64 (musl, statik CLI). `Dockerfile` CLI ile eñ az obraz quracaq.

## Video dersler

Aqiqiy ilovede yazılğan, 8 tilde altyazılı on qısqa ders (ro, en, fr, it, es, pt, de, hu): ilk taramaq, süzgüçler, bağlantı tafsilâtı, tercihler, ihraç, Guardian (tüzetmeler; domenler, harita, tendensiyalar), komanda satırı, HTML neşri ve taşınabilir neşir. Olarnı https://veriga.chiuta.ro/#tutoriale adresinde baqıñız yaki fayllarnı `assets/tutorials/` içinden alıñız: her `.mp4` barı 8 altyazı izini taşıy, `.vtt` fayllarını ise yanında tapasıñız. Ses yoq; añlatmalar altyazılardadır.

## Taşınabilir neşir (PortableApps.com)

VERIGA ayrıca **PortableApps.com Format 3.9** paketi olaraq, `VERIGAPortable_<version>_Multilingual.zip` (relız resurslarında) kele. Onı her yerde açıñız (USB sürücü, sinkronizatsiyalı klasör) ve `VERIGAPortable.exe`ni başlatıñız.

- İlovenıñ yaratqan her şeyi `Data\` ichinde qala (Guardian vaziyeti `Data\.veriga` ichinde); reyestrge yaki `%APPDATA%`ge eşbir şey yazılmay. `Data\`ni silmek emniyetli: o tekrar yaratıla.
- Çalıştırıcı x64 yaki ARM64 yığımını yerli arhitekturağa köre saylay; `VERIGAPortable.exe session.veriga` saqlanğan seansnı açar (`.veriga` fayl baylaması).
- CLI — `App\VERIGA\veriga.exe`. Tertip CI'de `portableapps/validate.py` ile teşkerile; çalıştırıcınıñ menba kodu — `crates/veriga-launcher`.
- Resmiy `.paf.exe` quruçısı PortableApps.com Installer (Windows quralı) ile yasala; klasör evelden kerekli tertipte.

## Telefon ve server içün paketlev

PWA (qurulabilir, oflayn): <https://veriga.chiuta.ro/app/> · Termux: `packaging/termux/install.sh` · Docker: `docker run --rm ghcr.io/chiuta/veriga check https://example.org` · systemd taymeri, `.deb`/`.rpm`, Kubernetes CronJob ve **YunoHost** paketi: [`packaging/`](packaging/README.md)ge baqıñız. Yerli Android APK berilmey.

## Bir faylı HTML neşri

`web/veriga.html` brauzerde 100 % server olmadan çalışa:

- **Mahalliy klasör** (sayt klasörini sürükleñiz yaki "Klasör saylañız"): ich bağlantılarnıñ, CSS'niñ, lengerlerniñ, yetimlerniñ,
  büyük-kiçik arıf uyuşmazlıqlarınıñ, tekrarlanğan başlıqlarnıñ tam teşkerüvi. Bu yerde brauzer çegi yoq.
- **Onlayn sayt**: brauzer başqa domenlerniñ HTTP vaziyetini oquyalmay (CORS). Fayl
  aynı saytından yaki öz CORS proksiñiz vastasınen (`https://proxy/?u={url}` şablonı) açılğanda tolu neticeler. Aksi halde tış bağlantılar
  server cevap bergende *teşkerilmez*, bermegende *bağlantı yoq* olaraq işaretlene — asla yañlış "OK" degil.
- **URL cedveli / yapıştırılğan HTML**.
- FTP'ni teşkermey ve robots.txt'ni oqumay (brauzer çeklemeleri). Olar içün CLI/GUI qullanıñız.

## Guardian — tüzetüv, tarih, uyğunlıq

VERIGA ayrıca "bağlantı qorçısı" (link guardian; *Trade-Free Link Guardian* WordPress plaginden ilhamlanğan) imkânlarını da içine ala, amma **fayllar** üzerinde çalışqan musteqil bir qural olaraq: HTML, Markdown, WordPress ihracı (WXR `.xml`, menyular dahil) ve sayt haritaları.

* **Muayyen tüzetmeler, canlı teşkerilgen** — `scheme_typo` (`htp://`, `https//`), `unmangle` (eki qat şema, `%20`, soñki noqtalama), `missing_scheme` (`www.…`), `tracking` (`utm_*`, `fbclid`, `gclid`…), `protocol` (http→https), `www` (tutarlılıq), `redirect` (yalıñız 301/308). Tüzetmeler **yalıñız yañı URL muvaffaqiyetli cevap berse** avtomatik tatbiq etile; teşkerüvsiz "teklif" olaraq qala.
* **Qol ile tüzetmeler** — URL deñiştirüv, "bağlantını ğaybet" (metin saqlana), Wayback Machine qıdıruvı (ihtiyariy, asla avtomatik çağırılmay).
* **Emniyet** — her çalışuv içün yedek nusha, deñişiklikler jurnalı, ayrı-ayrı yaki çalışuv başına **keri qaytarmaq** (bayt-bayt, `&amp;` dahil); yalıñız aralıqtaki baytlar yazıla.
* **401/403 = "tekrar baqmağa degerli"**, bozuq bağlantı degil (tercih, kendiliginden açıq).
* **Körünişler ve raportlar** — domenler, sayfa başına sağlam haritası, "kitap" körünişi, yönelmeler (daimiy/vaqtlı), münderice deñişüvi (evelki çalışuvğa köre başlıq/H1), yañı/çezilgen, tarihten tendensiyalar, devir **uyğunlıq raportı**, tesir nişanı (menyude yaki ≥ 3 sayfada). CSV ihraçları formula hücrelerini zararsızlandıra.
* **Kirüv jurnallarından 404'ler** (Apache/nginx), yönelme teklifleri ve `.htaccess` ihracı ile.
* **Rejalaştıruv** — `veriga wizard` (4 adım) `veriga-guardian.json`nı yaza; `veriga watch --config … [--once]` devriy çalışa (yaki cron/Task Scheduler'den), tarihni saqlay, saylanğan qaideler boyunca avtomatik tüzete ve webhook yaki `sendmail` ile haber bere.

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

GUI: **🛡 Guardian** tüymecigi. HTML neşri: **Guardian** bölügi (deñişiklikler ğafızada yapıla; fayllarnı ceylersiñiz yaki brauzer izin berse bir klasörge yazasıñız; canlı teşkerüv CORS ile çeklengen).

**WordPress plaginden tekrarlanamaydıq şeyler:** `old slug` veritabanı qıdıruvı, redaktor saqlav qarmağı, WP-Cron, multisite ve `wp_mail`. Olarnıñ yerinde: WXR içe aktarma, diskteki fayllar, `watch`/cron ve `sendmail`/webhook. İmkânlar cedveli ğumumiy tarifinden ve evelki sohbetlerden tiklengen, plaginniñ menba kodundan degil.

Proyektni destekleñiz: https://www.buymeacoffee.com/echo.of.the.strings

## Belli çeklemeler

- **Şebeke qorçısı:** hususiy adres teşkerüvi hostnı çeze, soñra HTTP müşteri onı tekrar çeze (DNS rebinding peñceresi bar); VERIGA'nı ışanılmağan saytlarda hususiy aralıqlarğa çıqalmağan bir şebekeden çalıştırıñız.
- **`veriga watch`** kendiliginden cari qatalogtan `./veriga-guardian.json`nı oquy, ve o fayl bir `sendmail` komandasını ve qaytadan yazılacaq menbalarnı adlandıra bile: ona ışanmağan qatalogta çalıştırmañız.
- E-poçta (SMTP) ile raportlar yollamay ve FTP üzerinden yetimlerni añlamay — yalıñız mahalliy qatalogta.
- Sıqılğan `.xml.gz` sayt haritaları oqula (gzip genişlemeden degil, ilk baytlardan añlanıla); açılğan ölçü 50 MB ile çeklengen ve sayt haritası ilk 50 000 URL'ge qadar oqula.
- Bağlantılarnı JavaScript ile qurğan sayfalar kösterilmey (brauzer motorı yoq); berilgen HTML tahlil etile.
- Grafik fasıl yalıñız sanal ekranda (Linux/X11) sınalğan: gezüv, süzgüçler, tafsilât paneli ve Guardian. Windows ve macOS yığımları CI ile yasala, amma interaktiv sınalmağan.

## "Clean-room" etiketi aqqında

VERIGA **musteqil icra**dır, hüjjetlengen clean-room degil. Resmiy eki toparlı clean-room usulı (ayrı tahlil ve
icra topları, közden keçirilgen şartnameler) tatbiq etilmedi, ve saqlav tarihı bir büyük commit ile başlay. Kod bağlantı teşkerüvçilerniñ
ğumumiy hareketine ve ğumumiy şartnamelerge (HTML, CSS, HTTP, robots.txt/RFC 9309, FTP, sitemaps.org) köre yazılğan. Başqa bağlantı teşkerüvçiniñ kodı yaki icraiy faylı qullanılmağanı müellifniñ beyanıdır; isbatlanmağan. Ösüv seanslarınıñ yalıñız bir qısmı közden keçirilgen, ve közden keçirilmegen qısımlarda bunıñ qullanılmağanı kösterilemez. Menşe qaydı ve onıñ açıq maddeleri
[docs/clean-room/PROVENANCE.md](docs/clean-room/PROVENANCE.md) içinde.

Lisenziya: MIT.


## Emniyet ve tehdit modeli

VERIGA ışanılmağan mündericeni (veb sayfalar, ihraç etilgen fayllar, sazlama fayllar) işley. Kendiliginden çareler:

- **Anti-SSRF:** hususiy/mahalliy maqsatlar (127.0.0.0/8, RFC1918, link-local, `localhost`, `.local`, IPv6 ULA) ençelene, yönelmeden soñ da. Açıq vazgeçüv: `--allow-private` (CLI) / GUI işaretleme qutusı. *Çek:* teşkerüv ve bağlantı arasındaki DNS rebinding tamamen qapatılmağan.
- **Hassas başlıqlar** (`Authorization`, `Cookie`, API açqıçları) yalıñız ich menbağa yollana, asla başqa host'larğa yaki tış yönelmeden soñ yollanmay.
- **Tüzetmeler içün inyeksiya süzgüçi:** Markdown'da tırnaq, `<`, `>`, boşluqlar, kerü tırnaqlar, kerü egri çizgiler yaki ayraçlar ihtiva etken yañı URL (meselâ duşmanlıq `Location`) red etile (`unsafe_url_for` / `gUnsafeUrl`).
- **Emniyetli yazuvlar:** benzersiz yedek nusha, atomik yazuvlar, kooperativ qulfulav, tatbiq etmezden evel mündericeni tekrar teşkerüv (TOCTOU), ruhsatlarnı/simvolik bağlantılarnı saqlav; eskirgen teklifler yañlış yerlerde tatbiq etilmey, taşlana.
- **CSV ihracı** formulalarğa qarşı qorğalğan (`=`, `+`, `-`, `@`).
- **Haberler:** `sendmail` mutlaq yol olmalı; ışanılmağan menbalardan sazlama fayllarını qullanmañız (saylanğan ikilik faylnıñ çalıştırılmasını başlata bilirler).
- **Belli çeklemeler:** WXR'daki ekran qılınğan HTML tarama etilmey (yañlış menfiy neticeler); veb neşri CORS ile çeklengen; `lint` bulğular olğanda 2 kodu ile çıqa.

## Standartlar ve uyğunlıq (29.10.2026 teşkerilgen)

| Saha | Vaziyet |
|---|---|
| Rust | edition **2024**, MSRV **1.88** (özek + CLI; olarnıñ bağlılıqları en çoq 1.88 bildire), GUI **1.95** (egui 0.37); `cargo clippy -- -D warnings` ve `cargo fmt --check` temiz; CI'de `--locked` |
| Bağlılıqlar | reqwest 0.13 (rustls + platform verifier, HTTP/2, gzip/brotli/zstd), scraper 0.29, jiff 1.0, eframe/egui 0.37, rfd 0.17; `cargo audit` 0 zayıflıq; `cargo deny` (advisories, licenses, sources, bans) |
| robots.txt | **RFC 9309**: birleştirilgen toparlar, mahsulat belgisi üzerinde tam uyuşuv, yüzde/UTF-8 normallaştıruv, `*` ve `$`, eñ uzun qaide ğalebe çala (beraberlikte Allow), 500 KiB çek, 4xx ⇒ izinli, 5xx/şebeke ⇒ mevcut degil, teşkerüv devam ete (ölü sayt "0 bozuq" degil, bozuq olaraq kösterile); başlanğıç sayfa robots.txt ile asla ençelenmey |
| HTTP | RFC 9110: 429/503 üzerinde `Retry-After` (saniye/tarih), 301/302/303/307/308 yönelmeleri, nisbiy `Location`, `GET`ke qaytuv ile `HEAD` |
| URL | `url` crate'i (`idna` ile) vastasınen WHATWG URL / IDNA (UTS 46) |
| Sayt haritası | sitemaps.org 0.9 (index + urlset) |
| Veb (veriga.html) | **WCAG 2.2 AA** (axe-core 4.14: 0 bozuv, açıq/qara tema), klaviatura ile WAI-ARIA APG sekmeleri, `prefers-reduced-motion`, `forced-colors`, maqsatlar ≥ 24 px, `status`/`progressbar` bölgeleri; hash'li **CSP** (skriptler içün `unsafe-inline` yoq), `referrer: no-referrer`; ihraç etilgen raportlar öz CSP'sini taşıy |
| Tedarik zinciri | `LICENSE` (MIT), `SECURITY.md`, `deny.toml`, Dependabot, SHA-256 cemleri ve menşe şahadetnamesi (Sigstore/SLSA) ile relızler, neşirde üçünci taraf action'ları yoq |

Veb sınavları: `cd web/tests && npm install && npx playwright install chromium && npm test`. `veriga.html` her deñiştirilgenden soñ: `python3 web/stamp-csp.py web/veriga.html`.
