# VERIGA — bağlantı denetleyicisi (bağımsız uygulama)

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · **Türkçe** · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**İndir:** https://veriga.chiuta.ro/#descarca · https://github.com/chiuta/VERIGA/releases/tag/v1.5.1

Sürüm: 1.5.1 · Son güncelleme: 22 Kasım 2026 · Tanıtım sitesi: https://veriga.chiuta.ro

Windows, macOS ve Linux (x86-64 ve ARM64) için, bir web sitesini
veya yerel bir klasörü tarayıp bağlantılarını denetleyen 64 bit Rust uygulaması. Tek bir sonuç modelini paylaşan üç biçimde sunulur:

| Biçim | Nerede | Ne yapar |
|---|---|---|
| `veriga` (CLI) | terminal, CI, kapsayıcılar (statik musl ikili dosyası) | tam denetim, raporlar, çıkış kodu |
| `veriga-gui` | yerel masaüstü (egui) | sıralanabilir/süzülebilir tablo, ayrıntı paneli, duraklat/durdur, dışa aktarma |
| `web/veriga.html` | herhangi bir tarayıcı, tek dosya, çevrimdışı | yerel klasör analizi, çevrimiçi site (CORS sınırları içinde), URL listesi |

Oturumlar (`.veriga`, JSON) üç biçim arasında birbirinin yerine kullanılabilir.

## Neleri denetler

- **HTML bağlantıları**: `a`, `area`, `img` (+`srcset`, `data-src`), `source`, `video`/`audio`/`track`, `embed`, `object`/`param`,
  `applet`, `iframe`/`frame`, `script`, `link` (stil, simgeler, preload), `form[action]` (isteğe bağlı), `input[type=image]`,
  `background=`, `meta refresh`, `og:image`/`twitter:image`, `cite`, SVG `image`/`use`, `<base href>`.
