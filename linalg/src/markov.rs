//! Rantai Markov berhingga dan rantai penyerap (absorbing chain).
//!
//! Konvensi: matriks transisi `P` baris-stokastik, `P[i][j]` = peluang
//! berpindah dari state `i` ke state `j`, dan distribusi adalah vektor baris
//! sehingga `π_{k+1} = π_k · P`.

use crate::error::LinalgError;
use crate::gauss::Solution;
use crate::matrix::Matrix;
use crate::EPS;

fn validate_stochastic(p: &Matrix) -> Result<(), LinalgError> {
    if !p.is_square() {
        return Err(LinalgError::NotSquare);
    }
    for i in 0..p.rows() {
        let mut sum = 0.0;
        for j in 0..p.cols() {
            let entry = p[(i, j)];
            if entry < -EPS {
                return Err(LinalgError::NotStochastic);
            }
            sum += entry;
        }
        if (sum - 1.0).abs() > 1e-9 {
            return Err(LinalgError::NotStochastic);
        }
    }
    Ok(())
}

fn submatrix(m: &Matrix, rows: &[usize], cols: &[usize]) -> Matrix {
    let data: Vec<f64> = rows
        .iter()
        .flat_map(|&r| cols.iter().map(move |&c| m[(r, c)]))
        .collect();
    Matrix::new(rows.len(), cols.len(), data).expect("submatriks tidak kosong")
}

/// Rantai Markov homogen berhingga.
#[derive(Clone, Debug)]
pub struct MarkovChain {
    p: Matrix,
}

impl MarkovChain {
    /// Membuat rantai dari matriks transisi.
    ///
    /// Syarat: persegi, semua entri `>= -EPS`, dan tiap baris berjumlah 1
    /// (toleransi `1e-9`).
    ///
    /// # Errors
    /// `NotSquare` / `NotStochastic` bila syarat tidak terpenuhi.
    pub fn new(p: Matrix) -> Result<Self, LinalgError> {
        validate_stochastic(&p)?;
        Ok(Self { p })
    }

    /// Matriks transisi.
    pub fn matrix(&self) -> &Matrix {
        &self.p
    }

    /// Satu langkah: `dist · P`.
    ///
    /// # Errors
    /// `DimensionMismatch` bila panjang `dist` bukan jumlah state.
    pub fn step(&self, dist: &[f64]) -> Result<Vec<f64>, LinalgError> {
        if dist.len() != self.p.rows() {
            return Err(LinalgError::DimensionMismatch);
        }
        let n = self.p.rows();
        let mut next = vec![0.0; n];
        for i in 0..n {
            if dist[i] == 0.0 {
                continue;
            }
            for j in 0..n {
                next[j] += dist[i] * self.p[(i, j)];
            }
        }
        Ok(next)
    }

    /// Distribusi stasioner `π` dengan menyelesaikan `(Pᵀ - I)π = 0`
    /// dan mengganti satu persamaan dengan `Σπ = 1`.
    ///
    /// # Errors
    /// `NoUniqueStationary` bila solusinya tidak tunggal atau ada entri
    /// negatif di luar toleransi.
    pub fn stationary(&self) -> Result<Vec<f64>, LinalgError> {
        let n = self.p.rows();
        let mut rows: Vec<Vec<f64>> = (0..n)
            .map(|i| {
                let mut row: Vec<f64> = (0..n).map(|j| self.p[(j, i)]).collect();
                row[i] -= 1.0;
                row
            })
            .collect();
        // Ganti persamaan terakhir agar sistem punya solusi unik bila ada.
        rows[n - 1] = vec![1.0; n];
        let mut b = vec![0.0; n];
        b[n - 1] = 1.0;
        let a = Matrix::from_rows(&rows)?;

        match a.solve(&b)? {
            Solution::Unique(pi) => {
                if pi.iter().any(|x| *x < -1e-9) {
                    return Err(LinalgError::NoUniqueStationary);
                }
                let mut pi: Vec<f64> = pi.iter().map(|x| x.max(0.0)).collect();
                let sum: f64 = pi.iter().sum();
                if sum <= 0.0 {
                    return Err(LinalgError::NoUniqueStationary);
                }
                for x in &mut pi {
                    *x /= sum;
                }
                Ok(pi)
            }
            _ => Err(LinalgError::NoUniqueStationary),
        }
    }

