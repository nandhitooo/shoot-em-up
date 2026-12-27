# PRD: Rustplatypus — Game Shoot 'em Up 2D Berbasis GUI dengan Rust

| Item | Detail |
|---|---|
| Nama proyek | Rustplatypus (nama kerja) |
| Versi dokumen | 1.0 |
| Tanggal | 13 November 2026 |
| Genre | Side-scrolling shoot 'em up (shmup) dengan presentasi 3D low-poly |
| Referensi gameplay | Platypus (Idigicon) |
| Bahasa | Rust (edition 2021 atau lebih baru) |
| Platform target | Windows, Linux, macOS (desktop); opsional WebAssembly |
| Status | Draft |

---

## 1. Ringkasan

Rustplatypus adalah game pesawat tembak-tembakan 2D dengan layar bergulir horizontal. Pemain mengendalikan satu pesawat, menembak gelombang musuh, mengambil power-up, dan melawan boss di akhir tiap level. Game dibuat sepenuhnya dengan Rust dan memiliki antarmuka grafis (GUI) dengan menu, HUD, dan efek visual.

Proyek ini punya dua tujuan: menghasilkan game yang bisa dimainkan dan menyenangkan, serta menjadi proyek belajar Rust yang praktis (ownership, trait, ECS/struktur data, concurrency ringan, dan manajemen aset).

## 2. Tujuan dan Non-Tujuan

### 2.1 Tujuan
- Gameplay shmup horizontal yang responsif, berjalan stabil di 60 FPS.
- Minimal 3 level lengkap dengan boss di akhir masing-masing.
- Sistem senjata dan power-up yang bisa di-upgrade selama permainan.
- Menu utama, pause, game over, dan layar skor tertinggi.
- Struktur kode modular dan idiomatik Rust, sehingga mudah ditambah konten baru (musuh, level, senjata).
- Build lintas platform dengan satu basis kode.

### 2.2 Non-Tujuan (di luar cakupan v1.0)
- Mode multiplayer online.
- Model 3D bertekstur/beranimasi kompleks; presentasi memakai geometri low-poly yang dibuat di kode.
- Editor level visual (level didefinisikan lewat file data).
- Monetisasi, akun pengguna, dan leaderboard online.
- Port mobile.

## 3. Target Pengguna

- **Pemain kasual** yang menyukai game arcade klasik dan sesi bermain singkat (5–15 menit).
- **Penggemar shmup** yang menginginkan tantangan dan skor tinggi.
- **Pengembang/pelajar Rust** yang memakai proyek ini sebagai referensi atau bahan belajar (sekunder).

## 4. Fitur Utama (Functional Requirements)

Prioritas: **P0** = wajib untuk MVP, **P1** = penting, **P2** = nice-to-have.

### 4.1 Gameplay Inti

| ID | Requirement | Prioritas |
|---|---|---|
| FR-01 | Pemain mengendalikan pesawat bebas ke 8 arah di area layar | P0 |
| FR-02 | Pesawat menembak peluru ke kanan (tahan tombol = tembakan beruntun) | P0 |
| FR-03 | Layar bergulir otomatis ke kanan dengan background parallax berlapis | P0 |
| FR-04 | Musuh muncul berdasarkan skrip gelombang (wave) per level | P0 |
| FR-05 | Deteksi tabrakan: peluru-musuh, peluru musuh-pemain, pemain-musuh | P0 |
| FR-06 | Sistem nyawa dan health; pemain mati saat health habis | P0 |
| FR-07 | Sistem skor dan kombo (membunuh musuh beruntun menaikkan pengali) | P1 |
| FR-08 | Boss di akhir level dengan beberapa fase serangan | P0 |
| FR-09 | Invulnerability singkat setelah terkena serangan atau respawn | P1 |
| FR-10 | Bom/serangan khusus yang membersihkan peluru musuh (jumlah terbatas) | P1 |

### 4.2 Senjata dan Power-Up

