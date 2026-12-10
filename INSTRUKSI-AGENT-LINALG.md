# Tugas: Library Aljabar Linear + Integrasi ke V-Resonance

Kamu bekerja di repo **V-Resonance** (Rust + WASM, `game_wasm/`, `server/`, `public/`). Tugas ini adalah tugas kuliah: mengimplementasikan materi **aljabar linear dasar**, **ruang vektor umum**, dan **rantai Markov**, dengan game sebagai konteks pemakaian.

## Cara penilaian (menentukan prioritas)

Dosen hanya menilai **implementasi kode, laporan, dan tes**. Demo game hanya untuk kepuasan pribadi pengguna. Karena itu:

1. Kebenaran dan kejelasan library `linalg` serta kualitas tesnya adalah prioritas tertinggi.
2. Integrasi ke game cukup tipis, dan harus benar-benar memanggil `linalg` (bukan menyalin logika).
3. Laporan sudah ada templatenya dan ditulis pengguna. Tugasmu di sisi laporan hanya menyediakan `linalg/TRACEABILITY.md` (lihat Tahap 6).

## Aturan keras

- `linalg` **tanpa dependency apa pun** (tidak boleh `nalgebra`, `ndarray`, `rand`, dsb.), termasuk `dev-dependencies`. Semua algoritma ditulis sendiri.
- `linalg` tidak boleh tahu apa-apa soal WASM, game, atau `std::time`/thread. Harus lolos `cargo check --target wasm32-unknown-unknown`.
- Tanpa `unsafe`. Tanpa `unwrap()`/`expect()`/`panic!` di kode non-tes pada `linalg`; input tidak valid mengembalikan `Err(LinalgError::...)`. Satu-satunya pengecualian: `Index<(usize, usize)>` pada `Matrix` boleh panic seperti indexing slice, dan harus didokumentasikan.
- Jangan melemahkan atau menghapus tes agar lulus. Jika tes gagal, perbaiki implementasi. Jika kamu yakin spesifikasi di dokumen ini salah secara matematis, **berhenti dan laporkan**, jangan diam-diam mengubahnya.
- Komentar dokumentasi (`///`, `//!`) dalam **bahasa Indonesia**, sertakan rumus dan nama teorema yang dipakai. Nama identifier API dalam bahasa Inggris (seperti spesifikasi di bawah). Nama fungsi tes dalam bahasa Indonesia deskriptif (konsisten dengan tes yang sudah ada di repo).
- Format: `cargo fmt`; lint: `cargo clippy --all-targets -- -D warnings` harus bersih.
- Toleransi numerik: `pub const EPS: f64 = 1e-9;` dan helper `approx_eq(a, b, tol)`. Jangan membandingkan `f64` dengan `==` kecuali pada nilai bulat yang pasti eksak.

## Di luar cakupan (jangan dikerjakan)

- Jangan mengubah `server/`, `docs/`, aset sprite, dan semantik render sprite stacking.
- Jangan "memperbaiki" masalah gameplay lain (ekonomi, combat, collision, keamanan server). Itu ditangani terpisah.
- Jangan menambah fitur yang tidak ada di dokumen ini.

## Struktur target

```text
linalg/                          # crate BARU, murni Rust
├── Cargo.toml                   # edition 2021, tanpa dependency
├── src/
│   ├── lib.rs                   # re-export + EPS + approx_eq
│   ├── error.rs                 # LinalgError
│   ├── matrix.rs                # Matrix + operasi dasar
│   ├── gauss.rs                 # RREF, rank, det, invers, SPL
│   ├── vector_space.rs          # trait + Gram-Schmidt, proyeksi
│   ├── spaces.rs                # RVec<N>, Poly<N>
│   ├── markov.rs                # MarkovChain, AbsorbingChain
│   ├── mat2.rs                  # Mat2 untuk kamera/transformasi 2D
│   └── eigen.rs                 # eigen 2x2, power iteration
├── tests/
│   ├── common/mod.rs            # PRNG xorshift deterministik + generator matriks
│   ├── gauss_props.rs
│   ├── vector_space.rs
│   ├── markov.rs
│   └── eigen.rs
└── TRACEABILITY.md              # tabel teorema/properti -> tes (Tahap 6)

game_wasm/src/
├── weather.rs                   # BARU: cuaca = MarkovChain
├── dungeon.rs                   # BARU: ruangan = AbsorbingChain
├── tuning.rs                    # BARU: Meja Tuning = ruang vektor
├── render.rs                    # Camera memakai Mat2
└── world.rs, lib.rs, save.rs    # penyambungan tipis
```

