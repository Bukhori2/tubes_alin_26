//! Jembatan Resonansi: menyeberangi sungai dengan menyatakan vektor target
//! sebagai koordinat dalam basis dua papan (shard).
//!
//! Memakai API `linalg` - `is_independent` untuk memvalidasi basis dan
//! `coords_in_basis` untuk menghitung koordinat target - bukan menyalin rumus.

use linalg::vector_space::{coords_in_basis, is_independent};
use linalg::RVec;

/// Target jembatan yang harus dinyatakan dalam basis pilihan.
pub const BRIDGE_TARGET: RVec<2> = RVec([4.0, 2.0]);

/// Toleransi koordinat yang dianggap tepat.
pub const BRIDGE_TOLERANCE: f64 = 1e-4;

/// Kesalahan saat mencoba membangun jembatan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BridgeError {
    SudahTerbuka,
    TerlaluJauh,
    BasisDependen,
    TargetDiLuarSpan,
    KoordinatSalah,
}

impl BridgeError {
    /// Pesan singkat untuk dialog.
    pub fn message(self) -> &'static str {
        match self {
            Self::SudahTerbuka => "Jembatan sudah terbangun.",
            Self::TerlaluJauh => "Dekati tepi sungai untuk membangun jembatan.",
            Self::BasisDependen => "Dua papan itu sejajar - bukan basis.",
            Self::TargetDiLuarSpan => "Target jembatan di luar rentang dua papan itu.",
            Self::KoordinatSalah => "Koordinat belum tepat. Coba lagi.",
        }
    }
}

/// Laporan percobaan terakhir (untuk dialog dan tes).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BridgeReport {
    pub error: Option<BridgeError>,
    /// Jarak koordinat masukan ke koordinat seharusnya.
    pub residual: f64,
}

/// Jembatan beserta papan yang dimiliki.
#[derive(Clone, Debug)]
pub struct Bridge {
    pub open: bool,
    pub target: RVec<2>,
    pub shards: Vec<RVec<2>>,
    pub last: Option<BridgeReport>,
}

impl Bridge {
    pub fn new() -> Self {
        Self {
            open: false,
            target: BRIDGE_TARGET,
            // Sengaja memuat pasangan dependen (2,1) dan (4,2).
            shards: vec![
                RVec([1.0, 0.0]),
                RVec([1.0, 1.0]),
                RVec([2.0, 1.0]),
                RVec([4.0, 2.0]),
            ],
            last: None,
        }
    }

    /// Koordinat target dalam basis dua papan, bila basis valid dan target
    /// berada di span-nya.
    pub fn expected_coords(&self, first: usize, second: usize) -> Option<[f64; 2]> {
        let a = *self.shards.get(first)?;
        let b = *self.shards.get(second)?;
        if first == second || !is_independent(&[a, b]) {
            return None;
        }
        let coords = coords_in_basis(&[a, b], &self.target).ok()?;
        Some([coords[0], coords[1]])
    }

    /// Coba bangun jembatan dengan dua papan sebagai basis dan koordinat target.
    pub fn try_build(
        &mut self,
        first: usize,
        second: usize,
        c1: f64,
        c2: f64,
    ) -> Result<(), BridgeError> {
        if self.open {
            return Err(BridgeError::SudahTerbuka);
        }
        let expected = match self.expected_coords(first, second) {
            Some(coords) => coords,
            None => {
                // Bedakan basis dependen dari target di luar span.
                let a = self.shards.get(first).copied();
                let b = self.shards.get(second).copied();
                let error = match (a, b) {
                    (Some(a), Some(b)) if !is_independent(&[a, b]) => BridgeError::BasisDependen,
                    _ => BridgeError::TargetDiLuarSpan,
                };
                self.last = Some(BridgeReport {
                    error: Some(error),
                    residual: f64::INFINITY,
                });
                return Err(error);
            }
        };
        let residual = ((c1 - expected[0]).powi(2) + (c2 - expected[1]).powi(2)).sqrt();
        if residual <= BRIDGE_TOLERANCE {
            self.open = true;
            self.last = Some(BridgeReport {
                error: None,
                residual,
            });
            Ok(())
        } else {
            self.last = Some(BridgeReport {
                error: Some(BridgeError::KoordinatSalah),
                residual,
            });
            Err(BridgeError::KoordinatSalah)
        }
    }
}

impl Default for Bridge {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn koordinat_benar_membuka_jembatan() {
        let mut bridge = Bridge::new();
        // (4,2) = 2·(1,0) + 2·(1,1).
        assert_eq!(bridge.expected_coords(0, 1), Some([2.0, 2.0]));
        assert_eq!(bridge.try_build(0, 1, 2.0, 2.0), Ok(()));
        assert!(bridge.open);
    }

    #[test]
    fn koordinat_salah_ditolak_dengan_residual() {
        let mut bridge = Bridge::new();
        assert_eq!(
            bridge.try_build(0, 1, 4.0, 2.0),
            Err(BridgeError::KoordinatSalah)
        );
        let report = bridge.last.unwrap();
        assert_eq!(report.error, Some(BridgeError::KoordinatSalah));
        assert!(report.residual > BRIDGE_TOLERANCE);
        assert!(!bridge.open);
    }

    #[test]
    fn basis_dependen_ditolak() {
        let mut bridge = Bridge::new();
        assert_eq!(bridge.expected_coords(2, 3), None);
        assert_eq!(
            bridge.try_build(2, 3, 1.0, 1.0),
            Err(BridgeError::BasisDependen)
        );
        // Indeks sama juga bukan basis.
        assert_eq!(
            bridge.try_build(0, 0, 1.0, 1.0),
            Err(BridgeError::BasisDependen)
        );
    }

    #[test]
    fn semua_pasangan_bebas_memberi_koordinat_konsisten() {
        let bridge = Bridge::new();
        for first in 0..bridge.shards.len() {
            for second in 0..bridge.shards.len() {
                if first == second {
                    continue;
                }
                if let Some(coords) = bridge.expected_coords(first, second) {
                    // Rekonstruksi: c1·a + c2·b = target.
                    let a = bridge.shards[first];
                    let b = bridge.shards[second];
                    for k in 0..2 {
                        let value = coords[0] * a.0[k] + coords[1] * b.0[k];
                        assert!((value - bridge.target.0[k]).abs() < 1e-9);
                    }
                }
            }
        }
    }
}
