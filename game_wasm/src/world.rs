//! State dan simulasi dunia V-Resonance: pemain, kebun, musuh, waktu, combat.
//!
//! Seluruh logika permainan hidup di sini (di dalam WASM); JavaScript hanya
//! meneruskan input dan menggambar hasil render ke canvas.

use std::cell::Cell;

use linalg::RVec;

use crate::bridge::{Bridge, BridgeError};
use crate::depth::{decide_ending, layer, Ending, FINAL_DEPTH};
use crate::dungeon::{DungeonMap, STATE_HOME, STATE_NAMES, STATE_STAIRS, STATE_TRAP};
use crate::gate::EigenGate;
use crate::math::Vec2;
use crate::river::{River, BRIDGE_Z, WASH_OUT_SECS};
use crate::save::{PlotSave, SaveState, SAVE_VERSION};
use crate::systems::{
    item_def, npc_def, recipes_at, Equipment, Inventory, QuestEvent, QuestLog, Relations, Station,
    NPCS, RECIPES,
};
use crate::tuning::{TuningReport, TuningTable};
use crate::weather::Weather;
use crate::wind::Wind;

pub const WORLD_LIMIT: f32 = 304.0;
pub const DAY_LENGTH: f64 = 1440.0;

pub const ABYSS_LIMIT: f32 = 56.0;
pub const ABYSS_EXIT_Z: f32 = 40.0;
pub const ABYSS_ALTAR_Z: f32 = -20.0;
pub const PORTAL_X: f32 = -96.0;
pub const PORTAL_Z: f32 = 24.0;
pub const HOUSE_X: f32 = 40.0;
pub const HOUSE_Z: f32 = -32.0;

pub const TREE_SPOTS: [(f32, f32); 10] = [
    (-80.0, -56.0),
    (-108.0, 33.0),
    (-8.0, -72.0),
    (64.0, 40.0),
    (88.0, -16.0),
    (72.0, 72.0),
    (-16.0, 80.0),
    (104.0, 24.0),
    (-72.0, -96.0),
    (32.0, -64.0),
];

pub const PLOT_COUNT: usize = 6;
pub const PLAYER_SPEED: f32 = 7.0;
pub const ATTACK_RANGE: f32 = 3.2;
pub const ATTACK_CD: f32 = 0.60;
pub const IMPACT_AT: f32 = 0.27;
pub const ATTACK_DAMAGE: i32 = 2;
pub const CHASE_RANGE: f32 = 10.0;
pub const CHASE_SPEED: f32 = 2.4;
pub const WANDER_SPEED: f32 = 0.8;
pub const ENEMY_ATTACK_RANGE: f32 = 1.5;
pub const ENEMY_ATTACK_CD: f32 = 1.2;
pub const GROW_STAGE_SECS: f32 = 8.0;
pub const INTERACT_PLOT_RANGE: f32 = 2.0;
pub const INTERACT_PORTAL_RANGE: f32 = 3.0;
pub const MAX_ENEMIES: usize = 6;
pub const ZOOM_MIN: f32 = 0.6;
pub const ZOOM_MAX: f32 = 2.2;

/// Jarak maksimum ke Meja Tuning (di rumah) agar tombol T berfungsi.
pub const TUNE_RANGE: f32 = 3.5;

/// Jarak interaksi dengan stasiun crafting dan NPC.
pub const INTERACT_STATION_RANGE: f32 = 2.6;
pub const INTERACT_NPC_RANGE: f32 = 2.2;

/// Posisi stasiun crafting di dunia.
pub const WORKBENCH_POS: (f32, f32) = (HOUSE_X + 2.5, HOUSE_Z + 2.0);
pub const FURNACE_POS: (f32, f32) = (HOUSE_X - 2.5, HOUSE_Z + 2.0);
pub const ALTAR_POS: (f32, f32) = (PORTAL_X + 4.0, PORTAL_Z - 2.0);

/// Posisi Gerbang Eigen (di uji dengan tombol T).
pub const GATE_POS: (f32, f32) = (PORTAL_X - 5.0, PORTAL_Z + 3.0);
pub const GATE_RANGE: f32 = 3.0;

pub const BTN_UP: u8 = 1 << 0;
pub const BTN_DOWN: u8 = 1 << 1;
pub const BTN_LEFT: u8 = 1 << 2;
pub const BTN_RIGHT: u8 = 1 << 3;

#[derive(Clone, Debug)]
pub struct GameState {
    pub hp: i32,
    pub max_hp: i32,
    pub seeds: i32,
    pub wheat: i32,
    pub crystal: i32,
    pub potion: i32,
    pub day: u32,
    pub time_of_day: f64,
    pub wave_active: bool,
}

#[derive(Clone, Debug)]
pub struct Player {
    pub pos: Vec2,
    pub anim_timer: f32,
    pub attack_cd: f32,
    pub invuln: f32,
    pub moving: bool,
}