`game_wasm/Cargo.toml` menambah `linalg = { path = "../linalg" }`. Tidak perlu workspace.

## Cara kerja

1. **Tahap 0 (tanpa mengubah kode):** baca repo, jalankan `cargo test` di `game_wasm/` dan `server/` sebagai baseline, catat versi `rustc` (kode sekarang memakai `slice::as_chunks`, yang butuh Rust yang cukup baru; jangan menurunkan versi). Laporkan hasil dan asumsi dalam beberapa baris, lalu lanjut.
2. Kerjakan **tahap demi tahap** sesuai urutan. Tiap tahap berakhir dengan semua gerbang hijau (lihat "Gerbang kualitas"), lalu satu commit (jika repo git) dengan pesan jelas.
3. Setelah tiap tahap, laporkan singkat: berkas yang berubah, jumlah tes, ringkasan hasil perintah, dan penyimpangan dari dokumen ini (jika ada). Laporkan apa adanya, termasuk yang belum beres.
4. Jika ada ambiguitas yang mengubah desain publik, ajukan satu pertanyaan ringkas. Selain itu, jangan menunggu konfirmasi.

### Gerbang kualitas (tiap tahap)

```bash
cd linalg && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
cd linalg && cargo check --target wasm32-unknown-unknown
cd game_wasm && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test   # setelah Tahap 5
```

Di akhir (Tahap 6) tambah `wasm-pack build --target web --out-dir ../public/pkg` bila `wasm-pack` tersedia; jika tidak, katakan itu di laporan.

---

## Tahap 1: `error`, `matrix`, `gauss`

```rust
pub enum LinalgError {
    DimensionMismatch, NotSquare, Singular, Empty,
    NotStochastic, NoUniqueStationary, NoAbsorbingState,
    NoConvergence, DependentBasis,
}
```

`Matrix`: row-major `Vec<f64>`, `rows`, `cols`. Konstruktor `new(rows, cols, data) -> Result`, `zeros`, `identity`, `from_rows(&[Vec<f64>]) -> Result`. Operasi (mengembalikan `Result` bila dimensi bisa tidak cocok): `add`, `sub`, `scale`, `mul`, `mul_vec`, `transpose`. Implementasikan `Index<(usize, usize)>`.

`gauss.rs` (eliminasi dengan **partial pivoting**, ambang pivot `EPS`):

```rust
pub enum Solution {
    Unique(Vec<f64>),
    Infinite { particular: Vec<f64>, null_basis: Vec<Vec<f64>> }, // variabel bebas = 0 untuk particular
    None,
}
impl Matrix {
    pub fn rref(&self) -> (Matrix, Vec<usize>);                  // matriks tereduksi, indeks kolom pivot
    pub fn rank(&self) -> usize;
    pub fn det(&self) -> Result<f64, LinalgError>;               // lacak tanda dari pertukaran baris
    pub fn inverse(&self) -> Result<Matrix, LinalgError>;        // Gauss-Jordan pada [A | I]
    pub fn solve(&self, b: &[f64]) -> Result<Solution, LinalgError>;
}
```

**Tes minimal (`tests/gauss_props.rs` + unit test):**
- Contoh hitung tangan: `det([[2,1],[1,3]]) = 5`; invers `[[3,-1],[-1,2]] / 5`.
- SPL tiga jenis: tunggal; tak hingga (mis. `x+y+z=1` dan `2x+2y+2z=2`, nullity 2, tiap vektor `null_basis` memenuhi `A·v = 0`); tanpa solusi (`x+y=1`, `x+y=2`).
- Properti: `A·A⁻¹ = I`, `det(AB) = det(A)·det(B)`, `rank ≤ min(m,n)`, `rank(A) = rank(Aᵀ)`, teorema rank-nullity (`rank + dim(null_basis) = n`), `A·x = b` untuk solusi `Unique`.
- Kasus tepi: matriks singular (`inverse` dan `det` benar), tidak persegi, dimensi tidak cocok, matriks kosong.
- Matriks acak untuk tes properti: gunakan generator **diagonally dominant** agar well-conditioned; PRNG xorshift deterministik di `tests/common/mod.rs` (benih tetap, tanpa crate `rand`). Toleransi tes properti `1e-6`.

