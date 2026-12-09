# Vector Valley — Game Multi-Level (Bab 3 · Bab 4 · Bab 5)

Proyek praktikum **Aljabar Linear** yang menggabungkan esensi tiga bab menjadi **satu game
multi-level** berbasis **Rust + WebAssembly (WASM)** di sisi klien dan **Axum + SQLite** di sisi
server. Setiap level memakai satu konsep inti dari babnya:

| Level | Bab | Konsep inti | Modul esensi | Ringkasan gameplay |
| :---: | :--- | :--- | :--- | :--- |
| **1** | Bab 3 — Ruang Vektor Euclidean | Dot product, norma, proyeksi, sudut pandang | `game_wasm/src/linalg.rs` | Puzzle lantai es + 2 Trainer patroli dengan kerucut FOV & visualisasi vektor di framebuffer |
| **2** | Bab 4 — Basis & Determinan | Determinan, keterbebasan linear, koordinat dalam basis | `game_wasm/src/basis.rs` | Pungut item vektor, pilih dua vektor basis bebas linear, hitung koordinat target (4, 2) untuk membuka jembatan |
| **3** | Bab 5 — Rantai Markov | Distribusi stasioner, `x_{k+1} = P x_k`, sampling | `game_wasm/src/markov.rs` | Cuaca tiga keadaan & duel Trainer di pelataran; aksi lawan disampel dari rantai Markov |

Satu login, satu server, satu database untuk ketiga level. Pilih level lewat tab di bilah atas.

> Jobsheet dan lembar kerja per bab dikelola di repo terpisah. Repo ini khusus **implementasi
> semua esensi dalam satu game**.

---

## 1. Struktur Proyek

```text
v-resonance_project/
├── game_wasm/
│   └── src/
│       ├── lib.rs            # GameEngine (Level 1, Bab 3) + deklarasi modul
│       ├── level_bridge.rs   # BridgeEngine (Level 2, Bab 4)
│       ├── level_battle.rs   # BattleGame   (Level 3, Bab 5)
│       ├── linalg.rs         # esensi Bab 3: Vec2 + trainer_can_see
│       ├── basis.rs          # esensi Bab 4: determinant/spans_plane/coordinates_in_basis
│       ├── markov.rs         # esensi Bab 5: advance/stationary/sample
│       ├── tower.rs          # metadata peta Level 2
│       └── vector_items.rs   # katalog item vektor Level 2
├── server/
│   └── src/main.rs           # Axum: auth/sesi + endpoint ketiga level + migrasi
├── migrations/
│   ├── 001_init.sql          # users + player_saves (Level 1)
│   ├── 002_level2_bridge.sql # bridge_saves + player_vectors (Level 2)
│   └── 003_level3_battle.sql # battle_saves + player_catches + battle_logs (Level 3)
├── public/
│   ├── index.html            # login + tab Level 1/2/3
│   ├── vector-preview.js     # pratinjau SVG basis (Level 2)
│   ├── courtyard.js          # renderer peta pelataran (Level 3)
│   ├── sprites/*.png         # sprite Level 3
│   └── pkg/                  # output wasm-pack (dibuat saat build)
├── assets/sprites/*.rgba     # sprite framebuffer Level 2
└── docs/
    ├── PANDUAN_INSTALASI.md
    └── ARSITEKTUR.md
```

Arsitektur detail (alur data tiap level, skema DB, daftar endpoint) ada di
[`docs/ARSITEKTUR.md`](docs/ARSITEKTUR.md).

---

## 2. Prasyarat

Lihat [`docs/PANDUAN_INSTALASI.md`](docs/PANDUAN_INSTALASI.md) untuk Windows/macOS/Linux. Ringkas:

