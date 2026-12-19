//! Stable building IDs keep saved interiors mapped to their original doorway.
use crate::assets::Assets;
use crate::expedition::SITES;
use crate::math::Vec2;
use crate::render::{Canvas, Style};
use crate::world::{World, HOUSE_X, HOUSE_Z};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Visit {
    pub id: usize,
    pub feet: Vec2,
}

pub struct House {
    pub id: usize,
    pub door: Vec2,
    pub name: &'static str,
    pub style: &'static str,
    pub service: Option<usize>,
}

const STOPS: &[(f32, f32)] = &[
    (4., -1.),
    (64., -15.),
    (188., -15.),
    (-64., -15.),
    (-144., -15.),
    (-240., -15.),
    (20., -90.),
    (20., 85.),
    (20., 156.),
    (-204., -82.),
    (-204., 86.),
    (216., 96.),
    (96., 169.),
    (116., -172.),
    (-128., -155.),
    (-154., 161.),
];

pub fn buildings(clinic: bool) -> impl Iterator<Item = House> {
    let basic = [
        House {
            id: 0,
            door: Vec2::new(HOUSE_X, HOUSE_Z),
            name: "Pondok pemain",
            style: "pondok",
            service: None,
        },
        House {
            id: 1,
            door: Vec2::new(-6., 2.8),
            name: "Kincir desa",
            style: "kincir",
            service: Some(2),
        },
        House {
            id: 2,
            door: Vec2::new(36., 33.),
            name: "Kincir kebun",
            style: "kincir",
            service: Some(2),
        },
        House {
            id: 3,
            door: Vec2::new(-183., 162.),
            name: "Klinik Apotek Barat",
            style: "apotek",
            service: Some(4),
        },
    ];
    let villages = SITES.iter().enumerate().flat_map(|(i, &(name, _, x, z))| {
        let style = [
            "pasar",
            "bengkel",
            "kebun",
            "ekspedisi",
            "herbal",
            "penginapan",
        ][i];
        [
            House {
                id: 4 + 2 * i,
                door: Vec2::new(x - 5., z - 6.5),
                name: "Rumah warga",
                style: "pondok",
                service: None,
            },
            House {
                id: 5 + 2 * i,
                door: Vec2::new(x + 6., z - 7.),
                name,
                style,
                service: Some(i),
            },
        ]
    });
    let inns = STOPS.iter().enumerate().map(|(i, &(x, z))| House {
        id: i + 16,
        door: Vec2::new(x, z),
        name: "Kedai perjalanan",
        style: "kedai",
        service: Some(5),
    });
    basic
        .into_iter()
        .filter(move |h| h.id != 3 || clinic)
        .chain(villages)
        .chain(inns)
}

fn clear(x: f32, y: f32) -> bool {
    (32.0..=288.).contains(&x)
        && (65.0..=150.).contains(&y)
        && !((112.0..=208.).contains(&x) && y < 82.)
        && !(x < 91. && (y < 81. || x < 72. && y < 115. || y > 117.))
        && !(x > 226. && (y < 80. || x > 238. && y > 91.))
}

impl Visit {
    pub fn valid(self, world: &World) -> bool {
        !world.in_abyss
            && clear(self.feet.x, self.feet.y)
            && buildings(world.journal.clinic)
                .any(|h| h.id == self.id && h.door.distance_to(world.player.pos) < 2.5)
    }
    fn at_exit(self) -> bool {
        (self.feet.x - 160.).abs() <= 21. && self.feet.y >= 133.
    }
    fn at_counter(self) -> bool {
        (self.feet.x - 160.).abs() <= 42. && self.feet.y <= 97.
    }
    fn walk(&mut self, step: Vec2) {
        if clear(self.feet.x + step.x, self.feet.y) {
            self.feet.x += step.x
        }
        if clear(self.feet.x, self.feet.y + step.y) {
            self.feet.y += step.y
        }
    }
}

impl World {
    pub fn room(&self) -> Option<House> {
        let visit = self.journal.visit?;
        buildings(self.journal.clinic).find(|h| h.id == visit.id)
    }

    pub fn doorway(&self) -> Option<House> {
        if self.in_abyss || self.journal.visit.is_some() {
            return None;
        }
        buildings(self.journal.clinic).find(|h| {
            let delta = self.player.pos.sub(h.door);
            delta.x.abs() <= 1.5 && (-0.55..=1.9).contains(&delta.y)
        })
    }