#[derive(Clone, Debug)]
pub struct Plot {
    pub x: f32,
    pub z: f32,
    pub planted: bool,
    pub stage: u8,
    pub timer: f32,
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Enemy {
    /// Row of the creature atlas. Legacy encounters retain their original art.
    #[serde(default)]
    pub form: Option<u8>,
    pub x: f32,
    pub z: f32,
    pub hp: i32,
    pub atk_cd: f32,
    pub hit_flash: f32,
    pub wander: Vec2,
    pub wander_timer: f32,
    pub tactics: crate::combat::Tactics,
    pub from_wave: bool,
    pub boss: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Drop {
    pub x: f32,
    pub z: f32,
    /// Lama item sudah hanyut di sungai (untuk terdampar di tepi).
    pub in_river: f32,
}

pub struct World {
    pub impact: Option<(u8, f32)>,
    pub wild_cooldown: [f32; 3],
    pub journal: crate::expedition::Journal,
    pub dash_left: f32,
    pub dash_direction: Vec2,
    pub drift: Vec2,
    pub bolts: Vec<crate::combat::Bolt>,
    pub state: GameState,
    pub player: Player,
    pub plots: Vec<Plot>,
    pub in_abyss: bool,
    inactive_enemies: Vec<Enemy>,
    inactive_drops: Vec<Drop>,
    inactive_wave: bool,
    pub enemies: Vec<Enemy>,
    pub drops: Vec<Drop>,
    pub weather: Weather,
    pub wind: Wind,
    pub river: River,
    pub bridge: Bridge,
    pub dungeon: DungeonMap,
    pub tuning: TuningTable,
    pub last_tuning: Option<TuningReport>,
    // --- sistem RPG ---
    pub coins: i32,
    pub inventory: Inventory,
    pub equipment: Equipment,
    pub quests: QuestLog,
    pub relations: Relations,
    // --- kedalaman, gerbang eigen, ending ---
    pub depth: usize,
    pub cleared: [bool; 5],
    pub ending: Ending,
    pub gate: EigenGate,
    pub cam_yaw: f32,
    pub zoom: f32,
    pub input_mask: u8,
    pub toast_text: String,
    pub toast_timer: f32,
    pub spawn_timer: f32,
    pub attack_flash: f32,
    pub elapsed: f32,
    rng: Cell<u32>,
}

fn xorshift(state: &mut u32) -> f32 {
    *state ^= *state << 13;
    *state ^= *state >> 17;
    *state ^= *state << 5;
    (*state >> 8) as f32 / 16_777_216.0
}

impl World {
    pub fn new() -> Self {
        let mut plots = Vec::with_capacity(PLOT_COUNT);
        for i in 0..PLOT_COUNT {
            plots.push(Plot {
                x: 40.0 + (i % 3) as f32 * 2.6,
                z: 36.0 + (i / 3) as f32 * 2.6,
                planted: false,
                stage: 0,
                timer: 0.0,
            });
        }
        Self {
            impact: None,
            wild_cooldown: [0.; 3],
            state: GameState {
                hp: 10,
                max_hp: 10,
                seeds: 6,
                wheat: 0,
                crystal: 0,
                potion: 1,
                day: 1,
                time_of_day: 0.25,
                wave_active: false,
            },
            player: Player {
                pos: Vec2::ZERO,
                anim_timer: 0.0,
                attack_cd: 0.0,
                invuln: 0.0,
                moving: false,
            },
            plots,
            journal: Default::default(),
            dash_left: 0.,
            dash_direction: Vec2::ZERO,
            drift: Vec2::ZERO,
            bolts: vec![],
            in_abyss: false,
            inactive_enemies: Vec::new(),
            inactive_drops: Vec::new(),
            inactive_wave: false,
            enemies: Vec::new(),
            drops: Vec::new(),
            weather: Weather::new(),
            wind: Wind::new(),
            river: River::new(),
            bridge: Bridge::new(),
            dungeon: DungeonMap::new(),
            tuning: TuningTable::new(RVec([0.0; 3])),
            last_tuning: None,
            coins: 0,
            inventory: Inventory::default(),
            equipment: Equipment::default(),
            quests: QuestLog::new(),
            relations: Relations::default(),
            depth: 0,
            cleared: [false; 5],
            ending: Ending::None,
            gate: EigenGate::new(),
            cam_yaw: 0.0,
            zoom: 1.0,
            input_mask: 0,
            toast_text: String::new(),
            toast_timer: 0.0,
            spawn_timer: 4.0,
            attack_flash: 0.0,
            elapsed: 0.0,
            rng: Cell::new(0x1234_5678),
        }
    }

    // ------------------------------------------------------------- input & kamera

    pub fn set_input(&mut self, mask: u8) {
        self.input_mask = mask;
    }

    pub fn rotate_camera(&mut self, delta: f32) {
        if self.journal.visit.is_none() && delta.is_finite() {
            self.cam_yaw = (self.cam_yaw + delta).rem_euclid(std::f32::consts::TAU);
        }
    }

    pub fn zoom_camera(&mut self, delta: f32) {
        if self.journal.visit.is_none() && delta.is_finite() {
            self.zoom = (self.zoom + delta).clamp(ZOOM_MIN, ZOOM_MAX);
        }
    }

    /// Arah gerak di dunia dari input pemain, relatif terhadap kamera.
    ///
    /// Input dibaca dalam ruang layar (W = atas), lalu diputar balik dengan
    /// `R(-yaw)` supaya "atas" di layar selalu menjadi arah gerak pemain
    /// berapa pun rotasi kameranya. Normalisasi dilakukan di ruang layar agar
    /// kecepatan diagonal tetap konsisten.
    pub(crate) fn input_direction(&self) -> Vec2 {
        let mut screen = Vec2::ZERO;
        if self.input_mask & BTN_UP != 0 {
            screen.y -= 1.0;
        }
        if self.input_mask & BTN_DOWN != 0 {
            screen.y += 1.0;
        }
        if self.input_mask & BTN_LEFT != 0 {
            screen.x -= 1.0;
        }
        if self.input_mask & BTN_RIGHT != 0 {
            screen.x += 1.0;
        }
        let screen = screen.normalize_or_zero();
        if self.journal.visit.is_some() {
            return screen;
        }
        if screen.norm() < 1e-6 {
            return Vec2::ZERO;
        }
        let (sin, cos) = self.cam_yaw.sin_cos();
        Vec2::new(
            screen.x * cos + screen.y * sin,
            -screen.x * sin + screen.y * cos,
        )
    }

    // ------------------------------------------------------------- waktu dunia

    pub fn light(&self) -> f32 {
        if self.in_abyss {
            return 1.;
        }
        let sun = ((self.state.time_of_day - 0.25) * std::f64::consts::TAU).sin() as f32;
        let t = ((sun + 0.32) / 0.82).clamp(0., 1.);
        0.42 + 0.58 * t * t * (3. - 2. * t)
    }

    pub fn time_label(&self) -> &'static str {
        match (self.state.time_of_day * 24.) as u8 {
            6..=9 => "Pagi",
            10..=14 => "Siang",
            15..=17 => "Sore",
            _ => "Malam",
        }
    }

    pub fn clock_label(&self) -> String {
        let minutes = (self.state.time_of_day * 1440.) as u32;
        format!(
            "Hari {} · {} · {} · {:02}:{:02}",
            self.state.day,
            self.time_label(),
            self.weather.state().name(),
            minutes / 60,
            minutes % 60
        )
    }

    // Eight forecasts per day. Count crossed boundaries, including midnight.
    pub(crate) fn advance_time(&mut self, fraction: f64) {
        if !fraction.is_finite() || fraction <= 0. {
            return;
        }
        let prev = self.state.time_of_day;
        let next = prev + fraction;
        let changes = (next * 8.).floor() - (prev * 8.).floor();
        self.state.day = self.state.day.saturating_add(next.floor() as u32);
        self.state.time_of_day = next.fract();
        for _ in 0..(changes as usize).min(100) {
            let u = self.rng_next();
            self.weather.advance(u);
        }
    }

    /// Kualitas perawatan kebun 0..1: rata-rata pertumbuhan petak yang ditanami.
    pub fn garden_care(&self) -> f32 {
        let total: f32 = self
            .plots
            .iter()
            .map(|plot| {
                if plot.planted {
                    (plot.stage as f32 + 1.0) / 4.0
                } else {
                    0.0
                }
            })
            .sum();
        total / PLOT_COUNT as f32
    }

    // ------------------------------------------------------------- update

    pub fn update(&mut self, dt: f32) {
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        let dt = dt.min(0.1);
        self.elapsed += dt;
        self.impact = self.impact.and_then(|(id, age)| (age + dt < 0.6).then_some((id, age + dt)));

        // Waktu dunia (dan cuaca setiap tiga jam).
        self.weather.set_care(self.garden_care());
        self.advance_time(dt as f64 / DAY_LENGTH);

        // Angin mengikuti cuaca dan berputar pelan.
        self.wind.update(dt, self.weather.state());

        // Cooldown pemain dan efek.
        self.advance_attack(dt);
        self.player.invuln = (self.player.invuln - dt).max(0.0);
        self.attack_flash = (self.attack_flash - dt * 5.0).max(0.0);
        if self.toast_timer > 0.0 {
            self.toast_timer -= dt;
        }

        // Pertumbuhan tanaman, dipercepat/diperlambat cuaca.
        let growth = self.weather.growth_multiplier();
        for (i, plot) in self.plots.iter_mut().enumerate() {
            if !plot.planted || plot.stage >= 3 {
                continue;
            }
            plot.timer += dt * growth * [1., 1.4, 0.75][self.journal.planted[i].min(2) as usize];
            if plot.timer >= GROW_STAGE_SECS {
                plot.timer = 0.0;
                plot.stage += 1;
            }
        }

        if self.journal.visit.is_some() {
            self.walk_inside(dt);
            return;
        }
        let limit = if self.in_abyss {
            ABYSS_LIMIT
        } else {
            WORLD_LIMIT
        };
        // Gerak pemain, dimodulasi angin dan dihalangi sungai.
        let move_dir = self.input_direction();
        let outer = self.in_abyss && self.player.pos.x.abs() > 2.4;
        if let Some(i) = self.nearby_site() {
            self.journal.visited[i] = true;
        }
        let regen = if self.equipment.accessory.as_deref() == Some("farmer_ring") {
            26.
        } else {
            17.
        };
        if !(outer && self.depth == 4) {
            self.journal.stamina = (self.journal.stamina + regen * dt).min(100.);
        }
        if outer && self.depth == 2 {
            self.journal.stamina = (self.journal.stamina - 25. * dt).max(0.);
        }
        let mut velocity = move_dir.scale(PLAYER_SPEED * self.wind.speed_factor(move_dir));
        if outer {
            match self.depth {
                0 => velocity = velocity.scale(0.7),
                1 => velocity.x += 2.,
                3 => {
                    self.drift = self
                        .drift
                        .add(velocity.sub(self.drift).scale(1. - (-3. * dt).exp()));
                    velocity = self.drift;
                }
                _ => {}
            }
        } else {
            self.drift = Vec2::ZERO;
        }
        if move_dir.norm() > 0. && self.dash_left <= 0. && self.player.attack_cd <= 0. {
            self.journal.facing = move_dir;
        }
        let mut step = velocity.scale(dt);
        if self.dash_left > 0. {
            let t = self.dash_left.min(dt);
            step = self
                .dash_direction
                .scale(22. * t)
                .add(velocity.scale(dt - t));
            self.dash_left -= t;
        }
        self.player.moving = step.norm() > 0.;
        if self.player.moving {
            let mut next = self.player.pos.add(step);
            // Coba tiap sumbu terpisah agar pemain meluncur di tepian sungai.
            if !self.in_abyss
                && self
                    .river
                    .blocks(next.x, self.player.pos.y, self.bridge.open)
            {
                next.x = self.player.pos.x;
            }
            if !self.in_abyss && self.river.blocks(next.x, next.y, self.bridge.open) {
                next.y = self.player.pos.y;
            }
            self.player.pos = next.clamped(-limit, limit);
            self.player.anim_timer += dt;
        }

        // Musuh: kejar pemain bila dekat, selain itu berkeliaran.
        let player_pos = self.player.pos;
        let mut rng = self.rng.get();
        let mut damage_taken = 0;
        let mut element = 0;
        self.update_wildlife(dt);
        for enemy in &mut self.enemies {
            if self.in_abyss || enemy.form.is_some() {
                if !self.in_abyss {
                    let here = Vec2::new(enemy.x, enemy.z);
                    let Some(home) = enemy.form.and_then(|id| crate::cast::DENS.get(id as usize)) else {
                        continue;
                    };
                    // Stay outside settlements even when a player retreats into town.
                    if home.distance_to(player_pos) > 9. || here.distance_to(*home) > 10. {
                        enemy.tactics.phase = crate::combat::Phase::Approach;
                        let delta = home.sub(here);
                        let step = delta.normalize_or_zero().scale((dt * 3.).min(delta.norm()));
                        enemy.x += step.x;
                        enemy.z += step.y;
                        enemy.hit_flash = (enemy.hit_flash - dt).max(0.);
                        continue;
                    }
                }
                if enemy.tick_tactics(dt, player_pos, &mut self.bolts, layer(self.depth).boss_hp) {
                    let amount = if enemy.boss { 3 } else { 2 };
                    if amount > damage_taken {
                        damage_taken = amount;
                        element = enemy.element();
                    }
                }
                continue;
            }
            let to_player = player_pos.sub(Vec2::new(enemy.x, enemy.z));
            let distance = to_player.norm();
            let velocity = if distance < CHASE_RANGE {
                to_player.normalize_or_zero().scale(CHASE_SPEED)
            } else {
                enemy.wander_timer -= dt;
                if enemy.wander_timer <= 0.0 {
                    enemy.wander_timer = 1.5 + xorshift(&mut rng) * 2.0;
                    let angle = xorshift(&mut rng) * std::f32::consts::TAU;
                    enemy.wander = Vec2::new(angle.cos(), angle.sin());
                }
                enemy.wander.scale(WANDER_SPEED)
            };
            enemy.x = (enemy.x + velocity.x * dt).clamp(-limit, limit);
            enemy.z = (enemy.z + velocity.y * dt).clamp(-limit, limit);
            enemy.atk_cd = (enemy.atk_cd - dt).max(0.0);
            enemy.hit_flash = (enemy.hit_flash - dt).max(0.0);
            if distance < ENEMY_ATTACK_RANGE && enemy.atk_cd <= 0.0 {
                enemy.atk_cd = ENEMY_ATTACK_CD;
                if damage_taken == 0 { damage_taken = 1; element = 5; }
            }
        }
        self.bolts.retain_mut(|b| {
            let delta = b.velocity.scale(dt);
            let offset = player_pos.sub(b.pos);
            let t = (offset.dot(delta) / delta.dot(delta).max(1e-6)).clamp(0., 1.);
            let hit = offset.sub(delta.scale(t)).norm() < 0.8;
            b.pos = b.pos.add(delta);
            b.life -= dt;
            if hit && damage_taken < 2 {
                damage_taken = 2;
                element = b.element;
            }
            !hit && b.life > 0.
        });
        self.rng.set(rng);
        if damage_taken > 0 && self.player.invuln <= 0. {
            self.impact = Some((element, 0.));
            self.damage_player(damage_taken);
        }

        // Spawn malam hari di sekitar portal.
        let night = self.time_label() == "Malam";
        self.spawn_timer -= dt;
        if !self.in_abyss && night && self.spawn_timer <= 0.0 && self.enemies.iter().filter(|e| e.form.is_none()).count() < MAX_ENEMIES {
            self.spawn_timer = 5.0;
            let ox = (self.rng_next() - 0.5) * 14.0;
            let oz = (self.rng_next() - 0.5) * 14.0;
            self.spawn_slime(PORTAL_X + ox, PORTAL_Z + oz, false);
        } else if !night {
            self.spawn_timer = self.spawn_timer.max(2.0);
        }

        // Kristal jatuhan: hanyut di sungai, terdampar di tepi, atau diambil.
        let mut i = 0;
        while i < self.drops.len() {
            let drop = &mut self.drops[i];
            if !self.in_abyss && self.river.contains(drop.x, drop.z) {
                let (x, z) = self.river.advect(drop.x, drop.z, dt);
                drop.x = x;
                drop.z = z;
                drop.in_river += dt;
                if drop.in_river >= WASH_OUT_SECS {
                    drop.x = self.river.bank_x(self.player.pos.x);
                    drop.in_river = 0.0;
                }
            } else {
                drop.in_river = 0.0;
            }
            if Vec2::new(drop.x, drop.z).distance_to(self.player.pos) < 1.6 {
                self.drops.remove(i);
                self.state.crystal += 1;
                self.toast("Kristal +1");
                self.record_quest(QuestEvent::Crystal, "crystal", 1);
            } else {
                i += 1;
            }
        }
    }

    // ------------------------------------------------------------- aksi

    fn switch_map(&mut self) {
        std::mem::swap(&mut self.enemies, &mut self.inactive_enemies);
        std::mem::swap(&mut self.drops, &mut self.inactive_drops);
        std::mem::swap(&mut self.state.wave_active, &mut self.inactive_wave);
        self.bolts.clear();
        self.impact = None;
        self.drift = Vec2::ZERO;
        self.dash_left = 0.;
        self.player.attack_cd = 0.;
        self.in_abyss = !self.in_abyss;
        self.player.pos = if self.in_abyss {
            Vec2::new(0.0, ABYSS_EXIT_Z - 1.5)
        } else {
            Vec2::new(PORTAL_X, PORTAL_Z + 1.5)
        };
        self.attack_flash = 0.0;
    }

    pub fn interact(&mut self) {
        if let Some(note) = self.trail_note() {
            self.toast(note);
            return;
        }
        if self.deer_visible() && self.player.pos.distance_to(crate::cast::DEER) < 2.5 {
            self.impact = Some((11, 0.));
            self.toast("Rusa lentera · Cahaya tanduknya menuntunmu pulang.");
            return;
        }
        if self.at_memorial() {
            self.toast("Taman Kenangan · Untuk para perintis Lembah Resonansi.");
            return;
        }
        if self.use_room() {
            return;
        }
        if self.in_abyss {
            if self.player.pos.distance_to(crate::expedition::ARCH) < 2. {
                if self.journal.prism[self.depth] {
                    self.player.pos = Vec2::new(0., ABYSS_ALTAR_Z + 2.2);
                    self.toast("Gerbang prisma menuju altar. Tekan E untuk memulai tantangan.");
                } else {
                    self.toast("Selaraskan prisma timur untuk membuka gerbang.");
                }
                return;
            }
            if self.player.pos.distance_to(Vec2::new(0.0, ABYSS_EXIT_Z)) < INTERACT_PORTAL_RANGE {
                self.switch_map();
                self.toast("Kembali ke desa.");
            } else if self.player.pos.distance_to(Vec2::new(0.0, ABYSS_ALTAR_Z))
                < INTERACT_PORTAL_RANGE
                && !self.has_boss()
            {
                self.start_wave();
            } else if let Some(npc) = self.nearest_npc() {
                self.talk_to(npc.id);
            }
            return;
        }
        if let Some(i) = self.nearby_site() {
            self.district_service(i);
            return;
        }
        if let Some(index) = self.nearest_plot() {
            let message;
            let mut harvested = false;
            {
                let plot = &mut self.plots[index];
                if !plot.planted {
                    if self.state.seeds <= 0 {
                        message = "Benih habis.";
                    } else {
                        self.journal.planted[index] = self.journal.crop;
                        self.state.seeds -= 1;
                        plot.planted = true;
                        plot.stage = 0;
                        plot.timer = 0.0;
                        message = ["Gandum ditanam.", "Herba ditanam.", "Umbi tempa ditanam."]
                            [self.journal.crop as usize];
                    }
                } else if plot.stage >= 3 {
                    match self.journal.planted[index] {
                        1 => self.state.potion += 1,
                        2 => self.state.crystal += 2,
                        _ => self.state.wheat += 2,
                    }
                    self.state.seeds += 1;
                    plot.planted = false;
                    plot.stage = 0;
                    plot.timer = 0.0;
                    harvested = self.journal.planted[index] == 0;
                    message = [
                        "Panen: gandum +2, benih +1.",
                        "Herba menjadi 1 ramuan, benih +1.",
                        "Umbi tempa menghasilkan 2 kristal, benih +1.",
                    ][self.journal.planted[index] as usize];
                } else {
                    message = "Tanaman belum siap dipanen.";
                }
            }
            self.toast(message);
            if harvested {
                self.record_quest(QuestEvent::Harvest, "wheat", 1);
            }
            return;
        }
        if Vec2::new(PORTAL_X, PORTAL_Z).distance_to(self.player.pos) < INTERACT_PORTAL_RANGE {
            self.switch_map();
            self.toast("Memasuki Abyss.");
            return;
        }
        if let Some(npc) = self.nearest_npc() {
            if npc.id == "mira" && self.journal.contract == 0 {
                self.journal.contract = 1;
                self.toast("Pesanan Mira: bawa 2 gandum ke Toran. Hadiah 12 koin dan ramuan.");
            } else {
                self.talk_to(npc.id);
            }
            return;
        }
        if let Some(station) = self.nearest_station() {
            self.craft(station);
        }
    }

    // ------------------------------------------------------------- sistem RPG

    fn nearest_station(&self) -> Option<Station> {
        [
            (Station::Workbench, WORKBENCH_POS),
            (Station::Furnace, FURNACE_POS),
            (Station::Altar, ALTAR_POS),
        ]
        .into_iter()
        .find(|(_, (x, z))| Vec2::new(*x, *z).distance_to(self.player.pos) < INTERACT_STATION_RANGE)
        .map(|(station, _)| station)
    }

    pub fn npc_on_map(&self, npc: &crate::systems::NpcDef) -> bool {
        npc.abyss_depth == self.in_abyss.then_some(self.depth)
    }

    fn nearest_npc(&self) -> Option<&'static crate::systems::NpcDef> {
        let station_distance = [WORKBENCH_POS, FURNACE_POS, ALTAR_POS]
            .iter()
            .map(|&(x, z)| Vec2::new(x, z).distance_to(self.player.pos))
            .fold(f32::INFINITY, f32::min);
        NPCS.iter().filter(|npc| self.npc_on_map(npc))
            .filter(|npc| {
                let d = self.npc_pos(npc).distance_to(self.player.pos);
                d < INTERACT_NPC_RANGE && (self.in_abyss || d <= station_distance)
            })
            .min_by(|a, b| {
                self.npc_pos(a)
                    .distance_to(self.player.pos)
                    .total_cmp(&self.npc_pos(b).distance_to(self.player.pos))
            })
    }

