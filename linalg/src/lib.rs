//! `linalg` - library aljabar linear murni Rust tanpa dependency.
//!
//! Mencakup operasi matriks, eliminasi Gauss-Jordan, rantai Markov, ruang
//! vektor umum (termasuk polinom), transformasi 2D, dan eigen 2×2.
//!
//! Semua komentar dokumentasi memakai bahasa Indonesia; nama API bahasa
//! Inggris.

pub mod eigen;
pub mod error;
pub mod gauss;
pub mod markov;
pub mod mat2;
pub mod matrix;
pub mod spaces;
pub mod vector_space;

pub use eigen::{eigen2, power_iteration, Eigen2};
pub use error::LinalgError;
pub use gauss::Solution;
pub use markov::{AbsorbingChain, MarkovChain};
pub use mat2::Mat2;
pub use matrix::Matrix;
pub use spaces::{Poly, RVec};
pub use vector_space::{FiniteDim, InnerProduct, VectorSpace};

/// Toleransi numerik bawaan untuk perbandingan `f64`.
pub const EPS: f64 = 1e-9;

/// Perbandingan dua bilangan riil dengan toleransi.
pub fn approx_eq(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn approx_eq_memakai_toleransi() {
        assert!(approx_eq(1.0, 1.0 + 1e-12, EPS));
        assert!(!approx_eq(1.0, 1.001, EPS));
    }
}