- **CSS**: `url(...)` ve `@import`; `.css` dosyalarından ve ayrıca `<style>` ile `style` niteliklerinden.
- **Protokoller**: HTTP/HTTPS (HEAD, başarısız olursa GET'e geri dönüşle), `file://` ve yerel yollar, FTP (kimlik doğrulama, `SIZE`/`CWD`),
  `mailto:` (sözdizimi).
- **Yönlendirmeler**: durum kodlarıyla tam zincir, döngü algılama, yapılandırılabilir sınır, "yönlendirmeler hatadır" seçeneği.
- **`#fragment` çapaları**: taranan sayfalarda denetlenir (`id` ve `name`).
- **Yetim dosyalar**: site dizininde hiçbir bağlantının işaret etmediği dosyalar.
- Yerel yollarda **büyük/küçük harf uyumsuzlukları** (Windows/macOS'ta çalışır, Linux'ta bozulur).
- **robots.txt** (gruplar, `*` ve `$` ile `Allow`/`Disallow`, `Crawl-delay`) ve **sitemap.xml** ile başlangıç listesi oluşturma.
- **Gözlemler**: yinelenen/eksik başlıklar, yavaş yanıtlar, MIME türüne göre istatistikler.
- Karakter kodlamaları (başlık, BOM, `<meta charset>`) — eski Windows-1250 sayfaları dahil.

## Ana seçenekler

Eşzamanlı iş parçacıkları ve ana makine başına sınır, zaman aşımı, yeniden denemeler (`Retry-After` dikkate alınır), azami derinlik, URL sınırı,
dış bağlantılar evet/hayır, "dizinde kal", hariç tut / izleme / yalnızca bunlar (regex), ek dahili ana makineler,
Tamam sayılan HTTP kodları (örn. 999), User-Agent, vekil sunucu (HTTP/SOCKS), Basic kimlik doğrulama (yalnızca dahili ana makineler),
başlıklar ve çerezler, geçersiz sertifikalar, istekler arası gecikme.

`--honor-nofollow` — `rel="nofollow"` işaretli bağlantılar yine denetlenir (HTTP durumu) ancak hedef sayfa başka bağlantılar için taranmaz; varsayılan olarak kapalıdır. `--report-rel` ile her bağlantının `rel` belirteçleri (büyük/küçük harfe duyarsız, benzersiz) JSON'da (`rel`), CSV/TSV'de (`Rel` sütunu) ve metin raporunda bozuk bağlantıların yanında da raporlanır; bu olmadan çıktılar tam olarak v1.1.0'daki gibidir.

`--check-schemes` — `tel:`, `geo:` ve `data:` adreslerinin sözdizimini doğrular (RFC 3966, RFC 5870, Fetch base64 hoşgörüsüyle RFC 2397); ağ isteği yapılmaz. Geçersiz olanlar nedenleriyle birlikte "Geçersiz URL" olarak raporlanır; 1 MiB'ı aşan `data:` adresleri doğrulanmadı olarak raporlanır. Varsayılan olarak kapalıdır (bu şemalar sessizce yok sayılır).

`--check-link-names` — her `<a href>` öğesinin erişilebilir adını hesaplar (aria-labelledby, aria-label, görsel `alt` dahil içerik, ardından `title`; gizli içerik yok sayılır) ve adı olmayan ya da yalnızca noktalama işaretlerinden oluşan bağlantıları (WCAG 2.4.4 / 4.1.2) metin ve JSON raporlarında (`a11y`) bildirir. `--check-ambiguous-names`, aynı sayfada özdeş adlar (büyük/küçük harfe duyarsız) farklı adreslere işaret ettiğinde bilgilendirici bir not ekler. İkisi de varsayılan olarak kapalıdır.

`--check-link-header` — taranan sayfaların HTTP `Link` başlık alanlarını (RFC 8288) okur ve bildirilen her hedefi diğer bağlantılar gibi denetler (kaynak = istenen sayfa, "Link header: …" olarak gösterilir; `rel` belirteçleri korunur). Hatalı biçimli değerler uyarıyla atlanır (metin/JSON raporları, `warnings`); yanıt başına en fazla 100 bağlantı okunur. Varsayılan olarak kapalıdır.

`--check-seo-links` — `rel="canonical"` değerini (bozuk hedef, ayrıca raporlanan yönlendirilmiş hedef, bir sayfada birbirinden farklı birden çok canonical; sayfanın kendisini gösteren canonical sorun değildir, `--check-link-header` ile `Link` başlığından da okunur) ve `link rel=alternate` / `a` üzerindeki `hreflang` değerlerini denetler (yalnızca BCP 47 sözdizimi, IANA kayıt defteri yok; `x-default` hata olarak değil, harici bir gelenek olarak listelenir). Bulgular metin ve JSON raporlarındadır (`seo`). Varsayılan olarak kapalıdır.

`--check-mixed-content` — `https:` sayfalarında `http:` üzerinden yüklenen alt kaynakları (karışık içerik) bildirir: görseller, ses ve video "isteğe bağlı engellenebilir"dir; betikler, stil sayfaları, preload'lar, iframe'ler, nesneler, yazı tipleri, CSS `@import` ve form eylemleri "engellenebilir"dir. Düz gezinme bağlantıları alt kaynak değildir; `localhost`, `127.0.0.0/8` ve `[::1]` asla raporlanmaz; `Content-Security-Policy: upgrade-insecure-requests` başlığı bulguyu iptal etmek yerine bir not ekler; `http:` adresine yönlendiren bir `https:` alt kaynak da raporlanır. Sonuçlar metin ve JSON raporlarındadır (`mixed`). Varsayılan olarak kapalıdır.

`--check-feeds` — `<link rel="alternate" type="application/rss+xml|application/atom+xml">` ile bulunan (veya taranırken herhangi bir XML yanıtı olan) RSS 2.0 ve Atom 1.0 beslemelerini okur ve içlerindeki bağlantıları denetler: channel/item `link`, `comments`, `enclosure@url`, `source@url`, görsel `url`/`link`, kalıcı bir `guid`, Atom `link@href` (eksik `rel` = alternate), `content@src` ile kaçışlı/CDATA HTML açıklamalarındaki ve Atom `html`/`xhtml` içeriğindeki bağlantılar. Göreli adresler önce `xml:base`'i, sonra besleme adresini izler. Hatalı biçimli XML veya besleme olmayan bir belge uyarı üretir ve bağlantı üretmez. Varsayılan olarak kapalıdır.

`--check-sri` — `<script src>` ve `<link rel=stylesheet|preload|modulepreload>` öğelerinin `integrity` niteliğini doğrular: sözdizimi (standart base64, doğru özet uzunluğu), tanınan algoritmalar (sha256/384/512 — mevcut olanların en güçlüsü belirleyicidir, değerlerinden herhangi biri eşleşebilir), indirilen baytların SHA-2 özeti ve çapraz kaynaklı kaynaklar için CORS (`crossorigin` niteliği ile eşleşen bir `Access-Control-Allow-Origin`). Kararlar: eşleşiyor / eşleşmiyor / geçersiz sözdizimi / tanınan algoritma yok / CORS yok / doğrulanmadı; diğer öğelerdeki `integrity` uygulanamaz olarak not edilir. Kaynaklar yalnızca bir bağlantı denetim istediğinde tam olarak (GET) indirilir. Sonuçlar metin ve JSON raporlarındadır (`sri`). Varsayılan olarak kapalıdır.

`--check-cert-expiry` / `--cert-warn-days N` (varsayılan 14) — denetim sırasında her `https` ana makine:port'unun sunduğu yaprak TLS sertifikasını okur ve ana makine:port başına bir kez, orada denetlenen bağlantı sayısıyla birlikte raporlar: süresi dolmuş, henüz geçerli değil, N gün içinde bitiyor (eşik; `0` = yalnızca süresi dolmuş), okunamıyor veya hiçbir SAN girdisiyle eşleşmeyen bir ad. `--insecure` ile de çalışır. TLS'yi araya giren bir vekil sunucu kendi sertifikasını gösterir; yanlış bir sistem saati algılanamaz. Sonuçlar metin ve JSON raporlarındadır (`certs`). Varsayılan olarak kapalıdır.

## Ücretsiz, etik vekil sunucular

`--proxy-preset tor|tor-browser|warp` ile bir ön ayar seçin (`--list-proxy-presets` ile listeleyin) ya da GUI'de "Ücretsiz etik vekil sunucu…" altından. Tüm ön ayarlar yerel SOCKS5 uç noktalarıdır (`socks5h://127.0.0.1:…`); bu yüzden adları sisteminiz değil vekil sunucu çözümler. Tor (gönüllü, kâr amacı gütmeyen, açık kaynaklı) önerilen seçimdir; denetim 4 iş parçacığı ve sunucu başına 2 bağlantı ile sınırlıdır ve bazı siteler Tor çıkışlarını engeller, bu yüzden yanlış "bozuk bağlantılar" bekleyin. Cloudflare WARP ücretsizdir ancak istemcisi kapalı kaynaklı ticari bir hizmettir. Açık genel vekil sunucu listeleri bilinçli olarak dahil edilmemiştir: sıklıkla ele geçirilmiş durumdadırlar veya trafiği araya girerek dinlerler. Kendi vekil sunucunuz `--proxy` ile hâlâ kullanılabilir.

## Raporlar

Kendi kendine yeten HTML (her yerde açılır), CSV, TSV, JSON, metin, sitemap.xml, bir site ağacı, bir `.veriga` oturumu.
Kaydedilmiş bir oturumdan **bozuk bağlantıların yeniden denetimi** (`--recheck`, GUI/web'de bir düğme).

**Takma ad adresleri** (`--report-aliases`): aynı adresin farklı yazımları (ana makine harf büyüklüğü, varsayılan port, gereksiz yüzde kodlu karakterler, nokta segmentleri) metin ve JSON raporlarında (`aliases`) bilgilendirici gruplar olarak listelenir; yol/sorgu harf büyüklüğü, parametre sırası, sondaki eğik çizgi ve `www.` asla gruplanmaz. İzleme bellek sınırlıdır (100.000 adres, adres başına 10 yazım, yazım başına 20 sayfa). `--canonical-urls` ek olarak bu yazımları tek bir denetimde birleştirir (ve normalleştirilmiş adresi raporlar); varsayılan olarak URL'ler v1.1.0'daki gibi tam olarak yazıldığı şekliyle denetlenir ve raporlanır. Varsayılan olarak kapalı diğer anahtarlar: `--xml-encoding` (başlık veya meta charset verilmediğinde `<?xml encoding=…?>` değerine uy).

**SARIF 2.1.0** (`-o report.sarif`): bozuk bağlantılar `error`, yönlendirmeler / 401-403 / yavaş yanıtlar `warning`, atlanan veya yetim öğeler `note` olur; sağlam bağlantılar yayımlanmaz. Konum, bağlantıyı içeren sayfa (veya dosya) olup URI olarak verilir; `region.startLine` yalnızca satır biliniyorsa yazılır (tarama sonuçları şu an satır taşımadığından atlanır). Çıktı belirlenimcidir ve atomik olarak yazılır.

**JUnit XML** (`-o report.junit`): kaynak sayfa başına bir `testsuite`, denetlenen bağlantı başına bir `testcase` (`name` = hedef, `classname` = kaynak sayfa). Bozuk bağlantılar `failure`; zaman aşımları / bağlantı yok `error`; atlanan veya yalnızca inceleme gerektiren öğeler `skipped` olur; XML 1.0'da geçersiz karakterler U+FFFD olur. Yetim dosyalar bağlantı değildir ve dışarıda bırakılır.

## CLI

```bash
veriga https://example.com -o report.html -o broken.csv --only-broken
veriga ./site --orphans ./site --fragments -o report.html          # local folder + orphans
veriga https://example.com --sitemap --stay-in-dir -d 4 -t 50
veriga --recheck session.veriga -o report.html                      # broken links only
veriga https://example.com --ignore-status 999 --exclude '/logout' -o s.veriga
```

Bozuk bağlantı bulunursa çıkış kodu `2` (CI'da kullanışlı); `--no-fail` bunu kapatır. `veriga --help` her şeyi listeler. Çalışma iptal edilirse veya `--max-urls` / `--max-per-pattern` ile kesilirse (tarayıcı tuzakları, yol şablonu başına varsayılan 5000 sayfa) çıkış kodu `3`; `3`, `2`'ye göre önceliklidir. `veriga check URL`, `veriga URL` ile eşdeğerdir.

## Derleme

```bash
cargo build --release                 # veriga + veriga-gui
cargo build --release -p veriga-cli   # CLI only
cargo test --workspace
```

`.github/workflows/build.yml` iş akışı şunlar için arşivler üretir: Windows x64/ARM64, macOS Intel/Apple Silicon,
Linux x64/ARM64 (glibc, GUI ile), eski dağıtımlar için Linux x64/ARM64 (`-glibc2.17`: CentOS/RHEL 7+, Debian 8+, Ubuntu 14.04+, GUI ile) ve Linux x64/ARM64 (musl, statik CLI). `Dockerfile`, CLI içeren asgari bir imaj derler.

## Video eğitimleri

Gerçek uygulama üzerinde kaydedilmiş, 8 dilde (ro, en, fr, it, es, pt, de, hu) altyazılı on kısa eğitim: ilk tarama, süzgeçler, bağlantı ayrıntıları, seçenekler, dışa aktarma, Guardian (düzeltmeler; alan adları, harita, eğilimler), komut satırı, HTML sürümü ve taşınabilir sürüm. Bunları https://veriga.chiuta.ro/#tutoriale adresinden izleyin veya dosyaları `assets/tutorials/` içinden alın: her `.mp4` 8 altyazı kaydının tamamını taşır ve `.vtt` dosyaları yanında durur. Ses yoktur; açıklamalar altyazılardadır.

## Taşınabilir sürüm (PortableApps.com)

VERIGA ayrıca bir **PortableApps.com Format 3.9** paketi olarak, `VERIGAPortable_<version>_Multilingual.zip` adıyla (sürüm varlıkları) sunulur. Herhangi bir yere (USB bellek, eşitlenen klasör) açın ve `VERIGAPortable.exe` dosyasını başlatın.

- Uygulamanın ürettiği her şey `Data\` içinde kalır (Guardian durumu `Data\.veriga` içinde); kayıt defterine veya `%APPDATA%` konumuna hiçbir şey yazılmaz. `Data\` klasörünü silmek güvenlidir: yeniden oluşturulur.
- Başlatıcı, yerel mimariye göre x64 veya ARM64 derlemesini seçer; `VERIGAPortable.exe session.veriga` kaydedilmiş bir oturumu açar (`.veriga` dosya ilişkilendirmesi).
- CLI, `App\VERIGA\veriga.exe` dosyasıdır. Düzen, CI'da `portableapps/validate.py` ile denetlenir; başlatıcının kaynağı `crates/veriga-launcher` içindedir.
- Resmî `.paf.exe` yükleyicisi PortableApps.com Installer (bir Windows aracı) ile derlenir; klasör zaten gereken düzendedir.

## Mobil ve sunucu için paketleme

PWA (kurulabilir, çevrimdışı): <https://veriga.chiuta.ro/app/> · Termux: `packaging/termux/install.sh` · Docker: `docker run --rm ghcr.io/chiuta/veriga check https://example.org` · systemd zamanlayıcısı, `.deb`/`.rpm`, Kubernetes CronJob ve bir **YunoHost** paketi: bkz. [`packaging/`](packaging/README.md). Yerel bir Android APK'sı sunulmamaktadır.

## Tek dosyalık HTML sürümü

`web/veriga.html` sunucusuz, tamamen tarayıcıda çalışır:

- **Yerel klasör** (site klasörünü sürükleyin veya "Klasör seç"): dahili bağlantıların, CSS'in, çapaların, yetimlerin,
  büyük/küçük harf uyumsuzluklarının ve yinelenen başlıkların tam denetimi. Burada tarayıcı kaynaklı bir sınırlama yoktur.
- **Çevrimiçi site**: bir tarayıcı başka alan adlarının HTTP durumunu okuyamaz (CORS). Dosya aynı siteden
  açıldığında veya kendi CORS vekil sunucunuz üzerinden (şablon `https://proxy/?u={url}`) tam sonuç alınır. Aksi halde dış bağlantılar,
  sunucu yanıt veriyorsa *doğrulanamaz*, vermiyorsa *bağlantı yok* olarak işaretlenir — asla yanlış bir "OK" gösterilmez.
- **URL listesi / yapıştırılmış HTML**.
- FTP'yi denetlemez ve robots.txt'yi okumaz (tarayıcı kısıtlamaları). Bunlar için CLI/GUI kullanın.

## Guardian — onarım, geçmiş, uyumluluk

VERIGA, *Trade-Free Link Guardian* WordPress eklentisinden esinlenen bir "bağlantı koruyucusu"nun özelliklerini de içerir, ancak **dosyalar** üzerinde çalışan bağımsız bir araç olarak: HTML, Markdown, WordPress dışa aktarımı (WXR `.xml`, menüler dahil) ve site haritaları.

* **Canlı doğrulanan belirlenimci onarımlar** — `scheme_typo` (`htp://`, `https//`), `unmangle` (ikilenmiş şema, `%20`, sondaki noktalama), `missing_scheme` (`www.…`), `tracking` (`utm_*`, `fbclid`, `gclid`…), `protocol` (http→https), `www` (tutarlılık), `redirect` (yalnızca 301/308). Bir onarım **yalnızca yeni URL başarıyla yanıt verdiyse** otomatik uygulanır; doğrulama olmadan "öneri" olarak kalır.
* **Elle onarımlar** — URL değiştirme, "bağlantıyı kaldır" (metni korur), Wayback Machine sorgusu (isteğe bağlı, asla otomatik çağrılmaz).
* **Güvenlik** — çalıştırma başına bir yedek, bir değişiklik günlüğü, tek tek veya çalıştırma başına **geri alma** (bayt bayt, `&amp;` dahil); yalnızca aralıktaki baytlar yazılır.
* **401/403 = "bir daha bakmaya değer"**, bozuk bağlantı değil (bir seçenek, varsayılan olarak açık).
* **Görünümler ve raporlar** — alan adları, sayfa başına sağlık haritası, "kitap" görünümü, yönlendirmeler (kalıcı/geçici), içerik kayması (başlık/H1, önceki çalıştırmaya göre), yeni/çözülen, geçmişten eğilimler, dönemsel bir **uyumluluk raporu**, bir etki rozeti (menüde veya ≥ 3 sayfada). CSV dışa aktarımları formül hücrelerini etkisiz hale getirir.
* **Erişim günlüklerinden 404'ler** (Apache/nginx), yönlendirme önerileri ve `.htaccess` dışa aktarımıyla.
* **Zamanlama** — `veriga wizard` (4 adım) `veriga-guardian.json` dosyasını yazar; `veriga watch --config … [--once]` düzenli aralıklarla (veya cron/Görev Zamanlayıcı'dan) çalışır, geçmişi tutar, seçilen kuralları otomatik onarır ve webhook veya `sendmail` ile bildirir.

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

GUI: **🛡 Guardian** düğmesi. HTML sürümü: **Guardian** bölümü (değişiklikler bellekte yapılır; dosyaları indirirsiniz veya tarayıcının izin verdiği yerde bir klasöre yazarsınız; canlı doğrulama CORS ile sınırlıdır).

**Bir WordPress eklentisinden taklit edilemeyenler:** veritabanındaki `old slug` sorgusu, düzenleyicinin kaydetme kancası, WP-Cron, çoklu site ve `wp_mail`. Bunların yerine: WXR içe aktarma, diskteki dosyalar, `watch`/cron ve `sendmail`/webhook. Özellik listesi, eklentinin kaynak kodundan değil, kamuya açık açıklamadan ve önceki konuşmalardan yeniden oluşturulmuştur.

Projeyi destekleyin: https://www.buymeacoffee.com/echo.of.the.strings

## Bilinen sınırlar

- **Ağ koruması:** özel adres denetimi ana makineyi çözümler, ardından HTTP istemcisi onu yeniden çözümler (bir DNS-rebinding aralığı vardır); VERIGA'yı güvenilmeyen sitelerde özel aralıklara erişemeyen bir ağdan çalıştırın.
- **`veriga watch`** varsayılan olarak geçerli dizindeki `./veriga-guardian.json` dosyasını okur ve bu dosya bir `sendmail` komutunu ve yeniden yazılacak kaynakları belirtebilir: güvenmediğiniz bir dizinde çalıştırmayın.
- Raporları e-posta (SMTP) ile göndermez ve FTP üzerinden yetim dosyaları algılamaz — yalnızca yerel bir dizinde.
- Sıkıştırılmış `.xml.gz` site haritaları okunur (gzip, uzantıdan değil ilk baytlardan algılanır); açılmış boyut 50 MB ile sınırlıdır ve bir site haritası ilk 50.000 URL'sine kadar okunur.
- Bağlantılarını JavaScript ile oluşturan sayfalar işlenmez (tarayıcı motoru yoktur); sunulan HTML analiz edilir.
- Grafik arayüz yalnızca sanal bir ekranda (Linux/X11) denendi: tarama, süzgeçler, ayrıntı paneli ve Guardian. Windows ve macOS derlemeleri CI tarafından üretilir ancak etkileşimli olarak test edilmemiştir.

## "Clean-room" etiketi hakkında

VERIGA **bağımsız bir uygulamadır**, belgelenmiş bir clean-room uygulaması değildir. Resmî bir iki ekipli clean-room prosedürü (ayrı analiz ve
uygulama ekipleri, gözden geçirilmiş şartnameler) uygulanmadı ve depo geçmişi tek bir büyük işlemeyle başlar. Kod, bağlantı denetleyicilerinin
genel davranışından ve kamuya açık şartnamelerden (HTML, CSS, HTTP, robots.txt/RFC 9309, FTP, sitemaps.org) yazılmıştır. Başka bir bağlantı denetleyicisinin kodunun veya çalıştırılabilir dosyasının kullanılmadığı yazarın beyanıdır; kanıtlanmış değildir. Geliştirme oturumları yalnızca kısmen gözden geçirilmiştir ve gözden geçirilmeyen kısımlarda böyle bir kullanımın bulunmadığı gösterilemez. Kaynak kaydı ve açık maddeleri
[docs/clean-room/PROVENANCE.md](docs/clean-room/PROVENANCE.md) dosyasındadır.

Lisans: MIT.


## Güvenlik ve tehdit modeli

VERIGA güvenilmeyen içeriği (web sayfaları, dışa aktarılmış dosyalar, yapılandırma dosyaları) işler. Varsayılan önlemler:

- **Anti-SSRF:** özel/yerel hedefler (127.0.0.0/8, RFC1918, link-local, `localhost`, `.local`, IPv6 ULA) bir yönlendirmeden sonra dahil olmak üzere engellenir. Açık devre dışı bırakma: `--allow-private` (CLI) / GUI onay kutusu. *Sınır:* denetim ile bağlantı arasındaki DNS rebinding tam olarak kapatılmamıştır.
- **Hassas başlıklar** (`Authorization`, `Cookie`, API anahtarları) yalnızca dahili kaynağa gönderilir; diğer ana makinelere veya bir dış yönlendirmeden sonra asla gönderilmez.
- **Onarımlar için enjeksiyon süzgeci:** tırnak işareti, `<`, `>`, boşluk, ters kesme işareti, ters eğik çizgi veya Markdown'da köşeli parantez içeren yeni bir URL (örn. düşmanca bir `Location`) reddedilir (`unsafe_url_for` / `gUnsafeUrl`).
- **Güvenli yazma:** benzersiz bir yedek, atomik yazma, işbirlikçi kilitleme, uygulamadan önce içeriğin yeniden denetlenmesi (TOCTOU), izinlerin/sembolik bağlantıların korunması; bayat öneriler yanlış konumlara uygulanmaz, bırakılır.
- **CSV dışa aktarımı** formüllere karşı korunur (`=`, `+`, `-`, `@`).
- **Bildirimler:** `sendmail` mutlak bir yol olmalıdır; güvenilmeyen kaynaklardan gelen yapılandırma dosyalarını kullanmayın (seçilmiş bir ikili dosyanın çalıştırılmasını tetikleyebilirler).
- **Bilinen sınırlar:** WXR'deki kaçışlı HTML taranmaz (yanlış negatifler); web sürümü CORS ile sınırlıdır; `lint` bulgu olduğunda 2 koduyla çıkar.

## Standartlar ve uyumluluk (29.10.2026 tarihinde denetlendi)

| Alan | Durum |
|---|---|
| Rust | edition **2024**, MSRV **1.88** (çekirdek + CLI; bağımlılıkları en fazla 1.88 bildirir), GUI **1.95** (egui 0.37); `cargo clippy -- -D warnings` ve `cargo fmt --check` temiz; CI'da `--locked` |
| Bağımlılıklar | reqwest 0.13 (rustls + platform verifier, HTTP/2, gzip/brotli/zstd), scraper 0.29, jiff 1.0, eframe/egui 0.37, rfd 0.17; `cargo audit` 0 güvenlik açığı; `cargo deny` (advisories, licenses, sources, bans) |
| robots.txt | **RFC 9309**: birleştirilmiş gruplar, ürün belirtecinde tam eşleşme, yüzde/UTF-8 normalleştirme, `*` ve `$`, en uzun kural kazanır (eşitlikte Allow), 500 KiB sınırı, 4xx ⇒ izinli, 5xx/ağ ⇒ kullanılamaz, denetim sürer (ölü bir site "0 bozuk" olarak değil, bozuk olarak görünür); başlangıç sayfası robots.txt tarafından asla engellenmez |
| HTTP | RFC 9110: 429/503'te `Retry-After` (saniye/tarih), 301/302/303/307/308 yönlendirmeleri, göreli `Location`, `GET`'e geri dönüşlü `HEAD` |
| URL | `url` crate'i (`idna` ile) üzerinden WHATWG URL / IDNA (UTS 46) |
| Site haritası | sitemaps.org 0.9 (dizin + urlset) |
| Web (veriga.html) | **WCAG 2.2 AA** (axe-core 4.14: 0 ihlal, açık/koyu tema), klavyeli WAI-ARIA APG sekmeleri, `prefers-reduced-motion`, `forced-colors`, hedefler ≥ 24 px, `status`/`progressbar` bölgeleri; özetli **CSP** (betikler için `unsafe-inline` yok), `referrer: no-referrer`; dışa aktarılan raporlar kendi CSP'sini taşır |
| Tedarik zinciri | `LICENSE` (MIT), `SECURITY.md`, `deny.toml`, Dependabot, SHA-256 toplamları ve kaynak doğrulaması (Sigstore/SLSA) içeren sürümler, yayımlamada üçüncü taraf action yok |

Web testleri: `cd web/tests && npm install && npx playwright install chromium && npm test`. `veriga.html` üzerinde her değişiklikten sonra: `python3 web/stamp-csp.py web/veriga.html`.
