//! Trait ruang vektor abstrak dan algoritma umum di atasnya.
//!
//! `VectorSpace` = aksioma ruang vektor; `FiniteDim` = ruang berdimensi
//! hingga dengan koordinat terhadap basis standar; `InnerProduct` = ruang
//! hasil kali dalam sehingga norma dan ortogonalitas terdefinisi.

use crate::error::LinalgError;
use crate::matrix::Matrix;
use crate::EPS;

/// Aksioma ruang vektor: penjumlahan, perkalian skalar, dan vektor nol.
pub trait VectorSpace: Clone {
    fn add(&self, other: &Self) -> Self;
    fn scale(&self, k: f64) -> Self;
    fn zero_like(&self) -> Self;
}

/// Ruang vektor berdimensi hingga dengan basis standar.
pub trait FiniteDim: VectorSpace {
    /// Dimensi ruang.
    fn dim(&self) -> usize;
    /// Koordinat terhadap basis standar tipe ini.
    fn coords(&self) -> Vec<f64>;
    /// Membangun elemen dari koordinat basis standar.
    ///
    /// # Errors
    /// `DimensionMismatch` bila panjang `c` tidak sama dengan `dim()`.
    fn from_coords(c: &[f64]) -> Result<Self, LinalgError>;
}

/// Ruang hasil kali dalam.
pub trait InnerProduct: VectorSpace {
    fn inner(&self, other: &Self) -> f64;

    /// Norma yang diinduksi hasil kali dalam, `‖v‖ = √⟨v,v⟩`.
    fn norm(&self) -> f64 {
        self.inner(self).sqrt()
    }
}

/// Kombinasi linear `Σ cᵢ·vᵢ`.
///
/// # Errors
/// `Empty` bila tidak ada vektor, `DimensionMismatch` bila panjang
/// `coeffs` dan `vectors` berbeda.
pub fn linear_combination<V: VectorSpace>(coeffs: &[f64], vectors: &[V]) -> Result<V, LinalgError> {
    if vectors.is_empty() {
        return Err(LinalgError::Empty);
    }
    if coeffs.len() != vectors.len() {
        return Err(LinalgError::DimensionMismatch);
    }
    let mut acc = vectors[0].scale(coeffs[0]);
    for (coeff, vector) in coeffs.iter().zip(vectors).skip(1) {
        acc = acc.add(&vector.scale(*coeff));
    }
    Ok(acc)
}

/// Rank matriks koordinat himpunan vektor = dimensi span.
pub fn span_rank<V: FiniteDim>(vectors: &[V]) -> usize {
    if vectors.is_empty() {
        return 0;
    }
    let dim = vectors[0].dim();
    let data: Vec<f64> = vectors.iter().flat_map(|v| v.coords()).collect();
    Matrix::new(vectors.len(), dim, data)
        .map(|m| m.rank())
        .unwrap_or(0)
}

/// Benar bila himpunan vektor bebas linear (rank = jumlah vektor).
pub fn is_independent<V: FiniteDim>(vectors: &[V]) -> bool {
    span_rank(vectors) == vectors.len()
}

/// Koordinat `x` terhadap `basis`.
///
/// # Errors
/// `DependentBasis` bila basis tidak bebas linear atau `x` di luar span basis;
/// `Empty` bila basis kosong.
pub fn coords_in_basis<V: FiniteDim>(basis: &[V], x: &V) -> Result<Vec<f64>, LinalgError> {
    if basis.is_empty() {
        return Err(LinalgError::Empty);
    }
    let n = x.dim();
    // Kolom matriks = vektor basis, sehingga A·c = x.
    let rows: Vec<Vec<f64>> = (0..n)
        .map(|i| (0..basis.len()).map(|j| basis[j].coords()[i]).collect())
        .collect();
    let a = Matrix::from_rows(&rows)?;
    match a.solve(&x.coords())? {
        crate::gauss::Solution::Unique(coords) => Ok(coords),
        _ => Err(LinalgError::DependentBasis),
    }
}

/// Gram-Schmidt: basis ortonormal dari himpunan bebas linear.
///
/// # Errors
/// `DependentBasis` bila ada vektor yang bergantung (norma sisa `< EPS`),
/// `Empty` bila masukan kosong.
pub fn gram_schmidt<V: InnerProduct>(vectors: &[V]) -> Result<Vec<V>, LinalgError> {
    if vectors.is_empty() {
        return Err(LinalgError::Empty);
    }
    let mut basis: Vec<V> = Vec::with_capacity(vectors.len());
    for vector in vectors {
        let mut w = vector.clone();
        for e in &basis {
            // e sudah ortonormal: proyeksi = ⟨w, e⟩·e
            let projection = e.scale(w.inner(e));
            w = w.add(&projection.scale(-1.0));
        }
        let norm = w.norm();
        if norm < EPS {
            return Err(LinalgError::DependentBasis);
        }
        basis.push(w.scale(1.0 / norm));
    }
    Ok(basis)
}

/// Proyeksi ortogonal `x` ke span `basis`.
///
/// Basis boleh bergantung; hanya bagian bebas linear yang dipakai.
///
/// # Errors
/// `Empty` bila basis kosong.
pub fn project_onto_span<V: InnerProduct>(basis: &[V], x: &V) -> Result<V, LinalgError> {
    if basis.is_empty() {
        return Err(LinalgError::Empty);
    }
    // Ortonormalisasi bagian yang bebas linear saja.
    let mut orthonormal: Vec<V> = Vec::with_capacity(basis.len());
    for vector in basis {
        let mut w = vector.clone();
        for e in &orthonormal {
            let projection = e.scale(w.inner(e));
            w = w.add(&projection.scale(-1.0));
        }
        let norm = w.norm();
        if norm >= EPS {
            orthonormal.push(w.scale(1.0 / norm));
        }
    }
    let mut projection = x.zero_like();
    for e in &orthonormal {
        projection = projection.add(&e.scale(x.inner(e)));
    }
    Ok(projection)
}
