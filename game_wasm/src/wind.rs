//! Angin lembah: arah vektor yang berubah pelan, kekuatannya mengikuti cuaca.
//!
//! Kecepatan pemain dimodulasi oleh proyeksi arah geraknya pada arah angin
//! (dot product): searah dipercepat, berlawanan diperlambat, tegak lurus netral.

use linalg::{InnerProduct, RVec};

use crate::math::Vec2;
use crate::weather::WeatherState;

/// Pengaruh maksimum angin terhadap kecepatan (25% dari kecepatan dasar).
pub const WIND_GAIN: f64 = 0.25;
/// Batas bawah/atas faktor kecepatan agar gerak tidak pernah ekstrem.
pub const WIND_MIN_FACTOR: f32 = 0.7;
pub const WIND_MAX_FACTOR: f32 = 1.3;
/// Kecepatan perubahan arah angin (radian per detik).
const TURN_RATE: f64 = 0.08;

/// Angin dengan arah satuan dan kekuatan 0..1.
#[derive(Clone, Debug)]
pub struct Wind {
    /// Arah angin di dunia sebagai vektor satuan.
    pub direction: RVec<2>,
    /// Kekuatan 0..1 (Cerah tenang, Hujan sedang, Badai kencang).
    pub strength: f64,
    angle: f64,
}

impl Wind {
    pub fn new() -> Self {
        Self {
            direction: RVec([1.0, 0.0]),
            strength: 0.2,
            angle: 0.0,
        }
    }

    /// Perbarui arah (berputar pelan) dan kekuatan dari state cuaca.
    pub fn update(&mut self, dt: f32, weather: WeatherState) {
        if dt.is_finite() && dt > 0.0 {
            self.angle = (self.angle + dt as f64 * TURN_RATE).rem_euclid(std::f64::consts::TAU);
        }
        self.direction = RVec([self.angle.cos(), self.angle.sin()]);
        self.strength = match weather {
            WeatherState::Cerah => 0.2,
            WeatherState::Hujan => 0.6,
            WeatherState::Badai => 1.0,
            WeatherState::Salju => 0.32,
            WeatherState::Angin => 0.94,
        };
    }

    /// Set arah langsung (dipakai tes): vektor dinormalisasi.
    #[allow(dead_code)] // hanya dipakai tes untuk mengunci arah angin
    pub fn set_direction(&mut self, x: f64, y: f64) {
        let length = (x * x + y * y).sqrt();
        if length > 1e-9 {
            self.direction = RVec([x / length, y / length]);
            self.angle = (y / length).atan2(x / length);
        }
    }

    /// Faktor pengali kecepatan untuk arah gerak `move_dir`.
    ///
    /// `1 + 0.25·kekuatan·⟨arah gerak, arah angin⟩`, dijepit ke `0.7..=1.3`.
    pub fn speed_factor(&self, move_dir: Vec2) -> f32 {
        let dir = move_dir.normalize_or_zero();
        if dir.norm() < 1e-6 {
            return 1.0;
        }
        let alignment = self.direction.inner(&RVec([dir.x as f64, dir.y as f64]));
        ((1.0 + WIND_GAIN * self.strength * alignment) as f32)
            .clamp(WIND_MIN_FACTOR, WIND_MAX_FACTOR)
    }
}

impl Default for Wind {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn searah_mempercepat_berlawanan_memperlambat_tegak_lurus_netral() {
        let mut wind = Wind::new();
        wind.set_direction(1.0, 0.0);
        wind.strength = 0.6;

        assert!(wind.speed_factor(Vec2::new(1.0, 0.0)) > 1.0);
        assert!(wind.speed_factor(Vec2::new(-1.0, 0.0)) < 1.0);
        assert!((wind.speed_factor(Vec2::new(0.0, 1.0)) - 1.0).abs() < 1e-6);
        // Tanpa gerak tidak ada pengaruh.
        assert_eq!(wind.speed_factor(Vec2::ZERO), 1.0);
    }

    #[test]
    fn faktor_selalu_dijepit() {
        let mut wind = Wind::new();
        wind.set_direction(1.0, 0.0);
        wind.strength = 2.0; // di luar rentang normal, untuk menguji jepitan
        assert!((wind.speed_factor(Vec2::new(1.0, 0.0)) - WIND_MAX_FACTOR).abs() < 1e-6);
        assert!((wind.speed_factor(Vec2::new(-1.0, 0.0)) - WIND_MIN_FACTOR).abs() < 1e-6);
    }

    #[test]
    fn kekuatan_mengikuti_cuaca() {
        let mut wind = Wind::new();
        wind.update(0.016, WeatherState::Cerah);
        assert!((wind.strength - 0.2).abs() < 1e-9);
        wind.update(0.016, WeatherState::Hujan);
        assert!((wind.strength - 0.6).abs() < 1e-9);
        wind.update(0.016, WeatherState::Badai);
        assert!((wind.strength - 1.0).abs() < 1e-9);
    }

    #[test]
    fn arah_berputar_pelan_dan_tetap_satuan() {
        let mut wind = Wind::new();
        let before = wind.direction;
        wind.update(1.0, WeatherState::Cerah);
        let after = wind.direction;
        assert!(after.inner(&after) > 1.0 - 1e-6, "arah harus vektor satuan");
        assert!(
            (after.inner(&before) - 1.0).abs() < 1e-2,
            "perubahan harus kecil"
        );
    }
}
