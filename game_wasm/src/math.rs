//! Vektor 2D sederhana untuk fisika, kamera, dan proyeksi.

#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0 };

    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    pub fn dot(self, other: Self) -> f32 {
        self.x * other.x + self.y * other.y
    }

    pub fn norm(self) -> f32 {
        self.dot(self).sqrt()
    }

    /// Vektor satuan; mengembalikan vektor nol bila panjangnya di bawah ambang.
    pub fn normalize_or_zero(self) -> Self {
        let length = self.norm();
        if length < 1e-6 {
            Self::ZERO
        } else {
            Self::new(self.x / length, self.y / length)
        }
    }

    pub fn scale(self, factor: f32) -> Self {
        Self::new(self.x * factor, self.y * factor)
    }

    pub fn add(self, other: Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y)
    }

    pub fn sub(self, other: Self) -> Self {
        Self::new(self.x - other.x, self.y - other.y)
    }

    pub fn distance_to(self, other: Self) -> f32 {
        self.sub(other).norm()
    }

    /// Batasi tiap komponen ke rentang [min, max].
    pub fn clamped(self, min: f32, max: f32) -> Self {
        Self::new(self.x.clamp(min, max), self.y.clamp(min, max))
    }
}

#[cfg(test)]
mod tests {
    use super::Vec2;

    #[test]
    fn dot_dan_norm() {
        let v = Vec2::new(3.0, 4.0);
        assert_eq!(v.dot(v), 25.0);
        assert!((v.norm() - 5.0).abs() < 1e-5);
    }

    #[test]
    fn normalize_dijaga_dari_vektor_nol() {
        assert_eq!(Vec2::new(2.0, 0.0).normalize_or_zero(), Vec2::new(1.0, 0.0));
        assert_eq!(Vec2::ZERO.normalize_or_zero(), Vec2::ZERO);
        assert_eq!(Vec2::new(1e-8, 0.0).normalize_or_zero(), Vec2::ZERO);
    }

    #[test]
    fn jarak_antar_vektor() {
        let a = Vec2::new(0.0, 0.0);
        let b = Vec2::new(3.0, 4.0);
        assert!((a.distance_to(b) - 5.0).abs() < 1e-5);
    }
}