    fn can_afford(&self, recipe: &crate::systems::Recipe) -> bool {
        recipe
            .cost
            .iter()
            .all(|(id, amount)| self.have_count(id) >= *amount)
    }

    /// Jumlah bahan yang dimiliki (wallet kebun atau inventori).
    pub fn have_count(&self, id: &str) -> i32 {
        match id {
            "coins" => self.coins,
            "wheat" => self.state.wheat,
            "crystal" => self.state.crystal,
            "seeds" => self.state.seeds,
            _ => self.inventory.count(id),
        }
    }

    /// Apakah pemain cukup dekat dengan stasiun tertentu?
    pub fn near_station(&self, station: Station) -> bool {
        if self.journal.visit.is_some() {
            return false;
        }
        if self.in_abyss {
            return false;
        }
        let (x, z) = match station {
            Station::Workbench => WORKBENCH_POS,
            Station::Furnace => FURNACE_POS,
            Station::Altar => ALTAR_POS,
        };
        Vec2::new(x, z).distance_to(self.player.pos) < INTERACT_STATION_RANGE
    }

    fn pay(&mut self, recipe: &crate::systems::Recipe) {
        for (id, amount) in recipe.cost {
            match *id {
                "coins" => self.coins -= amount,
                "wheat" => self.state.wheat -= amount,
                "crystal" => self.state.crystal -= amount,
                "seeds" => self.state.seeds -= amount,
                _ => {
                    self.inventory.remove(id, *amount);
                }
            }
        }
    }

    /// Tambahkan hadiah; sumber daya wallet tetap di `GameState`.
    fn grant(&mut self, id: &str, count: i32) {
        match id {
            "potion" => self.state.potion += count,
            "wheat" => self.state.wheat += count,
            "crystal" => self.state.crystal += count,
            "seeds" => self.state.seeds += count,
            _ => {
                self.inventory.add(id, count);
            }
        }
    }

