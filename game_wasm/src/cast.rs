//! Independent actor, attack and hit layers. Direction always comes from world space.
use crate::{
    combat::{Kind, Phase},
    math::Vec2,
    render::{Camera, Canvas, Rgba, Sprite, Style},
    systems::NpcDef,
    world::{Enemy, World},
};
use std::collections::HashMap;

pub struct Strip(Vec<Sprite>);
impl Strip {
    fn row(sheet: &Sprite, row: usize, side: usize) -> Self {
        let width = sheet.w as usize;
        Self(
            (0..width / side)
                .map(|col| {
                    let mut pixels = Vec::with_capacity(side * side);
                    for y in row * side..(row + 1) * side {
                        let start = y * width + col * side;
                        pixels.extend_from_slice(&sheet.pixels[start..start + side]);
                    }
                    Sprite {
                        w: side as u32,
                        h: side as u32,
                        pixels,
                    }
                })
                .collect(),
        )
    }
    pub fn pose(&self, i: usize) -> &Sprite {
        &self.0[i % self.0.len()]
    }
    fn mirrored(&self) -> Self {
        Self(
            self.0
                .iter()
                .cloned()
                .map(|mut p| {
                    for row in p.pixels.chunks_exact_mut(p.w as usize) {
                        row.reverse()
                    }
                    p
                })
                .collect(),
        )
    }
}
pub fn residents() -> HashMap<&'static str, Strip> {
    let sheet = Sprite::from_png(include_bytes!("../../assets/sprites/cast/people.png")).unwrap();
    PEOPLE
        .iter()
        .enumerate()
        .map(|(i, &id)| (id, Strip::row(&sheet, i, 64)))
        .collect()
}

pub fn patrol(n: &NpcDef, time: f32) -> (f32, bool) {
    let phase = (time + 0.37 * n.x.abs() + n.z.abs()).rem_euclid(10.);
    let moving = (2.0..4.0).contains(&phase) || (7.0..9.0).contains(&phase);
    let offset = (phase - 2.).clamp(0., 2.) - (phase - 7.).clamp(0., 2.);
    ((offset - 1.) * 0.85, moving)
}

pub struct Cast {
    beasts: Vec<[Strip; 2]>,
    effects: Vec<Strip>,
}
impl Cast {
    pub fn load() -> Self {
        let sheet =
            Sprite::from_png(include_bytes!("../../assets/sprites/cast/beasts.png")).unwrap();
        let effects =
            Sprite::from_png(include_bytes!("../../assets/sprites/cast/impact.png")).unwrap();
        Self {
            beasts: (0..24)
                .map(|i| {
                    let left = Strip::row(&sheet, i, 72);
                    let right = left.mirrored();
                    [left, right]
                })
                .collect(),
            effects: (0..12).map(|i| Strip::row(&effects, i, 64)).collect(),
        }
    }
    pub fn creature(&self, e: &Enemy, w: &World) -> Option<&Sprite> {
        let pair = self.beasts.get(e.form? as usize)?;
        let t = &e.tactics;
        let dir = if t.phase == Phase::Approach {
            w.player.pos.sub(Vec2::new(e.x, e.z))
        } else {
            t.aim
        };
        let (s, c) = w.cam_yaw.sin_cos();
        let right = dir.x * c - dir.y * s > 0.;
        let frame = match t.phase {
            Phase::Approach => {
                if (w.elapsed * 3.) as usize % 2 == 0 {
                    0
                } else {
                    11
                }
            }
            Phase::Aim => 1 + ((1. - t.timer / 0.8).clamp(0., 0.999) * 4.) as usize,
            Phase::Strike => 5 + ((1. - t.timer / 0.32).clamp(0., 0.999) * 3.) as usize,
            Phase::Recover => 8 + ((1. - t.timer).clamp(0., 0.999) * 4.) as usize,
        };
        Some(pair[right as usize].pose(frame))
    }
    pub fn deer(&self, w: &World) -> &Sprite {
        self.beasts[3][0].pose(if (w.elapsed * 2.) as usize % 2 == 0 {
            0
        } else {
            11
        })
    }
    pub fn overlay(&self, c: &mut Canvas, cam: &Camera, w: &World) {
        if w.deer_visible() {
            let (x, y) = cam.project(DEER.x, DEER.y);
            crate::atmosphere::glow(
                c,
                x,
                y - 28. * cam.zoom,
                22. * cam.zoom,
                [255, 185, 72],
                0.38 + 0.08 * (w.elapsed * 3.).sin(),
            );
        }
        for b in &w.bolts {
            let dir = b.velocity.normalize_or_zero();
            let mut color = tint(b.element);
            for i in (0..9).rev() {
                let p = b.pos.sub(dir.scale(i as f32 * 0.14));
                let r = 0.37 - i as f32 * 0.033;
                color[3] = 255 - i * 23;
                c.draw_world_ellipse(cam, p, Vec2::new(r, r), color, 1.);
            }
            c.draw_world_ellipse(cam, b.pos, Vec2::new(0.17, 0.17), [255, 255, 243, 255], 1.);
        }
        for e in &w.enemies {
            if e.tactics.phase != Phase::Strike || e.tactics.kind == Kind::Shooter {
                continue;
            }
            let aim = e.tactics.aim;
            let progress = 1. - e.tactics.timer / 0.32;
            for i in 0..36 {
                let angle = progress * 2.4 - 1.2 - i as f32 * 0.037;
                let (s, k) = angle.sin_cos();
                let v = Vec2::new(aim.x * k - aim.y * s, aim.x * s + aim.y * k);
                let p = Vec2::new(e.x, e.z).add(v.scale(1.55));
                let (x, y) = cam.project(p.x, p.y);
                let mut color = tint(e.element());
                color[3] = 250 - i * 6;
                for j in 0..(cam.zoom * 2.).ceil() as i32 {
                    c.blend(x as i32, (y - 8. * cam.zoom) as i32 + j, color);
                }
            }
        }
        if let Some((element, age)) = w.impact {
            if let Some(effect) = self.effects.get(element as usize) {
                c.draw_sprite(
                    effect.pose(((age * 10.) as usize).min(5)),
                    cam.view_w / 2.,
                    cam.view_h / 2. - 20. * cam.zoom,
                    0.,
                    cam.zoom,
                    Style::new(1.),
                );
            }
        }
    }
}

