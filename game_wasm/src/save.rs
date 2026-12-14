//! Bentuk data simpanan (serialisasi JSON) yang dikirim ke server SQLite.

use serde::{Deserialize, Serialize};

use crate::depth::Ending;
use crate::systems::{Equipment, Inventory, QuestLog, Relations};

fn legacy_version() -> u32 {
    1
}

pub const SAVE_VERSION: u32 = 5;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct PlotSave {
    pub planted: bool,
    pub stage: u8,
    pub timer: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Encounter {
    pub active: Vec<crate::world::Enemy>,
    pub inactive: Vec<crate::world::Enemy>,
    pub drops: Vec<crate::world::Drop>,
    pub other_drops: Vec<crate::world::Drop>,
    pub wave: bool,
    pub other_wave: bool,
    pub bolts: Vec<crate::combat::Bolt>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SaveState {
    pub expedition: crate::expedition::Journal,
    pub encounter: Option<Encounter>,
    #[serde(default = "legacy_version")]
    pub version: u32,
    pub hp: i32,
    pub seeds: i32,
    pub wheat: i32,
    pub crystal: i32,
    pub potion: i32,
    pub day: u32,
    pub time_of_day: f64,
    /// Indeks state cuaca (0 Cerah, 1 Hujan, 2 Badai, 3 Salju, 4 Angin); format lama default 0.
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
    pub in_abyss: bool,
    pub depth: usize,
    pub cleared: [bool; 5],
    pub ending: Ending,
    pub gate_open: bool,
    pub gate_attempt: usize,
}

impl Default for SaveState {
    fn default() -> Self {
        Self {
            expedition: Default::default(),
            encounter: None,
            version: SAVE_VERSION,
            hp: 10,
            seeds: 6,
            wheat: 0,
            crystal: 0,
            potion: 1,
            day: 1,
            time_of_day: 0.25,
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
            in_abyss: false,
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
        assert_eq!(parsed.version, 1);
    }

    #[test]
    fn json_tidak_valid_gagal() {
        assert!(serde_json::from_str::<SaveState>("bukan json").is_err());
    }
}

impl SaveState {
    /// Versions 1–4 used the original world-coordinate grid. Velocities and
    /// facing vectors are expressed in local units and keep their magnitude.
    pub fn migrate_coordinates(&mut self) {
        if self.version >= 5 {
            return;
        }
        self.px *= 4.;
        self.pz *= 4.;
        if let Some((_, x, z)) = &mut self.expedition.marker {
            *x *= 4.;
            *z *= 4.;
        }
        if let Some(e) = &mut self.encounter {
            for enemy in e.active.iter_mut().chain(&mut e.inactive) {
                enemy.x *= 4.;
                enemy.z *= 4.;
            }
            for drop in e.drops.iter_mut().chain(&mut e.other_drops) {
                drop.x *= 4.;
                drop.z *= 4.;
            }
            for bolt in &mut e.bolts {
                bolt.pos = bolt.pos.scale(4.);
            }
        }
        self.version = 5;
    }
}