    fn record_quest(&mut self, event: QuestEvent, target: &str, n: u32) {
        let finished = self.quests.record(event, target, n);
        for def in finished {
            self.coins += def.coins;
            if let Some(item) = def.item {
                self.grant(item, 1);
            }
            self.toast(&format!(
                "Quest selesai: {} (+{} koin)",
                def.title, def.coins
            ));
        }
    }

    pub fn craft(&mut self, station: Station) {
        let recipe = recipes_at(station).find(|recipe| self.can_afford(recipe));
        let Some(recipe) = recipe else {
            self.toast(&format!("Bahan tidak cukup di {}.", station.label()));
            return;
        };
        self.craft_recipe(recipe.id);
    }

    /// Craft berdasarkan id resep; harus berada di dekat stasiunnya.
    pub fn craft_recipe(&mut self, id: &str) -> bool {
        let Some(recipe) = RECIPES.iter().find(|recipe| recipe.id == id) else {
            return false;
        };
        if !self.near_station(recipe.station) {
            self.toast(&format!(
                "Dekati {} untuk membuat ini.",
                recipe.station.label()
            ));
            return false;
        }
        if !self.can_afford(recipe) {
            self.toast("Bahan tidak cukup.");
            return false;
        }
        if !matches!(
            recipe.output,
            "coins" | "wheat" | "crystal" | "seeds" | "potion"
        ) && self.inventory.count(recipe.output) == 0
            && self.inventory.slots.len() >= Inventory::CAPACITY
        {
            self.toast("Inventori penuh.");
            return false;
        }
        self.pay(recipe);
        let name = item_def(recipe.output)
            .map(|def| def.name)
            .unwrap_or(recipe.output);
        self.grant(recipe.output, recipe.output_count);
        self.toast(&format!(
            "{} dibuat: {} x{}",
            recipe.station.label(),
            name,
            recipe.output_count
        ));
        self.record_quest(QuestEvent::Craft, "any", 1);
        true
    }

    pub fn talk_to(&mut self, npc_id: &str) {
        let Some(npc) = npc_def(npc_id).filter(|npc| self.npc_on_map(npc)) else { return };
        if npc_id == "toran" && self.journal.contract == 1 && self.state.wheat >= 2 {
            self.state.wheat -= 2;
            self.journal.contract = 2;
            self.toast("Kompas terakit. Selaraskan prisma timur Abyss.");
            return;
        }
        if npc_id == "mira" && self.journal.contract == 3 {
            self.coins += 12;
            self.state.potion += 1;
            self.journal.contract = 4;
            self.toast("Ekspedisi selesai: +12 koin dan 1 ramuan.");
            return;
        }
        if npc_id == "mira" && self.journal.contract == 0 {
            self.journal.contract = 1;
        }
        let greeting = npc.greeting;
        match npc_id {
            "mira" => {
                if self.state.wheat >= 2 {
                    self.state.wheat -= 2;
                    self.coins += 5;
                    self.toast("Mira membeli 2 gandum: +5 koin.");
                } else if self.coins >= 10 {
                    self.coins -= 10;
                    self.state.seeds += 1;
                    self.toast("Membeli 1 benih dari Mira: -10 koin.");
                } else {
                    self.toast(greeting);
                }
            }
            "toran" => {
                if self.coins >= 15 && self.state.crystal >= 3 {
                    self.coins -= 15;
                    self.state.crystal -= 3;
                    self.inventory.add("iron_blade", 1);
                    self.toast("Toran menempa Bilah Besi untukmu!");
                } else {
                    self.toast(greeting);
                }
            }
            _ => self.toast(greeting),
        }
        self.relations.add(npc_id, 1);
        self.record_quest(QuestEvent::Talk, "npc", 1);
    }

    pub fn attack(&mut self) {
        self.begin_attack(self.input_direction());
    }

    pub fn begin_attack(&mut self, aim: Vec2) -> bool {
        if self.journal.visit.is_some() || self.player.attack_cd > 0. {
            return false;
        }
        if aim.norm() > 0. {
            self.journal.facing = aim;
        }
        self.player.attack_cd = ATTACK_CD;
        true
    }

    pub(crate) fn advance_attack(&mut self, dt: f32) {
        let before = self.player.attack_cd;
        self.player.attack_cd = (before - dt).max(0.);
        let threshold = ATTACK_CD - IMPACT_AT;
        if before <= threshold || self.player.attack_cd > threshold {
            return;
        }
        self.attack_flash = 1.0;
        let player_pos = self.player.pos;
        let damage = ATTACK_DAMAGE + self.equipment.attack_bonus();
        let mut defeated = Vec::new();
        for (index, enemy) in self.enemies.iter_mut().enumerate() {
            let offset = Vec2::new(enemy.x, enemy.z).sub(player_pos);
            if offset.norm() > ATTACK_RANGE {
                continue;
            }
            if offset.norm() > 0.2 && self.journal.facing.dot(offset.normalize_or_zero()) < 0.1 {
                continue;
            }
            if !self.in_abyss
                && (self.river.blocks(
                    player_pos.x + offset.x * 0.5,
                    player_pos.y + offset.y * 0.5,
                    self.bridge.open,
                ) || self.river.blocks(enemy.x, enemy.z, self.bridge.open))
            {
                continue;
            }
            if (self.in_abyss || enemy.form.is_some())
                && enemy.tactics.kind == crate::combat::Kind::Guard
                && enemy.tactics.phase != crate::combat::Phase::Recover
            {
                continue;
            }
            enemy.hp -= damage;
            enemy.hit_flash = 0.15;
            let knockback = offset.normalize_or_zero().scale(1.2);
            let limit = if self.in_abyss {
                ABYSS_LIMIT
            } else {
                WORLD_LIMIT
            };
            enemy.x = (enemy.x + knockback.x).clamp(-limit, limit);
            enemy.z = (enemy.z + knockback.y).clamp(-limit, limit);
            if enemy.hp <= 0 {
                defeated.push(index);
            }
        }
        for index in defeated.into_iter().rev() {
            let enemy = self.enemies.remove(index);
            if let Some(id @ 0..=2) = enemy.form { self.wild_cooldown[id as usize] = 60.; }
            self.drops.push(Drop {
                x: enemy.x,
                z: enemy.z,
                in_river: 0.0,
            });
            self.inventory.add("slime_jelly", 1);
            self.record_quest(QuestEvent::Kill, "slime", 1);
            if enemy.boss {
                self.defeat_boss();
            } else if enemy.from_wave {
                let remaining = self.enemies.iter().filter(|e| e.from_wave).count();
                if remaining == 0 && self.state.wave_active {
                    self.state.wave_active = false;
                    self.state.crystal += 3;
                    self.toast("Gelombang selesai! +3 kristal.");
                    if !self.cleared[self.depth] && !self.has_boss() {
                        self.spawn_boss();
                    }
                }
            }
        }
    }

    pub fn use_potion(&mut self) {
        if self.state.potion <= 0 {
            self.toast("Tidak ada ramuan.");
            return;
        }
        if self.state.hp >= self.state.max_hp {
            self.toast("Nyawa sudah penuh.");
            return;
        }
        self.state.potion -= 1;
        self.state.hp = (self.state.hp + 5).min(self.state.max_hp);
        self.toast("Ramuan diminum: +5 nyawa.");
    }

    /// Telusuri gema di portal (tombol F): satu jalan acak ruang penyerap.
    ///
    /// Tangga memberi
    /// +2 kristal, Jebakan -2 HP (tidak mematikan), Pulang tanpa efek.
    pub fn explore(&mut self) {
        if self.journal.visit.is_some() {
            return;
        }
        if self.in_abyss
            || Vec2::new(PORTAL_X, PORTAL_Z).distance_to(self.player.pos) >= INTERACT_PORTAL_RANGE
        {
            self.toast("Tidak ada gema di sini. Dekati portal.");
            return;
        }
        let outcome = self.dungeon.simulate(&mut || self.rng_next());

        let place = STATE_NAMES[outcome.end];
        match outcome.end {
            STATE_STAIRS => {
                self.state.crystal += 2;
                self.toast(&format!("Gema berakhir di {place}: kristal +2."));
            }
            STATE_TRAP => {
                self.state.hp = (self.state.hp - 2).max(1);
                self.toast(&format!("Gema berakhir di {place}: nyawa -2."));
            }
            STATE_HOME => {
                self.toast(&format!("Gema berakhir di {place}. Tidak ada yang dibawa."));
            }
            _ => {
                self.toast(&format!("Gema berakhir di {place}."));
            }
        }
        self.record_quest(QuestEvent::Explore, "echo", 1);
    }

    /// Setel Meja Tuning di dekat rumah (tombol T): target acak dibulatkan
    /// -3..=3, lalu kombinasi bahan terbaik dihitung otomatis.
    pub fn tune(&mut self) {
        if self.journal.visit.is_some() {
            return;
        }
        if self.in_abyss {
            return;
        }
        if Vec2::new(GATE_POS.0, GATE_POS.1).distance_to(self.player.pos) < GATE_RANGE {
            self.test_gate();
            return;
        }
        if Vec2::new(HOUSE_X, HOUSE_Z).distance_to(self.player.pos) >= TUNE_RANGE {
            self.toast("Meja Tuning ada di dekat rumah; Gerbang Eigen di tepi portal.");
            return;
        }
        let target = RVec([
            (self.rng_next() * 7.0).floor() as f64 - 3.0,
            (self.rng_next() * 7.0).floor() as f64 - 3.0,
            (self.rng_next() * 7.0).floor() as f64 - 3.0,
        ]);
        self.tuning.target = target;
        let (coeffs, result) = self.tuning.best_fit();
        if result.residual_norm < 1e-6 {
            self.state.crystal += 2;
            self.toast("Nada selaras sempurna! Kristal +2.");
        } else {
            self.toast(&format!("Sisa disonansi: {:.2}", result.residual_norm));
        }
        self.last_tuning = Some(TuningReport {
            target,
            coeffs,
            residual_norm: result.residual_norm,
        });
    }

