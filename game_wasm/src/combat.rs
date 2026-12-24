use crate::math::Vec2;
use crate::world::{Enemy, ABYSS_LIMIT};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum Kind {
    #[default]
    Charger,
    Shooter,
    Guard,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum Phase {
    #[default]
    Approach,
    Aim,
    Strike,
    Recover,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Tactics {
    pub kind: Kind,
    pub phase: Phase,
    pub timer: f32,
    pub aim: Vec2,
    pub shots: u32,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bolt {
    pub pos: Vec2,
    pub velocity: Vec2,
    pub life: f32,
    #[serde(default)]
    pub element: u8,
}
impl Enemy {
    pub fn tick_tactics(
        &mut self,
        dt: f32,
        player: Vec2,
        bolts: &mut Vec<Bolt>,
        boss_hp: i32,
    ) -> bool {
        let to = player.sub(Vec2::new(self.x, self.z));
        let distance = to.norm();
        let element = self.element();
        let t = &mut self.tactics;
        t.timer -= dt;
        self.hit_flash = (self.hit_flash - dt).max(0.);
        let mut velocity = Vec2::ZERO;
        let mut hit = false;
        match t.phase {
            Phase::Approach => {
                let reach = if t.kind == Kind::Shooter { 9. } else { 4. };
                if distance > reach {
                    velocity = to.normalize_or_zero().scale(2.6)
                } else {
                    t.phase = Phase::Aim;
                    t.aim = if distance > 0.001 {
                        to.normalize_or_zero()
                    } else {
                        Vec2::new(0., 1.)
                    };
                    t.timer = if self.boss && self.hp <= boss_hp / 2 {
                        0.55
                    } else {
                        0.8
                    };
                }
            }
            Phase::Aim if t.timer <= 0. => {
                t.phase = Phase::Strike;
                t.timer = 0.32;
                if t.kind == Kind::Shooter {
                    bolts.push(Bolt {
                        pos: Vec2::new(self.x, self.z),
                        velocity: t.aim.scale(11.),
                        life: 1.6,
                        element,
                    });
                }
            }
            Phase::Strike => {
                if t.kind != Kind::Shooter {
                    velocity = t.aim.scale(if t.kind == Kind::Guard { 6. } else { 14. });
                    hit = distance < 1.6
                        && (distance < 0.35 || t.aim.dot(to.normalize_or_zero()) > 0.);
                }
                // On contact, recoil along the locked approach instead of passing through Lumi.
                if hit {
                    velocity = t.aim.scale(-4.);
                }
                if hit || t.timer <= 0. {
                    t.phase = Phase::Recover;
                    t.timer = 1.;
                }
            }
            Phase::Recover if t.timer > 0.8 && t.kind != Kind::Shooter => {
                velocity = t.aim.scale(-4.);
            }
            Phase::Recover if t.timer <= 0. => {
                t.phase = Phase::Approach;
                t.shots += 1;
                if self.boss {
                    t.kind = if self.hp <= boss_hp / 2 && t.shots % 3 == 0 {
                        Kind::Guard
                    } else if t.shots % 2 == 0 {
                        Kind::Charger
                    } else {
                        Kind::Shooter
                    }
                }
            }
            _ => {}
        }
        let limit = if self.form.is_some_and(|id| id < 4) {
            crate::world::WORLD_LIMIT
        } else {
            ABYSS_LIMIT
        };
        self.x = (self.x + velocity.x * dt).clamp(-limit, limit);
        self.z = (self.z + velocity.y * dt).clamp(-limit, limit);
        hit
    }
}

#[cfg(test)]
mod encounter_tests {
    use super::*;
    use crate::world::World;

    #[test]
    fn charge_locks_aim_and_shooter_emits_one_bolt_per_cycle() {
        let mut w = World::new();
        w.in_abyss = true;
        w.start_wave();
        let mut bolts = Vec::new();
        for e in &mut w.enemies {
            e.x = 0.;
            e.z = 0.;
            e.tick_tactics(0.01, Vec2::new(2., 0.), &mut bolts, 20);
            assert_eq!(e.tactics.phase, Phase::Aim);
            let locked = e.tactics.aim;
            for _ in 0..81 {
                e.tick_tactics(0.01, Vec2::new(0., 3.), &mut bolts, 20);
            }
            assert_eq!(e.tactics.aim, locked);
            assert_eq!(e.tactics.phase, Phase::Strike);
            for _ in 0..34 {
                e.tick_tactics(0.01, Vec2::new(0., 3.), &mut bolts, 20);
            }
            assert_eq!(e.tactics.phase, Phase::Recover);
        }
        assert_eq!(bolts.len(), 1);
        assert!(bolts[0].velocity.x > 0. && bolts[0].velocity.y.abs() < 1e-6);
    }

    #[test]
    fn five_boss_rewards_survive_checkpoints_and_are_not_paid_twice() {
        let mut w = World::new();
        w.in_abyss = true;
        for depth in 0..5 {
            assert_eq!(w.depth, depth);
            w.start_wave();
            for _ in 0..3 {
                let e = &mut w.enemies[0];
                e.hp = 1;
                e.tactics.phase = Phase::Recover;
                w.player.pos = Vec2::new(e.x, e.z);
                w.player.attack_cd = 0.;
                w.attack();
                w.advance_attack(crate::world::IMPACT_AT);
            }
            let boss = w.enemies.iter_mut().find(|e| e.boss).unwrap();
            boss.hp = 1;
            w.player.pos = Vec2::new(boss.x, boss.z);
            w.player.attack_cd = 0.;
            let mut restored = World::new();
            restored.load(&w.save());
            w = restored;
            w.attack();
            w.advance_attack(crate::world::IMPACT_AT);
            assert!(w.cleared[depth]);
            assert!(w.enemies.is_empty());
            let reward = w.state.crystal;
            w.player.attack_cd = 0.;
            w.attack();
            w.advance_attack(crate::world::IMPACT_AT);
            assert_eq!(reward, w.state.crystal);
        }
        assert_ne!(w.ending, crate::depth::Ending::None);
    }
}