| ID | Requirement | Prioritas |
|---|---|---|
| FR-11 | Senjata utama dengan 5 tingkat upgrade (jumlah dan pola peluru bertambah) | P0 |
| FR-12 | Tipe senjata sekunder: misil pencari, laser, tembakan menyebar (minimal 3) | P1 |
| FR-13 | Item drop dari musuh: upgrade senjata, health, perisai, bom, poin | P0 |
| FR-14 | Perisai sementara yang menyerap sejumlah serangan | P1 |
| FR-15 | Item hilang jika tidak diambil dalam waktu tertentu | P2 |

### 4.3 Musuh

| ID | Requirement | Prioritas |
|---|---|---|
| FR-16 | Minimal 8 tipe musuh biasa dengan pola gerak berbeda (lurus, sinus, mengejar, berhenti-menembak, formasi) | P0 |
| FR-17 | Pola tembakan musuh: lurus, mengarah ke pemain, melingkar, menyebar | P0 |
| FR-18 | Minimal 3 boss unik dengan pola serangan dan indikator health | P0 |
| FR-19 | Tingkat kesulitan naik bertahap dalam satu level dan antar-level | P1 |

### 4.4 Level dan Progres

| ID | Requirement | Prioritas |
|---|---|---|
| FR-20 | Level didefinisikan lewat file data (RON/JSON/TOML), bukan hard-coded | P0 |
| FR-21 | Minimal 3 level dengan tema visual berbeda | P0 |
| FR-22 | Layar ringkasan level (skor, akurasi, musuh terbunuh) | P1 |
| FR-23 | Pilihan tingkat kesulitan (Easy, Normal, Hard) | P1 |
| FR-24 | Penyimpanan skor tertinggi dan progres level ke disk | P1 |

### 4.5 Antarmuka (GUI)

| ID | Requirement | Prioritas |
|---|---|---|
| FR-25 | Menu utama: Mulai, Lanjut, Opsi, Skor Tertinggi, Keluar | P0 |
| FR-26 | HUD: health, nyawa, skor, jumlah bom, level senjata, health boss | P0 |
| FR-27 | Menu pause (Lanjut, Opsi, Kembali ke Menu) | P0 |
| FR-28 | Layar game over dengan opsi coba lagi | P0 |
| FR-29 | Menu opsi: volume musik/efek, mode layar penuh, kustomisasi tombol | P1 |
| FR-30 | Dukungan gamepad (kontroler Xbox/PlayStation generik) | P1 |

### 4.6 Audio dan Efek Visual

| ID | Requirement | Prioritas |
|---|---|---|
| FR-31 | Musik latar per level dan menu | P1 |
| FR-32 | Efek suara: tembakan, ledakan, item, boss, UI | P0 |
| FR-33 | Sistem partikel untuk ledakan, jejak mesin, dan percikan | P1 |
| FR-34 | Efek screen shake dan flash saat terkena serangan/ledakan besar | P2 |

## 5. Kontrol

| Aksi | Keyboard (default) | Gamepad |
|---|---|---|
| Gerak | WASD / Panah | Stick kiri / D-pad |
| Tembak | Spasi / J | Tombol A / X |
| Bom | B / K | Tombol B / Circle |
| Ganti senjata sekunder | Q / E | LB / RB |
| Pause | Esc / P | Start |

Semua tombol keyboard harus bisa dikustomisasi dari menu opsi (P1).

## 6. Persyaratan Non-Fungsional

| Kategori | Requirement |
|---|---|
| Performa | 60 FPS stabil pada PC dengan GPU terintegrasi (mis. Intel UHD); frame time rata-rata ≤ 16 ms |
| Latensi input | Input ke respons layar ≤ 1 frame |
| Ukuran | Binary release ≤ 50 MB tanpa aset, total instalasi ≤ 300 MB |
| Waktu muat | Start ke menu ≤ 3 detik; muat level ≤ 2 detik |
| Stabilitas | Tidak ada panic pada gameplay normal; error aset ditangani dengan pesan jelas |
| Portabilitas | Build lolos di Windows 10+, Ubuntu 22.04+, macOS 12+ |
| Resolusi | Resolusi logis tetap (mis. 1280×720) yang diskalakan ke jendela, mendukung rasio 16:9 dan letterbox |
| Determinisme | Logika game memakai fixed timestep (60 Hz) agar perilaku konsisten di berbagai mesin |
| Kualitas kode | `cargo clippy` tanpa warning, `cargo fmt` konsisten, `unsafe` dihindari kecuali terdokumentasi |

