//! Bentuk data simpanan (serialisasi JSON) yang dikirim ke server SQLite.

use serde::{Deserialize, Serialize};

use crate::depth::Ending;
use crate::systems::{Equipment, Inventory, QuestLog, Relations};

pub const SAVE_VERSION: u32 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct PlotSave {
    pub planted: bool,
    pub stage: u8,
    pub timer: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SaveState {
    pub version: u32,
    pub hp: i32,
    pub seeds: i32,
    pub wheat: i32,
    pub crystal: i32,
    pub potion: i32,
    pub day: u32,
    pub time_of_day: f32,
    /// Indeks state cuaca (0 Cerah, 1 Hujan, 2 Badai); format lama default 0.
    pub weather: u8,
    /// Jembatan Resonansi sudah terbangun?
    pub bridge_open: bool,
    pub px: f32,
    pub pz: f32,
    pub plots: Vec<PlotSave>,
    // --- v2: sistem RPG ---
    pub coins: i32,
    pub inventory: Inventory,
    pub equipment: Equipment,
    pub quests: QuestLog,
    pub relations: Relations,
    // --- v3: kedalaman, gerbang eigen, ending ---
    pub depth: usize,
    pub cleared: [bool; 5],
    pub ending: Ending,
    pub gate_open: bool,
    pub gate_attempt: usize,
}

impl Default for SaveState {
    fn default() -> Self {
        Self {
            version: SAVE_VERSION,
            hp: 10,
            seeds: 6,
            wheat: 0,
            crystal: 0,
            potion: 1,
            day: 1,
            time_of_day: 0.3,
            weather: 0,
            bridge_open: false,
            px: 0.0,
            pz: 0.0,
            plots: Vec::new(),
            coins: 0,
            inventory: Inventory::default(),
            equipment: Equipment::default(),
            quests: QuestLog::new(),
            relations: Relations::default(),
            depth: 0,
            cleared: [false; 5],
            ending: Ending::None,
            gate_open: false,
            gate_attempt: 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_bolong_memakai_nilai_default() {
        let parsed: SaveState = serde_json::from_str(r#"{"hp": 4}"#).unwrap();
        assert_eq!(parsed.hp, 4);
        assert_eq!(parsed.seeds, 6);
        assert_eq!(parsed.version, SAVE_VERSION);
    }

    #[test]
    fn json_tidak_valid_gagal() {
        assert!(serde_json::from_str::<SaveState>("bukan json").is_err());
    }
}
