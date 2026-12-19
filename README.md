# V-Resonance

Prototipe web game V-Resonance: sprite pixel 2D ditumpuk menjadi objek 3D semu
(**sprite stacking**) di dalam engine **Rust + WebAssembly**, dengan **server Axum
+ SQLite** untuk akun dan simpanan progres.

Di atas fondasi itu berjalan sistem RPG lengkap: item & inventori, equipment,
crafting, quest, NPC, ekonomi, lima lapisan kedalaman dengan boss, Gerbang
Eigen, dan dua ending cerita.

## Tech stack

| Lapisan | Teknologi |
| --- | --- |
| Engine game & renderer | Rust (`game_wasm/`) → WebAssembly via `wasm-bindgen` + `wasm-pack` |
| Render | Software rasterizer sprite stacking ke framebuffer 320×180 RGBA |
| Server | Rust + Axum + SQLite (`server/`) |
| Frontend | `public/index.html` tipis: canvas, HUD DOM, form login |
| Aset | Sprite PNG pixel-art dari `tools/gen_sprites.py` |

JavaScript hanya meneruskan input, mem-blit framebuffer ke canvas, dan
memperbarui HUD. Seluruh simulasi (pemain, musuh, kebun, waktu, combat,
inventori, simpan/muat) dan render berjalan di Rust/WASM.

## Cara menjalankan

Butuh Rust/Cargo, target `wasm32-unknown-unknown`, `wasm-pack`, dan build tools C
(untuk SQLite `bundled`).

```bash
# 1. Uji engine lalu bangun paket WASM ke public/pkg
cd game_wasm
cargo test
wasm-pack build --target web --out-dir ../public/pkg

# 2. Jalankan server (SQLite dibuat otomatis di server/game.db)
cd ../server
cargo run
```

Buka **http://localhost:3000**. Akun dibuat otomatis saat login pertama dengan
nama pengguna yang belum terdaftar; gunakan kata sandi yang sama saat login
kembali. Port bisa diganti lewat `V_RESONANCE_PORT`.

## Kontrol

| Tombol | Aksi |
| --- | --- |
| WASD / panah | Bergerak (relatif kamera: W selalu ke atas layar) |
| Spasi / J | Menyerang |
| E | Menanam / memanen / gelombang di portal / bangun jembatan / craft / bicara NPC |
| Q | Minum ramuan |
| F | Menelusuri gema di portal |
| T | Meja Tuning di rumah / uji vektor Gerbang Eigen |
| C | Buka/tutup codex aljabar linear |
| I | Buka/tutup panel inventori & resep crafting |
| Drag mouse | Memutar kamera |
| Scroll | Zoom |

Mekanik dunia: angin (dari cuaca) mempercepat/memperlambat gerak sesuai arahnya;
sungai tidak bisa dimasuki dan menghanyutkan item yang jatuh ke arusnya; Jembatan
Resonansi dibangun dengan memilih dua papan sebagai basis dan memasukkan
koordinat target dalam basis itu.

Di permukaan ada tiga stasiun crafting (Workbench, Furnace, Altar) dan tiga NPC
(Mira pedagang, Toran pandai besi, Sela penjaga gerbang) plus Nyx utusan Abbys di
tepi portal. Portal membuka lima lapisan kedalaman berurutan: tiap gelombang
memunculkan boss; mengalahkan boss membuka lapisan berikutnya, dan boss
terakhir menentukan ending.

## Struktur

```text
.
├── linalg/                  # Library aljabar linear murni Rust (tanpa dependency)
│   ├── src/
│   │   ├── lib.rs           # Re-export, EPS, approx_eq
│   │   ├── error.rs         # LinalgError
│   │   ├── matrix.rs        # Matrix + operasi dasar
│   │   ├── gauss.rs         # RREF, rank, det, invers, SPL
│   │   ├── markov.rs        # MarkovChain, AbsorbingChain
│   │   ├── vector_space.rs  # Trait + Gram-Schmidt, proyeksi
│   │   ├── spaces.rs        # RVec<N>, Poly<N>
│   │   ├── mat2.rs          # Mat2 untuk kamera/transformasi 2D
│   │   └── eigen.rs         # Eigen 2×2, power iteration
│   ├── tests/               # Tes properti + PRNG xorshift sendiri
│   └── TRACEABILITY.md      # Materi → implementasi → nama tes
├── game_wasm/               # Engine game Rust → WASM
│   └── src/
│       ├── lib.rs           # API wasm-bindgen (GameEngine)
│       ├── world.rs         # Simulasi: pemain, musuh, kebun, waktu, combat, RPG
│       ├── systems.rs       # Item, inventori, equipment, crafting, quest, NPC
│       ├── depth.rs         # Lima lapisan kedalaman, boss, dua ending
│       ├── gate.rs          # Gerbang Eigen (uji vektor eigen)
│       ├── scene.rs         # Menyusun frame: tanah, objek, urutan gambar
│       ├── render.rs        # Framebuffer, raster sprite, kamera 2.5D (Mat2)
│       ├── weather.rs       # Cuaca sebagai MarkovChain
│       ├── dungeon.rs       # Ruang gema sebagai AbsorbingChain
│       ├── tuning.rs        # Meja Tuning berbasis ruang vektor
│       ├── assets.rs        # Memuat sprite PNG yang ditanam ke binary
│       ├── save.rs          # Bentuk data simpanan (JSON, versi 3)
│       └── math.rs          # Vektor 2D
├── server/                  # Backend Axum + SQLite
│   └── src/main.rs
├── migrations/              # Skema SQLite
├── public/                  # Halaman game (canvas + HUD) & paket WASM
├── assets/sprites/          # Sprite PNG hasil generator
│   └── lpc/                 # Sheet karakter LPC 4 arah (NPC) + CREDITS.md
├── assets/lumi/             # Atlas pemain Lumi 8 arah (run8, attack8)
├── tools/gen_sprites.py     # Generator sprite (Pillow)
├── tools/build_lpc_characters.py # Komposisi sheet karakter LPC
└── docs/                    # GDD, World Bible, item & crafting, panduan sprite
```

