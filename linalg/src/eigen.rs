//! Eigen untuk matriks 2×2 dan iterasi pangkat untuk matriks umum.

use crate::error::LinalgError;
use crate::mat2::Mat2;
use crate::matrix::Matrix;
use crate::EPS;

/// Hasil analisis eigen matriks 2×2.
#[derive(Clone, Debug, PartialEq)]
pub enum Eigen2 {
    /// Eigenvalue riil beserta vektor eigen satuan.
    ///
    /// Berisi dua pasangan untuk eigenvalue berbeda, satu pasangan bila
    /// eigenvalue kembar dan defektif (mis. shear), dua pasangan bila
    /// eigenvalue kembar dan eigenspace-nya 2 dimensi.
    Real { pairs: Vec<(f64, [f64; 2])> },
    /// Diskriminan negatif: eigenvalue kompleks konjugat `re ± im·i`,
    /// tidak ada vektor eigen riil.
    Complex { re: f64, im: f64 },
}

/// Vektor eigen satuan untuk eigenvalue `lambda`.
fn eigenvector(m: &Mat2, lambda: f64) -> [f64; 2] {
    let [[a, b], [c, d]] = [
        [m.0[0][0] - lambda, m.0[0][1]],
        [m.0[1][0], m.0[1][1] - lambda],
    ];
    // Baris (A - λI) dengan norma terbesar; vektor ortogonal terhadapnya.
    let v = if a.hypot(b) >= c.hypot(d) {
        [-b, a]
    } else {
        [-d, c]
    };
    let norm = v[0].hypot(v[1]);
    if norm < EPS {
        [1.0, 0.0]
    } else {
        [v[0] / norm, v[1] / norm]
    }
}

/// Eigenvalue dan vektor eigen matriks 2×2 lewat `λ = (tr ± √(tr² - 4·det))/2`.
pub fn eigen2(m: &Mat2) -> Eigen2 {
    let trace = m.0[0][0] + m.0[1][1];
    let det = m.det();
    let discriminant = trace * trace - 4.0 * det;
    if discriminant < -EPS {
        return Eigen2::Complex {
            re: trace / 2.0,
            im: (-discriminant).sqrt() / 2.0,
        };
    }
    let sqrt_disc = discriminant.max(0.0).sqrt();
    let l1 = (trace + sqrt_disc) / 2.0;
    let l2 = (trace - sqrt_disc) / 2.0;

    let mut pairs = vec![(l1, eigenvector(m, l1))];
    if (l1 - l2).abs() > EPS {
        pairs.push((l2, eigenvector(m, l2)));
    } else {
        // Kembar: bila A - λI = 0 maka seluruh bidang adalah eigenspace.
        let is_zero = (m.0[0][0] - l1).abs() <= EPS
            && m.0[0][1].abs() <= EPS
            && m.0[1][0].abs() <= EPS
            && (m.0[1][1] - l1).abs() <= EPS;
        if is_zero {
            pairs.push((l1, [0.0, 1.0]));
        }
    }
    Eigen2::Real { pairs }
}

/// Iterasi pangkat untuk eigenvalue dominan (nilai mutlak terbesar).
///
/// Mulai dari vektor seragam ternormalisasi, tiap iterasi `v ← A·v / ‖A·v‖`
/// dan `λ` diestimasi dengan hasil bagi Rayleigh `vᵀAv`.
///
/// # Errors
/// `NotSquare` bila `a` tidak persegi, `NoConvergence` bila melewati
/// `max_iter` (mis. matriks rotasi yang berosilasi).
pub fn power_iteration(
    a: &Matrix,
    tol: f64,
    max_iter: usize,
) -> Result<(f64, Vec<f64>), LinalgError> {
    if !a.is_square() {
        return Err(LinalgError::NotSquare);
    }
    let n = a.rows();
    let mut v = vec![1.0 / (n as f64).sqrt(); n];
    for _ in 0..max_iter {
        let av = a.mul_vec(&v)?;
        let norm = av.iter().map(|x| x * x).sum::<f64>().sqrt();
        if norm < EPS {
            return Err(LinalgError::NoConvergence);
        }
        let next_v: Vec<f64> = av.iter().map(|x| x / norm).collect();
        // Hasil bagi Rayleigh λ = vᵀAv.
        let next_lambda: f64 = v.iter().zip(&av).map(|(vi, avi)| vi * avi).sum();
        // Konvergensi diukur dari residual ‖A·v − λ·v‖, bukan selisih λ:
        // matriks rotasi punya λ = 0 tiap iterasi tetapi vektor terus berputar.
        let residual: f64 = av
            .iter()
            .zip(&v)
            .map(|(avi, vi)| (avi - next_lambda * vi).abs())
            .sum();
        v = next_v;
        if residual < tol {
            return Ok((next_lambda, v));
        }
    }
    Err(LinalgError::NoConvergence)
}
