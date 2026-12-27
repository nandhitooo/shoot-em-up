# Rustplatypus

Shoot 'em up antariksa yang ditulis dengan Rust dan
[macroquad](https://macroquad.rs/). Simulasi permainan berjalan di bidang 2D
dengan langkah logika tetap 60 Hz, tetapi gambarnya ditampilkan sebagai adegan 3D
low-poly: kapal bersegi, bintang berlapis, ledakan, dan enam bos dengan bentuk
masing-masing. Semua grafik digambar dari kode dan semua suara disintesis saat
game dijalankan, jadi repositori ini tidak berisi file aset.

Versi ini adalah rilis **1.0.0**: enam sektor, tiga pesawat, sembilan jenis
musuh, empat jenis rintangan, enam bos, tiga mode senjata, sistem progres, dan
menu lengkap dalam Bahasa Indonesia.

## Fitur

- Resolusi logika tetap 1280x720, diskalakan dengan letterbox sehingga layar
  penuh tidak pernah meregangkan gambar.
- Tiga pesawat: **Platypus** (seimbang), **Kilat** (cepat, 70 HP), dan
  **Benteng** (berat, 140 HP, lambat).
- Tiga mode senjata yang bisa diganti saat bermain: **Pulsa**, **Laser**, dan
  **Misil**. Tingkat senjata naik sampai 5 lewat pickup.
- Sembilan jenis musuh: Scout, Weaver, Hunter, Gunner, Diver, Bomber, Tank,
  Carrier, dan Drone.
- Empat rintangan: Asteroid yang pecah, Ranjau angkasa, Gerbang laser, dan Dinding
  bangkai.
- Enam sektor dengan palet, latar, dan bos sendiri: Nebula Fajar, Sabuk Asteroid,
  Inti Galaksi, Badai Ion, Kuburan Armada, dan Gerbang Hitam. Setiap bos punya
  tiga fase dengan serangan berbeda.
- Progres tersimpan: sektor terbuka, pesawat terbuka (Kilat setelah sektor 2,
  Benteng setelah sektor 4), skor terbaik per sektor, dan skor tertinggi.
- Pengaturan: volume musik, volume efek, getaran layar, layar penuh, dan
  kesulitan (Mudah, Normal, Sulit).
- Overlay debug F3: FPS dan jumlah musuh, peluru, serta partikel.

## Kontrol

Diambil dari `src/input.rs`.

| Aksi | Tombol |
| --- | --- |
| Bergerak | `W` `A` `S` `D` atau tombol panah, atau mouse |
| Menembak | tahan klik kiri, `Spasi`, atau `J` |
| Ganti senjata | roda mouse, `Q`, atau `E` |
| Bom | klik kanan, `B`, atau `K` |
| Jeda / lanjut | `Esc` atau `P` |
| Navigasi menu | `W` `S` atau tombol panah, atau mouse |
| Konfirmasi menu | `Enter` atau klik kiri |
| Ubah nilai pengaturan | `A` `D` atau panah kiri/kanan, atau mouse |
| Overlay debug | `F3` (hanya build debug: `1` `2` `3` memilih pesawat) |

Kapal mengikuti kursor setelah mouse digerakkan; menekan tombol gerak
mengembalikan kendali ke papan tombol.

## Build dan jalankan

Butuh Rust dengan dukungan edition 2024 (Rust 1.85 atau lebih baru).

```sh
cargo run            # build debug lalu jalankan
cargo test           # jalankan semua tes
```

Di Linux, build perlu header pengembangan X11/GL dan ALSA (backend audio
macroquad). Contoh di Debian/Ubuntu:

```sh
sudo apt-get install pkg-config libasound2-dev libx11-dev libxi-dev libgl1-mesa-dev libudev-dev
```

Log keluar lewat `env_logger`:

```sh
RUST_LOG=info cargo run
```

### Build rilis

```sh
cargo build --release
./target/release/platypus-rs
```

Profil rilis di `Cargo.toml` memakai `opt-level = 3`, `lto = "thin"`,
`codegen-units = 1`, dan `strip = true`, sehingga binernya kecil dan cepat.

### Pemeriksaan sebelum rilis

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
```

## Tempat file simpanan

Game menulis tiga file teks biasa (`highscore.txt`, `settings.txt`,
`progress.txt`) ke folder data pengguna, memakai `std` saja:

| Sistem | Folder |
| --- | --- |
| Windows | `%APPDATA%\rustplatypus` |
| macOS | `~/Library/Application Support/rustplatypus` |
| Linux | `$XDG_DATA_HOME/rustplatypus`, jika kosong `~/.local/share/rustplatypus` |

Kalau variabel lingkungan tidak ada, file disimpan di folder kerja. File lama
yang masih ada di folder kerja disalin satu kali ke folder data pengguna; file
lamanya tidak dihapus. File simpanan yang rusak tidak pernah menghentikan game:
isinya dibaca dengan toleransi dan nilai yang tidak terbaca diganti nilai
bawaan.

## Cara menambah sektor baru

Semua data level ada di `src/level/mod.rs`.

1. Tambah satu entri `Level` ke tabel `LEVELS` dengan `name`, `theme`
   (`SpaceTheme`: warna langit, nebula, dan `scroll_scale`), `backdrop`,
   `waves`, `obstacles`, dan `boss`.
2. Tulis skrip gelombangnya sebagai `&[Wave]`. Satu `Wave` berisi `time`,
   `count`, `interval`, `y`, `kind` (`EnemyKind`), dan `pattern`
   (`MovementPattern`).
3. Tulis skrip rintangannya sebagai `&[ObstacleSpec]` (`time`, `kind`, `y`, dan
   `gap` untuk dinding bangkai).
4. Isi `BossSpec`: `name`, `time`, `health`, `width`, `height`, `model`,
   `phases` (tiga `BossPattern`), dan `station`.
5. Naikkan `SECTOR_COUNT` di `src/config.rs` bila jumlah sektor berubah, lalu
   jalankan `cargo test`. Tes data menjaga jumlah kejadian spawn, jarak tenang
   sebelum bos, dan waktu bunuh bos tetap masuk target.

## Cara menambah jenis musuh baru

1. Tambah varian ke `EnemyKind` di `src/entities/enemy.rs`.
2. Isi barisnya di `EnemyKind::stats` (health, size, speed, score, tint) dan di
   `EnemyKind::movement` untuk pola geraknya.
3. Bila butuh perilaku baru, tambah varian `MovementPattern` dan tangani di
   `Enemy::update`.
4. Gambar bentuknya di `render3d::draw_enemy` (fungsi `enemy_look` memilih
   warna dan ukuran).
5. Pakai jenis itu di skrip gelombang mana pun, lalu jalankan `cargo test`.
   Tes tabel memastikan setiap jenis punya statistik, warna, dan pola gerak.

## Struktur singkat

| Berkas | Isi |
| --- | --- |
| `src/main.rs` | jendela, render target 1280x720, loop frame |
| `src/game.rs` | langkah logika tetap dan mesin status |
| `src/states/` | layar: boot, menu, pilih pesawat, pilih sektor, bermain, jeda, hasil, akhir, pengaturan |
| `src/entities/` | pemain, musuh, peluru, bos, rintangan, pickup |
| `src/level/` | data level, skrip gelombang, skrip rintangan |
| `src/render3d.rs` | semua gambar 3D prosedural |
| `src/vfx.rs` | kumpulan partikel tetap dan popup skor |
| `src/audio.rs` | semua efek suara dan musik yang disintesis |
| `src/save.rs`, `src/settings.rs`, `src/paths.rs` | simpanan dan lokasinya |
| `src/ui.rs` | tema dan pembantu tampilan |

## Aset

Tidak ada aset pihak ketiga. Semua bentuk dan suara dibuat dari kode, jadi
lisensinya mengikuti lisensi proyek ini.