    pub fn start_wave(&mut self) {
        if self.state.wave_active {
            self.toast("Gelombang masih berlangsung.");
            return;
        }
        self.state.wave_active = true;
        for role in 0..3 {
            let angle = self.rng_next() * std::f32::consts::TAU;
            self.spawn_slime(angle.cos() * 4.0, ABYSS_ALTAR_Z + angle.sin() * 4.0, true);
            if self.in_abyss {
                let enemy = self.enemies.last_mut().unwrap();
                enemy.form = Some(((self.depth+1)*4+role) as u8);
            }
        }
        self.toast("Gelombang kedalaman dimulai!");
    }

    pub(crate) fn prepare_lumi_trial(&mut self) {
        self.player.pos = Vec2::new(12., -8.);
        self.state.time_of_day = 0.45;
        self.spawn_slime(15., -8., false);
        self.spawn_slime(4., -8., false);
        self.toast("Latihan Lumi · Klik kiri untuk menyerang");
    }

    pub(crate) fn spawn_slime(&mut self, x: f32, z: f32, from_wave: bool) {
        let hp = layer(self.depth).enemy_hp;
        self.enemies.push(Enemy {
            form: None,
            x,
            z,
            hp,
            atk_cd: 0.0,
            hit_flash: 0.0,
            wander: Vec2::new(1.0, 0.0),
            wander_timer: 0.0,
            tactics: crate::combat::Tactics {
                kind: match self.enemies.len() % 3 {
                    1 => crate::combat::Kind::Shooter,
                    2 => crate::combat::Kind::Guard,
                    _ => crate::combat::Kind::Charger,
                },
                ..Default::default()
            },
            from_wave,
            boss: false,
        });
    }

    pub(crate) fn spawn_boss(&mut self) {
        let boss = layer(self.depth);
        self.enemies.push(Enemy {
            form: self.in_abyss.then_some(((self.depth+1)*4+3) as u8),
            x: 0.0,
            z: ABYSS_ALTAR_Z,
            hp: boss.boss_hp,
            atk_cd: 0.0,
            hit_flash: 0.0,
            wander: Vec2::new(1.0, 0.0),
            wander_timer: 0.0,
            tactics: Default::default(),
            from_wave: false,
            boss: true,
        });
        self.toast(&format!("BOSS muncul: {}!", boss.boss_name));
    }

    fn has_boss(&self) -> bool {
        self.enemies.iter().any(|enemy| enemy.boss)
    }

    /// Boss lapisan ini dikalahkan: hadiah, buka lapisan berikutnya, atau ending.
    fn defeat_boss(&mut self) {
        let boss = layer(self.depth);
        self.state.crystal += boss.reward_crystal;
        self.cleared[self.depth] = true;
        self.bolts.clear();
        if self.depth >= FINAL_DEPTH {
            let abbys = self.relations.get("nyx");
            let empire = self.relations.get("sela");
            self.ending = decide_ending(abbys, empire);
            self.toast(&format!(
                "Rootwarden tumbang. Ending: {}",
                self.ending.label()
            ));
        } else {
            self.depth += 1;
            let next = layer(self.depth);
            self.toast(&format!(
                "{} dikalahkan! +{} kristal · {} terbuka.",
                boss.boss_name, boss.reward_crystal, next.name
            ));
        }
    }

    fn damage_player(&mut self, amount: i32) {
        if self.player.invuln > 0.0 {
            return;
        }
        self.player.invuln = 1.0;
        let mitigated = (amount - self.equipment.defense_bonus() / 2).max(1);
        self.state.hp -= mitigated;
        if self.state.hp <= 0 {
            self.state.hp = self.state.max_hp;
            self.impact = None;
            if self.in_abyss {
                self.switch_map();
            }
            self.player.attack_cd = 0.;
            self.player.pos = Vec2::ZERO;
            self.toast("Kamu tumbang... kembali ke pondok.");
        }
    }

    pub fn toast(&mut self, message: &str) {
        self.toast_text = message.to_string();
        self.toast_timer = 2.2;
    }

    pub fn toast_visible(&self) -> &str {
        if self.toast_timer > 0.0 {
            &self.toast_text
        } else {
            ""
        }
    }

    // ------------------------------------------------------------- query HUD

    pub fn nearest_plot(&self) -> Option<usize> {
        if self.in_abyss {
            return None;
        }
        let mut best = None;
        let mut best_distance = INTERACT_PLOT_RANGE;
        for (index, plot) in self.plots.iter().enumerate() {
            let distance = Vec2::new(plot.x, plot.z).distance_to(self.player.pos);
            if distance < best_distance {
                best = Some(index);
                best_distance = distance;
            }
        }
        best
    }

