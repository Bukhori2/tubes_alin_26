//! Atlas Lumi: baris searah jarum jam mulai dari utara, kolom urutan pose.
use crate::{
    render::Sprite,
    world::{World, ATTACK_CD, IMPACT_AT},
};
use std::f32::consts::FRAC_PI_4;

const SIDE: usize = 48;
const COUNT: usize = 8;
// Telapak kaki pada y=40. Sisakan delapan piksel untuk efek di bawah kaki.
pub const FEET_OFFSET: f32 = 40. - SIDE as f32 * 0.5;
type Atlas = [[Sprite; COUNT]; COUNT];

pub struct Lumi {
    run: Atlas,
    attack: Atlas,
}

fn atlas(png: &[u8]) -> Atlas {
    let sheet = Sprite::from_png(png).expect("atlas Lumi RGBA");
    let width = SIDE * COUNT;
    assert_eq!((sheet.w as usize, sheet.h as usize), (width, width));
    std::array::from_fn(|dir| {
        std::array::from_fn(|frame| {
            let mut pixels = Vec::with_capacity(SIDE * SIDE);
            for y in 0..SIDE {
                let start = (dir * SIDE + y) * width + frame * SIDE;
                pixels.extend_from_slice(&sheet.pixels[start..start + SIDE]);
            }
            Sprite {
                w: SIDE as u32,
                h: SIDE as u32,
                pixels,
            }
        })
    })
}

fn direction(w: &World) -> usize {
    let f = w.journal.facing;
    if f.norm() < 1e-6 {
        return 4;
    }
    // Arah tersimpan dalam koordinat dunia. Interior memakai koordinat layar.
    let yaw = if w.journal.visit.is_some() {
        0.
    } else {
        w.cam_yaw
    };
    let angle = f.x.atan2(-f.y) + yaw;
    ((angle / FRAC_PI_4).round() as i32).rem_euclid(8) as usize
}

impl Lumi {
    pub fn load() -> Self {
        Self {
            run: atlas(include_bytes!("../../assets/lumi/run8.png")),
            attack: atlas(include_bytes!("../../assets/lumi/attack8.png")),
        }
    }

    pub fn frame(&self, w: &World) -> &Sprite {
        let dir = direction(w);
        if w.journal.visit.is_none() && w.player.attack_cd > 0. {
            // Gunakan ambang cooldown yang sama dengan perhitungan dampak.
            let frame = [0.08, 0.17, 0.22, IMPACT_AT, 0.36, 0.43, 0.50]
                .partition_point(|&t| w.player.attack_cd <= ATTACK_CD - t);
            &self.attack[dir][frame]
        } else if w.player.moving {
            &self.run[dir][(w.player.anim_timer * 10.) as usize % COUNT]
        } else {
            // Pose netral pertama dan terakhir hanya berbeda di ujung syal.
            &self.attack[dir][if w.elapsed % 1.6 < 0.8 { 0 } else { 7 }]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{BTN_DOWN as D, BTN_LEFT as L, BTN_RIGHT as R, BTN_UP as U};
    use std::ptr::eq;
    const KEYS: [u8; 8] = [U, U | R, R, D | R, D, D | L, L, U | L];

    #[test]
    fn all_screen_directions_follow_camera_and_keep_last_pose() {
        let lumi = Lumi::load();
        let mut w = World::new();
        for yaw in [0., 0.67, 2.4, 5.92] {
            w.cam_yaw = yaw;
            for (dir, mask) in KEYS.into_iter().enumerate() {
                w.set_input(mask);
                w.update(1. / 60.);
                assert_eq!(direction(&w), dir);
                for i in 0..8 {
                    w.player.anim_timer = (i as f32 + 0.5) / 10.;
                    assert!(eq(lumi.frame(&w), &lumi.run[dir][i]));
                }
                w.set_input(0);
                w.update(1. / 60.);
                assert_eq!(direction(&w), dir);
                assert!([0, 7]
                    .iter()
                    .any(|&i| eq(lumi.frame(&w), &lumi.attack[dir][i])));
            }
        }
    }

    #[test]
    fn attack_keeps_aim_and_uses_all_eight_frames() {
        let lumi = Lumi::load();
        for (dir, mask) in KEYS.into_iter().enumerate() {
            let mut w = World::new();
            w.cam_yaw = 1.23;
            w.set_input(mask);
            w.attack();
            w.set_input(KEYS[(dir + 4) % 8]);
            let mut seen = Vec::new();
            for _ in 0..36 {
                let pose = lumi.frame(&w);
                let i = lumi.attack[dir].iter().position(|p| eq(p, pose)).unwrap();
                if seen.last() != Some(&i) {
                    seen.push(i);
                }
                w.update(1. / 60.);
            }
            assert_eq!(seen, [0, 1, 2, 3, 4, 5, 6, 7]);
            w.update(1. / 60.);
            assert_eq!(direction(&w), (dir + 4) % 8);
        }
    }

    #[test]
    fn interior_uses_screen_axes_and_unarmed_frames() {
        let lumi = Lumi::load();
        let mut w = World::new();
        w.player.pos = crate::math::Vec2::new(4., 0.);
        w.cam_yaw = 2.6;
        w.interact();
        assert!(w.room().is_some());
        for (dir, mask) in KEYS.into_iter().enumerate() {
            w.set_input(mask);
            w.update(1. / 60.);
            assert_eq!(direction(&w), dir);
            assert!(!w.begin_attack(w.journal.facing));
            for sprite in lumi.run[dir]
                .iter()
                .chain([&lumi.attack[dir][0], &lumi.attack[dir][7]])
            {
                assert!(!sprite.pixels.contains(&[52, 241, 244, 255]));
                assert!(sprite.pixels.iter().any(|p| p[3] != 0));
            }
        }
    }
}
