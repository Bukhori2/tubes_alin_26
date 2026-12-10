//! Eliminasi Gauss-Jordan: RREF, rank, determinan, invers, dan penyelesaian SPL.

use crate::error::LinalgError;
use crate::matrix::Matrix;
use crate::EPS;

/// Himpunan solusi sistem persamaan linear `A·x = b`.
#[derive(Clone, Debug, PartialEq)]
pub enum Solution {
    /// Solusi tunggal.
    Unique(Vec<f64>),
    /// Tak hingga banyak solusi.
    Infinite {
        /// Solusi dengan seluruh variabel bebas diset nol.
        particular: Vec<f64>,
        /// Basis ruang nol (satu vektor per variabel bebas).
        null_basis: Vec<Vec<f64>>,
    },
    /// Tidak ada solusi.
    None,
}

impl Matrix {
    /// Bentuk eselon baris tereduksi (RREF) dengan partial pivoting.
    ///
    /// Mengembalikan matriks tereduksi dan indeks kolom pivot.
    /// Ambang pivot: [`EPS`].
    pub fn rref(&self) -> (Matrix, Vec<usize>) {
        let mut m = self.clone();
        let mut pivot_cols = Vec::new();
        let mut pivot_row = 0;
        for col in 0..m.cols() {
            if pivot_row >= m.rows() {
                break;
            }
            // Partial pivoting: pilih baris dengan |entri| terbesar di kolom ini.
            let mut best = pivot_row;
            for r in pivot_row..m.rows() {
                if m[(r, col)].abs() > m[(best, col)].abs() {
                    best = r;
                }
            }
            if m[(best, col)].abs() <= EPS {
                continue;
            }
            m.swap_rows(pivot_row, best);

            // Normalisasi baris pivot.
            let pivot = m[(pivot_row, col)];
            for c in 0..m.cols() {
                let value = m[(pivot_row, c)] / pivot;
                m.set(pivot_row, c, value);
            }
            // Eliminasi kolom pivot di semua baris lain.
            for r in 0..m.rows() {
                if r == pivot_row {
                    continue;
                }
                let factor = m[(r, col)];
                if factor.abs() <= EPS {
                    continue;
                }
                for c in 0..m.cols() {
                    let value = m[(r, c)] - factor * m[(pivot_row, c)];
                    m.set(r, c, value);
                }
            }
            pivot_cols.push(col);
            pivot_row += 1;
        }
        (m, pivot_cols)
    }

    /// Rank matriks = jumlah baris bukan nol pada RREF.
    pub fn rank(&self) -> usize {
        self.rref().1.len()
    }

    /// Determinan dengan eliminasi Gauss + partial pivoting.
    ///
    /// # Errors
    /// `NotSquare` bila matriks tidak persegi.
    pub fn det(&self) -> Result<f64, LinalgError> {
        if !self.is_square() {
            return Err(LinalgError::NotSquare);
        }
        let mut m = self.clone();
        let n = m.rows();
        let mut det = 1.0;
        for col in 0..n {
            let mut best = col;
            for r in col..n {
                if m[(r, col)].abs() > m[(best, col)].abs() {
                    best = r;
                }
            }
            if m[(best, col)].abs() <= EPS {
                return Ok(0.0);
            }
            if best != col {
                m.swap_rows(best, col);
                det = -det; // tiap pertukaran baris membalik tanda determinan
            }
            let pivot = m[(col, col)];
            det *= pivot;
            for r in (col + 1)..n {
                let factor = m[(r, col)] / pivot;
                for c in col..n {
                    let value = m[(r, c)] - factor * m[(col, c)];
                    m.set(r, c, value);
                }
            }
        }
        Ok(det)
    }

    /// Invers lewat Gauss-Jordan pada `[A | I]`.
    ///
    /// # Errors
    /// `NotSquare` bila tidak persegi, `Singular` bila tidak punya invers.
    pub fn inverse(&self) -> Result<Matrix, LinalgError> {
        if !self.is_square() {
            return Err(LinalgError::NotSquare);
        }
        let n = self.rows();
        let mut left = self.clone();
        let mut right = Matrix::identity(n)?;
        for col in 0..n {
            let mut best = col;
            for r in col..n {
                if left[(r, col)].abs() > left[(best, col)].abs() {
                    best = r;
                }
            }
            if left[(best, col)].abs() <= EPS {
                return Err(LinalgError::Singular);
            }
            left.swap_rows(col, best);
            right.swap_rows(col, best);

            let pivot = left[(col, col)];
            for c in 0..n {
                let l = left[(col, c)] / pivot;
                left.set(col, c, l);
                let r = right[(col, c)] / pivot;
                right.set(col, c, r);
            }
            for r in 0..n {
                if r == col {
                    continue;
                }
                let factor = left[(r, col)];
                if factor.abs() <= EPS {
                    continue;
                }
                for c in 0..n {
                    let l = left[(r, c)] - factor * left[(col, c)];
                    left.set(r, c, l);
                    let rv = right[(r, c)] - factor * right[(col, c)];
                    right.set(r, c, rv);
                }
            }
        }
        Ok(right)
    }

    /// Selesaikan `A·x = b` lewat RREF matriks yang diperbesar `[A | b]`.
    ///
    /// # Errors
    /// `DimensionMismatch` bila `b.len() != A.rows()`.
    pub fn solve(&self, b: &[f64]) -> Result<Solution, LinalgError> {
        if b.len() != self.rows() {
            return Err(LinalgError::DimensionMismatch);
        }
        let n = self.cols();
        let augmented_rows: Vec<Vec<f64>> = (0..self.rows())
            .map(|r| {
                let mut row = self.row(r).to_vec();
                row.push(b[r]);
                row
            })
            .collect();
        let augmented = Matrix::from_rows(&augmented_rows)?;
        let (reduced, pivots) = augmented.rref();

        // Baris [0 ... 0 | bukan nol] berarti sistem tidak konsisten.
        for r in 0..reduced.rows() {
            let coefficients_zero = (0..n).all(|c| reduced[(r, c)].abs() <= EPS);
            if coefficients_zero && reduced[(r, n)].abs() > EPS {
                return Ok(Solution::None);
            }
        }
        let pivots: Vec<usize> = pivots.into_iter().filter(|&c| c < n).collect();

        if pivots.len() == n {
            let mut x = vec![0.0; n];
            for (i, &col) in pivots.iter().enumerate() {
                x[col] = reduced[(i, n)];
            }
            return Ok(Solution::Unique(x));
        }

        // Variabel bebas diset nol untuk solusi particular.
        let mut particular = vec![0.0; n];
        for (i, &col) in pivots.iter().enumerate() {
            particular[col] = reduced[(i, n)];
        }
        let free: Vec<usize> = (0..n).filter(|c| !pivots.contains(c)).collect();
        let mut null_basis = Vec::with_capacity(free.len());
        for &f in &free {
            let mut v = vec![0.0; n];
            v[f] = 1.0;
            for (i, &col) in pivots.iter().enumerate() {
                v[col] = -reduced[(i, f)];
            }
            null_basis.push(v);
        }
        Ok(Solution::Infinite {
            particular,
            null_basis,
        })
    }
}
