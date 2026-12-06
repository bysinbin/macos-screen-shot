# 📸 ScreenShot (macOS & Windows - Rust)

**macOS** ve **Windows** için geliştirilmiş, **iShot** ve **Shottr** kalitesinde, ultra hızlı, hafif ve zengin özelliklere sahip ekran alıntısı, sistem tepsisi/menubar ve işaretleme (screenshot & annotation) aracı.

Tamamen **Rust** ile geliştirilmiş olup her iki işletim sisteminin yerel grafik, pencere ve ekran yakalama API'lerini (macOS'ta AppKit/CoreGraphics, Windows'ta Win32/GDI/DWM) kullanır. Arka planda minimum kaynakla uyur ve global kısayollara anında tepki verir.

---

## ✨ Özellikler

### 1. 🎛️ Menubar (macOS) & Sistem Tepsisi (Windows)
- macOS'ta üst Menubar'da, Windows'ta ise görev çubuğu **Sistem Tepsisi (System Tray)** alanında (hem açık hem koyu tema uyumlu yüksek kontrastlı kamera simgesiyle) çalışır.
- Menüden tek tıkla:
  - 📸 **Ekran Alıntısı Al**
  - 🖥️ **Tüm Ekranı Yakala**
  - 📌 **Görsel Sabitle...**
  - ⚙️ **Ayarlar & Kısayollar...**
  - ❌ **Çıkış**

### 2. ⌨️ Özelleştirilebilir Global Kısayollar (Settings UI)
- **"Ayarlar & Kısayollar..."** penceresinden tüm global kısayolları dilediğiniz tuş kombinasyonuyla değiştirebilirsiniz:
  - **Windows varsayılanları:**
    - **Bölge Ekran Alıntısı**: `Win + Shift + A`
    - **Tam Ekran Yakalama**: `Win + Shift + X`
    - **Ekrana Sabitle**: `Alt + P`
    - Desteklenen değiştiriciler: `Win + Shift`, `Ctrl + Shift`, `Alt`, `Ctrl + Alt`, `Win + Alt`.
  - **macOS varsayılanları:**
    - **Bölge Ekran Alıntısı**: `⌥A` (Option + A)
    - **Tam Ekran Yakalama**: `⌥S` (Option + S)
    - **Ekrana Sabitle**: `⌥P` (Option + P)
- Ayarlar otomatik olarak işletim sisteminin standart ayar klasörüne kaydedilir ve anında yürürlüğe girer:
  - **Windows**: `%APPDATA%\macos_screenshot\config.json`
  - **macOS**: `~/.config/macos_screenshot/config.json`
- Otomatik panoya kopyalama, otomatik klasöre kaydetme, büyüteç aç/kapa ve görsel formatı (PNG / JPEG) seçimleri.

### 3. 🔍 Piksel Büyüteci (Loupe & Color Picker)
- İmlecin etrafındaki pikselleri **büyütülmüş ızgara** üzerinde gösterir.
- Merkezdeki hedef pikseli vurgular.
- Anlık piksel rengini **HEX (`#FF3B30`)** ve **RGB (`255, 59, 48`)** formatında görüntüler.
- **`C` tuşuyla** anında rengin HEX kodunu panoya kopyalar.

