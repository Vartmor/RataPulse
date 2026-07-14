# RataPulse — Geliştirme Planı

> Your system's pulse, right in the terminal

htop benzeri, Rust + Ratatui ile yazılmış Linux süreç ve sistem yöneticisi.
Hedef çok özellikli olmak değil; **ilk açılışta anlaşılan, hızlı ve güvenli** bir TUI.

---

## 1. Ürün hedefi

MVP kullanıcıya şunları sunar:

- CPU, RAM, swap ve sistem yükünü görmek
- Çalışan süreçleri listelemek
- Süreçleri aramak, sıralamak ve incelemek
- Seçili sürece **güvenli biçimde** sinyal göndermek
- Tamamen klavye ile kullanılabilmek
- Dar terminal pencerelerinde bozulmamak

Fare desteği V1'de **yok**. Kod ve kullanım basit kalsın.

---

## 2. MVP arayüzü

```text
┌ RataPulse ─ CPU 21% ─ RAM 4.2/16 GB ─ Load 0.82 ─ Uptime 3h ────────┐
│ Search: _                                      Sort: CPU ↓          │
├───────┬────────────┬────────┬────────┬─────────┬────────────────────┤
│ PID   │ USER       │ CPU %  │ MEM %  │ STATUS  │ COMMAND            │
├───────┼────────────┼────────┼────────┼─────────┼────────────────────┤
│ 4212  │ muhammed   │ 18.4   │  3.1   │ Running │ firefox            │
│ 1934  │ muhammed   │  7.2   │  1.4   │ Sleeping│ code               │
│  892  │ root       │  1.0   │  0.3   │ Sleeping│ NetworkManager     │
├───────┴────────────┴────────┴────────┴─────────┴────────────────────┤
│ ↑↓ Move  / Search  s Sort  Enter Details  t Terminate  ? Help  q Quit│
└─────────────────────────────────────────────────────────────────────┘
```

`Enter` ile detay paneli:

```text
Process Details
──────────────────────────
PID:       4212
Name:      firefox
User:      muhammed
CPU:       18.4%
Memory:    512 MB
Started:   14:32
Command:   /usr/lib/firefox/firefox ...
```

---

## 3. Klavye düzeni

| Tuş | İşlev |
| --- | --- |
| `↑ ↓` / `j k` | Süreç seçimi |
| `/` | Arama |
| `Esc` | Aramayı veya pencereyi kapat |
| `s` | Sıralama menüsü |
| `Enter` | Süreç detayları |
| `t` | `SIGTERM` gönder |
| `K` | `SIGKILL` gönder |
| `Space` | Otomatik yenilemeyi duraklat |
| `r` | Anında yenile |
| `?` | Yardım |
| `q` | Çıkış |

Sinyaller **doğrudan** uygulanmaz:

```text
4212 numaralı "firefox" süreci sonlandırılsın mı?
[y] Evet   [n/Esc] Vazgeç
```

- Varsayılan işlem `SIGTERM`.
- `SIGKILL` ayrı tuş + daha belirgin uyarı ister.
- Sinyal `nix::sys::signal::kill` ile **yalnızca pozitif PID'ye** gönderilir; böylece
  yanlışlıkla süreç grubuna sinyal gitmez.

---

## 4. Teknik yığın

Sürümler `cargo search` ile doğrulandı (2026-07-14):

| Crate | Sürüm | Görev |
| --- | --- | --- |
| `ratatui` | 0.30 | Çizim, tablo, panel, popup |
| `crossterm` | 0.29 | Klavye olayları, raw mode, terminal |
| `sysinfo` | 0.39 | CPU, bellek, süreç bilgisi |
| `nix` | 0.31 | Linux süreç sinyalleri |
| `color-eyre` | 0.6 | Hata yönetimi ve panic hook |
| `unicode-width` | 0.2 | Uzun süreç adlarının doğru kesilmesi |
| `insta` (dev) | 1.48 | Snapshot testleri |

