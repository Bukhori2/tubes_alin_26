//! Lima lapisan kedalaman, boss tiap lapisan, dan dua ending cerita.

use serde::{Deserialize, Serialize};

pub struct DepthLayer {
    pub name: &'static str,
    pub theme: &'static str,
    pub enemy_hp: i32,
    pub boss_name: &'static str,
    pub boss_hp: i32,
    pub reward_crystal: i32,
}

pub const LAYERS: &[DepthLayer] = &[
    DepthLayer { name: "Root Hollow", theme: "akar & jamur bercahaya", enemy_hp: 3, boss_name: "Penjaga Akar", boss_hp: 20, reward_crystal: 5 },
    DepthLayer { name: "Crystal Depths", theme: "kristal cyan & air bawah tanah", enemy_hp: 5, boss_name: "Sphinx Kristal", boss_hp: 30, reward_crystal: 6 },
    DepthLayer { name: "Ember Vault", theme: "bara abadi & batu hitam", enemy_hp: 7, boss_name: "Raksasa Bara", boss_hp: 40, reward_crystal: 7 },
    DepthLayer { name: "Frost Crypt", theme: "es biru pucat & aula makam", enemy_hp: 9, boss_name: "Roh Musim Dingin", boss_hp: 50, reward_crystal: 8 },
    DepthLayer { name: "Shadow Below", theme: "kabut ungu & cahaya samar", enemy_hp: 11, boss_name: "Rootwarden", boss_hp: 60, reward_crystal: 10 },
];

pub const FINAL_DEPTH: usize = 4;

pub fn layer(index: usize) -> &'static DepthLayer {
    &LAYERS[index.min(LAYERS.len() - 1)]
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Ending {
    #[default]
    None,
    Seal,
    Reconnect,
}

impl Ending {
    pub fn label(self) -> &'static str {
        match self {
            Ending::None => "Belum berakhir",
            Ending::Seal => "Segel Kembali",
            Ending::Reconnect => "Sambung Kembali",
        }
    }

    pub fn epilogue(self) -> &'static str {
        match self {
            Ending::None => "Cerita belum mencapai akhirnya.",
            Ending::Seal => {
                "Gerbang ditutup. Abbys kembali tidur, dan permukaan hidup damai dengan rasa kehilangan."
            }
            Ending::Reconnect => {
                "Gerbang dibuka. Dua dunia menyatu dan bernyanyi bersama, berisiko namun penuh harapan."
            }
        }
    }
}

/// Kedekatan Abbys membuka jalan "Sambung Kembali", selain itu "Segel Kembali".
pub fn decide_ending(abbys_affinity: i32, empire_affinity: i32) -> Ending {
    if abbys_affinity > empire_affinity {
        Ending::Reconnect
    } else {
        Ending::Seal
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lima_lapisan_berurutan_makin_keras() {
        assert_eq!(LAYERS.len(), 5);
        assert_eq!(FINAL_DEPTH, 4);
        for pair in LAYERS.windows(2) {
            assert!(pair[1].enemy_hp > pair[0].enemy_hp);
            assert!(pair[1].boss_hp > pair[0].boss_hp);
        }
    }

    #[test]
    fn indeks_kedalaman_dijepit() {
        assert_eq!(layer(99).name, LAYERS[4].name);
    }

    #[test]
    fn ending_ditentukan_relasi_faksi() {
        assert_eq!(decide_ending(5, 2), Ending::Reconnect);
        assert_eq!(decide_ending(2, 5), Ending::Seal);
        assert_eq!(decide_ending(3, 3), Ending::Seal);
    }
}
