# Traceability - Materi ke Implementasi dan Tes

Setiap materi aljabar linear yang diimplementasikan dipetakan ke fungsi dan nama
tes yang mengujinya. Jalankan `cargo test` di `linalg/` untuk tes library dan di
`game_wasm/` untuk tes integrasi game.

| Materi | Teorema/properti | Berkas & fungsi implementasi | Nama tes |
| --- | --- | --- | --- |
| Aljabar linear dasar | Determinan 2×2 dan invers eksak: `det([[2,1],[1,3]]) = 5`, `A⁻¹ = [[3,-1],[-1,2]]/5` | `linalg/src/gauss.rs` - `Matrix::det`, `Matrix::inverse` | `contoh_hitung_tangan_determinan_dan_invers` |
| Aljabar linear dasar | Tiga jenis solusi SPL: tunggal, tak hingga (dengan nullity), tanpa solusi | `linalg/src/gauss.rs` - `Matrix::solve`, `Solution` | `spl_tunggal`, `spl_tak_hingga_dengan_basis_ruang_nol`, `spl_tanpa_solusi` |
| Aljabar linear dasar | `A·A⁻¹ = I` dan `det(AB) = det(A)·det(B)` | `linalg/src/gauss.rs` - `inverse`, `det` | `properti_invers_dan_determinan` |
| Aljabar linear dasar | `rank ≤ min(m,n)` dan `rank(A) = rank(Aᵀ)` | `linalg/src/gauss.rs` - `rank`, `rref` | `properti_rank` |
| Aljabar linear dasar | Rank-nullity: `rank + dim(null_basis) = n` | `linalg/src/gauss.rs` - `solve` | `teorema_rank_nullity` |
| Aljabar linear dasar | Bentuk eselon baris tereduksi dan kolom pivot | `linalg/src/gauss.rs` - `rref` | `rref_memberi_kolom_pivot_dan_terereduksi` |
| Aljabar linear dasar | Kasus tepi: singular, tidak persegi, dimensi salah, kosong | `linalg/src/matrix.rs`, `linalg/src/gauss.rs` | `kasus_tepi` |
| Ruang vektor | Aksioma ruang vektor (komutatif, asosiatif, vektor nol, distributif) pada `RVec<3>` dan `Poly<3>` | `linalg/src/vector_space.rs` - `VectorSpace`; `linalg/src/spaces.rs` | `aksioma_ruang_vektor_rvec3`, `aksioma_ruang_vektor_poly3` |
| Ruang vektor | Hasil kali dalam simetris dan definit positif; norma terinduksi | `linalg/src/vector_space.rs` - `InnerProduct`; `linalg/src/spaces.rs` | `hasil_kali_dalam_simetris_dan_positif` |
| Ruang vektor | Kebebasan linear dan rank span | `linalg/src/vector_space.rs` - `is_independent`, `span_rank` | `bebas_linear_dan_span_rank` |
| Ruang vektor | Koordinat terhadap basis dan rekonstruksi kombinasi linear | `linalg/src/vector_space.rs` - `coords_in_basis`, `linear_combination` | `koordinat_dalam_basis_bolak_balik`, `kombinasi_linear_memvalidasi_dimensi` |
| Ruang vektor | Gram-Schmidt menghasilkan basis ortonormal; Legendre ternormalisasi dari `{1, x, x²}` | `linalg/src/vector_space.rs` - `gram_schmidt` | `gram_schmidt_ortonormal_rvec`, `gram_schmidt_poly_menghasilkan_legendre_ternormalisasi` |
| Ruang vektor | Proyeksi ortogonal ke span; residual ortogonal terhadap basis | `linalg/src/vector_space.rs` - `project_onto_span` | `proyeksi_ortogonal_ke_span` |
| Rantai Markov | Matriks stokastik: persegi, entri ≥ 0, baris berjumlah 1 | `linalg/src/markov.rs` - `MarkovChain::new` | `matriks_bukan_stokastik_ditolak` |
| Rantai Markov | Distribusi stasioner: `π·P = π` dan `Σπ = 1` | `linalg/src/markov.rs` - `MarkovChain::stationary` | `distribusi_stasioner_memenuhi_pi_p_dan_jumlah_satu` |
| Rantai Markov | Metode langsung sama dengan iterasi pangkat | `linalg/src/markov.rs` - `stationary`, `stationary_power` | `metode_langsung_sama_dengan_iterasi_pangkat` |
| Rantai Markov | Rantai periodik: stasioner tetap unik; iterasi pangkat bisa tidak konvergen | `linalg/src/markov.rs` - `stationary_power` | `rantai_periodik` |
| Rantai Markov | Stasioner tidak tunggal ditolak | `linalg/src/markov.rs` - `stationary` | `stasioner_tidak_tunggal_ditolak` |
| Rantai Markov | Rantai penyerap: `N = (I-Q)⁻¹`, `t = N·1`, `B = N·R` (Gambler's ruin) | `linalg/src/markov.rs` - `AbsorbingChain::{fundamental, expected_steps, absorption_probs}` | `gamblers_ruin_empat_state` |
| Rantai Markov | Validasi rantai penyerap: wajib ada state penyerap, tidak boleh ada kelas transien terjebak | `linalg/src/markov.rs` - `AbsorbingChain::new` | `rantai_penyerap_tidak_valid_ditolak` |
| Transformasi 2D | `M·M⁻¹ = I`, `det(rotation) = 1`, `rotation(a)·rotation(b) = rotation(a+b)`, invers singular | `linalg/src/mat2.rs` - `Mat2` | `mat2_invers_dan_rotasi` |
| Eigen | Eigen 2×2: `A·v = λ·v` untuk diagonal dan simetris | `linalg/src/eigen.rs` - `eigen2` | `eigen2_matriks_diagonal`, `eigen2_matriks_simetris` |
| Eigen | Eigen kompleks saat diskriminan negatif (rotasi 90°) | `linalg/src/eigen.rs` - `eigen2` | `rotasi_90_derajat_kompleks` |
| Eigen | Matriks defektif (shear) hanya punya satu vektor eigen | `linalg/src/eigen.rs` - `eigen2` | `shear_defektif_hanya_satu_pasangan` |
| Eigen | Iterasi pangkat mencari eigenvalue dominan; `NoConvergence` saat berosilasi | `linalg/src/eigen.rs` - `power_iteration` | `power_iteration_cocok_dengan_eigen2`, `power_iteration_tidak_konvergen_pada_rotasi` |
| Integrasi game | Kamera `Mat2` identik dengan rumus proyeksi lama | `game_wasm/src/render.rs` - `Camera::projection`, `Projection` | `proyeksi_mat2_identik_dengan_rumus_lama` |
| Integrasi game | Cuaca Markov: `P(care)` stokastik, `π·P = π`, π[Cerah] naik terhadap care, sampling kumulatif, frekuensi empiris, simpanan | `game_wasm/src/weather.rs`; `game_wasm/src/world.rs` | `semua_matriks_care_valid_sebagai_rantai_markov`, `distribusi_stasioner_memenuhi_pi_p`, `peluang_cerah_naik_monoton_terhadap_care`, `advance_memilih_state_sesuai_batas_kumulatif`, `frekuensi_empiris_mendekati_stasioner`, `cuaca_ikut_tersimpan_dan_mempengaruhi_tumbuh` |
| Integrasi game | Ruang gema: tiap baris `B` berjumlah 1, harapan langkah cocok Monte Carlo | `game_wasm/src/dungeon.rs` | `tiap_baris_b_berjumlah_satu`, `harapan_langkah_positif_dan_cocok_monte_carlo`, `semua_transien_mencapai_penyerap`, `simulasi_selalu_berakhir_di_state_penyerap` |
| Integrasi game | Aksi gema memajukan waktu dunia dan tidak mematikan pemain | `game_wasm/src/world.rs` - `World::explore` | `explore_memajukan_waktu_dan_tidak_membunuh` |
| Integrasi game | Meja Tuning: target di dalam/luar span, bahan redundan, rank, koefisien negatif | `game_wasm/src/tuning.rs` - `TuningTable` | `target_di_dalam_span_menghasilkan_residual_nol`, `target_di_luar_span_menyisakan_komponen_luar`, `bahan_redundan_dan_rank`, `koefisien_negatif_didukung` |
| Integrasi game | Aksi tuning dekat rumah memberi kristal saat cocok sempurna | `game_wasm/src/world.rs` - `World::tune` | `tune_di_dekat_rumah_memberi_hasil` |
