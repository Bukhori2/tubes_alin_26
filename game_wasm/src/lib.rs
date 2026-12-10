//! Engine game V-Resonance untuk WebAssembly.
//!
//! Seluruh simulasi dan render sprite stacking berjalan di Rust; JavaScript
//! hanya meneruskan input, membaca framebuffer, dan memperbarui HUD DOM.

mod assets;
mod bridge;
mod depth;
mod dungeon;
mod gate;
mod math;
mod render;
mod river;
mod save;
mod scene;
mod systems;
mod tuning;
mod weather;
mod wind;
mod world;

use assets::Assets;
use linalg::FiniteDim;
use render::{Canvas, VIEW_H, VIEW_W};
use save::SaveState;
use wasm_bindgen::prelude::*;
use world::World;

#[wasm_bindgen]
pub struct GameEngine {
    world: World,
    assets: Assets,
    canvas: Canvas,
}

#[wasm_bindgen]
impl GameEngine {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        let mut engine = Self {
            world: World::new(),
            assets: Assets::load(),
            canvas: Canvas::new(VIEW_W, VIEW_H),
        };
        engine.draw();
        engine
    }

    // -------------------------------------------------------------- input

    /// Bitmask tombol: 1 atas, 2 bawah, 4 kiri, 8 kanan.
    pub fn set_input(&mut self, mask: u8) {
        self.world.set_input(mask);
    }

    pub fn rotate_camera(&mut self, delta: f32) {
        self.world.rotate_camera(delta);
    }

    pub fn zoom_camera(&mut self, delta: f32) {
        self.world.zoom_camera(delta);
    }

    // -------------------------------------------------------------- aksi

    pub fn interact(&mut self) {
        self.world.interact();
    }

    /// Telusuri gema di dekat portal (tombol F).
    pub fn explore(&mut self) {
        self.world.explore();
    }

    /// Setel Meja Tuning di dekat rumah (tombol T).
    pub fn tune(&mut self) {
        self.world.tune();
    }

    pub fn attack(&mut self) {
        self.world.attack();
    }

    pub fn use_potion(&mut self) {
        self.world.use_potion();
    }

    // -------------------------------------------------------------- loop

    pub fn update(&mut self, dt: f32) {
        self.world.update(dt);
        self.draw();
    }

    // -------------------------------------------------------------- render

    pub fn get_buffer_ptr(&self) -> *const u8 {
        self.canvas.pixels.as_ptr()
    }

    pub fn get_view_width(&self) -> usize {
        VIEW_W
    }

    pub fn get_view_height(&self) -> usize {
        VIEW_H
    }

    // -------------------------------------------------------------- HUD

    pub fn get_hp(&self) -> i32 {
        self.world.state.hp
    }

    pub fn get_max_hp(&self) -> i32 {
        self.world.state.max_hp
    }

    pub fn get_seeds(&self) -> i32 {
        self.world.state.seeds
    }

    pub fn get_wheat(&self) -> i32 {
        self.world.state.wheat
    }

    pub fn get_crystal(&self) -> i32 {
        self.world.state.crystal
    }

    pub fn get_potion(&self) -> i32 {
        self.world.state.potion
    }

    // -------------------------------------------------------------- sistem RPG

    pub fn get_coins(&self) -> i32 {
        self.world.coins
    }

    pub fn get_quest_summary(&self) -> String {
        self.world.quests.active_summary()
    }

    /// Inventori sebagai JSON `[{id, count}, ...]`.
    pub fn get_inventory_json(&self) -> String {
        serde_json::to_string(&self.world.inventory).unwrap_or_default()
    }

    /// Equipment aktif sebagai JSON `{weapon, armor, accessory}`.
    pub fn get_equipment_json(&self) -> String {
        serde_json::to_string(&self.world.equipment).unwrap_or_default()
    }

    /// Pasang item dari inventori ke slot equipment-nya.
    pub fn equip_item(&mut self, id: &str) -> bool {
        self.world
            .equipment
            .equip(id, &mut self.world.inventory)
            .is_ok()
    }

    pub fn get_depth_name(&self) -> String {
        let layer = depth::layer(self.world.depth);
        format!("{} ({})", layer.name, layer.theme)
    }

    pub fn get_ending_label(&self) -> String {
        self.world.ending.label().to_string()
    }

    pub fn get_ending_epilogue(&self) -> String {
        self.world.ending.epilogue().to_string()
    }

    /// Status Gerbang Eigen sebagai JSON.
    pub fn get_gate_json(&self) -> String {
        serde_json::json!({
            "matrix": self.world.gate.matrix_rows(),
            "open": self.world.gate.open,
            "attempt": self.world.gate.attempt,
        })
        .to_string()
    }

    /// Daftar resep beserta kecukupan bahan saat ini.
    pub fn get_recipes_json(&self) -> String {
        let recipes: Vec<_> = systems::RECIPES
            .iter()
            .map(|recipe| {
                let name = systems::item_def(recipe.output)
                    .map(|def| def.name)
                    .unwrap_or(recipe.output);
                let cost: Vec<_> = recipe
                    .cost
                    .iter()
                    .map(|(id, amount)| {
                        serde_json::json!({
                            "id": id,
                            "amount": amount,
                            "have": self.world.have_count(id),
                        })
                    })
                    .collect();
                serde_json::json!({
                    "id": recipe.id,
                    "station": recipe.station.label(),
                    "output": recipe.output,
                    "output_name": name,
                    "output_count": recipe.output_count,
                    "cost": cost,
                    "affordable": recipe
                        .cost
                        .iter()
                        .all(|(id, amount)| self.world.have_count(id) >= *amount),
                })
            })
            .collect();
        serde_json::json!(recipes).to_string()
    }

    /// Craft satu resep berdasarkan id (harus dekat stasiunnya).
    pub fn craft_recipe(&mut self, id: &str) -> bool {
        self.world.craft_recipe(id)
    }

    /// Katalog item sebagai JSON (untuk panel inventori/kodeks).
    pub fn get_catalog_json(&self) -> String {
        let items: Vec<_> = systems::CATALOG
            .iter()
            .map(|def| {
                serde_json::json!({
                    "id": def.id,
                    "name": def.name,
                    "kind": format!("{:?}", def.kind),
                    "rarity": def.rarity.label(),
                    "attack": def.attack,
                    "defense": def.defense,
                    "price": def.price,
                })
            })
            .collect();
        serde_json::json!(items).to_string()
    }

    /// Daftar NPC sebagai JSON.
    pub fn get_npcs_json(&self) -> String {
        let npcs: Vec<_> = systems::NPCS
            .iter()
            .map(|npc| {
                serde_json::json!({
                    "id": npc.id,
                    "name": npc.name,
                    "faction": npc.faction,
                    "x": npc.x,
                    "z": npc.z,
                    "affinity": self.world.relations.get(npc.id),
                })
            })
            .collect();
        serde_json::json!(npcs).to_string()
    }

    pub fn get_day(&self) -> u32 {
        self.world.state.day
    }

    pub fn get_clock_label(&self) -> String {
        self.world.clock_label()
    }

    pub fn get_prompt(&self) -> String {
        self.world.prompt()
    }

    pub fn get_toast(&self) -> String {
        self.world.toast_visible().to_string()
    }

    pub fn get_pos_x(&self) -> f32 {
        self.world.player.pos.x
    }

    pub fn get_pos_z(&self) -> f32 {
        self.world.player.pos.y
    }

    // -------------------------------------------------------------- jembatan

    pub fn near_bridge(&self) -> bool {
        self.world.near_bridge()
    }

    pub fn bridge_open(&self) -> bool {
        self.world.bridge.open
    }

    /// Papan (shard) yang dimiliki sebagai JSON `[[x, y], ...]`.
    pub fn bridge_shards_json(&self) -> String {
        let shards: Vec<[f64; 2]> = self
            .world
            .bridge
            .shards
            .iter()
            .map(|shard| [shard.0[0], shard.0[1]])
            .collect();
        serde_json::json!(shards).to_string()
    }

    /// Vektor target jembatan sebagai JSON `[x, y]`.
    pub fn bridge_target_json(&self) -> String {
        let target = self.world.bridge.target;
        serde_json::json!([target.0[0], target.0[1]]).to_string()
    }

    /// Coba bangun jembatan; `true` bila koordinat tepat.
    pub fn try_open_bridge(&mut self, first: usize, second: usize, c1: f64, c2: f64) -> bool {
        self.world.try_open_bridge(first, second, c1, c2).is_ok()
    }

    /// Pesan kesalahan percobaan jembatan terakhir (kosong bila sukses).
    pub fn bridge_message(&self) -> String {
        self.world
            .bridge
            .last
            .and_then(|report| report.error)
            .map(|error| error.message().to_string())
            .unwrap_or_default()
    }

    /// Ringkasan data aljabar linear (cuaca, ruang gema, Meja Tuning) sebagai JSON.
    pub fn codex_json(&self) -> String {
        let weather = &self.world.weather;
        let dungeon = &self.world.dungeon;
        let dungeon_summary = dungeon.summary(dungeon::STATE_GATE);
        let tuning = &self.world.tuning;
        let last = self.world.last_tuning.as_ref();
        let json = serde_json::json!({
            "weather": {
                "state": weather.state().name(),
                "matrix": matrix_rows(&weather.matrix()),
                "stationary": weather.stationary(),
            },
            "dungeon": {
                "matrix": matrix_rows(dungeon.matrix()),
                "p_stairs": dungeon_summary.p_stairs,
                "p_trap": dungeon_summary.p_trap,
                "p_home": dungeon_summary.p_home,
                "expected_steps": dungeon_summary.expected_steps,
            },
            "tuning": {
                "ingredients": tuning.ingredients.iter().map(|v| v.coords()).collect::<Vec<_>>(),
                "rank": tuning.rank(),
                "last_target": last.map(|report| report.target.coords()),
                "last_coeffs": last.map(|report| report.coeffs.clone()),
                "last_residual": last.map(|report| report.residual_norm),
            },
            "depth": {
                "index": self.world.depth,
                "name": depth::layer(self.world.depth).name,
                "cleared": self.world.cleared,
            },
            "gate": {
                "matrix": self.world.gate.matrix_rows(),
                "open": self.world.gate.open,
            },
            "quest": self.world.quests.active_summary(),
            "ending": self.world.ending.label(),
        });
        json.to_string()
    }

    // -------------------------------------------------------------- simpan/muat

    pub fn save_json(&self) -> String {
        serde_json::to_string(&self.world.save()).unwrap_or_default()
    }

    /// Muat state dari JSON; mengembalikan `false` bila JSON tidak valid.
    pub fn load_json(&mut self, json: &str) -> bool {
        match serde_json::from_str::<SaveState>(json) {
            Ok(state) => {
                self.world.load(&state);
                self.world.toast("Progres dimuat dari simpanan.");
                self.draw();
                true
            }
            Err(_) => false,
        }
    }
}

