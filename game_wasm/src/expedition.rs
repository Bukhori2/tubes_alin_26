use crate::math::Vec2;
use crate::systems::NpcDef;
use crate::world::{World, ABYSS_LIMIT, WORLD_LIMIT};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

pub const SITES: [(&str, &str, f32, f32); 6] = [
    ("Pasar Rami", "Jual 2 gandum · 5 koin", 124.0, -8.0),
    ("Bengkel Utara", "Tempa bilah · 5 kristal", 208.0, -164.0),
    ("Kebun Timur", "Beli 4 benih · 3 koin", 176.0, 176.0),
    ("Pos Ekspedisi", "Tukar 2 kristal · 6 koin", -196.0, -148.0),
    (
        "Apotek Barat",
        "Bangun apotek · 8 koin + 3 kristal; ramuan 2 koin",
        -196.0,
        168.0,
    ),
    (
        "Pondok Selatan",
        "Istirahat memulihkan nyawa · 2 koin",
        12.0,
        240.0,
    ),
];
pub const ARCH: Vec2 = Vec2::new(40.0, -12.0);
pub const PRISM: Vec2 = Vec2::new(36.0, 8.0);
pub const RULES: [&str; 5] = [
    "Akar: lajur luar memperlambat langkah",
    "Arus: lajur luar mendorong ke timur",
    "Bara: hemat stamina di lajur luar",
    "Es: kaki meluncur di lajur luar",
    "Bayangan: stamina pulih hanya di jalan tengah",
];
pub const OBJECTIVES: [&str; 5] = [
    "Temui Mira untuk menerima pesanan ekspedisi.",
    "Bawa 2 gandum kepada Toran untuk merakit kompas.",
    "Selaraskan prisma di jalur timur Abyss.",
    "Kembali ke Mira untuk menerima 12 koin dan 1 ramuan.",
    "Pesanan ekspedisi selesai.",
];
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Journal {
    pub visit: Option<crate::interior::Visit>,
    pub visited: [bool; 6],
    pub marker: Option<(bool, f32, f32)>,
    pub contract: u8,
    pub clinic: bool,
    pub crop: u8,
    pub planted: [u8; 6],
    pub prism: [bool; 5],
    pub stamina: f32,
    pub facing: Vec2,
}
impl Default for Journal {
    fn default() -> Self {
        Self {
            visit:None,
            visited: [false; 6],
            marker: None,
            contract: 0,
            clinic: false,
            crop: 0,
            planted: [0; 6],
            prism: [false; 5],
            stamina: 100.,
            facing: Vec2::new(1., 0.),
        }
    }
}

impl World {
    pub fn npc_pos(&self, npc: &NpcDef) -> Vec2 {
        self.npc_pos_at(npc, self.state.time_of_day)
    }