1. **C/C++ Build Tools** (untuk menautkan Rust & mengompilasi SQLite `bundled`).
2. **Rust + Cargo** ([rustup.rs](https://rustup.rs/)).
3. Target WebAssembly:
   ```bash
   rustup target add wasm32-unknown-unknown
   ```
4. **`wasm-pack`** ([installer](https://wasm-bindgen.github.io/wasm-pack/installer/) atau `cargo install wasm-pack`).
5. Peramban modern.

---

## 3. Menjalankan

### Langkah 1 — Uji seluruh esensi (native)

```bash
cd game_wasm
cargo test
```

Semua unit test ketiga bab harus lulus: `linalg` (Bab 3), `basis` (Bab 4), `markov` (Bab 5),
serta test internal tiap engine.

### Langkah 2 — Build WebAssembly

```bash
wasm-pack build --target web --out-dir ../public/pkg
```

Menghasilkan `public/pkg/game_wasm.js` yang mengekspor `GameEngine`, `BridgeEngine`, dan
`BattleGame` dari satu modul. Ulangi setiap kali kode `game_wasm/` berubah.

### Langkah 3 — Jalankan server

```bash
cd ../server
cargo run
```

Buka **`http://localhost:3000`**. Port dapat diganti lewat `VECTOR_VALLEY_PORT`, misalnya
`VECTOR_VALLEY_PORT=8080 cargo run`. Akun uji contoh: `uji-multilevel` / `Vector-Uji-2026!`
(akun dibuat otomatis saat login pertama). SQLite menyimpan hash kata sandi dengan Argon2id.

---

## 4. Cara Bermain Tiap Level

- **Level 1 (Bab 3):** gerak dengan WASD/Panah. Lantai es memberi inersia. Dua Trainer berpatroli
  dengan sudut pandang berbeda; garis kuning = arah hadap, garis FOV = kerucut pandang, garis sian =
  vektor kecepatan pemain. Muncul peringatan saat terdeteksi. **Simpan** menyimpan posisi & jarak.
- **Level 2 (Bab 4):** pungut empat item vektor, lalu dekati sungai dan klik **Periksa jembatan**.
  Pilih dua vektor basis yang **bebas linear**, lalu isi koefisien `c₁, c₂` sehingga
  `c₁·b₁ + c₂·b₂ = (4, 2)`. Koordinat benar membuka jembatan. **Simpan** menyimpan posisi,
  status jembatan, dan item yang dipungut.
- **Level 3 (Bab 5):** jelajahi pelataran, baca papan POLBAN, dan tantang Trainer/slime. Saat duel
  Trainer, prediksi peluang **Serang** berikutnya (`P·x`) lalu pilih aksi. **Perbarui cuaca**
  memajukan rantai Markov cuaca. **Simpan** menyimpan cuaca, tangkapan, dan log giliran.

---

## 5. API Server

| Metode | Path | Fungsi |
| :--- | :--- | :--- |
| `POST` | `/api/login` | Login/registrasi; mengembalikan state ketiga level + set cookie sesi |
| `POST` | `/api/save` | Simpan Level 1 (posisi + `distance_walked`) |
| `POST` | `/api/bridge/save` | Simpan Level 2 (posisi + `bridge_open` + `player_vectors`) |
| `POST` | `/api/progress` | Simpan Level 3 (cuaca + tangkapan + satu giliran battle, idempoten) |
| `GET` | `/api/battle-logs` | Daftar log giliran battle Level 3 |
| `GET` | `/*` | Berkas statis dari `public/` |

Autentikasi memakai cookie sesi `vector_valley_session` (HttpOnly, SameSite=Strict, 8 jam).

---

## 6. Ringkasan Implementasi (`2B / v-resonance`)

**Anggota Kelompok:**
- Ahmad Bukhori (`251524033`)
- Muhammad Fawwaz Muzakki (`251524056`)

**Esensi yang disatukan:**
1. **Bab 3 — `linalg.rs`:** `Vec2::{dot, norm, normalize, project_onto, slide_along_wall}` dan
   `trainer_can_see` (jarak Euclidean + sudut FOV via dot product).
2. **Bab 4 — `basis.rs`:** `determinant`, `spans_plane`, `coordinates_in_basis` (aturan Cramer),
   dipakai oleh `BridgeEngine` untuk memvalidasi basis dan membuka jembatan.
3. **Bab 5 — `markov.rs`:** `advance` (`P·x`), `stationary` (iterasi daya / solusi aliran), dan
   `sample` (LCG deterministik), dipakai oleh `BattleGame` untuk cuaca & aksi lawan.

Migrasi SQLite dijalankan idempoten lewat tabel ledger `schema_migrations`, dan state tiap level
disimpan pada tabelnya sendiri (`player_saves`, `bridge_saves`, `battle_saves`).