## 7. Arsitektur dan Teknologi

### 7.1 Pilihan Teknologi

| Komponen | Pilihan utama | Alternatif |
|---|---|---|
| Framework game/GUI | **macroquad** (sederhana, cepat, lintas platform, mendukung WASM) | Bevy (ECS penuh, lebih kompleks), ggez |
| Audio | `macroquad::audio` atau `kira` | `rodio` |
| Entitas/komponen | `hecs` (ECS ringan) atau struct + `Vec` biasa untuk MVP | Bevy ECS |
| Serialisasi data level | `serde` + `ron` | JSON, TOML |
| Random | `fastrand` atau `rand` | — |
| Save data | `serde` + file JSON di direktori data pengguna (`directories`) | — |
| Matematika | `glam` | — |
| Logging | `log` + `env_logger` | `tracing` |
| Test | `cargo test` bawaan | — |

Catatan: macroquad dipilih karena kurva belajar rendah dan cocok untuk game 2D. Jika tujuan utama proyek adalah mempelajari ECS secara mendalam, Bevy bisa dipilih sebagai gantinya. Keputusan ini harus dikonfirmasi sebelum Milestone 1.

### 7.2 Struktur Proyek

```
rustplatypus/
├── Cargo.toml
├── PRD.md
├── README.md
├── assets/
│   ├── sprites/
│   ├── audio/
│   │   ├── music/
│   │   └── sfx/
│   ├── fonts/
│   └── levels/          # level_01.ron, level_02.ron, ...
└── src/
    ├── main.rs          # entry point, konfigurasi jendela
    ├── game.rs          # state machine utama
    ├── states/          # menu, playing, paused, game_over, level_complete
    ├── entities/        # player, enemy, boss, bullet, pickup
    ├── systems/         # movement, collision, spawn, weapon, ai, score
    ├── level/           # loader dan runner skrip gelombang
    ├── ui/              # hud, menu, widget
    ├── audio.rs
    ├── input.rs         # abstraksi keyboard + gamepad + keybinding
    ├── assets.rs        # pemuatan dan cache aset
    ├── save.rs          # skor tinggi dan progres
    └── config.rs        # konstanta dan pengaturan
```

### 7.3 Alur Game (State Machine)

```
Boot → MainMenu ⇄ Options
          │
          ▼
       Playing ⇄ Paused
          │
   ┌──────┴───────┐
   ▼              ▼
LevelComplete   GameOver
   │              │
   ▼              ▼
Playing (next)  MainMenu
```

### 7.4 Game Loop

- **Fixed update** 60 Hz untuk logika (gerak, tabrakan, AI, spawn).
- **Render** setiap frame dengan interpolasi posisi.
- Urutan sistem per tick: input → spawn → AI/gerak → tembakan → tabrakan → damage/skor → pembersihan entitas → audio/efek.

### 7.5 Tabrakan
- Hitbox sederhana (lingkaran dan AABB) per entitas.
- Spatial partitioning (grid seragam) jika jumlah peluru melebihi ambang performa.
- Object pooling untuk peluru dan partikel agar menghindari alokasi berulang.

### 7.6 Contoh Format Data Level (RON)

```ron
Level(
    name: "Nebula Dasar",
    background: "bg_nebula",
    music: "level01.ogg",
    waves: [
        Wave(time: 2.0, enemy: "scout", count: 5, pattern: SineWave(amplitude: 80.0), y: 200.0, interval: 0.5),
        Wave(time: 10.0, enemy: "gunner", count: 3, pattern: StopAndShoot, y: 360.0, interval: 1.0),
    ],
    boss: Some(Boss(id: "boss_01", time: 60.0)),
)
```

## 8. Aset dan Gaya Visual

- Gaya: low-poly 3D dengan kamera perspektif; pesawat, musuh, boss, peluru, dan item dibentuk dari mesh/geometri yang dihasilkan kode.
- Model: pesawat pemain, ≥ 8 musuh, ≥ 3 boss, peluru, item, dan efek ledakan 3D.
- Background: minimal 3 tema, masing-masing 3 lapis parallax.
- Aset sementara (placeholder berupa bentuk geometri) boleh dipakai sampai Milestone 3.
- Sumber aset: buat sendiri atau gunakan aset berlisensi bebas (CC0/CC-BY); catat atribusi di `README.md`.