## Tahap 2: `markov`

```rust
impl MarkovChain {
    pub fn new(p: Matrix) -> Result<Self, LinalgError>;      // persegi, entri >= -EPS, tiap baris berjumlah 1 (+-1e-9)
    pub fn step(&self, dist: &[f64]) -> Result<Vec<f64>, LinalgError>;    // dist · P
    pub fn stationary(&self) -> Result<Vec<f64>, LinalgError>;            // selesaikan (Pᵀ - I)π = 0 dengan satu persamaan diganti Σπ = 1
    pub fn stationary_power(&self, tol: f64, max_iter: usize) -> Result<Vec<f64>, LinalgError>;
}
```

`stationary` mengembalikan `Err(NoUniqueStationary)` bila solusinya tidak tunggal (rank kurang) atau mengandung entri negatif di luar toleransi. `stationary_power` mulai dari distribusi seragam dan berhenti saat selisih L1 < `tol`; `Err(NoConvergence)` bila melewati `max_iter`.

```rust
impl AbsorbingChain {
    pub fn new(p: Matrix) -> Result<Self, LinalgError>;      // state penyerap: P[i][i] = 1; harus >= 1; (I - Q) harus invertible
    pub fn transient(&self) -> &[usize];                     // indeks state asal, urut naik
    pub fn absorbing(&self) -> &[usize];
    pub fn fundamental(&self) -> Result<Matrix, LinalgError>;               // N = (I - Q)^-1
    pub fn expected_steps(&self) -> Result<Vec<f64>, LinalgError>;          // t = N · 1, per state transien
    pub fn absorption_probs(&self) -> Result<Matrix, LinalgError>;          // B = N · R (baris = transien, kolom = penyerap)
}
```

**Tes minimal (`tests/markov.rs`):**
- Matriks bukan stokastik ditolak (baris tidak berjumlah 1, entri negatif, tidak persegi).
- `π·P = π` dan `Σπ = 1`; `stationary()` sama dengan `stationary_power()` (selisih < 1e-6) pada rantai ireducible aperiodik.
- Rantai periodik `[[0,1],[1,0]]`: `stationary()` memberi `(0.5, 0.5)` sedangkan `stationary_power()` memberi `Err(NoConvergence)`.
- Rantai tidak ireducible dengan stasioner tidak tunggal -> `Err(NoUniqueStationary)`.
- Gambler's ruin 4 state (0 dan 3 penyerap, p = 1/2): dari state 1, peluang diserap di 3 adalah `1/3` dan langkah rata-rata `2`; dari state 2, peluang diserap di 3 adalah `2/3` dan langkah rata-rata `2`.
- Tiap baris `B` berjumlah 1; `AbsorbingChain::new` menolak rantai tanpa state penyerap dan rantai dengan state transien yang terjebak (tidak bisa mencapai penyerap).

## Tahap 3: `vector_space`, `spaces`

```rust
pub trait VectorSpace: Clone {
    fn add(&self, other: &Self) -> Self;
    fn scale(&self, k: f64) -> Self;
    fn zero_like(&self) -> Self;
}
pub trait FiniteDim: VectorSpace {
    fn dim(&self) -> usize;
    fn coords(&self) -> Vec<f64>;                          // terhadap basis standar tipe itu
    fn from_coords(c: &[f64]) -> Result<Self, LinalgError>;
}
pub trait InnerProduct: VectorSpace {
    fn inner(&self, other: &Self) -> f64;
    fn norm(&self) -> f64 { self.inner(self).sqrt() }
}

pub fn linear_combination<V: VectorSpace>(c: &[f64], v: &[V]) -> Result<V, LinalgError>;
pub fn is_independent<V: FiniteDim>(v: &[V]) -> bool;                              // rank dari matriks koordinat == v.len()
pub fn span_rank<V: FiniteDim>(v: &[V]) -> usize;
pub fn coords_in_basis<V: FiniteDim>(basis: &[V], x: &V) -> Result<Vec<f64>, LinalgError>;  // Err(DependentBasis) bila basis tidak bebas linear atau x di luar span
pub fn gram_schmidt<V: InnerProduct>(v: &[V]) -> Result<Vec<V>, LinalgError>;      // basis ortonormal; Err(DependentBasis) bila v tidak bebas linear
pub fn project_onto_span<V: InnerProduct>(basis: &[V], x: &V) -> Result<V, LinalgError>;  // proyeksi ortogonal; basis boleh dependen (gunakan hasil Gram-Schmidt dari bagian bebasnya)
```

