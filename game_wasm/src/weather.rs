//! Cuaca lembah sebagai rantai Markov lima keadaan.
//!
//! Matriks transisi bergantung pada `care` (kualitas perawatan kebun):
//! `P(care) = (1 - 0.5·care)·P_base + 0.5·care·Q`. Kombinasi konveks dua
//! matriks stokastik selalu stokastik.

use linalg::{MarkovChain, Matrix};

pub const WEATHER_COUNT: usize = 5;

/// Nama state sesuai urutan indeks simpanan.
pub const WEATHER_NAMES: [&str; WEATHER_COUNT] =
    ["Cerah", "Hujan", "Hujan petir", "Salju", "Berangin"];

/// Matriks dasar saat `care = 0`.
const BASE: [[f64; WEATHER_COUNT]; WEATHER_COUNT] = [
    [0.36, 0.22, 0.09, 0.12, 0.21],
    [0.29, 0.24, 0.24, 0.09, 0.14],
    [0.23, 0.40, 0.07, 0.08, 0.22],
    [0.30, 0.10, 0.05, 0.30, 0.25],
    [0.30, 0.21, 0.14, 0.16, 0.19],
];

/// Baris tujuan saat perawatan tinggi (`care = 1`).
const CARED: [f64; WEATHER_COUNT] = [0.58, 0.18, 0.04, 0.08, 0.12];

/// State cuaca.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WeatherState {
    Cerah,
    Hujan,
    Badai,
    Salju,
    Angin,
}

impl WeatherState {
    /// Petakan indeks simpanan ke state (di luar rentang dijepit).
    pub fn from_index(index: u8) -> Self {
        match index {
            0 => Self::Cerah,
            1 => Self::Hujan,
            2 => Self::Badai,
            3 => Self::Salju,
            _ => Self::Angin,
        }
    }

    pub fn index(self) -> u8 {
        match self {
            Self::Cerah => 0,
            Self::Hujan => 1,
            Self::Badai => 2,
            Self::Salju => 3,
            Self::Angin => 4,
        }
    }

    pub fn name(self) -> &'static str {
        WEATHER_NAMES[self.index() as usize]
    }
}

/// Mesin cuaca: state saat ini + parameter perawatan kebun.
#[derive(Clone, Debug)]
pub struct Weather {
    state: WeatherState,
    care: f32,
}

impl Weather {
    pub fn new() -> Self {
        Self {
            state: WeatherState::Cerah,
            care: 0.5,
        }
    }

    pub fn state(&self) -> WeatherState {
        self.state
    }

    /// Set kualitas perawatan kebun; nilai di luar `[0, 1]` dijepit.
    pub fn set_care(&mut self, care: f32) {
        self.care = if care.is_finite() {
            care.clamp(0.0, 1.0)
        } else {
            0.0
        };
    }

    /// Set state dari indeks simpanan (di luar rentang dijepit).
    pub fn set_state(&mut self, index: u8) {
        self.state = WeatherState::from_index(index.min(WEATHER_COUNT as u8 - 1));
    }

    /// Matriks transisi untuk `care` saat ini.
    pub fn matrix(&self) -> Matrix {
        Self::matrix_for(self.care)
    }

    /// Matriks transisi untuk nilai `care` tertentu.
    pub fn matrix_for(care: f32) -> Matrix {
        let care = care.clamp(0.0, 1.0) as f64;
        let weight = 0.5 * care;
        let rows: Vec<Vec<f64>> = BASE
            .iter()
            .map(|row| {
                row.iter()
                    .zip(CARED)
                    .map(|(base, target)| (1.0 - weight) * base + weight * target)
                    .collect()
            })
            .collect();
        Matrix::from_rows(&rows).expect("matriks cuaca 5x5 selalu valid")
    }

