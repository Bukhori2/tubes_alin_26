use serde::{Deserialize, Serialize};
use std::f32::consts::PI;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    pub fn add(self, o: Vec2) -> Vec2 {
        Vec2::new(self.x + o.x, self.y + o.y)
    }

    pub fn sub(self, o: Vec2) -> Vec2 {
        Vec2::new(self.x - o.x, self.y - o.y)
    }

    pub fn scale(self, s: f32) -> Vec2 {
        Vec2::new(self.x * s, self.y * s)
    }

    /// TUGAS 1 (Bab 3.2): Hitung hasil kali titik `u . v`.
    pub fn dot(self, _other: Vec2) -> f32 {
        self.x * _other.x + self.y * _other.y
    }

    /// TUGAS 2 (Bab 3.2): Hitung norma Euclidean (panjang vektor) `||v||`.
    pub fn norm(self) -> f32 {
        self.dot(self).sqrt()
    }

    /// TUGAS 3 (Bab 3.2): Normalisasi vektor (kembalikan `(0, 0)` jika normanya kurang dari `1e-6`).
    pub fn normalize(self) -> Vec2 {
        let n = self.norm();
        if n < 1e-6 {
            Vec2::new(0.0,0.0)
        } else {
            self.scale(1.0/n)
        }
    }

    /// TUGAS 4 (Bab 3.3): Proyeksikan vektor `u` (`self`) secara ortogonal pada vektor `a`.
    /// Rumus `proj_a(u) = ((u . a) / (a . a)) * a`
    /// Kembalikan `(0, 0)` jika `a . a` kurang dari `1e-12` untuk menghindari pembagian dengan nol.
    pub fn project_onto(self, _a: Vec2) -> Vec2 {
        let a_dot_a = _a.dot(_a);
        if a_dot_a < 1e-12 {
            Vec2::new(0.0, 0.0)
        } else {
            let scale_factor = self.dot(_a) / a_dot_a;
            _a.scale(scale_factor)
        }
    }

    /// TUGAS 5 (Bab 3.3): Hitung kecepatan luncur dengan mengurangi komponen yang sejajar dengan vektor normal dinding.
    /// Rumus `v_slide = v - proj_normal(v)`
    pub fn slide_along_wall(self, _wall_normal: Vec2) -> Vec2 {
        self.sub(self.project_onto(_wall_normal))
    }
}

/// TUGAS 6 (Bab 3.2): Deteksi pemain dalam jangkauan dan sudut pandang Trainer.
/// Kembalikan `true` jika jarak ke pemain tidak melebihi `range` dan sudut antara arah
/// hadap Trainer dan arah ke pemain tidak melebihi `fov_degrees / 2`.
pub fn trainer_can_see(
    _trainer_pos: Vec2,
    _trainer_dir: Vec2,
    _player_pos: Vec2,
    _range: f32,
    _fov_degrees: f32,
) -> bool {
    let _ = PI; // Gunakan (fov_degrees * 0.5 * PI / 180.0).cos()
    let to_player = _player_pos.sub(_trainer_pos);
    let dist = to_player.norm();

    // 1. Di luar jangkauan
    if dist > _range {
        return false;
    }

    // Pemain tepat di posisi Trainer: arah tidak terdefinisi, anggap terlihat
    if dist < 1e-6 {
        return true;
    }

    // Trainer tidak punya arah hadap
    let dir_len = _trainer_dir.norm();
    if dir_len < 1e-6 {
        return false;
    }

    // 2. cos(theta) = (a . b) / (|a| |b|), lalu bandingkan dengan cos(FOV/2)
    let cos_angle = _trainer_dir.dot(to_player) / (dir_len * dist);
    let cos_half_fov = (_fov_degrees * 0.5 * PI / 180.0).cos();

    cos_angle >= cos_half_fov
}

// ==========================================
// UJI UNIT (Jalankan cargo test)
// ==========================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dot_and_norm() {
        let u = Vec2::new(3.0, 4.0);
        let v = Vec2::new(-4.0, 3.0);
        assert!((u.norm() - 5.0).abs() < 1e-4);
        assert!(u.dot(v).abs() < 1e-4); // Ortogonal
        assert_eq!(Vec2::new(0.0, 0.0).normalize(), Vec2::new(0.0, 0.0));
    }

    #[test]
    fn test_projection_and_slide() {
        let vel = Vec2::new(2.0, 3.0);
        let wall_normal = Vec2::new(1.0, 0.0);
        let proj = vel.project_onto(wall_normal);
        assert!((proj.x - 2.0).abs() < 1e-4 && proj.y.abs() < 1e-4);

        let slide = vel.slide_along_wall(wall_normal);
        assert!(slide.x.abs() < 1e-4 && (slide.y - 3.0).abs() < 1e-4);
        assert_eq!(vel.project_onto(Vec2::new(0.0, 0.0)), Vec2::new(0.0, 0.0));
    }

    #[test]
    fn test_trainer_los() {
        let t_pos = Vec2::new(100.0, 100.0);
        let t_dir = Vec2::new(-1.0, 0.0); // Menghadap kiri
        assert!(trainer_can_see(t_pos, t_dir, Vec2::new(60.0, 100.0), 70.0, 60.0));
        assert!(!trainer_can_see(t_pos, t_dir, Vec2::new(140.0, 100.0), 70.0, 60.0)); // Di belakang
        assert!(!trainer_can_see(t_pos, t_dir, Vec2::new(20.0, 100.0), 70.0, 60.0)); // Terlalu jauh
        assert!(!trainer_can_see(t_pos, t_dir, Vec2::new(100.0, 60.0), 70.0, 60.0)); // Di luar FOV
    }
}