`spaces.rs`, dimensi dikunci di tipe dengan const generics sehingga ketidakcocokan dimensi tidak mungkin terjadi pada `add`:
- `RVec<const N: usize>`: `[f64; N]`, inner product = dot.
- `Poly<const N: usize>`: polinom derajat < N, koefisien `[f64; N]` (indeks i = koefisien `xⁱ`). Inner product **eksak**: `⟨p,q⟩ = Σᵢ Σⱼ pᵢqⱼ·(2/(i+j+1) jika i+j genap, selain itu 0)`, yaitu integral dari -1 sampai 1 `p(x)q(x) dx`. Jangan memakai integrasi numerik.

**Tes minimal (`tests/vector_space.rs`):**
- Aksioma ruang vektor diuji pada `RVec<3>` dan `Poly<3>` (komutatif, asosiatif, vektor nol, distributif) dengan sampel deterministik.
- `is_independent` / `span_rank`: kasus bebas dan kasus dependen (mis. `v3 = v1 + 2·v2`).
- `coords_in_basis` lalu `linear_combination` mengembalikan vektor semula; basis dependen -> `Err(DependentBasis)`.
- `gram_schmidt`: `⟨eᵢ,eⱼ⟩ = δᵢⱼ` dalam toleransi, pada `RVec<3>` dan pada `Poly<3>`. Pada `Poly<3>` dengan masukan `{1, x, x²}`, vektor ketiga adalah `(x² - 1/3) / sqrt(8/45)` (polinom Legendre ternormalisasi, tanda koefisien utama positif).
- `project_onto_span`: residual `x - proj` ortogonal terhadap setiap vektor basis; contoh eksak `proyeksi x² ke span{1, x} = 1/3`; proyeksi vektor yang sudah di span = vektor itu sendiri.

## Tahap 4: `mat2`, `eigen`

`Mat2` (`Copy`, `[[f64; 2]; 2]`): `new`, `identity`, `rotation(theta)` (konvensi `[[cos,-sin],[sin,cos]]`), `scaling(sx, sy)`, `mul`, `mul_vec([f64;2])`, `det`, `inverse() -> Result<Mat2, LinalgError>`, `transpose`.

```rust
pub enum Eigen2 {
    Real { pairs: Vec<(f64, [f64; 2])> },   // 1 atau 2 pasangan (nilai, vektor satuan); 1 pasangan bila eigenvalue kembar dan defektif (mis. shear)
    Complex { re: f64, im: f64 },           // diskriminan negatif; tidak ada eigenvector real
}
pub fn eigen2(m: &Mat2) -> Eigen2;          // λ = (tr ± sqrt(tr² - 4·det)) / 2
pub fn power_iteration(a: &Matrix, tol: f64, max_iter: usize) -> Result<(f64, Vec<f64>), LinalgError>;  // eigenvalue dominan
```

**Tes minimal (`tests/eigen.rs`):** `A·v = λ·v` untuk tiap pasangan; matriks diagonal; matriks simetris; rotasi 90° -> `Complex`; shear `[[1,1],[0,1]]` -> satu pasangan; `power_iteration` cocok dengan `eigen2` pada matriks 2×2 dominan; `Err(NoConvergence)` bila tidak konvergen. `Mat2`: `M·M⁻¹ = I`, `det(rotation) = 1`, `rotation(a)·rotation(b) = rotation(a+b)`, `inverse` pada matriks singular -> `Err(Singular)`.

---

## Tahap 5: integrasi ke `game_wasm`

Kerjakan sub-langkah berurutan; tiap sub-langkah punya tes sendiri di `game_wasm`. Pemakaian `linalg` wajib lewat API di atas.

### 5a. Kamera memakai `Mat2` (refaktor perilaku-identik)