const ELEMENTS: [u8; 24] = [
    0, 1, 2, 11, 3, 4, 2, 3, 5, 7, 6, 6, 8, 8, 8, 8, 9, 1, 9, 9, 10, 10, 10, 10,
];
pub fn tint(id: u8) -> Rgba {
    let [r, g, b] = [
        [255, 165, 110],
        [100, 255, 204],
        [211, 154, 102],
        [103, 203, 79],
        [188, 255, 49],
        [64, 166, 255],
        [201, 169, 255],
        [255, 230, 52],
        [255, 89, 21],
        [122, 240, 255],
        [194, 111, 255],
        [255, 219, 127],
    ]
    .get(id as usize)
    .copied()
    .unwrap_or([255; 3]);
    [r, g, b, 255]
}
impl Enemy {
    pub fn element(&self) -> u8 {
        // Legacy encounters default to physical damage.
        self.form
            .and_then(|id| ELEMENTS.get(id as usize).copied())
            .unwrap_or(0)
    }
}
pub const DEER: Vec2 = Vec2::new(-8., 19.);
pub const DENS: [Vec2; 3] = [
    Vec2::new(128., 89.),
    Vec2::new(-140., 68.),
    Vec2::new(-26., 28.),
];
impl World {
    pub fn deer_visible(&self) -> bool {
        !self.in_abyss && self.journal.visit.is_none() && self.time_label() == "Malam"
    }
    pub fn update_wildlife(&mut self, dt: f32) {
        if self.in_abyss {
            return;
        }
        for (i, home) in DENS.iter().enumerate() {
            self.wild_cooldown[i] = (self.wild_cooldown[i] - dt).max(0.);
            if self.wild_cooldown[i] > 0.
                || home.distance_to(self.player.pos) > 14.
                || self.enemies.iter().any(|e| e.form == Some(i as u8))
            {
                continue;
            }
            self.spawn_slime(home.x, home.y, false);
            let e = self.enemies.last_mut().unwrap();
            e.hp = [5, 4, 6][i];
            e.form = Some(i as u8);
            e.tactics.kind = [Kind::Charger, Kind::Shooter, Kind::Guard][i];
        }
    }
}