### 4. 🪟 Akıllı Pencere Yakalama (Smart Window Snapping) & Çoklu Monitör / Yüksek DPI
- Fare açık bir pencerenin üzerine geldiğinde pencereyi Z-sırasına göre otomatik algılar ve vurgular (Windows'ta DWM gerçek pencere sınırları kullanılır).
- **`Boşluk (Space)` tuşuna** basarak veya tıklayarak pencerenin tam sınırlarını seçebilirsiniz.
- Windows'ta imlecin bulunduğu monitörü otomatik algılar ve %100 / %125 / %150 / %200 DPI ölçeklemelerinde birebir piksel doğruluğuyla çalışır.

### 5. ✏️ Zengin İşaretleme Araçları (Annotation Toolkit)
- 🔲 **Dikdörtgen (`R`)**: Vurgulamak istediğiniz alanlar için kenarlıklı veya hafif dolgulu kutu.
- ⭕ **Daire / Elips (`O`)**: Oval veya dairesel alan vurgulama.
- ➔ **Vektörel Ok (`A`)**: Yönlendirme ve dikkat çekme okları.
- ✎ **Kalem (`P`)**: Serbest çizim ve karalama.
- **T Metin (`T`)**: Seçim üzerine metin ekleme.
- ① **Adım Numaratörü (`N`)**: Tıkladıkça otomatik artan `1`, `2`, `3` rozetleri.
- ▦ **Buzlama & Mozaik (`B`)**: Şifreler, e-postalar veya hassas veriler için gerçek pikselli mozaik filtresi.
- ▨ **Vurgulayıcı (`H`)**: Yarı saydam marker çizimi.
- 🎨 **Renk Paleti**: Kırmızı, Mavi, Yeşil, Sarı, Mor, Beyaz.
- ↩ **Geri Al (`Ctrl+Z` / `Cmd+Z`)** & 🗑️ **Temizle**.

### 6. 📌 Ekrana Sabitle (Pin to Screen - Floating Window)
- Seçtiğiniz ekran alıntısını masaüstünde her şeyin üzerinde yüzen (`always-on-top`) şeffaf bir pencereye dönüştürür.
- İstediğiniz yere sürükleyebilir, fare tekerleğiyle yakınlaştırıp uzaklaştırabilir, `Ctrl+C` / `Cmd+C` ile kopyalayabilir veya çift tıklayarak / `Esc` ile kapatabilirsiniz.

### 7. 📋 Dışa Aktarma Seçenekleri
- **Panoya Kopyala (`Enter` / `Ctrl+C` / `Cmd+C`)**: Çizimlerle birlikte görüntüyü doğrudan panoya atar.
- **Masaüstüne Hızlı Kaydet (`Space`)**: Masaüstüne `Ekran Resmi YYYY-MM-DD HH.MM.SS.png` olarak anında kaydeder.
- **Farklı Kaydet (`Ctrl+S` / `Cmd+S`)**: Dosya konumu ve biçimi (PNG / JPEG) seçerek kaydeder.

---

## ⌨️ Klavye Kısayolları

### Global Kısayollar (Arka Planda Dinlenir & Ayarlanabilir)
| İşlev | Windows Varsayılan | macOS Varsayılan | Açıklama |
| :--- | :--- | :--- | :--- |
| **Ekran Alıntısı** | **`Win + Shift + A`** | **`⌥ + A`** | Tam ekran overlay açar, seçim ve çizim yaptırır |
| **Tam Ekran** | **`Win + Shift + X`** | **`⌥ + S`** | Tüm ekranı tek tıkla yakalar ve panoya/klasöre kaydeder |
| **Görsel Sabitle** | **`Alt + P`** | **`⌥ + P`** | Bölge yakalama / sabitleme akışını tetikler |

### Alıntı Esnasındaki Kısayollar
| Kısayol | İşlev |
| :--- | :--- |
| **`Enter` / `Ctrl+C` (`⌘+C`)** | Seçimi çizimlerle panoya kopyalar ve çıkar |
| **`Ctrl+S` (`⌘+S`)** | Farklı kaydet iletişim kutusu açar |
| **`Space`** | Hızlı masaüstüne kaydet (veya pencere üzerine gelindiğinde pencereyi seçer) |
| **`C`** | Büyüteç altındaki pikselin HEX renk kodunu kopyalar |
| **`V`** | Seçim / Taşıma aracı |
| **`R`** | Dikdörtgen aracı |
| **`O`** | Daire / Elips aracı |
| **`A`** | Ok aracı |
| **`P`** | Kalem aracı |
| **`T`** | Metin aracı |
| **`N`** | Adım numaratörü (1, 2, 3...) |
| **`B`** | Buzlama / Mozaik aracı |
| **`H`** | Vurgulayıcı (Highlighter) |
| **`Ctrl+Z` (`⌘+Z`)** | Son çizimi geri al |
| **`Esc` / Sağ Tık** | Önce aktif aracı/seçimi temizler, ardından alıntıyı iptal edip kapatır |

---

## 🚀 Kurulum ve Çalıştırma

### Windows (Windows 10 / 11)

#### 1. Tek Komutla Derleme ve Paketleme (PowerShell)
Gömülü uygulama ikonuyla `dist\ScreenShot.exe` oluşturmak için:
```powershell
.\scripts\build_windows.ps1
```
Uygulamayı `%LOCALAPPDATA%\Programs\ScreenShot` dizinine kurup Başlat Menüsü kısayolu oluşturmak için:
```powershell
.\scripts\build_windows.ps1 -Install
```
Windows açılışında otomatik olarak Sistem Tepsisi'nde başlamasını isterseniz:
```powershell
.\scripts\build_windows.ps1 -Install -AutoStart -Run
```

#### 2. Doğrudan Cargo ile Çalıştırma (Windows)
```powershell
# Sistem tepsisi servisi olarak başlat (release modunda konsol penceresi açılmaz)
cargo run --release

# Doğrudan Ayarlar penceresini aç
cargo run --release -- --settings

# Doğrudan Ekran Alıntısı modunu başlat
cargo run --release -- --capture

# Bir görseli masaüstüne sabitle (Pin)
cargo run --release -- --pin C:\path\to\image.png
```

---

### macOS

#### 1. `.app` Olarak Paketleme & Uygulamalara Yükleme
```bash
make app
# veya
./scripts/bundle_app.sh
```
Oluşan `ScreenShot.app` dosyasını `/Applications` klasörüne taşımak için:
```bash
make install
```
Artık **Spotlight** (`⌘ + Space`) veya **Launchpad** üzerinden *"ScreenShot"* yazarak doğrudan başlatabilirsiniz.

#### 2. Cargo ile Çalıştırma (macOS)
```bash
cargo run --release
cargo run --release -- --settings
cargo run --release -- --capture
cargo run --release -- --pin /path/to/image.png
```

#### 🔐 macOS İzinleri
macOS'ta uygulamanın ekranı okuyabilmesi için **Ekran Kaydı (Screen Recording)** iznine ihtiyacı vardır:
1. **Sistem Ayarları (System Settings)** > **Gizlilik ve Güvenlik (Privacy & Security)** bölümüne gidin.
2. **Ekran Kaydı (Screen Recording)** sekmesinde terminalinize veya uygulamanıza izin verin.