Rumus sekarang di `Camera::project`: `sx = W/2 + (dx·cos - dz·sin)·s`, `sy = H/2 + (dx·sin + dz·cos)·s·Y_SQUASH` dengan `s = zoom·PX_PER_UNIT`. Ini sama dengan `M = diag(s, s·Y_SQUASH) · rotation(yaw)`, dan `unproject` = `M⁻¹`.
- `Camera` menyimpan `m` dan `m_inv` yang dihitung **sekali** saat konstruksi (bukan per piksel). `unproject_raw` dipakai di jalur panas per piksel, jadi jangan menambah alokasi atau memanggil `inverse()` di dalam loop piksel.
- **Tes golden:** simpan rumus lama di modul tes sebagai referensi, bandingkan dengan implementasi baru pada grid titik dunia dan beberapa `yaw`/`zoom` (selisih < 1e-4). Tes yang sudah ada (`kamera_proyeksi_dan_inversnya_konsisten`, `render_mengisi_seluruh_framebuffer`) harus tetap lulus tanpa diubah.

### 5b. `weather.rs`

State: `Cerah`, `Hujan`, `Badai` (urutan indeks 0, 1, 2). Matriks dasar `P_base`:

```text
Cerah: [0.70, 0.25, 0.05]
Hujan: [0.40, 0.45, 0.15]
Badai: [0.35, 0.40, 0.25]
```

Parameter `care ∈ [0,1]` (kualitas perawatan kebun): `P(care) = (1 - 0.5·care)·P_base + 0.5·care·Q`, dengan `Q` semua baris `[0.80, 0.15, 0.05]`. Kombinasi konveks dua matriks stokastik selalu stokastik.
- `Weather::new()`, `Weather::advance(u: f32)` (`u` ∈ [0,1) dari RNG `World`; sampling dari baris state saat ini), `set_care`, `stationary() -> Vec<f64>`.
- Cuaca maju saat pergantian hari di `World::update`. Efek ke gameplay maksimal ±10 baris: pengali kecepatan tumbuh (`Hujan` ×1.25, `Badai` ×0.5, `Cerah` ×1.0).
- `SaveState` ditambah field `weather: u8` dengan default (`#[serde(default)]` sudah ada di struct; format lama tetap termuat). `load` menjepit nilai ke rentang valid.
- **Tes:** semua `P(care)` valid sebagai `MarkovChain`; `π·P = π`; `π[Cerah]` naik monoton terhadap `care` untuk `care ∈ {0, 0.5, 1}`; `advance` dengan `u` tertentu memilih state yang benar (uji batas kumulatif); frekuensi empiris dari 100.000 sampel PRNG mendekati `π` (toleransi 0.01); save/load.

### 5c. `dungeon.rs`

Peta tetap, 7 state: transien `0 Gerbang, 1 Lorong, 2 Aula, 3 Jamur`; penyerap `4 Tangga, 5 Jebakan, 6 Pulang` (baris identitas).

```text
Gerbang: Lorong 0.5, Aula 0.3, Pulang 0.2
Lorong : Gerbang 0.2, Aula 0.3, Jamur 0.2, Jebakan 0.2, Tangga 0.1
Aula   : Lorong 0.2, Jamur 0.3, Tangga 0.3, Jebakan 0.2
Jamur  : Aula 0.2, Lorong 0.1, Tangga 0.4, Jebakan 0.2, Pulang 0.1
```

- `DungeonMap::new()`, `summary(start) -> Summary { p_stairs, p_trap, p_home, expected_steps }` (dari `absorption_probs` dan `expected_steps`), `simulate(u_source) -> Outcome { end, steps }` (jalan acak memakai RNG `World`, kumpulkan jumlah langkah).
- Integrasi: aksi baru `explore()` di dekat portal (tombol F). Satu penelusuran menghabiskan waktu dunia sebanding `steps` (konstanta `STEP_TIME_COST` dalam satuan fraksi hari); `Tangga` +2 kristal, `Jebakan` -2 HP (tidak membunuh langsung; minimal HP 1), `Pulang` tanpa efek. Aksi gelombang yang ada (E di portal) tidak diubah.
- **Tes:** tiap baris `B` berjumlah 1; `expected_steps` > 0 dan cocok dengan estimasi Monte Carlo dari `simulate` (toleransi longgar, benih tetap); semua state transien mencapai penyerap (konstruksi sukses); `explore` memajukan waktu dan tidak membuat HP < 1.

