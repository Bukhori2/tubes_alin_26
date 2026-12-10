//! Matriks 2×2 untuk transformasi bidang dan kamera.

use crate::error::LinalgError;
use crate::EPS;

/// Matriks 2×2 row-major.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat2(pub [[f64; 2]; 2]);

impl Mat2 {
    pub fn new(rows: [[f64; 2]; 2]) -> Self {
        Self(rows)
    }

    pub fn identity() -> Self {
        Self([[1.0, 0.0], [0.0, 1.0]])
    }

    /// Rotasi berlawanan arah jarum jam: `[[cos,-sin],[sin,cos]]`.
    pub fn rotation(theta: f64) -> Self {
        let (sin, cos) = theta.sin_cos();
        Self([[cos, -sin], [sin, cos]])
    }

    /// Skala per sumbu.
    pub fn scaling(sx: f64, sy: f64) -> Self {
        Self([[sx, 0.0], [0.0, sy]])
    }

    /// Perkalian matriks `self · other`.
    // Nama `mul` mengikuti spesifikasi API tugas; operator `*` tidak dipakai.
    #[allow(clippy::should_implement_trait)]
    pub fn mul(self, other: Self) -> Self {
        let mut out = [[0.0; 2]; 2];
        for i in 0..2 {
            for j in 0..2 {
                out[i][j] = (0..2).map(|k| self.0[i][k] * other.0[k][j]).sum();
            }
        }
        Self(out)
    }

    /// Perkalian dengan vektor kolom.
    pub fn mul_vec(self, v: [f64; 2]) -> [f64; 2] {
        [
            self.0[0][0] * v[0] + self.0[0][1] * v[1],
            self.0[1][0] * v[0] + self.0[1][1] * v[1],
        ]
    }

    pub fn det(self) -> f64 {
        self.0[0][0] * self.0[1][1] - self.0[0][1] * self.0[1][0]
    }

    /// Invers matriks.
    ///
    /// # Errors
    /// `Singular` bila `|det| < EPS`.
    pub fn inverse(self) -> Result<Self, LinalgError> {
        let det = self.det();
        if det.abs() < EPS {
            return Err(LinalgError::Singular);
        }
        let [[a, b], [c, d]] = self.0;
        Ok(Self([[d / det, -b / det], [-c / det, a / det]]))
    }

    pub fn transpose(self) -> Self {
        Self([[self.0[0][0], self.0[1][0]], [self.0[0][1], self.0[1][1]]])
    }
}
