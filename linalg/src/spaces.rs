//! Contoh konkret ruang vektor: vektor riil `RVec<N>` dan polinom `Poly<N>`.
//!
//! Dimensi dikunci di tipe lewat const generics sehingga ketidakcocokan
//! dimensi pada `add` tidak mungkin terjadi.

use crate::error::LinalgError;
use crate::vector_space::{FiniteDim, InnerProduct, VectorSpace};

/// Vektor riil berdimensi `N`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RVec<const N: usize>(pub [f64; N]);

impl<const N: usize> VectorSpace for RVec<N> {
    fn add(&self, other: &Self) -> Self {
        Self(std::array::from_fn(|i| self.0[i] + other.0[i]))
    }

    fn scale(&self, k: f64) -> Self {
        Self(std::array::from_fn(|i| self.0[i] * k))
    }

    fn zero_like(&self) -> Self {
        Self([0.0; N])
    }
}

impl<const N: usize> FiniteDim for RVec<N> {
    fn dim(&self) -> usize {
        N
    }

    fn coords(&self) -> Vec<f64> {
        self.0.to_vec()
    }

    fn from_coords(c: &[f64]) -> Result<Self, LinalgError> {
        if c.len() != N {
            return Err(LinalgError::DimensionMismatch);
        }
        let mut out = [0.0; N];
        out.copy_from_slice(c);
        Ok(Self(out))
    }
}

impl<const N: usize> InnerProduct for RVec<N> {
    fn inner(&self, other: &Self) -> f64 {
        (0..N).map(|i| self.0[i] * other.0[i]).sum()
    }
}

/// Polinom derajat `< N`; `coeffs[i]` adalah koefisien `xⁱ`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Poly<const N: usize>(pub [f64; N]);

impl<const N: usize> VectorSpace for Poly<N> {
    fn add(&self, other: &Self) -> Self {
        Self(std::array::from_fn(|i| self.0[i] + other.0[i]))
    }

    fn scale(&self, k: f64) -> Self {
        Self(std::array::from_fn(|i| self.0[i] * k))
    }

    fn zero_like(&self) -> Self {
        Self([0.0; N])
    }
}

impl<const N: usize> FiniteDim for Poly<N> {
    fn dim(&self) -> usize {
        N
    }

    fn coords(&self) -> Vec<f64> {
        self.0.to_vec()
    }

    fn from_coords(c: &[f64]) -> Result<Self, LinalgError> {
        if c.len() != N {
            return Err(LinalgError::DimensionMismatch);
        }
        let mut out = [0.0; N];
        out.copy_from_slice(c);
        Ok(Self(out))
    }
}

impl<const N: usize> InnerProduct for Poly<N> {
    /// Hasil kali dalam eksak `⟨p,q⟩ = ∫₋₁¹ p(x)q(x) dx`.
    ///
    /// Karena `∫₋₁¹ xⁿ dx = 2/(n+1)` untuk `n` genap dan `0` untuk `n` ganjil,
    /// `⟨p,q⟩ = Σᵢ Σⱼ pᵢqⱼ · (2/(i+j+1) jika i+j genap, selain itu 0)`.
    /// Tidak memakai integrasi numerik.
    fn inner(&self, other: &Self) -> f64 {
        let mut sum = 0.0;
        for (i, &a) in self.0.iter().enumerate() {
            for (j, &b) in other.0.iter().enumerate() {
                let power = i + j;
                if power % 2 == 0 {
                    sum += a * b * 2.0 / (power as f64 + 1.0);
                }
            }
        }
        sum
    }
}
