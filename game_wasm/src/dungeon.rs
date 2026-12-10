//! Penelusuran gema (dungeon) sebagai rantai Markov penyerap.
//!
//! State transien: 0 Gerbang, 1 Lorong, 2 Aula, 3 Jamur.
//! State penyerap: 4 Tangga, 5 Jebakan, 6 Pulang.

use linalg::{AbsorbingChain, Matrix};

pub const STATE_COUNT: usize = 7;
pub const STATE_GATE: usize = 0;
pub const STATE_STAIRS: usize = 4;
pub const STATE_TRAP: usize = 5;
pub const STATE_HOME: usize = 6;

/// Nama state sesuai urutan indeks.
pub const STATE_NAMES: [&str; STATE_COUNT] = [
    "Gerbang", "Lorong", "Aula", "Jamur", "Tangga", "Jebakan", "Pulang",
];

/// Batas langkah aman agar simulasi tidak pernah berputar selamanya.
const MAX_SIMULATED_STEPS: u32 = 10_000;

/// Ringkasan peluang akhir dan harapan langkah dari satu state awal.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Summary {
    pub p_stairs: f64,
    pub p_trap: f64,
    pub p_home: f64,
    pub expected_steps: f64,
}

/// Hasil satu penelusuran gema.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Outcome {
    /// Indeks state penyerap tempat penelusuran berakhir.
    pub end: usize,
    pub steps: u32,
}

/// Peta gema tetap: rantai penyerap 7 state.
#[derive(Clone, Debug)]
pub struct DungeonMap {
    chain: AbsorbingChain,
}

impl DungeonMap {
    pub fn new() -> Self {
        // Baris stokastik: transien menuju state lain/penyerap, penyerap identitas.
        let rows: Vec<Vec<f64>> = vec![
            vec![0.0, 0.5, 0.3, 0.0, 0.0, 0.0, 0.2],
            vec![0.2, 0.0, 0.3, 0.2, 0.1, 0.2, 0.0],
            vec![0.0, 0.2, 0.0, 0.3, 0.3, 0.2, 0.0],
            vec![0.0, 0.1, 0.2, 0.0, 0.4, 0.2, 0.1],
            vec![0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0],
            vec![0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0],
            vec![0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0],
        ];
        let matrix = Matrix::from_rows(&rows).expect("peta gema 7x7 valid");
        let chain = AbsorbingChain::new(matrix)
            .expect("peta gema punya state penyerap dan tidak ada kelas terjebak");
        Self { chain }
    }

    /// Matriks transisi 7×7.
    pub fn matrix(&self) -> &Matrix {
        self.chain.matrix()
    }

    /// Ringkasan dari `start`; indeks di luar rentang dijepit ke state terakhir.
    #[allow(dead_code)] // dipakai panel codex (Tahap 6)
    pub fn summary(&self, start: usize) -> Summary {
        let start = start.min(STATE_COUNT - 1);
        if let Some(position) = self.chain.transient().iter().position(|&s| s == start) {
            // Kolom penyerap urut naik: 4 Tangga, 5 Jebakan, 6 Pulang.
            let b = self
                .chain
                .absorption_probs()
                .expect("peta gema membentuk matriks B");
            let steps = self
                .chain
                .expected_steps()
                .expect("peta gema punya harapan langkah");
            Summary {
                p_stairs: b[(position, 0)],
                p_trap: b[(position, 1)],
                p_home: b[(position, 2)],
                expected_steps: steps[position],
            }
        } else {
            Summary {
                p_stairs: if start == STATE_STAIRS { 1.0 } else { 0.0 },
                p_trap: if start == STATE_TRAP { 1.0 } else { 0.0 },
                p_home: if start == STATE_HOME { 1.0 } else { 0.0 },
                expected_steps: 0.0,
            }
        }
    }

    /// Jalan acak dari Gerbang memakai sumber bilangan seragam `[0, 1)`.
    pub fn simulate(&self, u_source: &mut dyn FnMut() -> f32) -> Outcome {
        let matrix = self.matrix();
        let absorbing = self.chain.absorbing();
        let mut state = STATE_GATE;
        let mut steps = 0u32;
        loop {
            steps += 1;
            let u = u_source().clamp(0.0, 1.0 - f32::EPSILON) as f64;
            let mut cumulative = 0.0;
            let mut next = state;
            for column in 0..STATE_COUNT {
                cumulative += matrix[(state, column)];
                if u < cumulative {
                    next = column;
                    break;
                }
            }
            state = next;
            if absorbing.contains(&state) || steps >= MAX_SIMULATED_STEPS {
                return Outcome { end: state, steps };
            }
        }
    }
}

impl Default for DungeonMap {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rng(seed: &mut u32) -> f32 {
        *seed ^= *seed << 13;
        *seed ^= *seed >> 17;
        *seed ^= *seed << 5;
        (*seed >> 8) as f32 / 16_777_216.0
    }

    #[test]
    fn tiap_baris_b_berjumlah_satu() {
        let map = DungeonMap::new();
        let chain = &map.chain;
        let b = chain.absorption_probs().unwrap();
        for r in 0..b.rows() {
            let sum: f64 = (0..b.cols()).map(|c| b[(r, c)]).sum();
            assert!((sum - 1.0).abs() < 1e-9, "baris {r} berjumlah {sum}");
        }
    }

    #[test]
    fn harapan_langkah_positif_dan_cocok_monte_carlo() {
        let map = DungeonMap::new();
        let summary = map.summary(STATE_GATE);
        assert!(summary.expected_steps > 0.0);
        assert!((summary.p_stairs + summary.p_trap + summary.p_home - 1.0).abs() < 1e-9);

        let mut seed = 0xdead_beefu32;
        let runs = 20_000;
        let total: f64 = (0..runs)
            .map(|_| map.simulate(&mut || rng(&mut seed)).steps as f64)
            .sum();
        let average = total / runs as f64;
        assert!(
            (average - summary.expected_steps).abs() < 0.5,
            "Monte Carlo {average} vs eksak {}",
            summary.expected_steps
        );
    }

    #[test]
    fn semua_transien_mencapai_penyerap() {
        let map = DungeonMap::new();
        assert_eq!(map.chain.transient(), &[0, 1, 2, 3]);
        assert_eq!(map.chain.absorbing(), &[4, 5, 6]);
        // Dari tiap state transien, peluang terserap total 1.
        for start in 0..4 {
            let summary = map.summary(start);
            let total = summary.p_stairs + summary.p_trap + summary.p_home;
            assert!((total - 1.0).abs() < 1e-9, "state {start} total {total}");
        }
    }

    #[test]
    fn simulasi_selalu_berakhir_di_state_penyerap() {
        let map = DungeonMap::new();
        let mut seed = 42u32;
        for _ in 0..1000 {
            let outcome = map.simulate(&mut || rng(&mut seed));
            assert!([STATE_STAIRS, STATE_TRAP, STATE_HOME].contains(&outcome.end));
            assert!(outcome.steps >= 1);
        }
    }
}