    fn trail_note(&self) -> Option<&'static str> {
        if self.journal.visit.is_some() {
            return None;
        }
        let pos = self.player.pos;
        if !self.in_abyss {
            if pos.distance_to(Vec2::new(-130., 68.)) < 3. {
                return Some("Jamur berembun tumbuh di barat. Ikuti jalan utara ke portal.");
            }
            if pos.distance_to(Vec2::new(118., 86.)) < 3. {
                return Some("Panen apel pagi. Jalan selatan menuju Kebun Timur.");
            }
            return None;
        }
        let i = crate::landscape::STOPS[self.depth]
            .iter()
            .position(|&(_, x, z)| pos.distance_to(Vec2::new(x, z)) < 3.2)?;
        Some(
            [
                [
                    "Akar menahan langkah. Kembali ke jalur tengah untuk berlari.",
                    "Spora di utara berkilau dekat sarang akar.",
                    "Ikuti cahaya ke timur laut untuk menemukan prisma.",
                ],
                [
                    "Arus timur makin terasa saat meninggalkan jalur tengah.",
                    "Jejak batu ke timur menuju jalur pulang.",
                    "Dari dermaga, ikuti jalur utara menuju prisma.",
                ],
                [
                    "Simpan stamina untuk pulang ke jalur tengah.",
                    "Lava di timur menandai jalan kembali ke pusat.",
                    "Gerbang prisma ada di tenggara menara.",
                ],
                [
                    "Nama para penjelajah terukir di dalam es.",
                    "Langkah meluncur di luar jalur tengah. Berhenti lebih awal.",
                    "Lonceng utara mengarah ke prisma.",
                ],
                [
                    "Hanya jalur tengah yang memulihkan stamina.",
                    "Altar berada tepat di selatan observatorium.",
                    "Ikuti jalur ungu ke utara untuk mencapai prisma.",
                ],
            ][self.depth][i],
        )
    }

    fn at_memorial(&self) -> bool {
        !self.in_abyss
            && self.journal.visit.is_none()
            && self.player.pos.distance_to(Vec2::new(-12., 13.)) < 2.8
    }

    pub fn prompt(&self) -> String {
        if self.trail_note().is_some() {
            return "E · Baca petunjuk lokasi".into();
        }
        if self.deer_visible() && self.player.pos.distance_to(crate::cast::DEER) < 2.5 {
            return "E · Sapa rusa lentera".into();
        }
        if self.at_memorial() {
            return "E · Baca prasasti Taman Kenangan".into();
        }
        if let Some(prompt) = self.room_prompt() {
            return prompt;
        }
        if self.in_abyss {
            if self.player.pos.distance_to(crate::expedition::ARCH) < 2. {
                return if self.journal.prism[self.depth] {
                    "E · Lewati gerbang ke altar"
                } else {
                    "Gerbang terkunci · Selaraskan prisma timur"
                }
                .into();
            }
            if self.player.pos.distance_to(Vec2::new(0.0, ABYSS_EXIT_Z)) < INTERACT_PORTAL_RANGE {
                return "E · Kembali ke desa".into();
            }
            if self.player.pos.distance_to(Vec2::new(0.0, ABYSS_ALTAR_Z)) < INTERACT_PORTAL_RANGE
                && !self.state.wave_active
                && !self.has_boss()
            {
                return "E · Tantangan: +3 kristal, lalu boss. Kalah: pulang ke pondok.".into();
            }
            if let Some(npc) = self.nearest_npc() {
                return format!("E · Bicara dengan {}", npc.name);
            }
            if self.near_prism() {
                return "M · Prisma: proyeksikan dan transformasikan vektor".into();
            }
            return String::new();
        }
        if let Some(i) = self.nearby_site() {
            let s = crate::expedition::SITES[i];
            return format!("E · {} · {}", s.0, s.1);
        }
        if let Some(index) = self.nearest_plot() {
            let plot = &self.plots[index];
            return if !plot.planted {
                format!(
                    "E · Tanam {}",
                    ["gandum", "herba", "umbi tempa"][self.journal.crop as usize]
                )
            } else if plot.stage >= 3 {
                format!(
                    "E · Panen {}",
                    ["gandum", "herba", "umbi tempa"][self.journal.planted[index] as usize]
                )
            } else {
                "Tanaman sedang tumbuh...".to_string()
            };
        }
        if Vec2::new(PORTAL_X, PORTAL_Z).distance_to(self.player.pos) < INTERACT_PORTAL_RANGE {
            return "E · Masuk ke Abyss".into();
        }
        if self.near_bridge() && !self.bridge.open {
            return "E · Bangun jembatan resonansi".to_string();
        }
        if Vec2::new(GATE_POS.0, GATE_POS.1).distance_to(self.player.pos) < GATE_RANGE {
            return "T · Uji vektor Gerbang Eigen".to_string();
        }
        if let Some(npc) = self.nearest_npc() {
            return format!("E · Bicara dengan {}", npc.name);
        }
        if let Some(station) = self.nearest_station() {
            return format!("E · Craft di {}", station.label());
        }
        String::new()
    }

    // ------------------------------------------------------------- jembatan

    /// Apakah pemain berada di dekat titik jembatan (dari tepi mana pun).
    pub fn near_bridge(&self) -> bool {
        if self.journal.visit.is_some() {
            return false;
        }
        if self.in_abyss {
            return false;
        }
        Vec2::new(self.river.center_x, BRIDGE_Z).distance_to(self.player.pos) < 4.5
    }

    /// Uji vektor berikutnya di Gerbang Eigen; vektor eigen membuka gerbang.
    fn test_gate(&mut self) {
        if self.gate.open {
            self.toast("Gerbang Eigen sudah terbuka.");
            return;
        }
        let (vector, correct) = self.gate.try_next();
        let label = format!("({}, {})", vector[0], vector[1]);
        if correct {
            self.state.crystal += 2;
            self.toast(&format!(
                "Vektor {label} sejajar eigen → gerbang terbuka! Kristal +2."
            ));
        } else {
            self.toast(&format!(
                "Vektor {label} bukan eigenvector. Tekan T untuk mencoba lagi."
            ));
        }
    }

    /// Coba bangun jembatan; harus berada di dekat tepi sungai.
    pub fn try_open_bridge(
        &mut self,
        first: usize,
        second: usize,
        c1: f64,
        c2: f64,
    ) -> Result<(), BridgeError> {
        if !self.near_bridge() {
            return Err(BridgeError::TerlaluJauh);
        }
        let result = self.bridge.try_build(first, second, c1, c2);
        if result.is_ok() {
            self.toast("Jembatan Resonansi terbangun!");
        }
        result
    }

    // ------------------------------------------------------------- simpan/muat

    pub fn save(&self) -> SaveState {
        SaveState {
            expedition: self.journal.clone(),
            encounter: Some(crate::save::Encounter {
                active: self.enemies.clone(),
                inactive: self.inactive_enemies.clone(),
                drops: self.drops.clone(),
                other_drops: self.inactive_drops.clone(),
                wave: self.state.wave_active,
                other_wave: self.inactive_wave,
                bolts: self.bolts.clone(),
            }),
            version: SAVE_VERSION,
            hp: self.state.hp,
            seeds: self.state.seeds,
            wheat: self.state.wheat,
            crystal: self.state.crystal,
            potion: self.state.potion,
            day: self.state.day,
            time_of_day: self.state.time_of_day,
            weather: self.weather.state().index(),
            bridge_open: self.bridge.open,
            px: self.player.pos.x,
            pz: self.player.pos.y,
            plots: self
                .plots
                .iter()
                .map(|plot| PlotSave {
                    planted: plot.planted,
                    stage: plot.stage,
                    timer: plot.timer,
                })
                .collect(),
            coins: self.coins,
            inventory: self.inventory.clone(),
            equipment: self.equipment.clone(),
            quests: self.quests.clone(),
            relations: self.relations.clone(),
            in_abyss: self.in_abyss,
            depth: self.depth,
            cleared: self.cleared,
            ending: self.ending,
            gate_open: self.gate.open,
            gate_attempt: self.gate.attempt,
        }
    }

    /// Terapkan simpanan; nilai yang tidak masuk akal dijepit ke rentang aman.
    pub fn load(&mut self, save: &SaveState) {
        self.player.attack_cd = 0.;
        self.state.hp = save.hp.clamp(1, self.state.max_hp);
        self.state.seeds = save.seeds.clamp(0, 999);
        self.state.wheat = save.wheat.clamp(0, 99_999);
        self.state.crystal = save.crystal.clamp(0, 99_999);
        self.state.potion = save.potion.clamp(0, 99);
        self.state.day = save.day.max(1);
        if save.time_of_day.is_finite() {
            self.state.time_of_day = save.time_of_day.rem_euclid(1.0);
        }
        self.weather.set_state(save.weather);
        self.in_abyss = save.in_abyss;
        self.inactive_enemies.clear();
        self.inactive_drops.clear();
        self.inactive_wave = false;
        self.bridge.open = save.bridge_open;
        self.state.wave_active = false;
        self.player.pos = Vec2::new(
            if save.px.is_finite() { save.px } else { 0.0 },
            if save.pz.is_finite() { save.pz } else { 0.0 },
        )
        .clamped(-WORLD_LIMIT, WORLD_LIMIT);
        // Tanpa jembatan, pemain tidak mungkin berada di seberang sungai:
        // pindahkan ke tepi timur agar tidak terjebak.
        if self.in_abyss {
            self.player.pos = self.player.pos.clamped(-ABYSS_LIMIT, ABYSS_LIMIT);
        }
        if !self.in_abyss && !self.bridge.open && self.player.pos.x < self.river.center_x {
            self.player.pos.x = self.river.center_x + self.river.half_width + 1.0;
        }
        for (plot, saved) in self.plots.iter_mut().zip(save.plots.iter()) {
            plot.planted = saved.planted;
            plot.stage = saved.stage.min(3);
            plot.timer = if saved.timer.is_finite() {
                saved.timer.clamp(0.0, GROW_STAGE_SECS)
            } else {
                0.0
            };
        }
        self.coins = save.coins.clamp(0, 999_999);
        self.inventory = save.inventory.clone();
        self.equipment = save.equipment.clone();
        self.quests = save.quests.clone();
        if self.quests.entries.is_empty() {
            self.quests = QuestLog::new();
        }
        self.relations = save.relations.clone();
        self.depth = save.depth.min(FINAL_DEPTH);
        self.cleared = save.cleared;
        self.ending = save.ending;
        self.gate = EigenGate::new();
        self.gate.open = save.gate_open;
        self.gate.attempt = save.gate_attempt;
        self.enemies.clear();
        self.drops.clear();
        self.dash_left = 0.;
        self.drift = Vec2::ZERO;
        self.bolts.clear();
        self.impact = None;
        self.player.invuln = 0.;
        self.wild_cooldown = [0.; 3];
        self.journal = save.expedition.clone();
        // Keep players already inside the old clinic at the relocated door.
        if self.journal.clinic
            && self.journal.visit.is_some_and(|v| v.id == 3)
            && self.player.pos.distance_to(Vec2::new(-192., 163.)) < 2.5
        {
            self.player.pos = Vec2::new(-183., 163.);
        }
        if self.journal.visit.is_some_and(|v| !v.valid(self)) {
            self.journal.visit = None;
        }
        self.journal.contract = self.journal.contract.min(4);
        self.journal.crop = self.journal.crop.min(2);
        self.journal.stamina = self.journal.stamina.clamp(0., 100.);
        for crop in &mut self.journal.planted {
            *crop = (*crop).min(2);
        }
        if let Some(e) = &save.encounter {
            self.enemies = e.active.clone();
            self.inactive_enemies = e.inactive.clone();
            self.drops = e.drops.clone();
            self.inactive_drops = e.other_drops.clone();
            self.state.wave_active = e.wave;
            self.inactive_wave = e.other_wave;
            self.bolts = e.bolts.clone();
        }
    }

    fn rng_next(&self) -> f32 {
        let mut state = self.rng.get();
        let value = xorshift(&mut state);
        self.rng.set(state);
        value
    }
}

impl Default for World {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::river::{RIVER_CENTER_X, RIVER_HALF_WIDTH};

    #[test]
    fn themed_residents_have_sprites_and_can_be_met_on_their_maps() {
        let assets = crate::assets::Assets::load();
        assert_eq!(assets.residents.len(), 36);
        for id in assets.residents.keys() {
            let npc = npc_def(id).unwrap();
            let mut world = World::new();
            world.in_abyss = npc.abyss_depth.is_some();
            world.depth = npc.abyss_depth.unwrap_or(0);
            world.player.pos = world.npc_pos(npc);
            assert!(world.prompt().contains(npc.name), "{}: {}", id, world.prompt());
            world.interact();
            assert_eq!(world.toast_visible(), npc.greeting);
            assert_eq!(world.relations.get(id), 1);
            world.in_abyss = !world.in_abyss;
            assert!(!world.npc_on_map(npc));
        }
    }

    #[test]
    fn menanam_menghabiskan_benih_dan_memanen_memberi_hasil() {
        let mut world = World::new();
        let plot = world.plots[0].clone();
        world.player.pos = Vec2::new(plot.x, plot.z);

        let seeds_before = world.state.seeds;
        world.interact();
        assert_eq!(world.state.seeds, seeds_before - 1);
        assert!(world.plots[0].planted);

        // Belum matang: panen ditolak.
        world.interact();
        assert_eq!(world.state.wheat, 0);

        // Tumbuhkan sampai stage 3.
        for _ in 0..3 {
            world.plots[0].timer = GROW_STAGE_SECS;
            world.update(0.016);
        }
        assert_eq!(world.plots[0].stage, 3);

        world.interact();
        assert_eq!(world.state.wheat, 2);
        assert!(!world.plots[0].planted);
    }

    #[test]
    fn lumi_hits_once_at_frame_five() {
        let mut w = World::new();
        w.spawn_slime(1., 0., false);
        w.spawn_slime(-1., 0., false);
        assert!(w.begin_attack(Vec2::new(-1., 0.)));
        assert!(!w.begin_attack(Vec2::new(1., 0.)));
        w.advance_attack(0.26);
        assert_eq!(w.enemies[1].hp, 3);
        w.advance_attack(0.02);
        assert_eq!(w.enemies[1].hp, 1);
        w.advance_attack(0.4);
        assert_eq!(w.enemies[1].hp, 1);
        assert_eq!(w.enemies[0].hp, 3);
    }