    pub fn npc_pos_at(&self, npc: &NpcDef, t: f64) -> Vec2 {
        let home = match npc.id {
            "mira" => Vec2::new(37., 38.),
            "toran" => Vec2::new(208., -166.),
            _ => {
                // A short out-and-back patrol with pauses at both ends.
                let (offset, _) = crate::cast::patrol(npc, self.elapsed);
                return Vec2::new(npc.x + offset, npc.z);
            }
        };
        // Outbound and return trips stay on the east side of the river.
        let away = if t < 0.24 {
            1.
        } else if t < 0.29 {
            (0.29 - t) / 0.05
        } else if t < 0.66 {
            0.
        } else {
            ((t - 0.66) / 0.05).min(1.)
        };
        let work = Vec2::new(npc.x, npc.z);
        work.add(home.sub(work).scale(away as f32))
    }
    pub fn nearby_site(&self) -> Option<usize> {
        if self.in_abyss {
            return None;
        }
        SITES
            .iter()
            .position(|s| self.player.pos.distance_to(Vec2::new(s.2, s.3)) < 3.5)
    }
    pub fn district_service(&mut self, i: usize) {
        let result = match i {
            0 if self.state.wheat >= 2 => {
                self.state.wheat -= 2;
                self.coins += 5;
                "Panen terjual."
            }
            1 if self.state.crystal >= 5 && self.inventory.add("iron_blade", 1) == 0 => {
                self.state.crystal -= 5;
                "Bilah besi siap dipakai."
            }
            2 if self.coins >= 3 => {
                self.coins -= 3;
                self.state.seeds += 4;
                "Benih +4."
            }
            3 if self.state.crystal >= 2 => {
                self.state.crystal -= 2;
                self.coins += 6;
                "Kontrak kristal selesai."
            }
            4 if !self.journal.clinic && self.coins >= 8 && self.state.crystal >= 3 => {
                self.coins -= 8;
                self.state.crystal -= 3;
                self.journal.clinic = true;
                "Apotek dibangun."
            }
            4 if self.journal.clinic && self.coins >= 2 => {
                self.coins -= 2;
                self.state.potion += 1;
                "Ramuan +1."
            }
            5 if self.coins >= 2 && self.state.hp < self.state.max_hp => {
                self.coins -= 2;
                self.state.hp = self.state.max_hp;
                "Nyawa pulih."
            }
            _ => "Periksa biaya, ruang inventori, atau kebutuhan layanan.",
        };
        self.toast(result);
    }
    pub fn travel(&mut self, i: usize) -> bool {
        let Some(s) = SITES.get(i) else { return false };
        if self.in_abyss || self.journal.visit.is_some()
            || !self.journal.visited[i]
            || (!self.bridge.open && s.2 < self.river.center_x)
            || self
                .enemies
                .iter()
                .any(|e| self.player.pos.distance_to(Vec2::new(e.x, e.z)) < 10.)
        {
            self.toast("Perjalanan terkunci atau musuh terlalu dekat.");
            return false;
        }
        self.player.attack_cd = 0.;
        self.player.pos = Vec2::new(s.2, s.3);
        true
    }
    pub fn dodge(&mut self) {
        if self.journal.visit.is_some(){return}
        if self.player.attack_cd > 0. || self.journal.stamina < 30. || self.dash_left > 0. {
            return;
        }
        let dir = self.input_direction();
        if dir.norm() > 0. {
            self.journal.facing = dir;
        }
        self.dash_direction = self.journal.facing.normalize_or_zero();
        self.dash_left = 0.18;
        self.player.invuln = self.player.invuln.max(0.18);
        self.journal.stamina -= 30.;
    }
    pub fn near_prism(&self) -> bool {
        self.in_abyss && self.player.pos.distance_to(PRISM) < 3.
    }
    pub fn solve_prism(&mut self, axis: u8, turns: i32, reflect: bool, scale: i32) -> bool {
        if !self.near_prism() {
            return false;
        }
        // Project (2,1) onto (1,0), then apply the chosen transform.
        let base = if axis == 0 {
            Vec2::new(1., 0.)
        } else {
            Vec2::new(0., 1.)
        };
        let mut vec = base.scale(Vec2::new(2., 1.).dot(base) * scale as f32);
        if reflect {
            vec.x = -vec.x
        }
        for _ in 0..turns.rem_euclid(4) {
            vec = Vec2::new(-vec.y, vec.x)
        }
        if vec != self.prism_target() {
            self.toast("Vektor belum mencapai sasaran.");
            return false;
        }
        if !self.journal.prism[self.depth] {
            self.journal.prism[self.depth] = true;
            self.state.crystal += 3;
        }
        if self.journal.contract == 2 {
            self.journal.contract = 3
        }
        self.toast("Prisma selaras.");
        true
    }
    fn prism_target(&self) -> Vec2 {
        [
            Vec2::new(0., 2.),
            Vec2::new(-4., 0.),
            Vec2::new(0., -2.),
            Vec2::new(4., 0.),
            Vec2::new(0., -4.),
        ][self.depth]
    }
    pub fn field_info(&self) -> Value {
        let j = &self.journal;
        json!({"room":self.room().map(|h|h.name),"boss":self.enemies.iter().find(|e|e.boss).map(|e|(e.hp,crate::depth::layer(self.depth).boss_hp)),"abyss":self.in_abyss,"x":self.player.pos.x,"z":self.player.pos.y,"face":j.facing,"stamina":j.stamina,"marker":j.marker,"sites":SITES,"visited":j.visited,"contract":OBJECTIVES[j.contract.min(4) as usize],"crop":j.crop,"clinic":j.clinic,"rule":RULES[self.depth],"nearPrism":self.near_prism(),"target":self.prism_target(),"cleared":j.prism[self.depth],"bridge":self.bridge.open,"portal":[crate::world::PORTAL_X,crate::world::PORTAL_Z],"roads":crate::scene::VILLAGE_ROADS,"river":[self.river.center_x,self.river.half_width,crate::river::BRIDGE_Z],"farm":[self.plots[0].x,self.plots[0].z],"abyssSites":[[0.,crate::world::ABYSS_EXIT_Z],[0.,crate::world::ABYSS_ALTAR_Z],[PRISM.x,PRISM.y],[ARCH.x,ARCH.y]],"limit":if self.in_abyss{ABYSS_LIMIT}else{WORLD_LIMIT}})
    }
}

