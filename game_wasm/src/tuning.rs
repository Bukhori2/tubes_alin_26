//! Meja Tuning: mencocokkan vektor target dengan kombinasi bahan nada memakai
//! basis, rank, dan proyeksi ortogonal dari `linalg`.
//!
//! Vektor nada adalah `RVec<3>`: (rendah, tengah, tinggi). Bahan tetap
//! `a = (1,0,0)`, `b = (0,1,0)`, `c = (1,1,0)` (sengaja dependen, `c = a + b`),
//! dan `d = (0,0,1)`.

use linalg::vector_space::{
    coords_in_basis, is_independent, linear_combination, project_onto_span, span_rank,
};
use linalg::{InnerProduct, RVec, VectorSpace};

pub type Tone = RVec<3>;

/// Hasil evaluasi satu kombinasi koefisien bahan.
#[derive(Clone, Debug, PartialEq)]
pub struct TuningResult {
    /// Kombinasi linear bahan yang dihasilkan.
    pub combo: Tone,
    /// Selisih target dengan kombinasi, `target - combo`.
    pub residual: Tone,
    /// Norma sisa (besar disonansi).
    pub residual_norm: f64,
}

/// Ringkasan tuning terakhir untuk panel codex.
#[derive(Clone, Debug, PartialEq)]
pub struct TuningReport {
    pub target: Tone,
    pub coeffs: Vec<f64>,
    pub residual_norm: f64,
}

/// Meja tuning dengan target dan daftar bahan.
#[derive(Clone, Debug)]
pub struct TuningTable {
    pub target: Tone,
    pub ingredients: Vec<Tone>,
}

impl TuningTable {
    /// Meja dengan bahan tetap `a, b, c, d`.
    pub fn new(target: Tone) -> Self {
        Self {
            target,
            ingredients: vec![
                RVec([1.0, 0.0, 0.0]),
                RVec([0.0, 1.0, 0.0]),
                RVec([1.0, 1.0, 0.0]),
                RVec([0.0, 0.0, 1.0]),
            ],
        }
    }

    /// Evaluasi kombinasi linear `coeffs` terhadap bahan.
    ///
    /// Koefisien boleh negatif. Bila panjang `coeffs` tidak cocok, kombinasi
    /// dianggap nol (tanpa panic).
    pub fn evaluate(&self, coeffs: &[f64]) -> TuningResult {
        let combo = linear_combination(coeffs, &self.ingredients)
            .unwrap_or_else(|_| RVec([0.0; 3]).zero_like());
        let residual = self.target.add(&combo.scale(-1.0));
        TuningResult {
            combo,
            residual,
            residual_norm: residual.norm(),
        }
    }

    /// Rank himpunan bahan.
    #[allow(dead_code)] // dipakai panel codex (Tahap 6)
    pub fn rank(&self) -> usize {
        span_rank(&self.ingredients)
    }

    /// Indeks bahan yang redundan: bahan yang tidak menambah rank saat
    /// diproses berurutan. Untuk bahan tetap di atas hasilnya `[2]` (bahan `c`).
    #[allow(dead_code)] // bagian API tugas; dipakai tes
    pub fn redundant_ingredients(&self) -> Vec<usize> {
        let mut kept: Vec<Tone> = Vec::new();
        let mut redundant = Vec::new();
        for (index, ingredient) in self.ingredients.iter().enumerate() {
            let before = span_rank(&kept);
            kept.push(*ingredient);
            if span_rank(&kept) == before {
                redundant.push(index);
                kept.pop();
            }
        }
        redundant
    }

    /// Bagian bahan yang bebas linear beserta indeks aslinya.
    fn independent_part(&self) -> (Vec<usize>, Vec<Tone>) {
        let mut indices = Vec::new();
        let mut kept: Vec<Tone> = Vec::new();
        for (index, ingredient) in self.ingredients.iter().enumerate() {
            kept.push(*ingredient);
            if is_independent(&kept) {
                indices.push(index);
            } else {
                kept.pop();
            }
        }
        (indices, kept)
    }

    /// Kombinasi terbaik: proyeksi ortogonal target ke span bahan bebas linear.
    ///
    /// Bahan redundan diberi koefisien 0. Mengembalikan koefisien dan hasilnya.
    pub fn best_fit(&self) -> (Vec<f64>, TuningResult) {
        let (indices, basis) = self.independent_part();
        let mut coeffs = vec![0.0; self.ingredients.len()];
        if let Ok(projection) = project_onto_span(&basis, &self.target) {
            if let Ok(basis_coeffs) = coords_in_basis(&basis, &projection) {
                for (slot, coeff) in indices.iter().zip(basis_coeffs) {
                    coeffs[*slot] = coeff;
                }
            }
        }
        let result = self.evaluate(&coeffs);
        (coeffs, result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use linalg::FiniteDim;

    #[test]
    fn target_di_dalam_span_menghasilkan_residual_nol() {
        let table = TuningTable::new(RVec([2.0, 3.0, 5.0]));
        let (coeffs, result) = table.best_fit();
        assert!(result.residual_norm < 1e-9, "sisa {}", result.residual_norm);
        // Bahan c redundan, jadi koefisiennya nol.
        assert_eq!(coeffs, vec![2.0, 3.0, 0.0, 5.0]);
    }

    #[test]
    fn target_di_luar_span_menyisakan_komponen_luar() {
        let mut table = TuningTable::new(RVec([0.0, 0.0, 5.0]));
        table.ingredients = vec![RVec([1.0, 0.0, 0.0]), RVec([0.0, 1.0, 0.0])];
        let (_, result) = table.best_fit();
        assert!((result.residual_norm - 5.0).abs() < 1e-9);
        assert!(result.residual.coords()[2].abs() - 5.0 < 1e-9);
    }

    #[test]
    fn bahan_redundan_dan_rank() {
        let table = TuningTable::new(RVec([0.0, 0.0, 0.0]));
        assert_eq!(table.rank(), 3);
        assert_eq!(table.redundant_ingredients(), vec![2]);
    }

    #[test]
    fn koefisien_negatif_didukung() {
        let table = TuningTable::new(RVec([0.0, 0.0, 0.0]));
        // a + b - c = 0 karena c = a + b.
        let result = table.evaluate(&[1.0, 1.0, -1.0, 0.0]);
        assert!(result.combo.coords().iter().all(|v| v.abs() < 1e-12));
        let negated = table.evaluate(&[-1.0, 0.0, 0.0, 0.0]);
        assert_eq!(negated.combo.coords(), vec![-1.0, 0.0, 0.0]);
    }
}
