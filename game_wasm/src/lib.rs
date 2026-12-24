//! Engine game V-Resonance untuk WebAssembly.
//!
//! Seluruh simulasi dan render sprite stacking berjalan di Rust; JavaScript
//! hanya meneruskan input, membaca framebuffer, dan memperbarui HUD DOM.

mod assets;
mod atmosphere;
mod bridge;
mod cast;
mod combat;
mod depth;
mod dungeon;
mod expedition;
mod gate;
mod interior;
mod landscape;
mod lumi;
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
    accumulated_time: f64,
    assets: Assets,
    canvas: Canvas,
}

#[wasm_bindgen]
impl GameEngine {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        let mut engine = Self {
            world: World::new(),
            accumulated_time: 0.,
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

    pub fn wildlife_json(&self) -> String {
        let mut points = Vec::new();
        if !self.world.in_abyss {
            for (i, pos) in cast::DENS.iter().enumerate() {
                points.push((cast::NAMES[i],pos.x,pos.y));
            }
            if self.world.deer_visible() {
                points.push((cast::NAMES[3],cast::DEER.x,cast::DEER.y));
            }
        }
        serde_json::json!(points).to_string()
    }

    pub fn character_list(&self) -> String {
        let people: Vec<_> = systems::NPCS.iter().map(|n| {
            (n.name, n.abyss_depth.map_or(0, |i| i + 1))
        }).collect();
        serde_json::json!({"people": people, "creatures": cast::NAMES}).to_string()
    }

    /// Disposable tour instance only. Never load this encounter into a saved game.
    pub fn preview_character(&mut self, index: usize, monster: bool) -> bool {
        let w = &mut self.world;
        let pos = if monster {
            if index >= cast::NAMES.len() || index / 4 != if w.in_abyss { w.depth + 1 } else { 0 } {
                return false;
            }
            if index == 3 {
                w.state.time_of_day = 0.875;
                cast::DEER
            } else if index < 3 {
                let p = cast::DENS[index];
                w.wild_cooldown[index] = 0.;
                p
            } else {
                let p = math::Vec2::new(0., world::ABYSS_ALTAR_Z);
                if index % 4 == 3 {
                    w.spawn_boss();
                } else {
                    w.spawn_slime(p.x, p.y, false);
                    let e = w.enemies.last_mut().unwrap();
                    e.form = Some(index as u8);
                    e.tactics.kind = [combat::Kind::Charger, combat::Kind::Shooter, combat::Kind::Guard][index % 4];
                }
                p
            }
        } else {
            let Some(npc) = systems::NPCS.get(index).filter(|n| w.npc_on_map(n)) else { return false; };
            w.npc_pos(npc)
        };
        let distance = if monster && index != 3 { 6. } else { 2.1 };
        let (sin,cos) = w.cam_yaw.sin_cos();
        w.player.pos = pos.add(math::Vec2::new(-distance * cos, distance * sin));
        w.journal.facing = math::Vec2::new(cos, -sin);
        self.draw();
        true
    }

    pub fn lumi_trial() -> Self {
        let mut game = Self::new();
        game.world.prepare_lumi_trial();
        game.draw();
        game
    }

    pub fn attack_at(&mut self, x: f32, y: f32) -> bool {
        if !x.is_finite() || !y.is_finite() {
            return false;
        }
        let cam = render::Camera {
            focus: self.world.player.pos,
            yaw: self.world.cam_yaw,
            zoom: self.world.zoom,
            view_w: self.canvas.w as f32,
            view_h: self.canvas.h as f32,
        };
        let (wx, wz) = cam.unproject(x, y);
        let aim = math::Vec2::new(wx, wz).sub(cam.focus).normalize_or_zero();
        self.world.begin_attack(aim)
    }

    pub fn use_potion(&mut self) {
        self.world.use_potion();
    }

    // -------------------------------------------------------------- loop

    pub fn update(&mut self, dt: f32) {
        const STEP: f64 = 1.0 / 60.0;
        if dt.is_finite() && dt > 0. {
            // Keep the clock in real time even on slow frames; cap physics catch-up.
            if dt > 0.1 {
                self.world
                    .advance_time((f64::from(dt) - 0.1) / world::DAY_LENGTH);
            }
            self.accumulated_time += f64::from(dt.min(0.1));
            while self.accumulated_time >= STEP {
                self.world.update(STEP as f32);
                self.accumulated_time -= STEP;
            }
        }
        self.draw();
    }

    // -------------------------------------------------------------- render

    pub fn get_buffer_ptr(&self) -> *const u8 {
        self.canvas.pixels.as_ptr()
    }

    pub fn get_view_width(&self) -> usize {
        self.canvas.w
    }

    pub fn get_view_height(&self) -> usize {
        self.canvas.h
    }