    /// Distribusi stasioner lewat iterasi pangkat (power iteration) mulai dari
    /// distribusi seragam; berhenti saat selisih L1 antar-langkah `< tol`.
    ///
    /// # Errors
    /// `NoConvergence` bila melewati `max_iter`.
    pub fn stationary_power(&self, tol: f64, max_iter: usize) -> Result<Vec<f64>, LinalgError> {
        let n = self.p.rows();
        let mut dist = vec![1.0 / n as f64; n];
        for _ in 0..max_iter {
            let next = self.step(&dist)?;
            let diff: f64 = next.iter().zip(&dist).map(|(a, b)| (a - b).abs()).sum();
            dist = next;
            if diff < tol {
                return Ok(dist);
            }
        }
        Err(LinalgError::NoConvergence)
    }
}

/// Rantai Markov dengan state penyerap.
#[derive(Clone, Debug)]
pub struct AbsorbingChain {
    p: Matrix,
    transient: Vec<usize>,
    absorbing: Vec<usize>,
}

impl AbsorbingChain {
    /// Membuat rantai penyerap dari matriks transisi.
    ///
    /// Syarat: stokastik, minimal satu state penyerap (`P[i][i] = 1`), dan
    /// `(I - Q)` invertibel (semua state transien pasti terserap).
    ///
    /// # Errors
    /// `NotSquare`/`NotStochastic` untuk bentuk tidak valid,
    /// `NoAbsorbingState` bila tidak ada state penyerap, dan `Singular` bila
    /// ada kelas transien yang terjebak.
    pub fn new(p: Matrix) -> Result<Self, LinalgError> {
        validate_stochastic(&p)?;
        let n = p.rows();
        let absorbing: Vec<usize> = (0..n).filter(|&i| (p[(i, i)] - 1.0).abs() <= EPS).collect();
        if absorbing.is_empty() {
            return Err(LinalgError::NoAbsorbingState);
        }
        let transient: Vec<usize> = (0..n).filter(|i| !absorbing.contains(i)).collect();
        if !transient.is_empty() {
            // (I - Q) singular ⟺ ada kelas transien tertutup ⟺ ada state
            // transien yang tidak pernah terserap.
            let q = submatrix(&p, &transient, &transient);
            let i_minus_q = Matrix::identity(transient.len())?.sub(&q)?;
            i_minus_q.inverse()?;
        }
        Ok(Self {
            p,
            transient,
            absorbing,
        })
    }

    /// Matriks transisi.
    pub fn matrix(&self) -> &Matrix {
        &self.p
    }

    /// Indeks state transien, urut naik.
    pub fn transient(&self) -> &[usize] {
        &self.transient
    }

    /// Indeks state penyerap, urut naik.
    pub fn absorbing(&self) -> &[usize] {
        &self.absorbing
    }

    /// Matriks fundamental `N = (I - Q)⁻¹`.
    ///
    /// `N[i][j]` = harapan jumlah kunjungan ke state transien `j` sebelum
    /// terserap bila mulai dari state transien `i`.
    ///
    /// # Errors
    /// `Empty` bila tidak ada state transien atau `Singular` bila `(I - Q)`
    /// tidak invertibel.
    pub fn fundamental(&self) -> Result<Matrix, LinalgError> {
        if self.transient.is_empty() {
            return Err(LinalgError::Empty);
        }
        let q = submatrix(&self.p, &self.transient, &self.transient);
        let i_minus_q = Matrix::identity(self.transient.len())?.sub(&q)?;
        i_minus_q.inverse()
    }

    /// Harapan jumlah langkah sebelum terserap, `t = N·1`, per state transien.
    ///
    /// # Errors
    /// Meneruskan kesalahan [`Self::fundamental`].
    pub fn expected_steps(&self) -> Result<Vec<f64>, LinalgError> {
        if self.transient.is_empty() {
            return Ok(Vec::new());
        }
        let n = self.fundamental()?;
        Ok((0..self.transient.len())
            .map(|r| (0..self.transient.len()).map(|c| n[(r, c)]).sum())
            .collect())
    }

    /// Peluang penyerapan `B = N·R`; baris = state transien, kolom = state
    /// penyerap (urut naik sesuai [`Self::absorbing`]).
    ///
    /// # Errors
    /// Meneruskan kesalahan [`Self::fundamental`].
    pub fn absorption_probs(&self) -> Result<Matrix, LinalgError> {
        if self.transient.is_empty() {
            return Err(LinalgError::Empty);
        }
        let n = self.fundamental()?;
        let r = submatrix(&self.p, &self.transient, &self.absorbing);
        n.mul(&r)
    }
}
