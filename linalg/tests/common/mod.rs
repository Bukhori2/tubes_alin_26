//! Utilitas tes bersama: PRNG xorshift deterministik dan generator matriks.
//!
//! Tidak memakai crate `rand` (aturan keras: `linalg` tanpa dependency).

#![allow(dead_code)]

use linalg::Matrix;

/// PRNG xorshift32 deterministik dengan benih tetap.
pub struct Rng(u32);

impl Rng {
    pub fn new(seed: u32) -> Self {
        Self(if seed == 0 { 0x9e37_79b9 } else { seed })
    }

    pub fn next_u32(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x
    }

    /// Bilangan seragam di `[0, 1)`.
    pub fn next_f64(&mut self) -> f64 {
        (self.next_u32() >> 8) as f64 / 16_777_216.0
    }

    /// Bilangan seragam di `[lo, hi)`.
    pub fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + self.next_f64() * (hi - lo)
    }
}

/// Matriks acak berisi nilai `[-5, 5)`.
pub fn random_matrix(rng: &mut Rng, rows: usize, cols: usize) -> Matrix {
    let data = (0..rows * cols).map(|_| rng.range(-5.0, 5.0)).collect();
    Matrix::new(rows, cols, data).expect("dimensi generator valid")
}

/// Matriks acak `n × n` yang didominasi diagonal sehingga well-conditioned
/// dan hampir pasti memiliki invers.
pub fn diagonally_dominant(rng: &mut Rng, n: usize) -> Matrix {
    let mut m = random_matrix(rng, n, n);
    for i in 0..n {
        let off_diagonal: f64 = (0..n).filter(|&j| j != i).map(|j| m[(i, j)].abs()).sum();
        m = with_entry(m, i, i, off_diagonal + rng.range(1.0, 5.0));
    }
    m
}

fn with_entry(m: Matrix, r: usize, c: usize, value: f64) -> Matrix {
    let mut rows: Vec<Vec<f64>> = (0..m.rows()).map(|i| m.row(i).to_vec()).collect();
    rows[r][c] = value;
    Matrix::from_rows(&rows).expect("bentuk tetap valid")
}
