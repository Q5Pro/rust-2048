# 🎲 rust-2048

Terminal 2048 oyunu, Rust ile, sıfır harici bağımlılıkla. Hareket
mantığı, her yönü "sola kaydır" temel operasyonuna indirgeyen
transpose/reverse yaklaşımını kullanır.

## Özellikler

- 🎯 Klasik 2048 kuralları: birleştirme, puanlama, kazanma/kaybetme tespiti
- 🎨 Terminal kutu çizimleriyle net ızgara gösterimi
- 🏆 Oturum içi en iyi skor takibi
- ⌨️ WASD ve ok tuşları desteği
- 🪶 Sıfır harici bağımlılık (rastgele sayı üretimi dahi elle yazılmıştır)
- ✅ 9 birim testle doğrulanmış oyun mantığı

## Kurulum

```bash
cargo build --release
# Derlenen ikili dosya: target/release/rust-2048
```

## Kullanım

```bash
./target/release/rust-2048
```

| Tuş | Eylem |
|---|---|
| `W` / `↑` | Yukarı kaydır |
| `S` / `↓` | Aşağı kaydır |
| `A` / `←` | Sola kaydır |
| `D` / `→` | Sağa kaydır |
| `R` | Yeniden başlat |
| `Q` | Çıkış |

## Önemli tasarım notu: yön mantığı

Bu oyunun geliştirilmesi sırasında, **Python versiyonunda** basit 90°
matris rotasyonu kullanılarak yazılan ilk implementasyonda bir **yön
hatası** bulunup düzeltildi: rotasyon, sütun sırasını ters çevirdiği
için "yukarı kaydır" hareketi yanlışlıkla "aşağı sıkıştırma" gibi
davranıyordu.

Bu Rust implementasyonu, bu hatadan ders çıkararak başından itibaren
**transpose + reverse** yaklaşımını kullanır (basit rotasyon değil) ve
her 4 yön için satır/sütun sırasının korunduğu özel olarak test
edilmiştir (`cargo test`):

```rust
// Sütun [2, _, _, 4] yukarı kaydırıldığında üstte [2, 4, 0, 0]
// olmalı — rotasyon kullanılsaydı bu yanlış sırada çıkabilirdi.
```

## Test edilmiş doğruluk

```bash
cargo test
# 9 test: birleştirme mantığı, zincir-birleşme olmaması (2,2,2,2 -> 4,4,0,0),
# her 4 yönün doğru sıkıştırma sırası, kazanma/kaybetme koşulları
```

## Lisans

MIT


---

> Made in [discord.gg/codeshare](https://discord.gg/codeshare) · [astra-dev.com.tr](https://astra-dev.com.tr)