    #[test]
    fn serangan_membunuh_slime_dan_menjatuhkan_kristal() {
        let mut world = World::new();
        world.spawn_slime(1.0, 0.0, false);
        world.attack();
        world.advance_attack(IMPACT_AT);
        assert_eq!(world.enemies.len(), 1);
        // Cooldown harus selesai dulu sebelum serangan kedua.
        for _ in 0..5 {
            world.update(0.1);
        }
        world.player.pos = Vec2::new(world.enemies[0].x, world.enemies[0].z);
        world.attack();
        world.advance_attack(IMPACT_AT);
        assert!(world.enemies.is_empty());
        assert_eq!(world.drops.len(), 1);

        world.player.pos = Vec2::new(world.drops[0].x, world.drops[0].z);
        let before = world.state.crystal;
        world.update(0.016);
        assert_eq!(world.state.crystal, before + 1);
        assert!(world.drops.is_empty());
    }

    #[test]
    fn gelombang_selesai_memberi_tiga_kristal() {
        let mut world = World::new();
        world.player.pos = Vec2::new(PORTAL_X + 1.0, PORTAL_Z);
        world.start_wave();
        assert!(world.state.wave_active);
        assert_eq!(world.enemies.len(), 3);

        let before = world.state.crystal;
        // Habisi tiga slime gelombang; boss menyusul setelah gelombang selesai.
        for _ in 0..3 {
            world.player.attack_cd = 0.0;
            world.player.pos = Vec2::new(world.enemies[0].x, world.enemies[0].z);
            world.enemies[0].hp = 1;
            world.attack();
            world.advance_attack(IMPACT_AT);
        }
        assert!(!world.state.wave_active);
        assert_eq!(world.state.crystal, before + 3);
        assert!(
            world.enemies.iter().any(|enemy| enemy.boss),
            "boss muncul setelah gelombang"
        );
    }

    #[test]
    fn boss_membuka_lapisan_dan_boss_terakhir_menentukan_ending() {
        let mut world = World::new();
        world.spawn_boss();
        world.player.attack_cd = 0.0;
        world.player.pos = Vec2::new(world.enemies[0].x, world.enemies[0].z);
        world.enemies[0].hp = 1;
        world.attack();
        world.advance_attack(IMPACT_AT);
        assert!(world.cleared[0]);
        assert_eq!(world.depth, 1);

        world.depth = FINAL_DEPTH;
        world.relations.add("nyx", 4);
        world.spawn_boss();
        world.player.attack_cd = 0.0;
        world.player.pos = Vec2::new(world.enemies[0].x, world.enemies[0].z);
        world.enemies[0].hp = 1;
        world.attack();
        world.advance_attack(IMPACT_AT);
        assert_eq!(world.ending, Ending::Reconnect);
    }

    #[test]
    fn gerbang_eigen_terbuka_dengan_vektor_eigen() {
        let mut world = World::new();
        world.player.pos = Vec2::new(GATE_POS.0, GATE_POS.1);
        assert!(world.prompt().contains("Gerbang Eigen"));
        let before = world.state.crystal;
        world.tune(); // kandidat pertama (1,1) adalah eigenvector
        assert!(world.gate.open);
        assert_eq!(world.state.crystal, before + 2);
    }

    #[test]
    fn pemain_dijepit_di_batas_dunia() {
        let mut world = World::new();
        world.set_input(BTN_RIGHT | BTN_DOWN);
        for _ in 0..200 {
            world.update(0.05);
        }
        assert!(world.player.pos.x <= WORLD_LIMIT);
        assert!(world.player.pos.y <= WORLD_LIMIT);
    }

    #[test]
    fn tanpa_rotasi_kamera_input_sama_dengan_arah_lama() {
        let mut world = World::new();
        world.set_input(BTN_UP);
        assert_eq!(world.input_direction(), Vec2::new(0.0, -1.0));
        world.set_input(BTN_RIGHT);
        assert_eq!(world.input_direction(), Vec2::new(1.0, 0.0));
    }

    #[test]
    fn gerak_relatif_kamera_w_selalu_ke_atas_layar() {
        use crate::render::Camera;

        for yaw in [0.0, 0.7, std::f32::consts::FRAC_PI_2, 2.5, -1.3] {
            let mut world = World::new();
            world.cam_yaw = yaw;
            // Fokus kamera tetap di titik awal agar posisi layar bisa dibandingkan.
            let camera = Camera {
                focus: Vec2::ZERO,
                yaw,
                zoom: 1.0,
                view_w: crate::render::VIEW_W as f32,
                view_h: crate::render::VIEW_H as f32,
            };
            let (_, before_y) = camera.project(world.player.pos.x, world.player.pos.y);

            world.set_input(BTN_UP);
            world.update(0.1);

            let (_, after_y) = camera.project(world.player.pos.x, world.player.pos.y);
            assert!(
                after_y < before_y - 1.0,
                "W harus bergerak ke atas layar (yaw={yaw})"
            );
        }
    }

    #[test]
    fn gerak_relatif_kamera_kecepatan_diagonal_konsisten() {
        let mut world = World::new();
        world.cam_yaw = 0.9;
        world.set_input(BTN_UP | BTN_RIGHT);
        let dir = world.input_direction();
        assert!(
            (dir.norm() - 1.0).abs() < 1e-5,
            "diagonal tidak boleh lebih cepat"
        );
    }

    #[test]
    fn angin_mempengaruhi_kecepatan_pemain() {
        // Angin kencang (Badai) searah gerak vs berlawanan gerak.
        let mut tailwind = World::new();
        tailwind.weather.set_state(2);
        tailwind.wind.set_direction(1.0, 0.0);
        tailwind.set_input(BTN_RIGHT);
        tailwind.update(0.1);

        let mut headwind = World::new();
        headwind.weather.set_state(2);
        headwind.wind.set_direction(-1.0, 0.0);
        headwind.set_input(BTN_RIGHT);
        headwind.update(0.1);

        assert!(
            tailwind.player.pos.x > headwind.player.pos.x,
            "angin searah harus lebih cepat daripada berlawanan"
        );
    }

    #[test]
    fn sungai_menghalangi_pemain_menyeberang() {
        let mut world = World::new();
        world.set_input(BTN_LEFT);
        for _ in 0..400 {
            world.update(0.05);
        }
        assert!(
            world.player.pos.x >= RIVER_CENTER_X + RIVER_HALF_WIDTH - 0.2,
            "pemain berhenti di tepi timur, posisi {}",
            world.player.pos.x
        );
        assert!(world.player.pos.x < 0.0, "pemain tetap bergerak ke barat");
    }

    #[test]
    fn kristal_di_sungai_hanyut_dan_terdampar_di_tepi() {
        let mut world = World::new();
        world.drops.push(Drop {
            x: RIVER_CENTER_X,
            z: 0.0,
            in_river: 0.0,
        });
        let z_before = world.drops[0].z;
        world.update(0.1);
        assert!(
            world.drops[0].z > z_before,
            "item harus hanyut mengikuti arus"
        );

        // Setelah cukup lama hanyut, item terdampar di tepi sisi pemain.
        for _ in 0..(WASH_OUT_SECS as usize * 10 + 5) {
            world.update(0.1);
        }
        assert!(
            world.drops[0].x > RIVER_CENTER_X + RIVER_HALF_WIDTH,
            "item harus terdampar di tepi timur, x = {}",
            world.drops[0].x
        );
    }

    #[test]
    fn jembatan_terbuka_memungkinkan_menyeberang() {
        let mut world = World::new();
        world.player.pos = Vec2::new(RIVER_CENTER_X + RIVER_HALF_WIDTH + 1.0, BRIDGE_Z);
        world.try_open_bridge(0, 1, 2.0, 2.0).unwrap();
        assert!(world.bridge.open);

        world.set_input(BTN_LEFT);
        for _ in 0..200 {
            world.update(0.05);
        }
        assert!(
            world.player.pos.x < RIVER_CENTER_X - RIVER_HALF_WIDTH,
            "pemain harus sudah di seberang, x = {}",
            world.player.pos.x
        );
    }

    #[test]
    fn jembatan_hanya_bisa_dibangun_di_tepi_sungai() {
        let mut world = World::new();
        assert_eq!(
            world.try_open_bridge(0, 1, 2.0, 2.0).unwrap_err(),
            BridgeError::TerlaluJauh
        );
    }

    #[test]
    fn jembatan_tersimpan_dan_load_menyelamatkan_pemain_terdampar() {
        // Jembatan terbuka ikut tersimpan.
        let mut world = World::new();
        world.bridge.open = true;
        let json = serde_json::to_string(&world.save()).unwrap();
        let restored: SaveState = serde_json::from_str(&json).unwrap();
        let mut fresh = World::new();
        fresh.load(&restored);
        assert!(fresh.bridge.open);

        // Simpanan di seberang sungai tanpa jembatan -> dipindah ke tepi timur.
        let trapped = SaveState {
            px: RIVER_CENTER_X - 11.0,
            pz: 3.0,
            ..SaveState::default()
        };
        let mut rescued = World::new();
        rescued.load(&trapped);
        assert!(
            rescued.player.pos.x > world.river.center_x + world.river.half_width,
            "pemain tidak boleh terjebak di seberang tanpa jembatan"
        );
    }

    #[test]
    fn prompt_jembatan_muncul_di_tepi_sungai() {
        let mut world = World::new();
        world.player.pos = Vec2::new(RIVER_CENTER_X + RIVER_HALF_WIDTH + 1.0, BRIDGE_Z);
        assert!(world.prompt().contains("jembatan"));
        world.bridge.open = true;
        assert!(world.prompt().is_empty());
    }

    #[test]
    fn ramuan_menambah_nyawa_dan_mengurangi_stok() {
        let mut world = World::new();
        world.state.hp = 3;
        world.use_potion();
        assert_eq!(world.state.hp, 8);
        assert_eq!(world.state.potion, 0);
        world.use_potion();
        assert_eq!(world.state.hp, 8);
    }