## 9. Milestone dan Estimasi

| Milestone | Isi | Estimasi |
|---|---|---|
| M0 — Setup | Inisialisasi repo, pilih framework, jendela, game loop, CI (build + clippy + fmt) | 3–5 hari |
| M1 — Prototipe | Pesawat bergerak dan menembak, scrolling background, satu musuh, tabrakan dasar | 1–2 minggu |
| M2 — Gameplay inti | Wave spawner, banyak tipe musuh, health/nyawa, skor, item dan upgrade senjata | 2–3 minggu |
| M3 — Konten | Loader level dari file, 3 level, 3 boss, senjata sekunder, bom | 3–4 minggu |
| M4 — GUI dan audio | Menu, HUD, pause, game over, opsi, musik dan SFX, partikel | 2 minggu |
| M5 — Polish | Save skor, gamepad, kustomisasi tombol, balancing, optimasi, bug fixing | 2 minggu |
| M6 — Rilis | Build lintas platform, packaging, README, rilis v1.0 | 1 minggu |

Total estimasi: sekitar 11–15 minggu untuk satu pengembang paruh waktu. Estimasi bersifat kasar dan perlu disesuaikan.

## 10. Kriteria Penerimaan (Definition of Done untuk v1.0)

- [ ] Pemain bisa menamatkan 3 level dari menu utama sampai layar kemenangan tanpa crash.
- [ ] Semua fitur P0 selesai dan teruji.
- [ ] Game stabil di ≥ 55 FPS selama 30 menit bermain di perangkat target.
- [ ] Skor tertinggi tersimpan dan dimuat ulang setelah game ditutup.
- [ ] Build rilis tersedia untuk Windows, Linux, dan macOS.
- [ ] `cargo test`, `cargo clippy -- -D warnings`, dan `cargo fmt --check` lolos di CI.
- [ ] README memuat cara build, kontrol, dan atribusi aset.

## 11. Strategi Pengujian

- **Unit test:** logika murni (perhitungan skor, tabrakan, parser level, upgrade senjata).
- **Integration test:** muat semua file level dan validasi (musuh/aset yang dirujuk ada).
- **Playtest manual:** setiap akhir milestone, catat kesulitan dan bug.
- **Profiling:** pantau frame time dan alokasi pada skenario peluru banyak (stress test).

## 12. Risiko dan Mitigasi

| Risiko | Dampak | Mitigasi |
|---|---|---|
| Scope terlalu besar | Proyek tidak selesai | Kerjakan berdasarkan prioritas P0 → P1 → P2; rilis MVP lebih dulu |
| Performa menurun karena banyak peluru | FPS turun | Object pooling, spatial grid, profiling sejak dini |
| Kesulitan aset visual/audio | Jadwal molor | Mulai dengan placeholder; gunakan aset CC0 |
| Pilihan framework kurang cocok | Penulisan ulang | Putuskan di M0 dengan prototipe kecil; pisahkan logika game dari lapisan render |
| Balancing kesulitan | Game terlalu mudah/sulit | Playtest berkala, parameter kesulitan di file data |
| Kompleksitas ownership/borrow di Rust | Pengembangan lambat | Gunakan ECS atau indeks/ID alih-alih referensi antar-entitas |

## 13. Pertanyaan Terbuka

1. Framework final: macroquad atau Bevy?
2. Gaya visual: pixel art, vektor, atau gaya clay seperti Platypus asli?
3. Apakah target WebAssembly (main di browser) dimasukkan ke v1.0?
4. Apakah proyek akan open source, dan lisensi apa yang dipakai?
5. Apakah dibutuhkan mode tambahan (endless/survival, boss rush) setelah v1.0?

## 14. Lampiran: Rencana Pasca-v1.0

- Mode endless dan boss rush.
- Pilihan pesawat dengan statistik berbeda.
- Dukungan modding (level dan musuh kustom lewat file data).
- Leaderboard online.
- Rilis web (WASM) dan port mobile.
