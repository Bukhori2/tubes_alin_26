//! Sungai lembah: pita air yang tidak bisa dimasuki pemain, tetapi
//! menggeser item yang jatuh ke dalamnya mengikuti arus.
//!
//! Arus adalah vektor arah; pergeseran item = arus · kecepatan · dt
//! (proyeksi gerak item pada sumbu arus).

use crate::math::Vec2;

/// Posisi tengah sungai pada sumbu x (membentang penuh pada sumbu z).
pub const RIVER_CENTER_X: f32 = -36.0;
/// Setengah lebar sungai (total 4.4 unit).
pub const RIVER_HALF_WIDTH: f32 = 2.2;
/// Kecepatan arus (unit per detik).
pub const RIVER_FLOW_SPEED: f32 = 1.8;
/// Setelah sekian detik hanyut, item terdampar di tepi sisi pemain.
pub const WASH_OUT_SECS: f32 = 4.0;
/// Posisi z jembatan.
pub const BRIDGE_Z: f32 = -8.0;
/// Setengah panjang jembatan pada sumbu z (area yang bisa diseberangi).
pub const BRIDGE_HALF_LENGTH: f32 = 1.6;

/// Sungai dengan arus.
#[derive(Clone, Debug)]
pub struct River {
    pub center_x: f32,
    pub half_width: f32,
    /// Arah arus (vektor satuan).
    pub flow: Vec2,
    pub flow_speed: f32,
}

impl River {
    pub fn new() -> Self {
        Self {
            center_x: RIVER_CENTER_X,
            half_width: RIVER_HALF_WIDTH,
            flow: Vec2::new(0.0, 1.0),
            flow_speed: RIVER_FLOW_SPEED,
        }
    }

    /// Apakah titik berada di dalam pita sungai.
    pub fn contains(&self, x: f32, _z: f32) -> bool {
        (self.center_x - self.half_width..=self.center_x + self.half_width).contains(&x)
    }

    /// Apakah titik menghalangi gerak.
    ///
    /// Jembatan yang terbuka membuka jalur hanya di sekitar [`BRIDGE_Z`].
    pub fn blocks(&self, x: f32, z: f32, bridge_open: bool) -> bool {
        if !self.contains(x, z) {
            return false;
        }
        !(bridge_open && (z - BRIDGE_Z).abs() <= BRIDGE_HALF_LENGTH)
    }

    /// Geser item yang berada di sungai mengikuti arus.
    pub fn advect(&self, x: f32, z: f32, dt: f32) -> (f32, f32) {
        if !self.contains(x, z) {
            return (x, z);
        }
        (
            x + self.flow.x * self.flow_speed * dt,
            z + self.flow.y * self.flow_speed * dt,
        )
    }

    /// Tepi terdekat dari posisi pemain (item terdampar di sisi yang bisa dijangkau).
    pub fn bank_x(&self, player_x: f32) -> f32 {
        if player_x < self.center_x {
            self.center_x - self.half_width - 1.0
        } else {
            self.center_x + self.half_width + 1.0
        }
    }
}

impl Default for River {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hanya_pita_sungai_yang_terhalang() {
        let river = River::new();
        assert!(river.contains(RIVER_CENTER_X, 0.0));
        assert!(river.contains(RIVER_CENTER_X + RIVER_HALF_WIDTH, 0.0));
        assert!(!river.contains(RIVER_CENTER_X + RIVER_HALF_WIDTH + 0.1, 0.0));

        assert!(river.blocks(RIVER_CENTER_X, 0.0, false));
        assert!(!river.blocks(RIVER_CENTER_X + 3.0, 0.0, false));
    }

    #[test]
    fn jembatan_terbuka_hanya_membuka_area_jembatan() {
        let river = River::new();
        assert!(!river.blocks(RIVER_CENTER_X, BRIDGE_Z, true));
        assert!(river.blocks(RIVER_CENTER_X, BRIDGE_Z + 5.0, true));
        assert!(river.blocks(RIVER_CENTER_X, BRIDGE_Z, false));
    }

    #[test]
    fn item_di_sungai_hanyut_mengikuti_arus() {
        let river = River::new();
        let (x, z) = river.advect(RIVER_CENTER_X, 0.0, 1.0);
        assert_eq!(x, RIVER_CENTER_X);
        assert!((z - RIVER_FLOW_SPEED).abs() < 1e-5);
        // Di luar sungai tidak bergerak.
        let (x2, z2) = river.advect(0.0, 0.0, 1.0);
        assert_eq!((x2, z2), (0.0, 0.0));
    }

    #[test]
    fn tepi_mengikuti_sisi_pemain() {
        let river = River::new();
        assert!(river.bank_x(0.0) > RIVER_CENTER_X);
        assert!(river.bank_x(RIVER_CENTER_X - 11.0) < RIVER_CENTER_X);
    }
}
