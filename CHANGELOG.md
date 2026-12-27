# Changelog

Semua perubahan penting pada proyek ini dicatat di berkas ini.
Format mengikuti [Keep a Changelog](https://keepachangelog.com/id/1.1.0/),
dan versi mengikuti [Semantic Versioning](https://semver.org/lang/id/).

## [1.0.0] - 2026-12-27

### Ditambahkan

- Enam sektor: Nebula Fajar, Sabuk Asteroid, Inti Galaksi, Badai Ion, Kuburan
  Armada, dan Gerbang Hitam, masing-masing dengan palet, latar, skrip gelombang,
  dan bos sendiri.
- Tiga pesawat yang bisa dipilih: Platypus, Kilat, dan Benteng, dengan statistik
  dan model 3D berbeda.
- Sembilan jenis musuh: Scout, Weaver, Hunter, Gunner, Diver, Bomber, Tank,
  Carrier, dan Drone, lengkap dengan tabel statistik dan pola gerak.
- Enam bos dengan model sendiri, tiga fase, fase tidak bisa dilukai selama satu
  detik, dan urutan kematian.
- Tiga pola serangan bos baru: Beam, Summoner, dan Charge.
- Empat rintangan: Asteroid yang pecah menjadi dua, Ranjau angkasa, Gerbang
  laser, dan Dinding bangkai.
- Layar pilih pesawat dan pilih sektor dengan progres tersimpan.
- Layar hasil sektor dengan peringkat S/A/B/C, layar kalah dengan statistik, dan
  layar akhir setelah sektor keenam.
- Overlay debug F3 berisi FPS dan jumlah musuh, peluru, serta partikel.
- Efek partikel dalam kumpulan tetap 600 partikel, popup skor dan kombo, latar
  khusus per sektor, dan getaran layar.
- Musik satu loop per sektor plus tema bos, semuanya disintesis di `src/audio.rs`,
  dengan pengaturan volume musik terpisah dari volume efek.
- Pengaturan kesulitan Mudah, Normal, dan Sulit.

### Diubah

- File simpanan (`highscore.txt`, `settings.txt`, `progress.txt`) sekarang
  disimpan di folder data pengguna, bukan di folder kerja. File lama disalin satu
  kali, tidak dihapus.
- Kesehatan bos disetel ke 6300 sampai 7000 agar waktu bunuh dengan senjata Pulsa
  masuk target 40-90 detik pada tingkat 1 dan 15-45 detik pada tingkat 5.
- Jumlah musuh per sektor naik terus dari 24 sampai 62.
- Versi proyek naik dari 0.1.0 ke 1.0.0, dengan profil rilis yang disetel
  (`opt-level = 3`, `lto = "thin"`, `codegen-units = 1`, `strip = true`).

### Diperbaiki

- Menyelesaikan pengkabelan layar UI: hasil sektor sekarang diteruskan ke layar
  hasil, menu jeda membuka pengaturan dan kembali, dan skor terbaik per sektor
  disimpan.
- `Progress::ship_unlocked` membaca tabel lewat `get`, jadi slot yang hilang
  dianggap terkunci, bukan membuat game panik.

[1.0.0]: https://example.invalid/platypus-rs/releases/tag/v1.0.0