Notlar:

- Ratatui 0.30, Crossterm sürümünün açıkça seçilmesini destekler. Aynı projede
  uyumsuz Crossterm sürümleri olay kuyruğunu ve raw mode'dan çıkışı bozabilir —
  tek sürüm kullanılacak (`cargo tree -d` ile kontrol).
- `sysinfo` Linux'ta tüm süreç ve task bilgisini yenilemek yavaş olabildiği için
  `ProcessRefreshKind` ile **yalnızca gösterdiğimiz alanlar** yenilenecek.

---

## 5. Mimari

Tokio **yok**. Basit senkron ana döngü yeterli:

```text
Terminal olayını oku  (event.rs, timeout'lu)
        ↓
Event → Action        (event::to_action)
        ↓
Durumu güncelle       (App::update)
        ↓
Ekranı yeniden çiz    (ui::draw)
```

Ratatui zaten immediate-mode; her karede arayüz sıfırdan kurulur. Olayları merkezde
yakalayıp `Action`'a çevirmek, çizim kodunu iş mantığından ayırır.

### Dizin

```text
src/
├── main.rs              # terminal kurulum/temizlik, ana döngü
├── app.rs               # durum: seçim, filtre, sıralama, dialog, pause
├── action.rs            # kullanıcı ve sistem eylemleri
├── event.rs             # klavye + tick olayları, keybinding tablosu
├── system.rs            # sysinfo → uygulama modelleri, filtre, sıralama
├── signal.rs            # SIGTERM / SIGKILL (sonra STOP/CONT)
├── config.rs            # varsayılanlar, min terminal boyutu
├── error.rs             # kullanıcıya gösterilen hatalar
└── ui/                  # yalnızca çizim
    ├── mod.rs
    ├── header.rs
    ├── process_table.rs
    ├── process_details.rs
    ├── confirm_dialog.rs
    ├── sort_dialog.rs
    └── help.rs
```

Kural: `ui/` altındaki hiçbir dosya `App`'i **mutate etmez**.

---

## 6. Süreç kimliği

Yalnızca PID yetmez. İki yenileme arasında bir süreç kapanıp aynı PID ile başka bir
süreç açılabilir. Bu yüzden kimlik `(pid, start_time)` çiftidir (`ProcKey`), ve
**sinyal göndermeden hemen önce** süreç yeniden okunup `start_time` doğrulanır.
Eşleşmiyorsa sinyal gönderilmez, kullanıcıya "süreç artık yok" gösterilir.

---

## 7. Yenileme stratejisi

Varsayılan aralık: **750 ms**.

İlk açılış:

1. Sistem ve süreç bilgisi okunur.
2. Kısa süre sonra ikinci örnek alınır.
3. CPU yüzdeleri **bundan sonra** gösterilir.

`sysinfo` CPU kullanımını iki ölçüm arasındaki farktan hesaplar; ilk çağrıda değerler
sıfır veya hatalı olur. Hem sistem hem süreç CPU'su için en az iki yenileme gerekir.

Her tick:

- CPU, RAM ve süreç istatistikleri yenilenir
- Filtre yeniden uygulanır
- Liste sıralanır
- Seçili süreç hâlâ varsa **seçim korunur**
- Süreç kapanmışsa en yakın satıra geçilir

---

## 8. Geliştirme aşamaları

### Aşama 1 — Çalışan TUI iskeleti ✔

- [x] Raw mode + alternate screen
- [x] Panik/hata durumunda bile güvenli terminal temizleme (color-eyre hook)
- [x] `q` ile çıkış
- [x] Header, boş tablo, footer
- [x] Terminal küçülünce alternatif görünüm (min 60x10)

### Aşama 2 — Salt okunur görev yöneticisi ✔

