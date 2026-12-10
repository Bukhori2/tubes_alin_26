# V-Resonance

Prototipe web game V-Resonance: sprite pixel 2D ditumpuk menjadi objek 3D semu
(**sprite stacking**) di dalam engine **Rust + WebAssembly**, dengan **server Axum
+ SQLite** untuk akun dan simpanan progres.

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
| E | Menanam / memanen / gelombang di portal / bangun jembatan |
| Q | Minum ramuan |
| F | Menelusuri gema di portal |
| T | Menyetel Meja Tuning di rumah |
| C | Buka/tutup codex aljabar linear |
| Drag mouse | Memutar kamera |
| Scroll | Zoom |

Mekanik dunia: angin (dari cuaca) mempercepat/memperlambat gerak sesuai arahnya;
sungai tidak bisa dimasuki dan menghanyutkan item yang jatuh ke arusnya; Jembatan
Resonansi dibangun dengan memilih dua papan sebagai basis dan memasukkan
koordinat target dalam basis itu.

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
│       ├── world.rs         # Simulasi: pemain, musuh, kebun, waktu, combat
│       ├── scene.rs         # Menyusun frame: tanah, objek, urutan gambar
│       ├── render.rs        # Framebuffer, raster sprite, kamera 2.5D (Mat2)
│       ├── weather.rs       # Cuaca sebagai MarkovChain
│       ├── dungeon.rs       # Ruang gema sebagai AbsorbingChain
│       ├── tuning.rs        # Meja Tuning berbasis ruang vektor
│       ├── assets.rs        # Memuat sprite PNG yang ditanam ke binary
│       ├── save.rs          # Bentuk data simpanan (JSON)
│       └── math.rs          # Vektor 2D
├── server/                  # Backend Axum + SQLite
│   └── src/main.rs
├── migrations/              # Skema SQLite
├── public/                  # Halaman game (canvas + HUD) & paket WASM
├── assets/sprites/          # Sprite PNG hasil generator
├── tools/gen_sprites.py     # Generator sprite (Pillow)
└── docs/                    # GDD, World Bible, daftar item & crafting
```

## Aljabar linear

`linalg/` adalah library murni Rust tanpa dependency yang dipakai game untuk
kamera (`Mat2`), cuaca Markov, ruang gema (rantai penyerap), dan Meja Tuning
(proyeksi ruang vektor). Pemetaan materi ke tes ada di
[`linalg/TRACEABILITY.md`](linalg/TRACEABILITY.md).

```bash
cd linalg
cargo test
cargo clippy --all-targets -- -D warnings
cargo check --target wasm32-unknown-unknown
```

Tombol baru di game: **F** menelusuri gema di portal, **T** menyetel Meja Tuning
di dekat rumah, **C** membuka panel codex berisi matriks dan distribusi.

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
- Ini prototipe inti; konten penuh mengikuti dokumen di `docs/`.