    #[test]
    fn pemakaman_dan_tujuan_baru_bisa_dibaca() {
        let mut world = World::new();
        world.player.pos = Vec2::new(-12., 14.);
        assert!(world.prompt().contains("prasasti"));
        world.interact();
        assert!(world.toast_text.contains("Taman Kenangan"));
        world.in_abyss = true;
        for (depth, row) in crate::landscape::STOPS.iter().enumerate() {
            world.depth = depth;
            for &(_, x, z) in row {
                world.player.pos = Vec2::new(x, z);
                assert!(world.prompt().contains("petunjuk"));
                world.interact();
                assert!(!world.toast_text.is_empty());
            }
        }
    }

    #[test]
    fn cuaca_baru_dan_jam_tersimpan() {
        for code in 0..5 {
            let mut w = World::new();
            w.weather.set_state(code);
            w.state.time_of_day = 0.75;
            let json = serde_json::to_string(&w.save()).unwrap();
            let mut copy = World::new();
            copy.load(&serde_json::from_str(&json).unwrap());
            assert_eq!(copy.weather.state().index(), code);
            assert_eq!(copy.clock_label(), w.clock_label());
        }
    }

    #[test]
    fn siklus_24_menit() {
        let mut w = World::new();
        assert!(w.clock_label().ends_with("06:00"));
        for _ in 0..43200 {
            w.advance_time((1.0f32 / 60.) as f64 / DAY_LENGTH);
        }
        assert!(w.clock_label().ends_with("18:00"));
        assert_eq!(w.time_label(), "Malam");
        let mut restored = World::new();
        restored.load(&w.save());
        for _ in 0..43200 {
            restored.advance_time((1.0f32 / 60.) as f64 / DAY_LENGTH);
        }
        assert_eq!(restored.state.day, 2);
        assert_eq!(restored.time_label(), "Pagi");
        assert!(restored.clock_label().ends_with("06:00"));
    }

    #[test]
    fn hari_berganti_setelah_satu_siklus() {
        let mut world = World::new();
        world.state.time_of_day = 0.99999;
        world.update(0.1);
        assert_eq!(world.state.day, 2);
        assert!(world.state.time_of_day < 0.01);
    }

    #[test]
    fn explore_tidak_melompati_jam_dan_tidak_membunuh() {
        let mut world = World::new();
        // Jauh dari portal: tidak terjadi apa-apa.
        let time_before = world.state.time_of_day;
        world.explore();
        assert_eq!(world.state.time_of_day, time_before);

        world.player.pos = Vec2::new(PORTAL_X, PORTAL_Z);
        world.state.hp = 2;
        world.state.time_of_day = 0.2;
        let total_before = world.state.day as f64 + world.state.time_of_day;
        for _ in 0..20 {
            world.explore();
        }
        let total_after = world.state.day as f64 + world.state.time_of_day;
        assert_eq!(total_after, total_before);
        assert!(world.state.hp >= 1, "jebakan tidak boleh mematikan");
    }

    #[test]
    fn tune_di_dekat_rumah_memberi_hasil() {
        let mut world = World::new();
        world.tune();
        assert!(world.last_tuning.is_none(), "jauh dari rumah tidak berefek");

        world.player.pos = Vec2::new(HOUSE_X, HOUSE_Z);
        let before = world.state.crystal;
        world.tune();
        let report = world.last_tuning.clone().expect("tuning tercatat");
        // Bahan a,b,c,d merentang R³ sehingga selalu cocok sempurna.
        assert!(report.residual_norm < 1e-6);
        assert_eq!(world.state.crystal, before + 2);
    }

    #[test]
    fn save_load_bolak_balik() {
        let mut world = World::new();
        world.state.hp = 4;
        world.state.seeds = 2;
        world.state.wheat = 7;
        world.state.crystal = 9;
        world.state.potion = 0;
        world.state.day = 5;
        world.state.time_of_day = 0.62;
        world.player.pos = Vec2::new(12.5, 21.0);
        world.plots[2].planted = true;
        world.plots[2].stage = 2;
        world.plots[2].timer = 3.5;

        let json = serde_json::to_string(&world.save()).unwrap();
        let restored: SaveState = serde_json::from_str(&json).unwrap();
        let mut fresh = World::new();
        fresh.load(&restored);

        assert_eq!(fresh.state.hp, 4);
        assert_eq!(fresh.state.wheat, 7);
        assert_eq!(fresh.state.day, 5);
        assert!((fresh.player.pos.x - 12.5).abs() < 1e-4);
        assert!(fresh.plots[2].planted);
        assert_eq!(fresh.plots[2].stage, 2);
    }

    #[test]
    fn load_menjepit_nilai_liar() {
        let mut world = World::new();
        let save = SaveState {
            hp: 999,
            px: f32::NAN,
            pz: 10_000.0,
            time_of_day: 9.5,
            plots: vec![
                PlotSave {
                    planted: true,
                    stage: 99,
                    timer: f32::INFINITY,
                };
                PLOT_COUNT
            ],
            ..SaveState::default()
        };
        world.load(&save);
        assert_eq!(world.state.hp, world.state.max_hp);
        assert_eq!(world.player.pos.x, 0.0);
        assert_eq!(world.player.pos.y, WORLD_LIMIT);
        assert!(world.state.time_of_day < 1.0);
        assert_eq!(world.plots[0].stage, 3);
        assert_eq!(world.plots[0].timer, 0.0);
    }

    #[test]
    fn cuaca_ikut_tersimpan_dan_mempengaruhi_tumbuh() {
        let mut world = World::new();
        world.weather.set_state(1); // Hujan
        let json = serde_json::to_string(&world.save()).unwrap();
        let restored: SaveState = serde_json::from_str(&json).unwrap();
        let mut fresh = World::new();
        fresh.load(&restored);
        assert_eq!(fresh.weather.state().index(), 1);

        // Hujan (×1.25) harus menumbuhkan tanaman lebih cepat daripada Badai (×0.5).
        let mut rainy = World::new();
        rainy.weather.set_state(1);
        rainy.plots[0].planted = true;
        rainy.update(1.0);
        let rainy_timer = rainy.plots[0].timer;

        let mut stormy = World::new();
        stormy.weather.set_state(2);
        stormy.plots[0].planted = true;
        stormy.update(1.0);
        assert!(rainy_timer > stormy.plots[0].timer);
    }

    #[test]
    fn prompt_muncul_di_dekat_petak_dan_portal() {
        let mut world = World::new();
        assert_eq!(world.prompt(), "");
        let plot = world.plots[0].clone();
        world.player.pos = Vec2::new(plot.x, plot.z);
        assert!(world.prompt().contains("Tanam"));
        world.player.pos = Vec2::new(PORTAL_X, PORTAL_Z);
        assert!(world.prompt().contains("Abyss"));
        world.interact();
        assert!(world.in_abyss && world.enemies.is_empty());
        let saved = world.save();
        let mut loaded = World::new();
        loaded.load(&saved);
        assert!(loaded.in_abyss && loaded.prompt().contains("desa"));
        loaded.interact();
        assert!(!loaded.in_abyss && loaded.prompt().contains("Abyss"));
    }

    #[test]
    fn crafting_memakai_bahan_dan_memberi_item() {
        let mut world = World::new();
        world.state.crystal = 10;
        world.inventory.add("slime_jelly", 2);
        world.player.pos = Vec2::new(WORKBENCH_POS.0, WORKBENCH_POS.1);
        assert!(world.prompt().contains("Workbench"));
        world.interact();
        assert_eq!(world.state.crystal, 5);
        assert_eq!(world.inventory.count("slime_jelly"), 0);
        assert_eq!(world.inventory.count("iron_blade"), 1);
    }

    #[test]
    fn crafting_ditolak_bila_bahan_kurang() {
        let mut world = World::new();
        world.player.pos = Vec2::new(WORKBENCH_POS.0, WORKBENCH_POS.1);
        world.interact();
        assert!(world.toast_visible().contains("tidak cukup"));
        assert!(world.inventory.slots.is_empty());
    }

    #[test]
    fn mira_membeli_gandum_dan_quest_berjalan() {
        let mut world = World::new();
        world.state.wheat = 4;
        let coins_before = world.coins;
        world.talk_to("mira");
        assert_eq!(world.state.wheat, 2);
        assert_eq!(world.coins, coins_before + 5);
        assert_eq!(world.relations.get("mira"), 1);
    }

    #[test]
    fn quest_panen_selesai_memberi_hadiah() {
        let mut world = World::new();
        let coins_before = world.coins;
        world.state.wheat = 5;
        world.record_quest(QuestEvent::Harvest, "wheat", 5);
        assert_eq!(world.coins, coins_before + 30);
        assert!(world.quests.progress_of("q_harvest").1);
    }

    #[test]
    fn equipment_menambah_damage_serangan() {
        let mut world = World::new();
        world.inventory.add("emberfang", 1);
        world
            .equipment
            .equip("emberfang", &mut world.inventory)
            .unwrap();
        assert_eq!(world.equipment.attack_bonus(), 6);
        world.spawn_slime(1.0, 0.0, false);
        world.player.pos = Vec2::new(0.0, 0.0);
        world.attack();
        world.advance_attack(IMPACT_AT);
        assert!(world.enemies.is_empty(), "slime 3 HP habis oleh 2+6 damage");
    }

    #[test]
    fn save_v2_menyimpan_sistem_rpg() {
        let mut world = World::new();
        world.coins = 42;
        world.inventory.add("crystal_shard", 3);
        world.relations.add("toran", 2);
        let json = serde_json::to_string(&world.save()).unwrap();
        assert!(json.contains("crystal_shard"));

        let mut loaded = World::new();
        let save: SaveState = serde_json::from_str(&json).unwrap();
        loaded.load(&save);
        assert_eq!(loaded.coins, 42);
        assert_eq!(loaded.inventory.count("crystal_shard"), 3);
        assert_eq!(loaded.relations.get("toran"), 2);
    }
}