- [x] CPU ve bellek özeti
- [x] Süreç listesi
- [x] Satır seçimi (`↑↓`, `j/k`, PageUp/PageDown, `g`/`G`)
- [x] CPU / bellek / PID / ada göre sıralama (`s` ile menü)
- [x] Otomatik yenileme + seçim koruma

sysinfo ile öğrendiğimiz üç tuzak (hepsi koda yorum olarak düşüldü):

1. **CPU'yu ayrıca yenileme.** `refresh_cpu_usage()`'ı süreç yenilemesinden önce
   çağırmak, sysinfo'nun süreç CPU'sunu böldüğü aralığı kısaltıyor ve tüm süreç
   yüzdelerini 5-6 kat şişiriyor. Süreç yenilemesi global CPU anlık görüntüsünü
   kendisi alıyor; tek CPU yenilemesi o olmalı.
2. **`ProcessRefreshKind::nothing()` bile `tasks: true`.** Linux'ta her thread ayrı
   süreç olarak listeleniyordu: 474 süreç yerine 2390 satır ve tick başına ~230 ms.
   `.without_tasks()` ile satır sayısı `ps -e` ile birebir, tick ~25 ms.
3. **sysinfo'nun kullanıcı listesi daemon'ları atıyor** (kabuğu `/bin/false` olanları
   filtreliyor), yani ollama/polkitd/avahi gibi süreçlerin sahibi boş kalıyordu.
   uid'yi `getpwuid_r` (nix) ile çözüp önbelleğe alıyoruz.

> Bu aşamanın sonunda uygulama **kullanılabilir bir süreç izleyici** oldu.

### Aşama 3 — Kolay kullanım

- [ ] `/` ile canlı arama
- [ ] Detay popup'ı
- [ ] Yardım popup'ı
- [ ] Duraklatma (`Space`)
- [ ] Uzun komutların unicode-width ile düzgün kesilmesi
- [ ] Boş sonuç ve izin hatalarının gösterilmesi

### Aşama 4 — Süreç yönetimi

- [ ] `SIGTERM` + onay penceresi
- [ ] Sinyal öncesi `(pid, start_time)` doğrulaması
- [ ] Yetki hatalarının anlaşılır gösterimi (EPERM → çökme yok)
- [ ] `SIGKILL`: ayrı tuş, daha güçlü onay

### Aşama 5 — Test ve paketleme

- [ ] Sıralama ve filtreleme birim testleri
- [ ] Sinyal doğrulama testleri (PID reuse senaryosu)
- [ ] 80×24, 120×30 ve dar terminal testleri
- [ ] Ratatui `TestBackend` + `insta` ile snapshot testleri
- [ ] Release binary, `cargo install --path .`
- [ ] Sonra: `.deb`, Arch PKGBUILD, AppImage

---

## 9. V1 kapsam dışı

- Süreç ağacı görünümü
- GPU kullanımı
- Süreç başına ağ trafiği
- Docker / container görünümü
- systemd servis yönetimi
- Fare desteği
- Tema editörü
- Renice / öncelik değiştirme
- Grafik geçmişinin diske kaydı

---

## 10. MVP tamamlanma ölçütü

Uygulama şunları sağlıyorsa V1 hazırdır:

- [ ] Linux terminalinde sorunsuz açılıp kapanıyor
- [ ] Terminali bozuk raw mode'da bırakmıyor (panik dahil)
- [ ] Süreçleri düzenli yeniliyor
- [ ] Arama ve sıralama çalışıyor
- [ ] Seçim yenilemede kaybolmuyor
- [ ] `SIGTERM` öncesinde onay alıyor
- [ ] Yetkisiz işlemde çökmek yerine anlaşılır hata gösteriyor
- [ ] 80×24 terminalde kullanılabiliyor

**Sıra önemli:** önce salt okunur süreç tablosu → sonra arama/sıralama → **en son**
süreç sonlandırma. Tehlikeli işlemlere geçmeden önce arayüz ve veri akışı
sağlamlaştırılmış olur.
