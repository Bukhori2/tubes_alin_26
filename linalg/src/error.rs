//! Kesalahan yang dikembalikan API `linalg`.

/// Kesalahan domain aljabar linear.
///
/// Semua fungsi publik mengembalikan varian yang relevan alih-alih panik;
/// satu-satunya pengecualian adalah indexing `Matrix` seperti indexing slice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinalgError {
    /// Ukuran matriks/vektor tidak cocok untuk operasi yang diminta.
    DimensionMismatch,
    /// Operasi membutuhkan matriks persegi.
    NotSquare,
    /// Matriks singular (determinan nol) sehingga tidak punya invers.
    Singular,
    /// Matriks kosong (salah satu dimensi nol).
    Empty,
    /// Matriks bukan matriks stokastik.
    NotStochastic,
    /// Distribusi stasioner tidak tunggal atau tidak valid.
    NoUniqueStationary,
    /// Tidak ada state penyerap pada rantai yang diminta.
    NoAbsorbingState,
    /// Iterasi numerik tidak konvergen.
    NoConvergence,
    /// Himpunan vektor tidak bebas linear.
    DependentBasis,
}

impl std::fmt::Display for LinalgError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let text = match self {
            Self::DimensionMismatch => "dimensi tidak cocok",
            Self::NotSquare => "matriks harus persegi",
            Self::Singular => "matriks singular",
            Self::Empty => "matriks kosong",
            Self::NotStochastic => "matriks bukan stokastik",
            Self::NoUniqueStationary => "distribusi stasioner tidak tunggal",
            Self::NoAbsorbingState => "tidak ada state penyerap",
            Self::NoConvergence => "iterasi tidak konvergen",
            Self::DependentBasis => "himpunan vektor tidak bebas linear",
        };
        write!(f, "{text}")
    }
}

impl std::error::Error for LinalgError {}