    pub fn room_prompt(&self) -> Option<String> {
        if let Some(h) = self.doorway() {
            return Some(format!("E · Masuk {}", h.name));
        }
        let v = self.journal.visit?;
        let h = self.room()?;
        if v.at_exit() {
            return Some("E · Keluar ke desa".into());
        }
        if v.at_counter() {
            return Some(match h.service {
                Some(4) if self.journal.clinic => "E · Beli ramuan · 2 koin".into(),
                Some(i) => format!("E · {}", SITES[i].1),
                None => "E · Baca catatan di meja".into(),
            });
        }
        Some(format!("{} · Meja di utara, pintu di selatan", h.name))
    }

    pub fn use_room(&mut self) -> bool {
        if let Some(h) = self.doorway() {
            self.player.pos = h.door.add(Vec2::new(0., 1.));
            self.journal.visit = Some(Visit {
                id: h.id,
                feet: Vec2::new(160., 138.),
            });
            self.player.attack_cd = 0.;
            self.dash_left = 0.;
            self.player.moving = false;
            self.toast(h.name);
            return true;
        }
        let Some(v) = self.journal.visit else {
            return false;
        };
        if v.at_exit() {
            self.journal.visit = None;
            self.player.moving = false;
            self.toast("Kembali ke desa.");
        } else if v.at_counter() {
            if let Some(i) = self.room().and_then(|h| h.service) {
                self.district_service(i)
            } else {
                self.toast("Mira menjual benih. Bawa 2 gandum ke Toran untuk kompas ekspedisi.");
            }
        }
        true
    }

    pub fn walk_inside(&mut self, dt: f32) {
        let dir = self.input_direction();
        if let Some(v) = &mut self.journal.visit {
            if dir.norm() > 0. { self.journal.facing = dir; }
            v.walk(dir.scale(dt * 65.));
            self.player.moving = dir.norm() > 0.;
            self.player.anim_timer += dt;
            self.journal.stamina = (self.journal.stamina + 17. * dt).min(100.);
        }
    }
}

pub fn render(world: &World, assets: &Assets, canvas: &mut Canvas) -> bool {
    let Some(visit) = world.journal.visit else {
        return false;
    };
    let Some(h) = world.room() else { return false };
    let bg = &assets.village[format!("room_{}", h.style).as_str()];
    let (cw, ch) = (canvas.w as f32, canvas.h as f32);
    let scale = (cw / 320.0).max(ch / 180.0);
    let (cx, cy) = (cw / 2.0, ch / 2.0);
    let (bw, bh) = (bg.w as f32, bg.h as f32);
    for y in 0..canvas.h as usize {
        for x in 0..canvas.w as usize {
            let lx = ((x as f32 + 0.5 - cx) / scale + 160.0).clamp(0.0, bw - 0.001);
            let ly = ((y as f32 + 0.5 - cy) / scale + 90.0).clamp(0.0, bh - 0.001);
            let pixel = bg.pixel(lx as u32, ly as u32);
            let out = (y * canvas.w + x) * 4;
            canvas.pixels[out..out + 4].copy_from_slice(&pixel);
        }
    }
    let sprite = assets.lumi.frame(world);
    let sx = (visit.feet.x - 160.0) * scale + cx;
    let sy = (visit.feet.y - 90.0) * scale + cy;
    canvas.draw_sprite(
        sprite,
        sx,
        sy - crate::lumi::FEET_OFFSET * scale,
        0.,
        scale,
        Style::new(1.),
    );
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{BTN_DOWN, BTN_UP};
    #[test]
    fn all_doors_render_save_and_return_to_the_same_building() {
        let assets = Assets::load();
        let mut canvas = Canvas::new(320, 180);
        assert_eq!(buildings(true).count(), 32);
        for h in buildings(true) {
            let mut w = World::new();
            w.bridge.open = true;
            w.journal.clinic = true;
            w.player.pos = h.door;
            assert!(w.prompt().contains("Masuk"), "{}", h.name);
            w.interact();
            assert_eq!(w.room().unwrap().id, h.id);
            assert!(render(&w, &assets, &mut canvas));
            w.set_input(BTN_UP);
            for _ in 0..65 {
                w.update(1. / 60.)
            }
            assert!(w.journal.visit.unwrap().at_counter());
            assert!(!w.travel(0));
            let mut saved = World::new();
            saved.load(&w.save());
            assert_eq!(saved.room().unwrap().id, h.id);
            saved.set_input(BTN_DOWN);
            for _ in 0..65 {
                saved.update(1. / 60.)
            }
            assert!(saved.prompt().contains("Keluar"));
            saved.interact();
            assert!(saved.room().is_none());
            assert_eq!(saved.doorway().unwrap().id, h.id);
        }
    }
}