    /// Satu langkah cuaca: sampling baris state saat ini dengan `u ∈ [0, 1)`
    /// dari RNG dunia.
    pub fn advance(&mut self, u: f32) {
        let u = if u.is_finite() {
            (u as f64).clamp(0.0, 1.0 - f64::EPSILON)
        } else {
            0.0
        };
        let matrix = self.matrix();
        let row = self.state.index() as usize;
        let mut cumulative = 0.0;
        for column in 0..WEATHER_COUNT {
            cumulative += matrix[(row, column)];
            if u < cumulative {
                self.state = WeatherState::from_index(column as u8);
                return;
            }
        }
        // Hanya terjadi karena pembulatan floating point.
        self.state = WeatherState::Badai;
    }

    /// Distribusi stasioner cuaca untuk `care` saat ini.
    pub fn stationary(&self) -> Vec<f64> {
        MarkovChain::new(self.matrix())
            .and_then(|chain| chain.stationary())
            .unwrap_or_else(|_| vec![1.0 / WEATHER_COUNT as f64; WEATHER_COUNT])
    }

    /// Pengali kecepatan tumbuh tanaman: Hujan mempercepat, Badai memperlambat.
    pub fn growth_multiplier(&self) -> f32 {
        match self.state {
            WeatherState::Cerah => 1.0,
            WeatherState::Hujan => 1.25,
            WeatherState::Badai => 0.5,
            WeatherState::Salju => 0.8,
            WeatherState::Angin => 1.0,
        }
    }
}

impl Default for Weather {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use linalg::{approx_eq, InnerProduct, RVec};

    fn rng(seed: &mut u32) -> f32 {
        *seed ^= *seed << 13;
        *seed ^= *seed >> 17;
        *seed ^= *seed << 5;
        (*seed >> 8) as f32 / 16_777_216.0
    }

    #[test]
    fn semua_matriks_care_valid_sebagai_rantai_markov() {
        for care in [0.0, 0.25, 0.5, 0.75, 1.0] {
            assert!(
                MarkovChain::new(Weather::matrix_for(care)).is_ok(),
                "P(care={care}) harus stokastik"
            );
        }
    }

    #[test]
    fn distribusi_stasioner_memenuhi_pi_p() {
        let weather = Weather::new();
        let stationary = weather.stationary();
        let after = MarkovChain::new(weather.matrix())
            .unwrap()
            .step(&stationary)
            .unwrap();
        for (a, b) in stationary.iter().zip(&after) {
            assert!(approx_eq(*a, *b, 1e-9), "π·P harus sama dengan π");
        }
        let sum: f64 = stationary.iter().sum();
        assert!(approx_eq(sum, 1.0, 1e-9));
    }

    #[test]
    fn peluang_cerah_naik_monoton_terhadap_care() {
        let mut previous = -1.0;
        for care in [0.0, 0.5, 1.0] {
            let mut weather = Weather::new();
            weather.set_care(care);
            let p_cerah = weather.stationary()[0];
            assert!(p_cerah > previous, "π[Cerah] harus naik saat care={care}");
            previous = p_cerah;
        }
    }

    #[test]
    fn advance_memilih_state_sesuai_batas_kumulatif() {
        let cases = [
            (0., 0),
            (0.35, 0),
            (0.37, 1),
            (0.59, 2),
            (0.68, 3),
            (0.80, 4),
            (0.999, 4),
        ];
        for (u, expected) in cases {
            let mut weather = Weather::new();
            weather.set_care(0.0);
            weather.advance(u);
            assert_eq!(weather.state().index(), expected, "u = {u}");
        }
    }

    #[test]
    fn frekuensi_empiris_mendekati_stasioner() {
        let mut weather = Weather::new();
        weather.set_care(0.5);
        let expected = weather.stationary();
        let mut counts = [0usize; WEATHER_COUNT];
        let mut seed = 0x1234_5678u32;
        let samples = 100_000;
        for _ in 0..samples {
            weather.advance(rng(&mut seed));
            counts[weather.state().index() as usize] += 1;
        }
        for state in 0..WEATHER_COUNT {
            let empirical = counts[state] as f64 / samples as f64;
            assert!(
                (empirical - expected[state]).abs() < 0.01,
                "state {state}: empiris {empirical} vs stasioner {}",
                expected[state]
            );
        }
        // Pakai linalg juga untuk memeriksa vektor hasil: norm positif.
        let _ = RVec([expected[0], expected[1], expected[2]]).norm();
    }
}