## Aljabar linear

`linalg/` adalah library murni Rust tanpa dependency yang dipakai game untuk
kamera (`Mat2`), cuaca Markov, ruang gema (rantai penyerap), Meja Tuning
(proyeksi ruang vektor), dan Gerbang Eigen (analisis eigen 2×2). Pemetaan materi
ke tes ada di [`linalg/TRACEABILITY.md`](linalg/TRACEABILITY.md).

```bash
cd linalg
cargo test
cargo clippy --all-targets -- -D warnings
cargo check --target wasm32-unknown-unknown
```

Tombol di game: **F** menelusuri gema di portal, **T** menyetel Meja Tuning di
dekat rumah atau menguji vektor di Gerbang Eigen, **C** membuka panel codex
berisi matriks dan distribusi, **I** membuka panel inventori dan resep crafting.

## Sistem RPG

| Sistem | Isi |
| --- | --- |
| Item & inventori | Katalog 16 item (senjata, armor, aksesori, konsumabel, bahan); inventori 24 slot dengan penumpukan otomatis |
| Equipment | Slot senjata/armor/aksesori; bonus serang & bertahan langsung memengaruhi combat |
| Crafting | 8 resep di 3 stasiun: Workbench, Furnace, Altar (panel **I**) |
| Quest | 6 quest otomatis (panen, membunuh, kristal, crafting, bicara NPC, gema) dengan hadiah koin/item |
| NPC & relasi | Mira, Toran, Sela, Nyx - tiap NPC punya peran dan menaikkan relasi saat diajak bicara |
| Ekonomi | Koin dari quest, penjualan panen ke Mira, dan pembelian benih/gear |
| Kedalaman | 5 lapisan (Root Hollow s/d Shadow Below) dengan musuh dan boss yang makin kuat |
| Ending | Dua akhir: *Segel Kembali* atau *Sambung Kembali* (ditentukan relasi Nyx vs Sela) |
| Save | JSON versi 3: inventori, equipment, koin, quest, relasi, kedalaman, gerbang, ending |

Diverifikasi dengan **rustc 1.100.1**. Kode render memakai `slice::as_chunks`
sehingga butuh Rust yang cukup baru - jangan turunkan versi toolchain.

## Render: sprite stacking

Setiap objek digambar sebagai tumpukan irisan sprite 2D:

- Objek 3D semu dipotong menjadi N irisan horizontal; tiap irisan satu sprite.
- Semua irisan digambar dari bawah ke atas (painter's algorithm), masing-masing
  digeser ke atas sebesar `spacing` piksel per lapisan.
- Semua irisan memakai sudut dan pivot yang sama (tengah sprite). Offset
  vertikal tidak ikut berputar: posisi lapisan ditentukan dulu, baru sprite
  dirotasi mengelilingi pusatnya.
- Depth sorting antarobjek memakai `y` pangkal objek (lapisan paling bawah),
  bukan lapisan teratas.

## Karakter LPC dan Lumi

- Pemain memakai atlas **Lumi** delapan arah (`game_wasm/src/lumi.rs`,
  `assets/lumi/run8.png`, `assets/lumi/attack8.png`), dengan animasi lari dan
  serangan.
- Empat NPC (Mira, Toran, Sela, Nyx) memakai sheet karakter dari
  [Universal LPC Spritesheet Character Generator](https://liberatedpixelcup.github.io/Universal-LPC-Spritesheet-Character-Generator/).
  Sheet idle (`128×256`, 2 frame) dan walk (`576×256`, 9 frame) punya empat baris
  arah `up/left/down/right` dengan frame 64×64; renderer memilih baris arah dari
  gerak layar dan frame animasi (walk siklus 8 FPS, idle 2 frame).

Sheet NPC dibangun ulang oleh `tools/build_lpc_characters.py`. Atribusi penulis
dan lisensi tiap layer ada di `assets/sprites/lpc/CREDITS.md` dan wajib
ditampilkan/disertakan bersama game. Panduan lengkap mengganti/menambah sprite
ada di [`docs/SPRITE-GUIDE.md`](docs/SPRITE-GUIDE.md).

## Resolusi dinamis

Canvas menutup penuh viewport tanpa border atau letterbox. `public/index.html`
menghitung resolusi internal dari rasio jendela (sisi pendek 180 px, sisi
panjang maks 720 px) lalu memanggil `GameEngine::resize(w, h)`; `Camera` dan
scene memakai `canvas.w`/`canvas.h`, sehingga dunia membentang penuh mengikuti
jendela. Renderer Godot Web opsional tetap memakai buffer 320×180.

## API server

| Endpoint | Keterangan |
| --- | --- |
| `POST /api/login` | `{username, password}` → `{user_id, state_json}` + cookie sesi |
| `POST /api/save` | `{state_json}` → menyimpan progres ke SQLite |

Kata sandi disimpan sebagai hash Argon2id. Progres disimpan sebagai JSON dari
engine di tabel `player_saves`.

## Catatan

- Sprite dibuat dengan palet terbatas (`assets/sprites/palette.json`) dan bisa
  dirapikan di Aseprite.
- 103 unit test engine lulus (`cargo test` di `game_wasm/`), ditambah test
  library `linalg/`.
- Save versi lama tetap bisa dimuat: field baru memakai nilai default.
- Ini prototipe inti; konten penuh mengikuti dokumen di `docs/`.
