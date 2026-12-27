# Release checklist 1.0.0

Hal-hal di bawah ini butuh mata manusia. Semua pemeriksaan otomatis
(`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`,
`cargo build --release`) sudah dijalankan sebelum daftar ini; daftar ini adalah
sisa yang tidak bisa dilihat dari terminal.

Centang setiap baris di resolusi 1280x720 **dan** sekali lagi dalam layar penuh.

## Tampilan dan tata letak

- [ ] Menu utama: judul bergerak halus, baris yang dipilih terlihat jelas, skor
      tertinggi di kanan atas, petunjuk kontrol di bagian bawah tidak terpotong.
- [ ] Pilih pesawat: model berputar, tiga batang statistik (kecepatan, armor,
      tembakan) terlihat berbeda, pesawat terkunci tampak redup.
- [ ] Pilih sektor: sektor terkunci menampilkan "TERKUNCI", sektor terbuka
      menampilkan skor terbaik.
- [ ] HUD: panel kiri atas, panel senjata, dan panel skor tidak menutupi area
      tengah; bilah nyawa berdenyut saat nyawa rendah.
- [ ] Petunjuk tutorial sektor 1 muncul satu per satu dan hilang setelah tombolnya
      dipakai.
- [ ] Menu jeda, layar hasil (tally skor dan lencana peringkat), layar kalah, dan
      layar akhir: semua teks masuk ke dalam panel.
- [ ] Pengaturan: tujuh baris terbaca, nilai berubah saat panah kiri/kanan, dan
      "ATUR ULANG PROGRES" meminta konfirmasi.

## Layar penuh dan skala

- [ ] Layar penuh tidak meregangkan gambar: muncul bilah hitam di sisi yang
      lebih pendek.
- [ ] Kursor mouse tetap menunjuk baris menu yang benar setelah berganti mode.
- [ ] Keluar dari layar penuh mengembalikan jendela ke 1280x720.

## Kapal

- [ ] Platypus, Kilat, dan Benteng terlihat berbeda pada ukuran main (sekitar
      32 px): bentuk sayap, hidung, dan jumlah mesin.
- [ ] Benteng terasa lebih lambat dan lebih tahan; Kilat terasa lebih cepat dan
      menembak lebih rapat.
- [ ] Kemiringan kapal saat naik/turun terlihat, dan tidak memutar kotak tabrakan.

## Musuh dan rintangan

- [ ] Sembilan jenis musuh punya bentuk dan warna berbeda dan bisa dikenali saat
      bergerak.
- [ ] Lampu putih singkat muncul saat musuh terkena tembakan yang tidak mematikan.
- [ ] Tank butuh enam tembakan; Carrier melepas tiga Drone satu kali.
- [ ] Asteroid besar pecah menjadi dua, ranjau mengaktifkan diri lalu meledak,
      gerbang laser berkedip sebelum menyala, dan celah dinding bangkai cukup
      lebar.

## Bos

- [ ] Setiap bos (MATA FAJAR, PENJELAJAH SABUK, JANTUNG GALAKSI, RATU PETIR,
      KAPAL INDUK, PENJAGA SINGULARITAS) punya bentuk berbeda dan masuk layar
      dengan spanduk peringatan bernama.
- [ ] Tiga fase per bos terasa berbeda, peralihan fase memakai kilatan dan jeda
      menembak sekitar satu detik.
- [ ] Serangan Beam, Summoner, dan Charge selalu memberi peringatan sebelum
      menyerang dan masih bisa dihindari.
- [ ] Urutan kematian bos berjalan sekitar dua detik dan selalu menjatuhkan satu
      peningkatan senjata.

## Audio

- [ ] Setiap sektor memutar loop musiknya sendiri; tema bos mulai saat bos masuk.
- [ ] Volume musik dan volume efek bisa diatur terpisah dan tersimpan setelah
      game ditutup.
- [ ] Semua efek suara terdengar (tembak, ledakan, pickup, kena serang, bom,
      peringatan bos, ganti fase, sektor selesai, game over).
- [ ] Tanpa perangkat audio, game tetap berjalan dan hanya menulis peringatan di
      log.

## Simpanan dan progres

- [ ] Setelah keluar dan masuk lagi, skor tertinggi, pengaturan, dan progres
      sektor tetap ada.
- [ ] Menyelesaikan sektor 2 membuka Kilat; menyelesaikan sektor 4 membuka
      Benteng.
- [ ] File simpanan lama di folder kerja disalin ke folder data pengguna dan file
      lamanya masih ada.
- [ ] Mengosongkan atau merusak isi file simpanan tidak membuat game gagal jalan.

## Performa

- [ ] Sektor tersibuk (Kuburan Armada atau Gerbang Hitam) tetap 60 FPS dengan
      banyak musuh, peluru, dan partikel.
- [ ] Tekan F3: overlay FPS dan jumlah entitas muncul dan hilang lagi.

## Catatan rilis

- [ ] `CHANGELOG.md` menyebut versi 1.0.0.
- [ ] `README.md` berisi kontrol terbaru dan cara build rilis.
- [ ] Versi di `Cargo.toml` adalah 1.0.0.
