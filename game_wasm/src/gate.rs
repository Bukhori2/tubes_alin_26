//! Gerbang Eigen: pemain menguji kandidat vektor terhadap matriks 2x2.
//!
//! Vektor yang sejajar dengan salah satu eigenvector riil membuka gerbang.

use linalg::{eigen2, Eigen2, Mat2};

pub struct EigenGate {
    pub matrix: Mat2,
    pub options: [[f64; 2]; 4],
    pub attempt: usize,
    pub open: bool,
}

impl EigenGate {
    pub fn new() -> Self {
        Self {
            // [[2,1],[1,2]] punya eigenvector (1,1) dan (1,-1).
            matrix: Mat2::new([[2.0, 1.0], [1.0, 2.0]]),
            options: [[1.0, 1.0], [1.0, 0.0], [-1.0, 1.0], [0.0, 1.0]],
            attempt: 0,
            open: false,
        }
    }

    /// Apakah `v` sejajar dengan salah satu eigenvector riil matriks ini?
    pub fn is_eigenvector(&self, v: [f64; 2]) -> bool {
        let norm = v[0].hypot(v[1]);
        if norm < 1e-9 {
            return false;
        }
        let v = [v[0] / norm, v[1] / norm];
        match eigen2(&self.matrix) {
            Eigen2::Real { pairs } => pairs
                .iter()
                .any(|(_, e)| (v[0] * e[1] - v[1] * e[0]).abs() < 1e-6),
            Eigen2::Complex { .. } => false,
        }
    }

    /// Uji kandidat berikutnya; mengembalikan (vektor, benar?).
    pub fn try_next(&mut self) -> ([f64; 2], bool) {
        let candidate = self.options[self.attempt % self.options.len()];
        self.attempt += 1;
        let ok = self.is_eigenvector(candidate);
        if ok {
            self.open = true;
        }
        (candidate, ok)
    }

    pub fn matrix_rows(&self) -> [[f64; 2]; 2] {
        self.matrix.0
    }
}

impl Default for EigenGate {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vektor_eigen_dikenali() {
        let gate = EigenGate::new();
        assert!(gate.is_eigenvector([1.0, 1.0]));
        assert!(gate.is_eigenvector([1.0, -1.0]));
        assert!(gate.is_eigenvector([2.0, 2.0]), "kelipatan juga eigenvector");
        assert!(!gate.is_eigenvector([1.0, 0.0]));
        assert!(!gate.is_eigenvector([0.0, 0.0]));
    }

    #[test]
    fn percobaan_berputar_dan_membuka() {
        let mut gate = EigenGate::new();
        assert!(!gate.open);
        let (_, ok) = gate.try_next(); // (1,1) benar
        assert!(ok);
        assert!(gate.open);
        let mut gate2 = EigenGate::new();
        gate2.attempt = 1; // (1,0) salah
        assert!(!gate2.try_next().1);
        assert!(!gate2.open);
    }
}