impl GameEngine {
    fn draw(&mut self) {
        scene::render(&self.world, &self.assets, &mut self.canvas);
    }
}

/// Baris-baris matriks sebagai `Vec<Vec<f64>>` untuk serialisasi JSON.
fn matrix_rows(m: &linalg::Matrix) -> Vec<Vec<f64>> {
    (0..m.rows()).map(|r| m.row(r).to_vec()).collect()
}

impl Default for GameEngine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn engine_baru_merender_frame_lengkap() {
        let engine = GameEngine::new();
        assert_eq!(engine.get_view_width(), VIEW_W);
        assert_eq!(engine.get_view_height(), VIEW_H);
        assert!(!engine.canvas.pixels.is_empty());
        assert_eq!(engine.get_hp(), 10);
    }

    #[test]
    fn save_json_lalu_load_json_bolak_balik() {
        let mut engine = GameEngine::new();
        engine.world.state.wheat = 12;
        engine.world.state.day = 4;
        engine.world.player.pos = math::Vec2::new(7.0, -3.0);
        let json = engine.save_json();

        let mut fresh = GameEngine::new();
        assert!(fresh.load_json(&json));
        assert_eq!(fresh.get_wheat(), 12);
        assert_eq!(fresh.get_day(), 4);
        assert!((fresh.get_pos_x() - 7.0).abs() < 1e-4);
        assert!((fresh.get_pos_z() - -3.0).abs() < 1e-4);
    }

    #[test]
    fn load_json_menolak_json_rusak() {
        let mut engine = GameEngine::new();
        assert!(!engine.load_json("{rusak"));
        assert!(!engine.load_json("null"));
    }
}