### 5d. `tuning.rs` (Meja Tuning)

Vektor nada di `RVec<3>` (rendah, tengah, tinggi). Bahan tetap: `a = (1,0,0)`, `b = (0,1,0)`, `c = (1,1,0)` (sengaja dependen: `c = a + b`), `d = (0,0,1)`.
- `TuningTable { target: RVec<3>, ingredients: Vec<RVec<3>> }`.
- `evaluate(coeffs) -> TuningResult { combo, residual, residual_norm }` (koefisien boleh negatif).
- `best_fit() -> (Vec<f64>, TuningResult)`: pilih bagian bebas linear dari bahan (via `is_independent`/Gram-Schmidt), proyeksikan target dengan `project_onto_span`, kembalikan koefisien untuk bahan bebas (bahan redundan berkoefisien 0).
- `redundant_ingredients() -> Vec<usize>` dan `rank()`.
- Integrasi: aksi `tune()` di dekat rumah (tombol T): target dibangkitkan dari RNG `World` (komponen bulat di -3..=3), `best_fit` dihitung otomatis; bila `residual_norm < 1e-6` beri +2 kristal dan toast sukses, selain itu toast berisi sisa disonansi. Tidak perlu UI interaktif.
- **Tes:** target di dalam span -> residual 0; target di luar span (mis. bahan hanya `a`,`b`, target `(0,0,5)`) -> residual = komponen di luar span; `redundant_ingredients` melaporkan `c` (atau salah satu dari `a`,`b`,`c` secara konsisten; dokumentasikan pilihan); koefisien negatif didukung; `rank() = 3` untuk himpunan bahan di atas.

## Tahap 6: Codex, input, dokumentasi, verifikasi akhir

- `GameEngine::codex_json() -> String`: satu JSON berisi `weather { state, matrix, stationary }`, `dungeon { matrix, p_stairs, p_trap, p_home, expected_steps }`, `tuning { ingredients, rank, last_target, last_coeffs, last_residual }`. Bangun dengan `serde_json`. Tambahkan juga `explore()` dan `tune()` pada `GameEngine`.
- `public/index.html` (perubahan sekecil mungkin, di luar itu jangan disentuh): tombol `F` -> `engine.explore()`, `T` -> `engine.tune()`, `C` membuka/menutup panel teks yang menampilkan isi `codex_json()` secara terformat (matriks sebagai tabel teks sederhana). Tambahkan ke teks kontrol di HUD.
- `README.md`: bagian baru "Aljabar linear" (struktur `linalg`, cara menjalankan `cargo test`, tombol baru), dan catatan versi Rust minimum yang kamu verifikasi.
- **`linalg/TRACEABILITY.md`**: tabel dengan kolom `Materi | Teorema/properti | Berkas & fungsi implementasi | Nama tes`. Setiap teorema/properti yang diuji harus tercantum. Ini bahan langsung untuk laporan.
- Verifikasi akhir: seluruh gerbang kualitas hijau; `cargo test` di `linalg/`, `game_wasm/`, dan `server/` (server tidak boleh rusak); `wasm-pack build` bila tersedia. Laporkan jumlah tes per crate.

## Definisi selesai

- Semua tahap selesai, gerbang kualitas hijau, tidak ada tes yang dilemahkan atau di-skip (`#[ignore]` dilarang).
- `linalg` tanpa dependency, lolos `cargo check --target wasm32-unknown-unknown`, tanpa `unwrap`/`panic` di kode non-tes.
- Setiap materi (aljabar linear dasar, ruang vektor umum, rantai Markov) punya implementasi, tes, dan baris di `TRACEABILITY.md`.
- Game masih berjalan seperti sebelumnya (render identik pada kamera, simpanan lama tetap termuat) dan tiga mekanik baru (cuaca, penelusuran gema, tuning) memanggil `linalg`.
- Laporan akhirmu mencantumkan: ringkasan per tahap, jumlah tes, penyimpangan dari dokumen ini, dan hal yang belum bisa diverifikasi (mis. `wasm-pack` tidak tersedia).