const PEOPLE: [&str; 36] = [
    "jati",
    "laras",
    "bayu",
    "darto",
    "rima",
    "wira",
    "pipit",
    "kirana",
    "bima",
    "intan",
    "sena",
    "lira",
    "diah",
    "bram",
    "aska",
    "raka",
    "damar",
    "sekar",
    "nila",
    "tara",
    "astri",
    "jalu",
    "awan",
    "maya",
    "herbalist",
    "potter",
    "beekeeper",
    "baker",
    "cartographer",
    "climber",
    "signaler",
    "gardener",
    "ferryman",
    "geologist",
    "listener",
    "archivist",
];
pub const NAMES: [&str; 24] = [
    "Celeng apel",
    "Ngengat biji",
    "Siput nisan",
    "Rusa lentera",
    "Belalang duri",
    "Katak tudung",
    "Kumbang kayu",
    "Penjaga Akar",
    "Berang-berang sirip",
    "Ubur-ubur pemanah",
    "Kepiting prisma",
    "Sphinx Kristal",
    "Salamander api",
    "Kelelawar arang",
    "Armadilo lava",
    "Raksasa Bara",
    "Lynx taring es",
    "Burung hantu es",
    "Kura-kura benteng",
    "Roh Musim Dingin",
    "Macan komet",
    "Mata serpih",
    "Peti peniru",
    "Rootwarden",
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::combat::Bolt;

    #[test]
    fn can_aim_and_hit_at_any_bearing_even_after_camera_rotation() {
        for yaw in [0., 1.27] {
            for i in 0..32 {
                let angle = i as f32 * std::f32::consts::TAU / 32.;
                let dir = Vec2::new(angle.cos(), angle.sin());
                for role in 0..3 {
                    let mut w = World::new();
                    w.in_abyss = true;
                    w.start_wave();
                    let mut e = w.enemies.remove(role);
                    e.x = 0.;
                    e.z = 0.;
                    w.enemies = vec![e];
                    w.player.pos = dir.scale(if role == 1 { 7. } else { 2.5 });
                    w.update(0.01);
                    w.rotate_camera(yaw);
                    assert!(w.enemies[0].tactics.aim.dot(dir) > 0.999);
                    let mut shot = false;
                    for _ in 0..100 {
                        w.update(1. / 60.);
                        if let Some(b) = w.bolts.first() {
                            assert!(b.velocity.normalize_or_zero().dot(dir) > 0.999);
                            shot = true;
                        }
                        if w.impact.is_some() {
                            break;
                        }
                    }
                    assert_eq!(shot, role == 1);
                    assert_eq!(w.impact.unwrap().0, ELEMENTS[4 + role]);
                    assert_eq!(w.state.hp, 8);
                }
            }
        }
    }

    #[test]
    fn escaping_locked_aim_and_dodging_do_not_trigger_hit_effects() {
        let mut w = World::new();
        w.in_abyss = true;
        w.start_wave();
        w.enemies = vec![w.enemies.remove(1)];
        w.enemies[0].x = 0.;
        w.enemies[0].z = 0.;
        w.player.pos = Vec2::new(6., 0.);
        w.update(0.01);
        w.player.pos = Vec2::new(0., 6.);
        for _ in 0..100 {
            w.update(1. / 60.)
        }
        assert!(w.impact.is_none());
        for id in 0..12 {
            w.player.invuln = 1.;
            w.bolts.push(Bolt {
                pos: w.player.pos,
                velocity: Vec2::new(1., 0.),
                life: 1.,
                element: id,
            });
            w.update(0.01);
            assert!(w.impact.is_none());
        }
        assert_eq!(w.state.hp, 10);
    }

    #[test]
    fn all_new_poses_exist_and_old_saves_load() {
        let cast = Cast::load();
        for strip in cast
            .effects
            .iter()
            .chain(cast.beasts.iter().flatten())
            .chain(residents().values())
        {
            assert!(strip.0.iter().all(|p| p.pixels.iter().any(|px| px[3] > 0)));
        }
        let mut w = World::new();
        w.in_abyss = true;
        w.start_wave();
        let mut legacy = serde_json::to_value(&w.enemies[0]).unwrap();
        legacy.as_object_mut().unwrap().remove("form");
        assert_eq!(serde_json::from_value::<Enemy>(legacy).unwrap().form, None);
        let bolt: Bolt =
            serde_json::from_str(r#"{"pos":{"x":1,"y":2},"velocity":{"x":1,"y":0},"life":1}"#)
                .unwrap();
        assert_eq!(bolt.element, 0);
    }

    #[test]
    fn tour_visits_every_character_and_every_biome() {
        let mut g = crate::GameEngine::new();
        for (i, n) in crate::systems::NPCS.iter().enumerate() {
            g.world.in_abyss = n.abyss_depth.is_some();
            g.world.depth = n.abyss_depth.unwrap_or(0);
            assert!(g.preview_character(i, false));
        }
        for i in 0..24 {
            g.world = World::new();
            g.world.in_abyss = i >= 4;
            g.world.depth = (i / 4_usize).saturating_sub(1);
            assert!(g.preview_character(i, true));
            g.world.update(0.01);
            if i == 3 {
                assert!(g.world.deer_visible());
                g.world.interact();
                assert_eq!(g.world.impact.unwrap().0, 11);
            } else {
                assert_eq!(g.world.enemies[0].form, Some(i as u8));
                let mut restored = World::new();
                restored.load(&g.world.save());
                assert_eq!(restored.enemies[0].form, Some(i as u8));
            }
        }
    }
}