#[cfg(test)]
mod expedition_tests {
    use super::*;
    use crate::systems::npc_def;
    use crate::world::{BTN_RIGHT, BTN_UP, PORTAL_X, PORTAL_Z};
    fn meet(world: &mut World, id: &str) {
        world.player.pos = world.npc_pos(npc_def(id).unwrap());
        world.interact();
    }
    #[test]
    fn contract_crosses_maps_and_rewards_once() {
        let mut w = World::new();
        meet(&mut w, "mira");
        let plot = &w.plots[0];
        w.player.pos = Vec2::new(plot.x, plot.z);
        w.interact();
        for _ in 0..700 {
            w.update(0.1);
            if w.plots[0].stage == 3 {
                break;
            }
        }
        w.interact();
        assert_eq!(w.state.wheat, 2);
        meet(&mut w, "toran");
        assert_eq!(w.journal.contract, 2);
        w.bridge.open = true;
        w.player.pos = Vec2::new(PORTAL_X, PORTAL_Z);
        w.interact();
        assert!(w.in_abyss && w.enemies.is_empty());
        w.player.pos = PRISM;
        assert!(!w.solve_prism(0, 0, false, 1));
        assert!(w.solve_prism(0, 1, false, 1));
        let crystals = w.state.crystal;
        assert!(w.solve_prism(0, 1, false, 1));
        assert_eq!(w.state.crystal, crystals);
        let mut resumed = World::new();
        resumed.load(&w.save());
        resumed.player.pos = Vec2::new(0., crate::world::ABYSS_EXIT_Z);
        resumed.interact();
        meet(&mut resumed, "mira");
        assert_eq!(resumed.journal.contract, 4);
        assert_eq!(resumed.coins, w.coins + 12);
    }
    #[test]
    fn discovery_building_and_combat_travel_guards() {
        let mut w = World::new();
        assert!(!w.travel(4));
        w.bridge.open = true;
        w.player.pos = Vec2::new(SITES[4].2, SITES[4].3);
        w.update(0.01);
        w.coins = 10;
        w.state.crystal = 3;
        w.interact();
        assert!(w.journal.clinic);
        w.interact();
        assert_eq!(w.coins, 0);
        let save = w.save();
        let mut restored = World::new();
        restored.load(&save);
        assert!(restored.travel(4));
        restored.bridge.open = false;
        assert!(!restored.travel(4));
        restored.in_abyss = true;
        assert!(!restored.travel(4));
    }
    #[test]
    fn dodge_distance_is_independent_of_direction_and_tick_size() {
        fn distance(mask: u8, dt: f32) -> f32 {
            let mut w = World::new();
            w.set_input(mask);
            w.dodge();
            w.dodge();
            assert_eq!(w.journal.stamina, 70.);
            w.set_input(0);
            for _ in 0..(0.18 / dt).round() as usize {
                w.update(dt)
            }
            w.player.pos.norm()
        }
        assert!((distance(BTN_RIGHT, 0.03) - distance(BTN_RIGHT | BTN_UP, 0.01)).abs() < 0.001);
    }
    #[test]
    fn active_wave_checkpoint_preserves_roles_and_health() {
        let mut w = World::new();
        w.in_abyss = true;
        w.start_wave();
        w.enemies[1].hp = 1;
        w.update(0.05);
        let s = w.save();
        let mut other = World::new();
        other.load(&s);
        assert_eq!(other.enemies, w.enemies);
        assert!(other.state.wave_active);
        assert_eq!(other.enemies[1].tactics.kind, crate::combat::Kind::Shooter);
    }
    #[test]
    fn alternative_crops_yield_potions_and_crystal() {
        for crop in [1, 2] {
            let mut w = World::new();
            let p = &w.plots[0];
            w.player.pos = Vec2::new(p.x, p.z);
            w.journal.crop = crop;
            w.interact();
            w.plots[0].stage = 3;
            w.interact();
            assert_eq!(w.state.wheat, 0);
            if crop == 1 {
                assert_eq!(w.state.potion, 2)
            } else {
                assert_eq!(w.state.crystal, 2)
            }
        }
    }
}
