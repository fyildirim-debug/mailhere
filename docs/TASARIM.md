# Mailhere tasarım dili

Bu belge Mailhere arayüzünün **bağlayıcı** kurallarıdır. Yeni ekran, bileşen ya da değişiklik bu kurallara uyar; uymuyorsa önce bu belge güncellenir, sonra kod. Onaylı görsel kaynak: [tasarım tuvali](https://claude.ai/artifact/K3xuhJXmSEJnDgSDdrLkrP) (Ekim 2026, taslak 1, onaylandı).

Kodda tek doğruluk kaynağı `app/src/styles/tokens.css` dosyasıdır. Bu belgedeki değerler oradaki jetonlarla birebir aynıdır.

## 1. İlkeler

1. **Sakin zemin, tek vurgu.** Vurgu rengi yalnız birincil eylemde, seçimde, odak halkasında ve okunmamış işaretinde görünür. Süs için kullanılmaz.
2. **Hiyerarşi ağırlık ve boşlukla kurulur**, renk ve kutuyla değil. Kart, ancak gerçekten ayrı bir nesneyse (bildirim kartı, ek dosyası, menü) kullanılır; iç içe kart yoktur.
3. **Hızlı hissettirir.** Kullanıcı hiçbir zaman bir animasyonu beklemez. Veri yerelden gelir, iskelet ekran ancak gerçekten ağ beklenirken görünür.
4. **Klavye önce.** Her sık eylemin tek tuşu vardır ve arayüzde (ipucu, kısayol çipi) görünür.
5. **Gün boyu açık kalır.** Parlak beyaz alanlar sınırlı, metin karşıtlığı yüksek ama sert değil; koyu tema ayrı tasarlanmıştır, ters çevrilmemiştir.

## 2. Renk rolleri

Bileşenler **asla** ham renk yazmaz; yalnız aşağıdaki jetonları (`var(--…)`) kullanır. İstisna: avatar ve dosya türü paletleri (bkz. 2.3) ve platform pencere düğmesindeki kapat kırmızısı.

### 2.1 Açık tema

| Jeton | Rol | Değer |
| --- | --- | --- |
| `--ground` | pencere zemini, başlık çubuğu, kenar çubuğu | `#ECEEF2` |
| `--surface` | posta listesi, ikincil alanlar | `#F6F7F9` |
| `--paper` | okuma alanı, girdiler, kartlar | `#FFFFFF` |
| `--raised` | menü, açılır pencere, satır eylemleri | `#FFFFFF` |
| `--line` | ince ayraç | `#E1E4EA` |
| `--line-strong` | girdi ve düğme kenarı | `#D2D6DE` |
| `--ink` | birincil metin | `#15171C` |
| `--ink-2` | ikincil metin, ikonlar | `#4F5562` |
| `--ink-3` | üst bilgi, saat, sayaç, yer tutucu | `#5E6572` |
| `--accent` | birincil eylem, okunmamış noktası, odak | `#4655D4` |
| `--accent-ink` | vurgu üstündeki metin | `#FFFFFF` |
| `--accent-soft` | etiket zemini, odak gölgesi, seçili metin | `#E6E8FB` |
| `--accent-text` | vurgu renkli metin ve bağlantı | `#3A47B8` |
| `--sel` | seçili liste satırı | `#E4E7FA` |
| `--hover` | üzerine gelme katmanı | `rgba(21,23,28,.045)` |
| `--amber` | yıldız, erteleme, uyarı ikonu | `#C27D12` |
| `--amber-text` | amber uyarı metni | `#8F5A05` |
| `--ok` | başarı ikonu ve noktası | `#2E8A57` |
| `--ok-text` | başarı metni | `#237347` |
| `--danger` | hata, silme onayı | `#C2372E` |
| `--brand` | marka bölgesi (karşılama paneli); üstünde her temada beyaz metin | `#4655D4` (koyu: `#3440B0`) |
| `--signal` | logodaki "burada" noktası | `#F2B544` |
| `--mail-paper` | HTML postanın özgün kâğıdı: açık temada ve koyu temada "Özgün renkler" seçiliyken (posta kendi renkleriyle tasarlandığı için her temada beyaz) | `#FFFFFF` |
| `--qr-paper` / `--qr-ink` | QR kodun zemini ve modülleri; telefon kamerası ters (açık modül, koyu zemin) kodu güvenilir okumadığı için her temada beyaz üstüne koyu | `#FFFFFF` / `#15171C` |

### 2.2 Koyu tema

| Jeton | Değer |
| --- | --- |
| `--ground` | `#0F1115` |
| `--surface` | `#14161B` |
| `--paper` | `#191C22` |
| `--raised` | `#22252D` |
| `--line` | `#262A32` |
| `--line-strong` | `#343944` |
| `--ink` | `#E6E8ED` |
| `--ink-2` | `#AEB4BF` |
| `--ink-3` | `#8E95A1` |
| `--accent` | `#8C96F6` |
| `--accent-ink` | `#0D0F1F` |
| `--accent-soft` | `#272C4D` |
| `--accent-text` | `#AAB2FA` |
| `--sel` | `#242945` |
| `--hover` | `rgba(230,232,237,.05)` |
| `--amber` | `#E2A84A` |
| `--amber-text` | `#E2A84A` |
| `--ok` | `#5CC48A` |
| `--ok-text` | `#5CC48A` |
| `--danger` | `#EF7A70` |

Kurallar:

- Koyu temada HTML posta koyu temaya **eşlenir** (`app/src/lib/mail/darkmail.ts`), süzgeçle (`invert`) ters çevrilmez: açık zeminler `--paper` tonuna koyulaşır (beyaz tam `--paper`, açık griler biraz açık; ton korunur), koyu yazı `--ink` / `--ink-2`'ye, kenar çizgileri `--line` / `--line-strong`'a oturur. Görseller, zaten koyu ya da orta tonlu zeminler (başlık bandı, düğme) ve üstlerindeki yazı olduğu gibi kalır. Her postada "Özgün renkler" ikon düğmesi (`contrast`, `aria-pressed`) postayı beyaz kâğıtta (`--mail-paper`) kendi renkleriyle gösterir; "Postaları koyu temaya uyarla" ayarı kapalıysa postalar hep özgün renklerinde. Düz metin postalar temayı izler.
- QR kodu (cihazlar arası aktarım) koyu temada da beyaz kart (`--qr-paper`, köşe 12, `--line` kenar) üstünde `--qr-ink` modüllerle çizilir; 4 modüllük sessiz bölge kartın içindedir. Okunabilirlik temadan önce gelir; QR'ın kendisi hiçbir zaman tema rengine boyanmaz.
- Zemin katmanı sırası: `ground` → `surface` → `paper` → `raised`. Bir katman kendinden alttakinin üstüne oturur; tersi olmaz.
- `--ink-3` yalnız `surface`, `paper` ve `sel` üstünde kullanılır. `ground` üstünde üst bilgi için `--ink-2` kullanılır (karşıtlık).
- Uyarı ve başarı **metni** `--amber-text` / `--ok-text` ile yazılır (her zeminde ≥ 4.5:1); `--amber` / `--ok` yalnız ikon, nokta ve yıldızdadır (3:1 yeter). Koyu temada ikisi aynı tondur.
- Hesap rozetindeki harf hesap renginin mürekkeple koyulaşmışıdır: `color-mix(in srgb, var(--c) 60%, var(--ink))`, zemin aynı rengin %18'i; `--ink` temayla döndüğü için iki temada AA.
- Metin çiftleri her iki temada en az **4.5:1**, büyük metin ve ikonlar en az **3:1** karşıtlık sağlar.
- Tema varsayılan olarak sistemi izler; kullanıcı Açık / Koyu / Sistem seçebilir. Kök elemanda `data-theme="light|dark"`.

**AMOLED siyah (yalnız mobil kabuk).** Ayarlar › Genel › Koyu tema › "AMOLED siyah" anahtarı (varsayılan kapalı) kök elemana `data-amoled` yazar; `tokens.css`teki `:root[data-theme='dark'][data-amoled]` bloğu koyu temanın yalnız şu jetonlarını geçersiz kılar:

| Jeton | AMOLED değeri | Not |
| --- | --- | --- |
| `--ground`, `--surface`, `--paper` | `#000000` | üç zemin katmanı tam siyah (OLED'de pikseller kapanır); katmanlar çizgiyle ayrılır |
| `--raised` | `#16181D` | alt sayfa, alt şerit, seçim çubuğu, seçili segment: siyahın üstünde seçilir |
| `--line` | `#20232A` | ince ayraç |
| `--line-strong` | `#383D49` | girdi ve düğme kenarı, kapalı anahtarın izi |
| `--hover` | `rgba(230,232,237,.09)` | basma katmanı (siyahta %5 görünmezdi) |

- Metin, vurgu, durum, seçim (`--sel`, `--accent-soft`) ve gölge jetonları koyu temadakiyle **aynıdır**; her metin / zemin çifti yine en az 4.5:1 (`e2e/mobil-amoled.spec.ts` ölçer).
- Açık temada öznitelik dursa da hiçbir jeton değişmez; ayar "Şu an açık tema etkin…" diye söyler.
- Kişisel tercihtir: tarayıcı deposunda (`mailhere.mob.amoled`), yalnız o telefonda; arka uç ayarlarına ve cihazlar arası aktarıma girmez. Masaüstü kabuğu bu özniteliği hiç yazmaz.
- Segment izi (`--ground`) kâğıtla aynı siyaha indiği için AMOLED'de 1 px `--line` kenar alır (3 px iç boşluğun 1 px'i; ölçü değişmez). Zemin sırası kuralı (`ground` → `surface` → `paper` → `raised`) aynen geçerlidir; ilk üçü burada eşittir.
- HTML posta koyuya eşlenirken `--paper`'ı okur: AMOLED'de posta gövdesi de siyah kâğıda oturur; "Özgün renkler" yine beyaz kâğıttır.

### 2.3 Avatar ve dosya türü paletleri

Avatar; gönderici adresinden deterministik seçilen 9 tonlu paletten gelir (zemin + aynı tonda koyu metin, gri değil). Değerler `app/src/lib/ui/palette.ts` içindedir. Dosya türü rozetleri: PDF kırmızı tonu, tablo yeşil tonu, diğerleri nötr.

## 3. Yazı

- Tek aile: **Geist** (OFL), 400 / 500 / 600. Uygulamayla birlikte gelir (`app/src/assets/fonts`), ağdan yüklenmez. Yedek: `ui-sans-serif, system-ui, sans-serif`.
- Ölçek yalnız beş adım; ara boyut **yasak**:

| Boyut | Rol | Ağırlık / satır |
| --- | --- | --- |
| 30 | karşılama başlığı (hesap ekleme) | 600 · 1.15 · -0.025em |
| 24 | posta konusu, pencere başlığı | 600 · 1.25 · -0.02em |
| 19 | bölüm başlığı (liste başlığı, hızlı okuma konusu) | 600 · 1.3 · -0.015em |
| 15 | gövde, liste, düğme, girdi | 400 / 500 / 600 · 1.45 (okuma 1.65) |
| 12 | saat, sayaç, etiket, üst bilgi, kısayol çipi | 400 / 500 / 600 |

- Okunmamış satırda gönderen 600, konu 500 + `--ink`; okunmuşta gönderen 500, konu 400 + `--ink-2`.
- Okuma gövdesi en fazla **68ch** genişlikte, satır aralığı 1.65.
- Sayılar (saat, sayaç, boyut) `font-variant-numeric: tabular-nums`. Başlıklar `text-wrap: balance`.
- Harf aralığı -0.025em'den sıkı olmaz.

## 4. Boşluk, köşe, derinlik

- Boşluk tabanı **4 px**: 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 24, 28, 32, 40. Gruplar sıkı, gruplar arası cömert.
- Köşe yarıçapları: çip/kısayol 5 · küçük düğme 7 · ikon düğme 8 · düğme 9 · liste satırı, girdi 10 · ek kartı, toast 12 · bildirim kartı, palet 14–16 · etiket 999.
- Derinlik bir kez söylenir: **ya kenar ya gölge**. Gölgeler her zaman ofset + yumuşak bulanıklık taşır:
  - `--shadow-sm`: satır eylemleri, seçili segment
  - `--shadow`: menü, toast
  - `--shadow-lg`: komut paleti, seçici, katmanlar
  - `--shadow-card`: bildirim kartı ve özeti (saydam pencerede; gölge 20 px dolgunun içinde biter, pencere kenarı kesmez)
- Cam/bulanık arka plan, degrade, renkli sol kenar çizgisi, sıfır bulanıklıklı blok gölge **yasak**.

## 5. Bileşenler

| Bileşen | Kural |
| --- | --- |
| Birincil düğme | `--accent` zemin, `--accent-ink` metin, 36 px (küçük 32), köşe 9, 15/500. Ekranda tek birincil düğme. |
| Yumuşak düğme | `--paper` zemin, `--line-strong` kenar, 34 px. |
| İkon düğme | 34×34 (satır içinde 28×28), saydam zemin, `--ink-2` ikon; üzerine gelince `--hover` ve `--ink`. Her ikon düğmede `aria-label` ve kısayollu `title`. |
| Segment (akıllı süzgeç) | `--ground` iz, 3 px iç boşluk; seçili segment `--paper` + `--shadow-sm`. |
| Kenar çubuğu | varsayılan 248 px (ayırıcıyla 200–360), `--ground`; **geri çekilir**: pasif öğeler `--ink-2`, ikonlar 16 px, bölüm başlıklarındaki yönetim düğmeleri yalnız kenar çubuğu kullanılırken (üzerine gelme, klavye odağı) belirir, alt satır ayırıcısızdır. Sıra: Yeni posta (kısayol harfi düğmenin içinde, çipsiz) · çok hesapta **hesap kapsamı** ("Tüm hesaplar" + her hesap; 40 px iki satırlı: ad / alan adı, sağda okunmamış) · kapsama göre daralan görünümler · her hesabın başlığı altında yalnız **istenmeyen + özel klasörler** (rol klasörleri görünümlerle sunulduğu için yinelenmez; "Tüm hesaplar"da hesap grupları katlanır) · etiketler · kayıtlı aramalar; tek hesapta kapsam bölümü yoktur, hesap başlığı ad + alan adı taşır (ad kısalır, alan adı hiç kesilmez), "Hesap ekle" listenin sonunda. Kaydırma çubuğu ince ve sessizdir (`.scroll-quiet`: yalnız üzerine gelince ya da kaydırırken). Altta eşitleme durumu, Ayarlar ve "Kenar çubuğunu daralt" (Ctrl B). |
| İkon rayı | 56 px, `--ground`: Yeni posta (40 px `--accent` kare, ekranın tek birincil düğmesi) · "Kenar çubuğunu aç" (Ctrl B) · görünümler (40×38, ikon 18, etkin `--paper`/`--raised`) · altta eşitleme noktası ve Ayarlar. Sayaç ikonun sağ üstünde 12/600 `tabular-nums`, zemini düğmeninki (ikon çizgisini örter), 99'dan sonra "99+". Ad ve sayı `title` ve erişilebilir adda ("Gelen Kutusu · 3"). |
| Dar pencere | ≥ 1120 px kenar çubuğu · liste · okuma. 860–1120 px kenar çubuğu ikon rayına iner; Ctrl B tam kenar çubuğunu **katman** olarak açar (`--shadow-lg`, 200 ms soldan kayma + saydamlık, arkası `--ground` %40 örtü, bulanıklık yok); görünüm seçince, Esc ya da dışarı tıklayınca kapanır, odak ilk öğeye gider. Geniş pencerede Ctrl B kenar çubuğunu raya indirir (tercih kalıcı). < 860 px **yığın**: ray · liste YA DA okuma; posta açılınca (tık, Enter, palet, bildirim) okuma tam genişlik, araç çubuğunun başında "Listeye dön" (Esc); görünüm ya da arama değişince liste. Okuma alanı 680 px'ten darsa yanıt düğmeleri yalnız ikondur (kapsayıcı sorgusu). |
| Sütun ayırıcısı | sütunlar arasındaki 1 px `--line` çizgi, iki yanına taşan 9 px görünmez tutma alanı, `col-resize`; üzerine gelince `--line-strong`, sürüklerken ve klavye odağında `--accent`. `role="separator"`, `aria-valuenow/min/max` (soldaki sütunun genişliği); ←/→ 8 px, Home/End en dar/en geniş, Enter ya da çift tık varsayılan. Kenar çubuğu 200–360, liste 320–640 ve okuma alanına en az 440 px kalır. Genişlikler kişisel tercihtir (tarayıcı deposu). |
| Odak kipi | Shift O ya da palet ("Odak kipi"); listenin başlığındaki `focus` ikonlu düğme. Kenar çubuğu ve liste gizlenir, okuma alanı tam genişlik; 52 px üst çubukta "Odak" + 12/500 `tabular-nums` ilerleme ("3/17", `role="status"`) ve "Odaktan çık · Esc". Sağda 232 px `--surface` sütunda kısayol çipli dikey eylem listesi: Arşivle E (tek birincil, `--accent`), Ertele H, Yanıtla R, Sil #, Yıldızla S, Klasöre taşı V, Etiketle L · Okunmadı say U · Atla J, Önceki posta K. Listeden çıkaran eylemden sonra sıradaki işlenmemiş posta 120 ms saydamlıkla gelir; geri alma (toast, Ctrl Z) postayı kipe de geri getirir. Hepsi bitince boş durum ("Gelen kutusu bitti" + ne yapılabilir, Odaktan çık / Ertelenenleri aç). |
| Seçici (V / L) | 440 px, palet gibi (`--paper`, köşe 16, `--shadow-lg`); başlık 12/600 `--ink-3`, 40 px arama girdisi, 38 px satırlar (klasörler ağaç girintili, etiketler renk noktalı, takılı etiket `check`), seçili satır `--sel`; yazarak bulanık süzülür, eşleşen parça 600 + alt çizgi. Taşıma ve etiket mevcut komutlarla, geri alınabilir. Etiket yoksa boş durum + "Etiket oluştur". |
| Kısayol sayfası (?) | 920 px pencere, üç grup (Eylemler · Gezinme · Uygulama), her satırda kısayol çipleri ve açıklama; Esc ya da ? kapatır. Ayarlar › Güncellemeler › Klavye kısayolları aynı listeyi (`KEY_GROUPS`) gösterir. |
| Arama çipleri | arama sonuçlarının başlığı altında: Kimden, Tarih ve Hesap (çok hesapta) menülü; Ekli ve Okunmamış aç-kapa. 28 px, köşe 999, 12/500, `--line-strong` kenar; seçili `--accent-soft` + `--accent-text`, değerli çipte değer ve kaldır (×) düğmesi. Seçim sorgu metnine işleç olarak yazılır (`from:`, `after:`, `has:ek`, `is:okunmamış`, `hesap:`); çipin durumu metinden okunur. Arama başlığına basınca sorgu palette düzenlenir. |
| Kenar çubuğu öğesi | 34 px, köşe 8; etkin öğe `--paper` zemin (koyuda `--raised`). Sayaç 12/500 sağda, `tabular-nums`, tek sütunda hizalı. |
| Liste satırı | 3 satır (gönderen+saat, konu, önizleme), 8 px okunmamış noktası, 34 px avatar; seçili `--sel`; üzerine gelince sağ üstte Arşivle / Ertele / Sil eylemleri saati örter. |
| Okuma alanı | araç çubuğu 52 px (Arşivle · Ertele · Sil, 1×18 `--line` ayraç, Klasöre taşı · Okunmadı say · Sabitle · Etiketle); konu 24/600 (alan 680 px'ten darsa 19/600, tarih alıcı satırında); önceki iletiler tek satıra katlanır, tek iletide "1 ileti" satırı yoktur; seçili iletinin yanıtla / ilet düğmeleri yalnız araç çubuğundadır; gövde 68ch; ekler 252 px kartlar; altta hızlı yanıt kutusu: boş ve odaksızken tek satır, hazır yanıt çipleri, alıcılar ve Gönder odakla açılır. |
| Uzak içerik şeridi | koruma ikonu + "Uzak görseller ve izleme pikselleri engellendi" + "Bu göndericiye izin ver". Toplu gönderim şeridiyle ("Abonelikten çık") birlikteyse ikisi tek kutuda (`--surface`, `--line` kenar, köşe 10), aralarında 1 px `--line` çizgi. Gönderen satırında ad adresin kendisiyse adres yinelenmez. |
| Özgün renkler geçişi | gönderen satırında (hızlı okumada başlık çubuğunda) `contrast` ikonlu düğme; yalnız koyu temada ve HTML postada, `aria-pressed`; basılıyken `--accent-soft` zemin + `--accent-text`. Çerçeve yeniden yüklenmez, yalnız renkler değişir. |
| Toast | ters renk (`--ink` zemin), alt ortada, "Geri al" eylemi, 5 sn. Kısayol ipucu (masaüstü): metnin yanında soluk "Kısayol" + ters renkli kısayol çipi. |
| Bildirim kartı | 372 px, köşe 14, `--shadow-card` (pencere 412 px: kartın çevresinde 20 px saydam dolgu); başlık satırı (logo, hesap, zaman, sessize al, kapat), avatar 40, gönderen / konu / 2 satır önizleme, eylemler Aç + seçilen en çok üç bildirim düğmesi (varsayılan Yanıtla · Sil · İstenmeyen), altta 2 px geri sayım çizgisi (üzerine gelince durur). Kartın boş yerine ya da simgeye (logo, avatar) çift tık ana pencereyi öne getirip postayı açar. Yerinde yanıt alanı, onay satırı ve hata: §5.1. En çok 3 kart, fazlası "N posta daha" özeti. |
| Hızlı okuma | 440×700 pencere; başlık çubuğunda Üstte tut, Uygulamada aç, Kapat; altta hazır yanıt çipleri ve yanıt kutusu. |
| Yazma | Kimden / Kime (çipler) / Konu alanları, sade biçim çubuğu, "Gönder" + "Sonra gönder" bölünmüş düğmesi (kısayol yalnız düğmedeki "Ctrl Enter" çipinde), gönderdikten sonra 10 sn geri alma. Mobilde Bilgi ve Gizli tek ikon düğmede (`chevronDown`, 44 px) birlikte açılır; telefon genişliğinde (≤ 420 px) imza seçici yalnız ikon, tam ad erişilebilir adda. Alıcı eklenince "En az bir alıcı ekle." kalkar. |
| Komut paleti | 620 px, üstte 19 px arama girdisi; bölümler Arama · Eylemler · Postalar · Kişiler; ok tuşları + Enter. Her komutun kısayolu sağda çip olarak yazar. Komutlar iki dilin adlarıyla ve eşanlamlılarla bulanık eşleşir (Türkçe harf ve aksan katlanır); boş palette sık kullanılanlar üstte. Eşleşen parça renkle değil 600 + alt çizgiyle. İşleç tamamlama: `from:` kişi, `after:` / `before:` hazır tarih (bugün, bu hafta, bu ay, son 30 gün), `hesap:` hesap önerir; değer boşken öneriler, yazılınca Enter arar, Tab ilk öneriyi yazar. |
| Girdi | 44 px (form) / 32 px (satır içi), `--line-strong` kenar; odakta `--accent` kenar + 3 px `--accent-soft` halka. |
| Kısayol çipi | 20–22 px, köşe 5, `--line-strong` kenar, 12/500. |
| Menü | `--raised`, köşe 12, `--shadow`, 36 px satırlar; etiket kadar genişler (220–440 px, kırpılmaz), konum pencereye 8 px payla sıkıştırılır. Kısayol sağda kısayol çipiyle, sayı / adres / tarih soluk 12 px metinle. Mobilde alt sayfa. |
| Devre dışı | saydamlık tek değer: `--dim-disabled` (0.45); menü satırında saydamlık yerine `--ink-3` metin. |
| Kilit ekranı | parola kilidi açıkken (varsayılan kapalı; açılışta ve "her açışta sor" ile pencere yeniden açılınca) pencerenin gövdesi yerine gelir: `--paper` zemin, ortada 360 px panel; logo 40, başlık 24/600 "Mailhere kilitli", 15 `--ink-2` açıklama (neden kilitli, arka planda ne sürüyor), "Parola" etiketi + 44 px girdi (`autocomplete="current-password"`, odak otomatik, sağında göster/gizle ikon düğmesi), Caps Lock açıkken 12 `--amber-text` uyarı, hata 12 `--danger` (`role="alert"`, "ne oldu + ne yapılabilir"), bekleme sayacı 12 `--ink-2` (`role="status"`), tam genişlik "Kilidi aç" (ekranın tek birincil düğmesi), altında `btn-ghost` "Parolamı unuttum". Unutma paneli aynı yerde: 56 px `--accent-soft` disk içinde `alert`, üç olgu satırı (ne silinir, ne kalır, ne yapılır), "Vazgeç" ve `--danger` metinli yumuşak "Yerel veriyi sil ve baştan başla". Başlık çubuğu (sürükleme, tema, pencere düğmeleri) kalır; arama, kenar çubuğu, liste ve kısayollar yoktur; başlıkta okunmamış sayısı yazılmaz. İkincil pencereler (hızlı okuma, yazma) `compact` sürümü alır (320 px, 19 px başlık, unutma yolu yok). Ayarlar › Gizlilik ve güvenlik › Parola kilidi: durum satırı ("Kilidi kur" küçük birincil ya da `--ok-text` "Açık" + "Parolayı değiştir" / "Kilidi kapat" yumuşak düğmeleri), "Pencereyi her açışta parola sor" anahtarı; iletişim kutusu 440 px (`--r-palette`, `--shadow-lg`): kilit ikonu, 19/600 başlık, parola alanları (yeni parola iki kez, 12 px güç metni Zayıf `--amber-text` / Orta / Güçlü `--ok-text`), `--surface` zeminli uyarı kutusu ve zorunlu onay kutusu. |
| Boş durum | ikon 56 px `--accent-soft` disk içinde (`--accent-text`, 26 px), başlık 19/600, gövde `--ink-3` en çok 32ch; liste ve mobil ekranlarda aynı. Tek tanım `global.css` (`.empty`, `.empty-icon`, `.empty-title`, `.empty-body`). Sessiz yer tutucu (`.empty.quiet`: okuma alanı "Okumak için bir posta seç", kurallar, planlananlar, seçici) disksiz simge ve 15 px başlık taşır. Metin görünüme göre konuşur: arama sonucu "Sonuç yok", Ertelenenler, Yıldızlılar, Taslaklar, Gönderilenler, Arşiv, Çöp ve klasörün kendi metni var; gelen kutusu "Burası sakin". |

Boş durumlar ve hatalar her zaman iki şey söyler: **ne oldu** ve **ne yapılabilir**.

### 5.1 Bildirim kartı: düğmeler, yanıt, onay

- **Düğmeler.** Birincil eylem "Aç" (doğrulama kodu postasında "Kodu kopyala" birincil, "Aç" ikincil). Yanında Ayarlar › Bildirimler › **Bildirim düğmeleri**'nde seçilen en çok üç düğme, sabit sırayla: Yanıtla · Okundu · Arşivle · Sil · İstenmeyen (varsayılan Yanıtla, Sil, İstenmeyen; hiçbiri seçilmezse yalnız "Aç"). Sıra kartın tam iç genişliğinde, tek satır, 32 px yumuşak düğmeler ve kısa etiketler; erişilebilir ad ve ipucu eylemi tam söyler ("Okundu say", "İstenmeyen olarak işaretle"), görünen etiketi içerir. Etiketler sığmazsa (kod kartı, uzun dil) seçilen düğmeler sağa toplanıp 32×32 ikon düğmeye iner (`reply`, `check`, `archive`, `trash`, `spam`); taşma ve kırpma yoktur. Android aynı seçimi bildirim düğmesi olarak gösterir; seçim cihaza özgüdür, aktarımla taşınmaz.
- **Yanıt alanı.** "Yanıtla" kartı yerinde büyütür (pencere yüksekliği izler; kart penceresi odak çalmadan açılır, "Yanıtla"ya basınca odak alır): "Kime: …" 12 `--ink-2` (postada Reply-To varsa o), odaklanmış kutu 1 satırdan 4 satıra büyür (sonra içinde kayar), altta soluk "Ctrl Enter" ipucu, Vazgeç ve Gönder (kartın tek birincil düğmesi). Ctrl/Cmd Enter gönderir, Esc ve Vazgeç kapatır (yazılan kartta kalır, odak "Yanıtla"ya döner). Alan açıkken geri sayım yoktur, kart kendiliğinden kapanmaz. 200 ms saydamlık + 4 px kayma.
- **Onay satırı.** Eylemden sonra kart tek satıra iner (başlık ve önizleme kalkar): `--ok` ikon (`check`; yanıtta `send`), 15/500 ne olduğu ("Silindi", "Arşivlendi", "Okundu sayıldı", "İstenmeyen'e taşındı") ve 12 `--ink-3` "gönderen · konu", "Geri al" (yumuşak, küçük) ve Kapat. 5 sn sonra kart kapanır (üzerine gelince durur). Geri al taşınanı gelen kutusuna, okunduyu okunmamışa döndürür ve kartı posta haline (geri sayım baştan) getirir. Yanıtta satır "Yanıt giden kutusunda" + "N sn içinde gider · Kime" der; süre giden kutusunun geri alma süresidir ve durmaz; Geri al gönderimi iptal eder, metin kutuya döner. Gönderim yetişmişse "Yanıt çoktan gitti …" bilgisi Geri al'sız kalır. Odak karttaysa "Geri al"a geçer (onay satırında odak geri sayımı durdurmaz).
- **Hata.** Kartın içinde `alert` ikonu (`--danger`) + 12 `--ink-2` "Olmadı: …" (ne oldu + ne yapılabilir; ör. "Bu hesapta İstenmeyen klasörü yok. Postayı uygulamada aç ve bir klasöre taşı."), `role="alert"`. Hata yazan kart kendiliğinden kapanmaz; yanıtta metin kutuda kalır.
- **Geri sayım** posta halinde üzerine gelince ya da klavye odağı karttayken durur. Yanıt yazılan ya da geri alma bekleyen kart, yeni kartlar gelince "N posta daha" özetine düşmez.
- **Ayar.** Ayarlar › Bildirimler › Bildirim düğmeleri: beş anahtar (ikon, ad, kısa açıklama), satırın tamamı etiket; üçü seçiliyken diğerleri devre dışı ve altında "Üç düğme seçili. Başka birini seçmek için önce birini kapat." (`role="status"`). Masaüstünde altında kartın düğme sırasının önizlemesi ("Kartta"); mobilde 56 px satırlar, ayraç etiket hizasından.

### 5.2 İstenmeyen koruması, doğrulama kodu, kalıcı silme (0.11)

- **Şüpheli posta uyarısı** (`lib/mail/SpamNotice.svelte`; okuma alanı, konuşma görünümü, mobil okuma ve hızlı okuma). Gönderen satırının altında tek kutu: `--surface` zemin, 1 px `--line` kenar, köşe 10; renkli kenar çizgisi ve iç kart yok. Solda 18 px `alert` ikonu (`--amber`), başlık 15/600 `--amber-text` "Bu posta şüpheli görünüyor", altında her neden için bir satır 15 `--ink-2` (sözleşmedeki sırayla, en ağırı önce), en altta 32 px yumuşak düğmeler (mobilde 44; sığmazsa alt satıra iner): **İstenmeyen'e taşı** (posta zaten o kutudaysa ya da hesapta İstenmeyen kutusu yoksa yok), **Göndereni engelle** (gönderen zaten engelliyse yok), **Güvenli**. Kutu varken tek satırlık gönderen uyarısı gösterilmez. Hızlı okuma penceresinde yalnız başlık ve nedenler (düğmesiz). Eylemler `guard.svelte.ts` üzerinden: toast + Geri al iki kabukta aynı.
- **İstenmeyen değil.** İstenmeyen kutusundaki postada okuma çubuğunda yanıt düğmelerinden önce yumuşak düğme (`inbox` ikonu + "İstenmeyen değil"); okuma alanı 860 px'ten darsa yanıt düğmeleri ikona iner, etiket bu düğmeye kalır; 680 px'ten darsa o da ikondur, 500 px'ten darsa çubuktan kalkar (menüde durur). "Diğer eylemler" ve satır bağlam menüsünde: İstenmeyen kutusunda "İstenmeyen değil", başka yerdeki şüpheli postada "Güvenli say", her ikisinde "Göndereni engelle" (kendi adresimizde yok).
- **Satır işaretleri.** Şüpheli satırda gönderenin yanında 14 px `alert` ikonu (`--amber`, erişilebilir ad "Şüpheli posta"). Taze doğrulama kodunda (son 60 dakika) **kod çipi** (`lib/mail/OtpChip.svelte`): 24 px, köşe 999, `--paper` zemin, `--line-strong` kenar, 12/600 `tabular-nums` öbekli kod + 14 px `copy`. Satırın son metin satırının sağında durur (rahat görünümde önizleme, sıkı görünümde konu satırı); metin çipin soluna kadar kısalır, satır yüksekliği değişmez. Çip satır düğmesinin dışında ayrı bir düğmedir: tık, çift tık, Enter ve Boşluk yalnız kopyalar, postayı açmaz. Sıkı görünümde satır eylemleri çipi örtmemek için ikinci satırda, çipin solunda açılır (saat görünür kalır).
- **Onay penceresi** (`lib/ui/ConfirmDialog.svelte`, `askConfirm` + `ConfirmHost`). Geri alınamayan eylemden önce: 460 px, `--paper`, köşe 16, `--shadow-lg`, arkası `--ground` %60 örtü; 40 px rozet (`--danger` %14 zemin + `--danger` ikon), başlık 19/600 soru ("3 posta kalıcı silinsin mi?"), gövde 15 `--ink-2` ne olacağını ve "Bu işlem geri alınamaz."ı söyler; sağ altta "Vazgeç" (yumuşak) ve eylemi söyleyen onay düğmesi (`--danger` zemin, `--paper` metin). Odak onay düğmesinde açılır ve iki düğme arasında döner; Enter onaylar (odak Vazgeç'teyse vazgeçer), Esc ve dışarı tıklama vazgeçer; pencere açıkken arkadaki kısayollar çalışmaz; kapanınca odak açan öğeye döner. `role="alertdialog"`.
- **Kalıcı silme.** Çöp ve İstenmeyen kutusundaki postada "Sil" her yerde (okuma çubuğu, # / Del, satır düğmesi, bağlam menüsü, toplu panel, odak kipi, palet) **"Kalıcı sil"** olur ve onay penceresini açar; bildirimde "Geri al" yoktur. Bu görünümlerde liste başlığının altında `--danger` metinli küçük yumuşak düğme **"Çöpü boşalt" / "İstenmeyen'i boşalt"** (liste boşken yok); onay başlığı posta sayısını söyler. Klasör görünümü yalnız o hesabın kutusunu, Çöp görünümü kapsamdaki hesapların çöpünü boşaltır.
- **Daha eski postalar.** Yerel sayfalar bitince listenin sonunda ortada küçük yumuşak düğme (`download` + "Daha eski postalar"); beklerken devre dışı, `aria-busy`, dönen `refresh` ikonu ve "Daha eski postalar alınıyor…". İnen postalar listenin sonuna eklenir, kaydırma konumu korunur. Sunucuda kalmayınca düğmenin yerinde 12 `--ink-3` "Hepsi bu kadar" (`role="status"`). Hiç posta inmediyse toast nedenini söyler: sunucuda kalmadıysa "Sunucuda daha eski posta yok", kutu henüz hazır değilse "… Biraz sonra yeniden dene." (düğme yerinde kalır). Arama, süzgeç ve sanal görünümlerde (yıldızlı, ertelenen…) yoktur.
- **Bildirim kartında kod.** Kod postasında önizlemenin altında 12 `--ink-3` "Kod" + 24/600 `tabular-nums` öbekli kod (kutu yok; kart içinde kart olmaz). Kopyalanınca (ya da "Kodu kendiliğinden kopyala" açıkken gelen kartta) aynı satırın sağında `check` (`--ok`) + 12/500 `--ok-text` "Kod kopyalandı" (`role="status"`), kart kapanana dek kalır; birincil düğme iki saniye "Kod kopyalandı" der.
- **Arama.** Çip satırının sonunda "Diğer" menü çipi: Kod içeren (`has:kod`), Şüpheli (`is:şüpheli`), Okunmuş (`is:okunmuş`) ve hazır boyutlar (`larger:1mb` …); bunlar yalnız etkinken kendi çipleriyle görünür (aç-kapa çipleri basılı, boyut değerli ve × ile kalkar). Okunmuş ve Okunmamış birlikte olmaz. Palet ipuçları ve tamamlama: `to:` / `kime:` ve `cc:` kişi, `larger:` / `smaller:` (`büyük:` / `küçük:`) hazır boyut önerir; `kimden:` `from:` gibi tamamlanır; işlecin Türkçe adını yazmak da ipucunu getirir.
- **Ayarlar › Gizlilik ve güvenlik** (masaüstü; mobil aynı ayarları kendi bölümüyle sunar, §12). Parola kilidinin altında üç bölüm: *İstenmeyen koruması* (segment Kapalı / Uyar / İstenmeyen'e taşı; açıklama seçime göre değişir), *Engellenen göndericiler* (34 px girdi + "Engelle"; adres ya da `@alanadi`; hata 12 `--danger`, `role="alert"`, ne oldu + ne yapılabilir: geçersiz, yinelenen, kendi adresi, liste dolu; 44 px satırlı liste en çok 320 px yüksekliğinde kendi içinde kayar, alan adı girdisinde soluk "alan adının tümü", "Kaldır" geri alınabilir toast verir; boş durum metni) ve *Doğrulama kodları* (iki anahtar + segment Kapalı / 1 saat sonra / 1 gün sonra).

## 6. Hareket

| Süre | Kullanım |
| --- | --- |
| 120 ms | anlık geri bildirim (üzerine gelme, basma) |
| 200 ms | durum değişimi (seçim, sekme) |
| 180–280 ms | menü, toast, pencere içeriği |
| 520 ms | **bildirim kartının gelişi** — uygulamanın tek "yazılmış anı" |

- Eğri: `cubic-bezier(.16, 1, .3, 1)`. Çıkış girişten hızlıdır. Zıplama/elastik eğri yok.
- Yalnız `transform`, `opacity`, `filter` ve gölge canlandırılır; genişlik/yükseklik/konum canlandırılmaz. Tek istisna: mobilde yüzen "Yeni posta" düğmesinin etiketi (200 ms; etiketin `max-width`'i, düğmenin `padding` ve `gap`'i); 56 px'lik tek öğe, yerleşimi etkilemez.
- `prefers-reduced-motion: reduce` iken kayma ve bulanıklık kalkar; renk ve saydamlık geçişi kalır.

## 7. İkonlar

- Kendi çizimimiz: 24 px ızgara, **1.6** çizgi, yuvarlak uç ve birleşim, dolgu yok (yıldız dolu hali hariç). Tek kaynak `app/src/lib/ui/icons.ts`, tek bileşen `Icon.svelte`.
- Başka kütüphane ikonu, emoji ya da unicode sembolü ikon yerine kullanılmaz.
- Boyutlar: 14 (satır içi işaret), 16 (küçük düğme, kenar çubuğu satırı), 18 (araç çubuğu, ikon rayı), 28–32 (boş durum).

## 8. Kısayollar

| Tuş | Eylem |
| --- | --- |
| C | Yeni posta |
| R / A / F | Yanıtla / Tümünü yanıtla / İlet |
| E | Arşivle |
| H | Ertele |
| S | Yıldızla |
| U | Okunmadı say |
| P | Sabitle / sabitlemeyi kaldır |
| Del | Sil |
| J / K | Sonraki / önceki posta |
| Shift J / Shift K | Seçimi sonraki / önceki satıra genişlet |
| Ctrl A | Görünen tüm satırları seç |
| Enter | Seçili postayı aç |
| Ctrl K | Komut paleti |
| F5 | Postaları al (bağlantılar yenilenir, gelen kutuları eşitlenir) |
| Ctrl Enter | Gönder |
| Ctrl Z | Son işlemi geri al |
| Esc | Seçimi bırak / kapat / geri |
| V / L | Klasöre taşı / etiketle seçicisi |
| G sonra I / S / T / D / A / H / # | Gelen kutusu / Yıldızlılar / Gönderilenler / Taslaklar / Arşiv / Ertelenenler / Çöp |
| Shift O | Odak (tek tek işleme) kipi |
| ? | Kısayol sayfası |
| / | Arama (komut paleti) |
| Ctrl B | Kenar çubuğunu daralt / katman olarak aç |
| Ctrl + / Ctrl - / Ctrl 0 | Arayüz ölçeği büyüt / küçült / sıfırla |

Kısayollar metin girdisinde odak varken tek harfli tuşlarda çalışmaz (ölçek kısayolları çalışır).

Odak bir düğmeye Sekme ile taşındıysa Enter ve Boşluk o düğmeyi çalıştırır (araç çubuğu, satır eylemi); fareyle basılmış düğmede odak kalsa da Enter seçili postayı açar, Boşluk okuma alanını kaydırır. Menüde ve iletişim kutusunda Enter her zaman odaktaki öğenindir. Del / #, Çöp ve İstenmeyen kutusunda onay isteyerek kalıcı siler (§5.2).

İki tuşlu gezinme: G'den sonra sağ altta 12 px ipucu (`--raised`, `--shadow`) ikinci tuşları listeler; 1,5 sn içinde tanınmayan tuş ya da Esc zinciri bitirir ve tek harf eylemi tetiklemez. Sil için # ve Del ikisi de çalışır; arayüzde # yazılır.

Kısayol öğretimi: fareyle yapılan arşivle, ertele, yanıtla, sil, yıldızla ve okunmadı say eylemlerinden sonra toast kısayolu bir kez söyler (eylemin kendi toast'ına eklenir; toast'sız eylemde kısa ipucu toast'ı). Eylem başına en çok 3 kez; kısayol klavyeyle kullanıldıysa o eylem öğrenilmiş sayılır. Klavyeyle basılan düğme öğretmez. Ayarlar › Genel › "Kısayol ipuçları" kapatır (kişisel tercih).

Çoklu seçim: Ctrl (Cmd) + tık satırı tek tek işaretler, Shift + tık aralık seçer; satırın avatarı üzerine gelince çıkan seçim düğmesi de aynı işi yapar. İşaretli satır `--sel` zemini alır. Birden çok satır işaretliyken okuma alanının yerine toplu işlem paneli gelir (sayı, Arşivle, Sil, Okundu/Okunmadı, Yıldızla, Ertele, Klasöre taşı, Etiketler, Sabitle, Seçimi bırak); her eylem sayılı bildirimle geri alınabilir.

Sabitleme ve etiketler yalnız bu bilgisayarda tutulur; sunucuya bayrak ya da klasör yazılmaz. Sabitlenenler gelen kutusu ve klasör görünümlerinde "Sabitlenenler" grubunda en üstte durur. Etiket rengi hesap rengi gibi kullanıcı verisidir: sınırlı paletten seçilir (`TAG_COLORS`), listede 8 px nokta, okuma alanında renkli noktalı çip olarak görünür.

## 9. Metin ve dil

- Arayüz Türkçe (varsayılan) ve İngilizce. Metinler `app/src/lib/i18n` sözlüklerindedir; bileşende sabit metin yazılmaz.
- Düğme yaptığı eylemi söyler ("Arşivle", "Hesabı ekle"); "Tamam", "Gönder" dışında genel sözcük yok.
- Sesli, kısa, sakin. Ünlem yok, emoji yok, teknik jargon yalnız ayarlarda.
- Türkçe büyük/küçük harf dönüşümü `toLocaleUpperCase('tr')` ile yapılır (i/İ, ı/I).

## 10. Erişilebilirlik

- Tüm etkileşimli öğeler gerçek `<button>`, `<a>`, `<input>`; tıklanabilir `div` yok.
- Görünür odak halkası: 2 px `--accent`, 2 px ofset (`:focus-visible`).
- Yalnız renkle bilgi verilmez (okunmamış: nokta + kalın yazı; yıldız: ikon + etiket).
- Dokunma/tıklama hedefi en az 28 px, birincil hedefler 34 px+. Görünüşü küçük kalması gereken denetimler hedefini görünmez kenarla (`::before`) büyütür: metin bağlantı düğmesi (`.link`, ≈ 29 px; mobilde ≥ 44), anahtar (56×44); arama çipinin kaldır düğmesi 28×28, renk seçici 28 px.
- Seçim, imleç, kaydırma çubuğu ve odak halkası paletten temalandırılır.

## 11. Platform

- Pencereler kendi başlık çubuğunu çizer (46 px ana, 40–42 px ikincil); küçült / büyüt / kapat sağda, kapatın üzerine gelince `#C42B1C`.
- Uygulama kapatılınca tepside kalır; tepsi ikonunda okunmamış sayısı (ipucu arayüz dilinde: "Mailhere · 3 okunmamış" / "Hepsi okundu"). Tepsi menüsü: Mailhere'yi aç, Postaları al, Yeni posta, Bildirimleri 1 saat sessize al, ayraç, Çık. Pencere ilk kez tepsiye gizlenince bir kez sistem bildirimi: "Mailhere arka planda çalışmayı sürdürüyor; tepsideki simgeden açabilirsin." Linux'ta simgeyi gösterecek tepsi yoksa (AppIndicator kitaplığı ya da StatusNotifier / X11 tepsisi yok, ör. eklentisiz GNOME) pencere gizlenmez, simge durumuna küçülür.
- Açılışta başlama (Ayarlar › Genel › Başlangıç › "Açılışta başlat", varsayılan açık): satır adı + açıklama "Bilgisayar açılınca Mailhere tepside başlar ve postaları denetler; pencere açılmaz." ve sağda anahtar. Oturum açılınca `--tepside` ile başlar: pencere açılmaz, tepsi simgesi görünür, eşitleme ve kartlar çalışır; tepsi yoksa pencere simge durumunda açılır. Elle açılış ve ikinci açılış pencereyi gösterir. Kayıt yazılamazsa anahtar son duruma döner, toast nedeni ve çözümü söyler. Beklerken anahtar devre dışı bırakılmaz (odak kaybolmaz).
- Linux Wayland'de bildirim kartı konumlanamıyorsa işlem düğmeli sistem bildirimi kullanılır.
- Arayüz ölçeği %90 / 100 / 110 / 120 / 135 / 150: Ctrl + / Ctrl - / Ctrl 0 ve Ayarlar › Genel (yalnız masaüstü). Tauri'de web görünümü yakınlaştırması (`setZoom`; CSS piksel oranı değişir, yazı ölçeğinin oranları korunur, dar pencere kipleri ölçekli genişliğe göre seçilir), tarayıcıda kök öğeye CSS `zoom`. Kişisel tercih, tarayıcı deposunda; mobil kabukta etkisiz.

## 12. Mobil uyarlama

Android sürümü aynı arayüz kodundan (`app/`) derlenir; kabuk `mobile` olunca mobil bileşenler yüklenir. Yukarıdaki jeton, yazı, renk, ikon ve hareket kuralları **aynen** geçerlidir; bu bölüm yalnız ölçü ve gezinmeyi uyarlar.

**Ölçüler**

| Öğe | Mobil |
| --- | --- |
| Dokunma hedefi | en az 44×44, birincil eylem 48 |
| Liste satırı | 72 px (sıkı görünüm 60), sistem yazı ölçeğiyle orantılı büyür; sol oluk 8 px: okunmamış noktası (8 px) + 40 px avatar, metin 78 px'ten başlar. Avatar ayrı düğmedir (52 px hedef): dokunmak çoklu seçimi başlatır. Birleşik görünümde (birden çok hesap, hesap seçili değil) saatin solunda 8 px, köşe 2 hesap rengi karesi (yuvarlak okunmamış noktasıyla karışmaz); renkli kenar çizgisi yok |
| Uygulama çubuğu | 56 px; listede `--surface` zemin, başlık içerikte (aşağıda) |
| Liste başlığı | **büyük başlık**: 24/600 görünüm adı + 12/500 `--ink-3` okunmamış sayısı, kaydırılan alanın başında; içerik akınca uygulama çubuğuna 19/600 kopyası belirir (120 ms saydamlık), alt çizgi o zaman çıkar. Çevrimdışıyken altında 12 `--ink-3` **durum satırı**: "Çevrimdışı · N gönderim bekliyor" (giden kutusunda zamanı gelmiş gönderimler) ya da "Çevrimdışı · değişiklikler bağlantı gelince eşitlenir"; bağlantı gelince 200 ms'de söner; engelleyen iletişim kutusu yok |
| Kategori çipleri | gelen kutusunda büyük başlığın altında, 32 px (alt sınır), köşe 999, `--line-strong` kenar; seçili `--accent-soft` zemin + `--accent-text`; adın yanında okunmamış satır sayısı 12/500 `--ink-3` (seçilide `--accent-text`; sayı yoksa yazılmaz, 99+); satır yatay kayar ve içerik akınca üste **yapışır** (`position: sticky`, kaydırıcının doğrudan çocuğu); dokunma alanı görünmez kenarla 44 |
| Okuma şeridi | **tek alt şerit**, 56 px: geniş "Yanıtla" (`--accent-soft` zemin + `--accent-text`, köşe 12, 44 px), Arşivle, Sil, "Diğer eylemler" (44 px ikon düğmeler). Ayrı hızlı yanıt kutusu yoktur; posta, uygulama çubuğu ve şerit dışındaki tüm alanı alır |
| Yanıt alanı | "Yanıtla" şeridi yerinde açar (280 ms, yalnız transform + opacity; azaltılmış harekette anlık): başta "Kime: …" (12 `--ink-2`), "Tam ekran yaz" ve kapat (44 px); altında hazır yanıt çipleri (kutu boşken), tek satırdan büyüyen kutu ve 40 px yuvarlak gönder. Zemin `--raised`, üstte `--line` |
| Başparmak bölgesi | sağ altta, güvenli alanın üstünde, 12 px arayla: **arama** (48 px yuvarlak, `--paper` + `--line`, gölgesiz) ve **yeni posta** |
| Yüzen "Yeni posta" düğmesi | **genişletilmiş**: 56 px yükseklik, kalem ikonu + "Yeni posta" etiketi, köşe 16, `--accent` + `--shadow`; ekranda tek birincil. Liste aşağı kaydırılınca etiket 200 ms'de kapanır (56 × 56, yalnız ikon), yukarı kaydırılınca ya da başa varınca geri gelir; yön değişimi 12 px'ten sonra sayılır |
| Gezinme satırı | 48 px (çekmece, alt sayfa menüsü); köşe 10 |
| Bölüm başlığı | 12/600 `--ink-3`, üstte 10 px boşluk (`.m-section`) |
| İkon | masaüstü boyutlarına 22 eklenir (çubuk ve satır eylemleri) |
| Yazı | ölçek 12 / 15 / 19 / 24 / 30 değişmez; okumada konu **19** (masaüstünde 24); liste başlığı 24 |
| Alt sayfa satırı | 48 px, köşe 16 (`--r-palette`), `--raised` + `--shadow-lg` |
| Çekmece | sol, 300 px, `--ground`; başlıkta **hesap kimliği** (36 px renkli rozet, ad 15/600, adres 12 `--ink-2`; dokununca hesap ayarları), çok hesapta marka satırı |
| Boş durum | 56 px `--accent-soft` disk içinde 26 px `--accent-text` ikon, başlık 19/600, gövde `--ink-3` 32ch |
| Ayar listesi | 56 px satır (hesap 64), satırlar etiket hizasından başlayan `--line` çizgiyle ayrılır (tam genişlik değil), gruplar 20 px boşlukla |
| Satır işaretleri | şüpheli postada (`spam`) ilk satırda 14 px `alert` ikonu, `--amber`, erişilebilir adı "Şüpheli posta"; arama ekranının sonuç satırında da aynı ikon gönderenin yanında durur. Taze kod postasında (`otp`, son 60 dakika) konu satırının sağ ucunda **kod çipi** (`OtpChip`: 24 px, köşe 999, öbekli kod + `copy`); konu çipe 8 px yer bırakır, satır yüksekliği değişmez. Çip satır düğmesinin içinde değil üstündedir; dokunma alanı görünmez kenarla 44 px. Dokunmak kodu kopyalar (toast "Kod kopyalandı"), postayı açmaz, kaydırma ve uzun basış başlatmaz; seçim kipinde çip gizlenir |
| Listenin sonu | yerel sayfalar bitince ortada yumuşak düğme "Daha eski postalar" (`arrowDown`, 44 px); beklerken düğme yerinde kalır ("Daha eski postalar indiriliyor…", `aria-busy`, ikon döner); sunucuda kalmayınca 12 `--ink-3` "Hepsi bu kadar" (`role="status"`). Altında yüzen düğmelerin payı (104 px). İnen postalar düğmenin yerinde belirir, kaydırma konumu korunur. Arama, kategori ve süzgeçte çıkmaz |
| Onay alt sayfası | geri alınamayan işlemde (`ConfirmSheet`): başlık soru ("3 posta kalıcı silinsin mi?"), 15 `--ink-2` sonuç ("Bu işlem geri alınamaz; sunucudan da silinir."), iki yumuşak düğme 48 px: Vazgeç (ilk odak) ve `--danger` metinli onay (ikon + eylemin adı). Yan yana; sığmazsa alt alta. Örtü, Esc, aşağı kaydırma ve geri tuşu vazgeçer |
| Ekler alt sayfası | "Ekler": her ek 56 px satır — dosya rozeti, ad (kısalır), boyut; satırın kendisi açar, sağda 44 px `download` (Kaydet) ve `share` (Paylaş) ikon düğmeleri, erişilebilir adları dosya adını söyler |
| Kilit ekranı | tüm kabuğun yerine geçer (`m-screen`): güvenli alan + 24 px kenar, panel genişliği ekrana uyar; girdi ve "Kilidi aç" 48 px, göster/gizle ve "Parolamı unuttum" 44 px; metin "Uygulamaya dönüldü…" (yeniden kilitleme) ya da "Postaları almak için…" (açılış). Ayarda anahtarın adı "Uygulamaya dönünce parola sor" (1 dk eşiği) |

**Gezinme**

- Alt sekme çubuğu yok. Sol çekmece kenar çubuğunun karşılığıdır; **yalnız menü düğmesiyle** açılır (kenardan kaydırma Android'in geri hareketine bırakılır), örtüye dokunma, Esc ya da sola kaydırma kapatır: başlıkta hesap kimliği (tek hesap) ya da marka (çok hesap); görünümler (gelen kutusu, elek, ertelenen, bekleyen, yıldızlı, taslak, gönderilen, arşiv, çöp; 15/500, etkin 600 `--paper`/`--raised`); "Klasörler" bölümü (tek hesapta bölüm adı, çok hesapta katlanır hesap başlıkları; klasör satırı 15/400, ikon `--ink-3`); etiketler; kayıtlı aramalar; altta eşitleme durumu, Şimdi eşitle, tema ve Ayarlar.
- Yığın: liste → okuma → yazma; ayarlar yığına itilir. Her itme `history.pushState`; geri tuşu önce açık çekmece / alt sayfa / menüyü, sonra okuma ekranının yanıt alanını kapatır (yazılan korunur, şerit "Yanıta devam et" der), sonra yığından çıkar, kökte uygulamayı kapatır. Yanıt alanının üstüne alt sayfa açılabilir (katman yığını); "Tam ekran yaz" alanın girdisini yazma ekranına devreder.
- Menüler mobilde alt sayfa (`Sheet`) olarak açılır. Toast aynı kalır, alt çubuğun üstünde durur.
- Kaydırma: yön başına **ayarlanır** (Ayarlar › Genel › Kaydırma ve okuma; seçenekler ikon + adla, değer satırında da ikonuyla): Arşivle (`--accent`), Sil (`--danger`), İstenmeyen (`--danger`; hesabın `junk` rollü kutusuna taşır, kutu yoksa satır geri yaylanır, `haptic('reject')` ve "ne oldu + ne yapılabilir" toast'ı), Klasöre taşı (`--ink-2`; satır yerine döner, klasör seçici alt sayfası açılır, seçilince taşınır), Yarına ertele (`--amber`), Okundu / okunmadı (`--accent`), Sabitle (`--ink-2` zemin + `--paper`), Yok (o yön kapalı, satır yalnız 24 px direnir). Varsayılan sola Arşivle, sağa Ertele. Eşiğe (%40) kadar zemin nötr: `--paper` + `--ink-3` ikon; eşik geçilince zemin eylemin jetonuyla dolar, metin `--accent-ink`, ikon 120 ms'de 1.15'e büyür ve bir kez titreşir (`haptic('tick')`, yalnız Android). Bırakınca satırı çıkaran eylemde satır kenardan çıkar, okundu, sabitle ve klasör seçicide yerine döner; her eylem geri alma toast'ıyla gelir. 200 ms dönüş, yalnız `transform`; `prefers-reduced-motion` iken anlık.
- Çoklu seçim: avatara dokunmak ya da uzun basış (450 ms, `haptic('confirm')`) başlatır; seçim çubuğunda görünür adlı "Tümünü seç". Aşağı çekme eşitler.
- Okumada tek şerit: Yanıtla · Arşivle · Sil · Diğer eylemler (başta Tümünü yanıtla ve İlet, sonra taşı, etiket, sabitle, ertele…). Yıldız ve "okunmadı say" uygulama çubuğunda.
- Arşivleyip silince (taşı, ertele de): ayara göre listeye dönülür (varsayılan), listede bir alttaki ya da bir üstteki posta aynı ekranda açılır ve okundu sayılır; komşu yoksa listeye dönülür. Geri alınca ekran geri gelen postaya döner.
- **Çöp ve İstenmeyen** (`purgeRole`): "Sil" her yerde **"Kalıcı sil"** olur ve onay alt sayfası açar; geri alma toast'ı yoktur ("Posta kalıcı silindi"). Kaydırmada satır yerine döner, onay sonra gelir; seçim çubuğu Arşivle · Kalıcı sil · İstenmeyen · Diğer (İstenmeyen kutusunda "İstenmeyen" düğmesi yoktur); okuma şeridinde çöp ikonu "Kalıcı sil" adını alır (posta o kutulardaysa, hangi görünümden açılırsa açılsın). Uygulama çubuğu menüsünün sonunda `--danger` **"Çöpü boşalt" / "İstenmeyen'i boşalt"** (onaylı; klasör görünümünde yalnız o hesabın kutusu, Çöp görünümünde seçili kapsam).
- **Gönderici eylemleri:** okumada "Diğer eylemler"in sonunda `--danger` "Göndereni engelle" (ad kısa; kimin engellendiğini geri alınabilir toast söyler). Posta İstenmeyen kutusundaysa menünün **başında** "İstenmeyen değil", şüpheliyse (ve İstenmeyen'de değilse) engellemenin üstünde "Güvenli say". İstenmeyen kutusunda "İstenmeyen" kaydırması "İstenmeyen değil"dir (`inbox` ikonu, `--accent`). Seçim çubuğunun "Diğer" menüsü bu eylemleri yalnız **tek** posta seçiliyken taşır. Şüpheli postanın uyarı kutusu masaüstüyle ortak okuma bileşenindedir (`MessageView`); mobil ayrıca kutu çizmez.
- **Ekler:** ek kartı eki açar; kartların altındaki tam genişlik yumuşak düğme "Ekleri kaydet ya da paylaş" (ve "Diğer eylemler"deki aynı adlı giriş) Ekler alt sayfasını açar. Kaydedilince sayfa kapanır ve toast "Kaydedildi" der; kullanıcı sistemin kaydetme ekranından vazgeçerse hiçbir şey söylenmez, sayfa açık kalır; hata dosya adıyla söylenir ("… kaydedilemedi: ne oldu + ne yapılabilir").
- **Ayarlar › Gizlilik ve güvenlik** (mobil ek, `MobileGuard`): "İstenmeyen koruması" (seçim satırı → alt sayfa: Kapalı / Uyar / İstenmeyen'e taşı; satırın açıklaması seçime göre konuşur), "Engellenen göndericiler" (48 px satırlar, `block` ikonu, 44 px "Kaldır" + geri alma toast'ı; boş durum ne yapılabileceğini söyler; altında etiketli 44 px girdi + "Engelle", hata girdinin altında 12 `--danger`, `role="alert"`), "Doğrulama kodları" (iki anahtar + "Kod postalarını sil": Kapalı / 1 saat sonra / 1 gün sonra). **Ayarlar › Genel**'e "Koyu tema › AMOLED siyah" anahtarı eklenir (§2.2).
- Arama tam ekrandır ve alanı **altta**, klavyenin hemen üstündedir (geri düğmesi alanın solunda); boşken son aramalar (yalnız bu cihazda, en çok 6, "Geçmişi sil") ve işleç ipuçları alttan dizilir. Komut paleti ve klavye kısayolları yoktur; bildirim kartı, hızlı okuma ve pencere düğmeleri yoktur (işletim sistemi bildirimi kullanılır).
- Yazma: Kime boş ve odaktayken son yazışılan 5 kişi çip olarak (40 px, köşe 999; önce gönderilenlerin alıcıları, sonra Kişiler'den göndericiler); Gönder'e uzun basış "Sonra gönder" alt sayfasını açar (`haptic('confirm')`).

**Teknik**

- `index.html` görünüm alanı: `width=device-width, initial-scale=1, viewport-fit=cover, interactive-widget=resizes-content`; güvenli alan `env(safe-area-inset-*)`.
- Koyu tema aynı `data-theme`; mobil i18n anahtarları `mob.*` önekiyle. AMOLED siyah (`data-amoled`, §2.2) yalnız bu kabukta sunulur ve kabukla birlikte yüklenen `amoled.svelte.ts` uygular (kilit ekranı dahil ilk ekran doğru zeminle gelir). Android kenardan kenara çizildiği ve sistem çubukları saydam olduğu için çubukların arkası uygulama çubuğunun ve alt şeridin zeminidir: AMOLED'de onlar da siyaha (alt şerit `--raised`e) döner; `system_bars` koyu temadaki gibi açık simge ister.
- Geçişler yalnız `transform` / `opacity`, 200–280 ms; mobil kabuk tembel yüklenir, listeler sanallaştırılır, Geist önyüklenir.
- Ölçüler `app/src/styles/mobile.css` değişkenlerinde tek yerde tutulur: `--m-appbar` 56, `--m-bar` 56, `--m-row` 72 / `--m-row-compact` 60, `--m-touch` 44 / `--m-touch-lg` 48, `--m-nav-row` 48, `--m-gutter` 16, `--m-chip` 32, `--m-drawer` 300, `--m-fab` 56 (köşe 16), `--m-line` 1.3334 (15 px'te 20 px satır aralığı, birimsiz); güvenli alan `--sat/--sab/--sal/--sar`. Paylaşılan sınıflar: `.m-chip` (+ `.m-chip-n` sayı), `.m-section` (bölüm başlığı), `.m-empty` (boş durum), `.thumb` (başparmak bölgesi), `.m-fab` (+ `.m-fab-label`, `.small`), `.m-search-fab`. İkon boyutu çubuklarda 22, yüzen düğmede 22.
- **Sistem yazı ölçeği:** Android WebView kullanıcının yazı büyütmesini px yazılara da uygular. Metin taşıyan öğelerde yükseklik alt sınırdır (`min-height`; satırlar, çubuklar, çipler, menü ve çekmece satırları, düğmeler), satır aralığı birimsizdir (`--m-line`). Sanal listenin satır ve grup yükseklikleri görünmez bir ölçü metninden okunan oranla büyür (1.3× ölçekte satır 94 px). `setTextZoom(100)` ile ölçek kapatılmaz.
- **Titreşim:** yalnız Android kabuğunun `haptic` komutu (`tick` eşik, `confirm` uzun basış, `reject` ret); masaüstünde ve tarayıcıda komut yoktur, çağrı sessizce geçer.
- **Arka plan ve açılış:** Ayarlar › Genel › Başlangıç › "Açılışta başlat" masaüstüyle aynı anahtar, açıklaması "Telefon açılınca Mailhere arka planda başlar ve postaları denetler." (`mob.settings.autostartHint`); dokunma alanı 56×44. Telefonda uygulama görünmez: anlık bildirim hizmetinin bildirimi en düşük önemli kanalda (`arka-plan-sessiz`), durum çubuğunda simge yok, bildirim panelinin en altında katlı durur (Android ön plan hizmetinde bildirimin tamamen kaldırılmasına izin vermez).
- Liste sanal yerleşimi (`lib/ui/virtual.ts`) büyük başlık bloğunun yüksekliği kadar ötelenir (`scrollTop - headH`); başlık ve çipler kaydırılan alanın içindedir, satır konumları değişmez. Görünüm değişince başa dönülür; yerleşim ölçüleri değişince (yeni posta, saat) kaydırma konumu korunur.
- Seçim kipinde alt eylem çubuğu en çok dört düğmedir: Arşivle · Sil · İstenmeyen · Diğer (`more`). Diğer; okundu/okunmadı, yıldız, ertele, taşı ve etiketi alttan açılan menü sayfasında toplar (ertele, taşı, etiket aynı yerde alt menü açar). İstenmeyen klasörü yoksa ya da seçim birden çok hesaptaysa düğme nedenini söyleyen bildirim gösterir.
- Seçim kipinde uygulama çubuğu `--accent` zemin + `--accent-ink`. Örtü `color-mix(in srgb, var(--ink) 42%, transparent)`. Hareket: ekran itme 280 ms (`translateX(28px)` + opacity), çekmece 280 ms, kaydırma dönüşü ve alt çubuk 200 ms; hepsi `cubic-bezier(.16,1,.3,1)`.
- Kenardan kaydırma çekmeceyi **açmaz** (Android'in hareketle gezinmesinde sol kenar geri hareketidir); uzun basış 450 ms. Toast mobilde yüzen düğmenin ve şeridin üstünde durur.