    pub fn resize(&mut self, width: usize, height: usize) {
        let w = width.clamp(64, 1024);
        let h = height.clamp(64, 1024);
        if self.canvas.w != w || self.canvas.h != h {
            self.canvas = Canvas::new(w, h);
            self.draw();
        }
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

    pub fn landscape_json(&self) -> String {
        serde_json::json!({"stops":landscape::stops(&self.world),
            "paths":landscape::routes(self.world.depth),"link":landscape::LINK})
        .to_string()
    }

    pub fn entrances_json(&self) -> String {
        let doors: Vec<_> = interior::buildings(self.world.journal.clinic)
            .map(|h| (h.name, h.door.x, h.door.y))
            .collect();
        serde_json::to_string(&doors).unwrap_or_default()
    }
    pub fn field_info(&self) -> String {
        self.world.field_info().to_string()
    }
    pub fn dodge(&mut self) {
        self.world.dodge();
    }
    pub fn travel(&mut self, index: usize) -> bool {
        self.world.travel(index)
    }
    pub fn choose_crop(&mut self, index: u8) {
        self.world.journal.crop = index.min(2);
    }
    pub fn mark(&mut self, x: f32, z: f32) {
        let limit = if self.world.in_abyss {
            world::ABYSS_LIMIT
        } else {
            world::WORLD_LIMIT
        };
        self.world.journal.marker = if x.is_finite() && z.is_finite() {
            Some((
                self.world.in_abyss,
                x.clamp(-limit, limit),
                z.clamp(-limit, limit),
            ))
        } else {
            None
        };
    }
    pub fn align_prism(&mut self, axis: u8, turns: i32, reflect: bool, scale: i32) -> bool {
        self.world.solve_prism(axis, turns, reflect, scale)
    }
    pub fn get_depth_name(&self) -> String {
        if let Some(h) = self.world.room() {
            return h.name.to_string();
        }
        for &(name, x, z) in landscape::stops(&self.world) {
            if self.world.player.pos.distance_to(math::Vec2::new(x, z)) < 11. {
                return name.into();
            }
        }
        let layer = depth::layer(self.world.depth);
        if self.world.in_abyss {
            format!("Abyss · {} ({})", layer.name, layer.theme)
        } else {
            "Desa".into()
        }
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
                    "near": self.world.near_station(recipe.station),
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
            .filter(|npc| self.world.npc_on_map(npc))
            .map(|npc| {
                serde_json::json!({
                    "id": npc.id,
                    "name": npc.name,
                    "faction": npc.faction,
                    "x": self.world.npc_pos(npc).x,
                    "z": self.world.npc_pos(npc).y,
                    "affinity": self.world.relations.get(npc.id),
                })
            })
            .collect();
        serde_json::json!(npcs).to_string()
    }

    pub fn get_day(&self) -> u32 {
        self.world.state.day
    }

    pub fn storm_cycle(&self) -> f32 {
        if !self.world.in_abyss
            && self.world.journal.visit.is_none()
            && self.world.weather.state() == weather::WeatherState::Badai
        {
            self.world.elapsed.rem_euclid(11.7)
        } else {
            -1.
        }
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
            Ok(mut state) => {
                state.migrate_coordinates();
                self.world.load(&state);
                self.accumulated_time = 0.;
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
    fn resize_memperbarui_viewport_dan_buffer() {
        let mut engine = GameEngine::new();
        engine.resize(400, 225);
        assert_eq!(engine.get_view_width(), 400);
        assert_eq!(engine.get_view_height(), 225);
        assert_eq!(engine.canvas.pixels.len(), 400 * 225 * 4);
        engine.resize(80, 80);
        assert_eq!((engine.get_view_width(), engine.get_view_height()), (80, 80));
        assert_eq!(engine.get_buffer_ptr() as usize % 4, 0);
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
    fn legacy_map_positions_scale_only_on_first_load() {
        let mut g = GameEngine::new();
        assert!(g.load_json(
            r#"{"version":4,"in_abyss":true,"px":9,"pz":2,"expedition":{"marker":[false,-24,6]}}"#
        ));
        assert!(g.world.near_prism());
        assert_eq!(g.world.journal.marker, Some((false, -96., 24.)));
        let upgraded = g.save_json();
        assert!(g.load_json(&upgraded));
        assert!(g.world.near_prism());
        assert_eq!(g.world.journal.marker, Some((false, -96., 24.)));
        assert_eq!(world::ABYSS_LIMIT * 2., 112.);
        assert_eq!(world::WORLD_LIMIT * 2., 608.);
    }

    #[test]
    fn load_json_menolak_json_rusak() {
        let mut engine = GameEngine::new();
        assert!(!engine.load_json("{rusak"));
        assert!(!engine.load_json("null"));
    }
}
