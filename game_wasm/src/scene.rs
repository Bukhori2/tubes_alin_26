//! Menyusun seluruh dunia menjadi satu frame framebuffer.
//!
//! Urutan gambar: permukaan datar (rumput, jalan, lantai kedalaman, tanah
//! kebun) → efek di tanah (cincin serangan) → objek bertumpuk yang diurutkan
//! berdasarkan y pangkal (lapisan paling bawah), bukan lapisan teratas.

#[path = "scene_places.rs"]
mod places;
use crate::assets::{Assets, Direction, LpcSheet};
use crate::landscape;
use crate::math::Vec2;
use crate::render::{lit_color, Camera, Canvas, Rgba, SpriteStack, Style};
use crate::river::BRIDGE_Z;
use crate::world::{World, HOUSE_X, HOUSE_Z, PORTAL_X, PORTAL_Z, TREE_SPOTS};
use places::*;

const PATH: Rgba = [138, 106, 72, 255];
const DUNGEON: Rgba = [58, 50, 72, 255];
const SOIL: Rgba = [107, 74, 47, 255];
const WATER: Rgba = [57, 130, 160, 255];
const WATER_LIGHT: Rgba = [136, 201, 202, 255];
const WOOD: Rgba = [150, 104, 60, 255];
const WOOD_DARK: Rgba = [110, 74, 42, 255];
const STONE: Rgba = [140, 143, 152, 255];

struct StackDraw<'a> {
    base_x: f32,
    base_y: f32,
    stack: SpriteStack<'a>,
    angle: f32,
    flash: f32,
    bob: f32,
}

struct CharacterDraw<'a> {
    x: f32,
    z: f32,
    sheet: &'a LpcSheet,
    direction: Direction,
    moving: bool,
    phase: f32,
}

pub fn render(world: &World, assets: &Assets, canvas: &mut Canvas) {
    if crate::interior::render(world, assets, canvas) {
        return;
    }
    let cam = Camera {
        focus: world.player.pos,
        yaw: world.cam_yaw,
        zoom: world.zoom,
        view_w: canvas.w as f32,
        view_h: canvas.h as f32,
    };
    let light = world.light();

    if world.in_abyss {
        draw_abyss(canvas, &cam, &assets.abyss_floor[world.depth]);
        landscape::abyss_floor(canvas, &cam, world);
    } else {
        // Permukaan tanah.
        draw_grass(canvas, &cam, &assets.meadow, light);
        // Main roads meet at the bridge. The farm spur ends before the plots.
        for &(x, z, half_x, half_z) in VILLAGE_ROADS {
            canvas.draw_world_rect(
                &cam,
                Vec2::new(x, z),
                Vec2::new(half_x, half_z),
                PATH,
                light,
            );
        }
        landscape::village_floor(canvas, &cam, light);
        // Pasangan batu pipih memandu pemain sepanjang jalan desa.
        for step in -30..=30 {
            let stagger = if step % 2 == 0 { -0.32 } else { 0.38 };
            let z = step as f32 * 1.65;
            canvas.draw_world_ellipse(
                &cam,
                Vec2::new(12.0 + stagger, z),
                Vec2::new(0.58, 0.31),
                [169, 141, 100, 255],
                light,
            );
            canvas.draw_world_ellipse(
                &cam,
                Vec2::new(11.85 + stagger, z - 0.08),
                Vec2::new(0.29, 0.09),
                [191, 161, 117, 255],
                light,
            );
        }
        canvas.draw_world_ellipse(
            &cam,
            Vec2::new(PORTAL_X, PORTAL_Z),
            Vec2::new(6.5, 5.0),
            DUNGEON,
            light,
        );
        for plot in &world.plots {
            canvas.draw_world_rect(
                &cam,
                Vec2::new(plot.x, plot.z),
                Vec2::new(1.1, 1.1),
                SOIL,
                light,
            );
            for ridge in [-0.67, 0.0, 0.67] {
                canvas.draw_world_rect(
                    &cam,
                    Vec2::new(plot.x + ridge, plot.z),
                    Vec2::new(0.08, 0.87),
                    [134, 92, 61, 255],
                    light,
                );
            }
        }

        if world.weather.state() == crate::weather::WeatherState::Salju {
            // Snow settles on grass more heavily than on the travelled paths.
            for pixel in canvas.pixels.chunks_exact_mut(4) {
                let mix = if pixel[1] > pixel[0] { 0.70 } else { 0.20 };
                for (k, c) in [203., 226., 239.].into_iter().enumerate() {
                    pixel[k] =
                        (pixel[k] as f32 * (1. - mix) + c * mix * (0.44 + 0.56 * light)) as u8;
                }
            }
        }
        // Sungai di atas permukaan tanah: pita air + garis arus bergerak.
        let river = &world.river;
        canvas.draw_world_rect(
            &cam,
            Vec2::new(river.center_x, 0.0),
            Vec2::new(river.half_width, crate::world::WORLD_LIMIT + 8.0),
            WATER,
            light,
        );
        for side in [-1.0, 1.0] {
            canvas.draw_world_rect(
                &cam,
                Vec2::new(river.center_x + side * (river.half_width - 0.22), 0.0),
                Vec2::new(0.22, crate::world::WORLD_LIMIT + 8.0),
                [96, 166, 170, 255],
                light,
            );
        }
        for i in 0..240 {
            let z =
                (i as f32 * 2.7 + world.elapsed * river.flow_speed * 2.0).rem_euclid(648.0) - 324.0;
            canvas.draw_world_rect(
                &cam,
                Vec2::new(
                    river.center_x + (((i * 7) % 11) as f32 / 6.0 - 0.8) * river.half_width,
                    z,
                ),
                Vec2::new(river.half_width * 0.16, 0.09),
                WATER_LIGHT,
                light,
            );
        }

        // Jembatan: papan kayu bila terbuka, tiang batu bila belum.
        if world.bridge.open {
            canvas.draw_world_rect(
                &cam,
                Vec2::new(river.center_x, BRIDGE_Z),
                Vec2::new(river.half_width + 0.6, 1.2),
                WOOD,
                light,
            );
            for i in -4..=4 {
                canvas.draw_world_rect(
                    &cam,
                    Vec2::new(river.center_x + i as f32 * 0.56, BRIDGE_Z),
                    Vec2::new(0.055, 1.1),
                    WOOD_DARK,
                    light,
                );
            }
            for offset in [-1.0f32, 1.0] {
                canvas.draw_world_rect(
                    &cam,
                    Vec2::new(river.center_x, BRIDGE_Z + offset),
                    Vec2::new(river.half_width + 0.6, 0.15),
                    WOOD_DARK,
                    light,
                );
            }
        } else {
            for side in [-1.0f32, 1.0] {
                canvas.draw_world_rect(
                    &cam,
                    Vec2::new(river.center_x + side * (river.half_width + 0.4), BRIDGE_Z),
                    Vec2::new(0.4, 1.2),
                    STONE,
                    light,
                );
            }
        }
    }

    if world.in_abyss || world.enemies.iter().any(|e| e.form.is_some()) {
        use crate::combat::{Kind, Phase};
        for enemy in &world.enemies {
            let pos = Vec2::new(enemy.x, enemy.z);
            if enemy.tactics.phase == Phase::Aim {
                let count = if enemy.tactics.kind == Kind::Shooter {
                    13
                } else {
                    6
                };
                for i in 1..=count {
                    canvas.draw_world_ellipse(
                        &cam,
                        pos.add(enemy.tactics.aim.scale(i as f32 * 0.72)),
                        Vec2::new(0.16, 0.16),
                        crate::cast::tint(enemy.element()),
                        1.,
                    );
                }
            }
            if enemy.tactics.kind == Kind::Guard && enemy.tactics.phase != Phase::Recover {
                canvas.draw_world_ring(&cam, pos, 1.3, 1.5, [184, 218, 242, 255], 1.);
            }
            if enemy.boss && enemy.hp <= crate::depth::layer(world.depth).boss_hp / 2 {
                canvas.draw_world_ring(&cam, pos, 2.1, 2.25, [254, 165, 103, 255], 1.);
            }
        }
    }
    // Ground contact is tied to world positions, including airborne enemies.
    for pos in
        std::iter::once(world.player.pos).chain(world.enemies.iter().map(|e| Vec2::new(e.x, e.z)))
    {
        let (cx, cy) = cam.project(pos.x, pos.y);
        let rx = 6.0 * cam.zoom;
        let ry = 2.3 * cam.zoom;
        for y in -ry.ceil() as i32..=ry.ceil() as i32 {
            for x in -rx.ceil() as i32..=rx.ceil() as i32 {
                if (x as f32 / rx).powi(2) + (y as f32 / ry).powi(2) <= 1. {
                    canvas.blend(cx as i32 + x, cy as i32 + y, [23, 25, 38, 95]);
                }
            }
        }
    }
    // Jejak kristal mengikuti arah bidik di bidang tanah.
    if world.attack_flash > 0. {
        let aim = world.journal.facing;
        for i in -32..=32 {
            let t = i as f32 / 32.;
            let (s, c) = (t * 1.25).sin_cos();
            let dir = Vec2::new(aim.x * c - aim.y * s, aim.x * s + aim.y * c);
            let p = world.player.pos.add(dir.scale(3.2 - t * t));
            let (x, y) = cam.project(p.x, p.y);
            let alpha = (230. * world.attack_flash * (1. - t.abs())) as u8;
            canvas.blend(x as i32, y as i32, [133, 255, 255, alpha]);
            canvas.blend(x as i32, y as i32 + 1, [24, 208, 240, alpha]);
        }
    }

    // Objek bertumpuk (sprite stacking).
    let mut stacks: Vec<StackDraw> = Vec::with_capacity(220);

    draw_frontier(&mut stacks, &cam, assets, world);
    for npc in crate::systems::NPCS.iter().filter(|npc| world.npc_on_map(npc)) {
        if let Some(strip) = assets.residents.get(npc.id) {
            let moving = crate::cast::patrol(npc, world.elapsed).1;
            let frame = if moving { (world.elapsed * 10.) as usize } else { 0 };
            push(&mut stacks, &cam, world.npc_pos(npc), SpriteStack {
                sprite: strip.pose(frame), layers: 1, spacing: 0., scale: 0.75, base_shade: 1.,
            }, 0., 0., -3. * cam.zoom);
        }
    }
    if world.deer_visible() {
        push(&mut stacks, &cam, crate::cast::DEER, SpriteStack {
            sprite: assets.cast.deer(world), layers: 1, spacing: 0., scale: 0.88, base_shade: 1.,
        }, 0., 0., 7. * -cam.zoom);
    }
    if world.in_abyss {
        use crate::world::{ABYSS_ALTAR_Z, ABYSS_EXIT_Z};
        let life = &assets.depth_life[world.depth];
        depth_details(&mut stacks, &cam, assets, world);
        let landmarks = [
            (
                -6.,
                ABYSS_EXIT_Z - 2.4,
                life.frame(world.elapsed * 4.),
                1.25,
            ),
            (
                7.5,
                ABYSS_ALTAR_Z - 3.2,
                life.frame(world.elapsed * 4. + 1.),
                1.25,
            ),
            (
                crate::expedition::PRISM.x - 5.,
                crate::expedition::PRISM.y - 2.5,
                life.frame(world.elapsed * 4. + 2.),
                1.1,
            ),
            (0.0, ABYSS_EXIT_Z, &assets.portal, 1.1),
            (0.0, ABYSS_ALTAR_Z, &assets.crystal, 1.6),
            (
                crate::expedition::ARCH.x,
                crate::expedition::ARCH.y,
                if world.journal.prism[world.depth] {
                    &assets.portal
                } else {
                    &assets.crystal
                },
                1.2,
            ),
            (
                crate::expedition::PRISM.x,
                crate::expedition::PRISM.y,
                &assets.crystal,
                2.2,
            ),
            (-40.0, 20.0, &assets.abyss_relic[world.depth], 1.0),
            (-30.4, -14.8, &assets.abyss_relic[world.depth], 0.75),
            (21.2, -42.0, &assets.abyss_relic[world.depth], 0.95),
            (-22.8, 44.0, &assets.abyss_relic[world.depth], 0.85),
            (46.4, 30.4, &assets.abyss_relic[world.depth], 1.15),
            (44.0, -40.0, &assets.abyss_relic[world.depth], 1.1),
            (-48.0, -44.0, &assets.abyss_relic[world.depth], 1.0),
        ];
        for (x, z, sprite, scale) in landmarks {
            if std::ptr::eq(sprite, &assets.abyss_relic[world.depth])
                && (landscape::near_path(world.depth, Vec2::new(x, z), 3.)
                    || landscape::STOPS[world.depth]
                        .iter()
                        .any(|&(_, a, b)| (x - a).hypot(z - b) < 9.))
            {
                continue;
            }
            push(
                &mut stacks,
                &cam,
                Vec2::new(x, z),
                SpriteStack {
                    sprite,
                    layers: 3,
                    spacing: 0.6,
                    scale,
                    base_shade: 0.7,
                },
                0.0,
                0.0,
                0.0,
            );
        }
    } else {
        draw_settlements(&mut stacks, &cam, assets, world);
        for &(x, z) in TREE_SPOTS.iter() {
            push(
                &mut stacks,
                &cam,
                Vec2::new(x, z),
                SpriteStack {
                    sprite: &assets.tree,
                    layers: 10,
                    spacing: 0.55,
                    scale: 2.2,
                    base_shade: 0.45,
                },
                0.0,
                0.0,
                0.0,
            );
        }

        let portal_pulse = 1.0 + (world.elapsed * 2.0).sin() * 0.04;
        push(
            &mut stacks,
            &cam,
            Vec2::new(PORTAL_X, PORTAL_Z),
            SpriteStack {
                sprite: &assets.portal,
                layers: 8,
                spacing: 0.65,
                scale: 1.9 * portal_pulse,
                base_shade: 0.55,
            },
            0.0,
            0.0,
            0.0,
        );

        for (index, plot) in world.plots.iter().enumerate() {
            if !plot.planted {
                continue;
            }
            let stage = plot.stage.min(3) as usize;
            // Tanaman miring mengikuti angin (offset kecil di ruang dunia).
            let sway = Vec2::new(
                world.wind.direction.0[0] as f32,
                world.wind.direction.0[1] as f32,
            )
            .scale(world.wind.strength as f32 * 0.18);
            push(
                &mut stacks,
                &cam,
                Vec2::new(plot.x + sway.x, plot.z + sway.y),
                SpriteStack {
                    sprite: match world.journal.planted[index] {
                        1 => &assets.herb[stage],
                        2 => &assets.tuber[stage],
                        _ => &assets.wheat[stage],
                    },
                    layers: 3,
                    spacing: 1.0,
                    scale: 1.2,
                    base_shade: 0.7,
                },
                0.0,
                0.0,
                0.0,
            );
        }
    }
    let hopping = (world.elapsed * 6.0).sin() > 0.0;
    for enemy in &world.enemies {
        let creature = assets.cast.creature(enemy, world);
        let sprite = if let Some(sprite) = creature {
            sprite
        } else if world.in_abyss || enemy.boss {
            let role = if enemy.boss {
                3
            } else {
                match enemy.tactics.kind {
                    crate::combat::Kind::Charger => 0,
                    crate::combat::Kind::Shooter => 1,
                    crate::combat::Kind::Guard => 2,
                }
            };
            assets.monsters[world.depth][role].frame(world.elapsed * 4.0)
        } else if hopping {
            &assets.slime_hop
        } else {
            &assets.slime_idle
        };
        let (layers, scale) = if creature.is_some() {
            (1, if enemy.boss { 1.15 } else { 0.84 })
        } else if enemy.boss {
            (3, 1.4)
        } else if world.in_abyss {
            (2, 1.1)
        } else {
            (3, 1.4)
        };
        push(
            &mut stacks,
            &cam,
            Vec2::new(enemy.x, enemy.z),
            SpriteStack {
                sprite,
                layers,
                spacing: 1.2,
                scale,
                base_shade: 0.6,
            },
            0.0,
            (enemy.hit_flash / 0.15).clamp(0.0, 1.0),
            if creature.is_some() {
                let step = if enemy.tactics.phase == crate::combat::Phase::Approach {
                    (world.elapsed * 8. + enemy.x).sin().abs() * 2.
                } else { 0. };
                (step - 8. * scale) * cam.zoom
            } else if world.in_abyss && enemy.tactics.kind == crate::combat::Kind::Shooter {
                (world.elapsed * 4.0 + enemy.x).sin() * 1.5 + 2.
            } else {
                0.
            },
        );
    }

    for drop in &world.drops {
        let bob = ((world.elapsed * 6.0 + drop.x).sin() * 1.5).max(0.0);
        push(
            &mut stacks,
            &cam,
            Vec2::new(drop.x, drop.z),
            SpriteStack {
                sprite: &assets.crystal,
                layers: 3,
                spacing: 1.0,
                scale: 1.4,
                base_shade: 0.7,
            },
            0.0,
            0.0,
            bob,
        );
    }

    // Gerbang Eigen: kristal besar berdenyut; menyala penuh saat terbuka.
    if !world.in_abyss {
        let pulse = ((world.elapsed * 2.0).sin() * 1.0 + 1.0) * 0.5;
        let gate_pos = Vec2::new(crate::world::GATE_POS.0, crate::world::GATE_POS.1);
        push(
            &mut stacks,
            &cam,
            gate_pos,
            SpriteStack {
                sprite: &assets.crystal,
                layers: if world.gate.open { 9 } else { 5 },
                spacing: 1.4,
                scale: 2.4 + pulse * 0.3,
                base_shade: if world.gate.open { 1.0 } else { 0.55 },
            },
            0.0,
            if world.gate.open { 1.0 } else { 0.0 },
            pulse * 2.0,
        );
    }

    let player_sprite = assets.lumi.frame(world);
    push(
        &mut stacks,
        &cam,
        world.player.pos,
        SpriteStack {
            sprite: player_sprite,
            layers: 1,
            spacing: 0.,
            scale: 1.,
            base_shade: 0.6,
        },
        0.0,
        0.0,
        (crate::lumi::FEET_OFFSET - player_sprite.h as f32 * 0.5) * cam.zoom,
    );

    // Painter's algorithm antarobjek: y pangkal (lapisan bawah) terkecil dulu.
    sort_stacks(&mut stacks);
    for item in &stacks {
        canvas.draw_stack(
            &item.stack,
            item.base_x,
            item.base_y - item.bob,
            item.angle,
            cam.zoom,
            Style {
                flash: item.flash,
                ..Style::new(light)
            },
        );
    }

    // Always keep Lumi readable when a tall foreground tree covers the player.
    let (center_x, center_y) = (cam.view_w / 2.0, cam.view_h / 2.0);
    if stacks.iter().any(|o| {
        o.base_y > center_y
            && o.base_y - o.stack.sprite.h as f32 * o.stack.scale * cam.zoom < center_y - 12.
            && (o.base_x - center_x).abs()
                < o.stack.sprite.w as f32 * o.stack.scale * cam.zoom * 0.42
    }) {
        canvas.draw_sprite(
            player_sprite,
            center_x,
            center_y - crate::lumi::FEET_OFFSET * cam.zoom,
            0.,
            cam.zoom,
            Style::new(light),
        );
    }
    // Silhouettes identify combat roles even when colors are hard to distinguish.
    if !world.enemies.is_empty() {
        use crate::combat::{Kind, Phase};
        for enemy in &world.enemies {
            if !world.in_abyss && enemy.form.is_none() { continue; }
            let glyph: &[&str] = if enemy.tactics.phase == Phase::Recover {
                &["...", "...", "###"]
            } else {
                match enemy.tactics.kind {
                    Kind::Charger => &[".#.", "###", ".#.", ".#."],
                    Kind::Shooter => &[".#.", "#.#", ".#."],
                    Kind::Guard => &["###", "#.#", "###", ".#."],
                }
            };
            let (x, y) = cam.project(enemy.x, enemy.z);
            let height = if enemy.boss { 66. } else if enemy.form.is_some() { 46. } else { 26. };
            for (j, row) in glyph.iter().enumerate() {
                for (i, c) in row.bytes().enumerate() {
                    if c == b'#' {
                        canvas.set(
                            x as i32 + i as i32 - 1,
                            (y - height * cam.zoom) as i32 + j as i32,
                            [255, 236, 185, 255],
                        );
                    }
                }
            }
        }
    }
    // Partikel angin digambar paling atas.
    if !world.in_abyss {
        draw_wind(canvas, world, &cam, light);
        crate::atmosphere::draw(canvas, world, &cam);
    }
    highlights(canvas, world, &cam, assets, &stacks);
    assets.cast.overlay(canvas, &cam, world);
}

// Roads and district centers are expressed in the same world space as the river.
pub(crate) const VILLAGE_ROADS: &[(f32, f32, f32, f32)] = &[
    (0.0, -8.0, 256.0, 3.3),
    (12.0, 0.0, 3.2, 248.0),
    (-196.0, 0.0, 3.2, 236.0),
    (123., -164., 109., 3.),
    (127., 176., 113., 3.),
    (-137., -148., 57., 3.),
    (-164.0, 168.0, 32.0, 4.0),
    (24., 40., 12., 1.4),
    (36., 38.5, 1.25, 2.9),
    (-96., 9., 1.65, 11.),
    (224., 6., 3., 168.),
    (40., -21., 1.55, 10.5),
    (0., 27., 12., 1.3),
    (-12., 26., 1.3, 2.),
    (-130., 30., 1.6, 38.),
    (-163., 68., 33., 1.6),
    (139., 23., 1.7, 29.),
    (128.5, 52., 10.5, 1.65),
    (118., 88.5, 1.65, 36.5),
    (154.5, 125., 36.5, 1.65),
    (191., 150., 1.65, 25.),
    (65., 85., 53., 1.65),
    (45., -88., 33., 1.65),
    (78., -126., 1.65, 38.),
    (-196., -241., 1.65, 5.),
    (-145., -246., 51., 1.65),
    (-94., -197., 1.65, 49.),
    (224., -190., 1.65, 34.),
    (175., -224., 50., 1.65),
    (125., -194., 1.65, 30.),
    (-196., 240., 1.65, 5.),
    (-148., 245., 48., 1.65),
    (-100., 206.5, 1.65, 38.5),
    (-116., 168., 16., 1.65),
    (224., 210., 1.65, 34.),
    (157., 244., 67., 1.65),
    (90., 210., 1.65, 34.),
    (51., 253., 39., 1.65),
    (12., 250., 1.65, 4.),
    (90., 248., 1.65, 5.),
];

// Each settlement is built around a pedestrian square.

fn draw_settlements<'a>(
    stacks: &mut Vec<StackDraw<'a>>,
    cam: &Camera,
    assets: &'a Assets,
    world: &World,
) {
    let time = world.elapsed;
    let mut characters: Vec<CharacterDraw<'a>> = Vec::new();
    {
        let mut place = |x: f32, z: f32, sprite: &'a crate::render::Sprite, scale: f32| {
            push(
                stacks,
                cam,
                Vec2::new(x, z),
                SpriteStack {
                    sprite,
                    layers: 2,
                    spacing: 0.5,
                    scale,
                    base_shade: 0.74,
                },
                0.,
                0.,
                0.,
            );
        };
        // Repeated road markers sit on the shoulder, outside paths and entrances.
    let props = &assets.village;
    for &(x, z, w, h) in VILLAGE_ROADS {
        let horizontal = w > h;
        let length = w.max(h);
        for i in -(length / 8.) as i32..=(length / 8.) as i32 {
            let offset = 8. * i as f32;
            let side = if i.rem_euclid(2) == 0 { 1. } else { -1. };
            let px = x + if horizontal { offset } else { side * (w + 1.) };
            let pz = z + if horizontal { side * (h + 1.) } else { offset };
            if (px + 36.).abs() < 10. && (pz + 8.).abs() < 9.
                || landscape::reserved(px, pz)
                || (cam.focus.x - px).abs() > 43.
                || (cam.focus.y - pz).abs() > 43.
                || (px.abs() < 12. && pz.abs() < 10.)
                || ((px - 42.).abs() < 10. && (pz - 38.).abs() < 9.)
                || (px - world.river.center_x).abs() < 4.
                || crate::interior::buildings(world.journal.clinic)
                    .any(|b| (b.door.x - px).abs() < 5. && (b.door.y - pz).abs() < 4.)
                || crate::expedition::SITES
                    .iter()
                    .any(|s| (px - s.2).abs() < 16. && (pz - s.3).abs() < 13.)
                || VILLAGE_ROADS
                    .iter()
                    .any(|&(rx, rz, rw, rh)| (px - rx).abs() < rw && (pz - rz).abs() < rh)
            {
                continue;
            }
            let prop = match i.rem_euclid(6) {
                0 => &assets.village_lamp,
                1 => &props["bench"],
                2 => &props["bush"],
                3 => &props["fence"],
                4 => &props["sign"],
                _ => &props["maple"],
            };
            place(px, pz, prop, 1.1);
            place(px + 1.3, pz + 0.6, &props["lavender"], 0.85);
        }
    }
    village_details(assets, world, &mut place, &mut characters);
    for &(x, z, key) in &[
        (-10., 4., "hay"),
        (-13., 6., "crate"),
        (-4., 6., "fence"),
        (-1., 6., "fence"),
        (6., 3., "bench"),
        (6., 7.8, "sunflowers"),
        (-8., 6., "berries"),
        (35., -33., "barrel"),
        (43., -29., "anvil"),
        (45., -32., "crate"),
        (43., 33., "hay"),
        (46., 33., "grainbin"),
        (50., 33., "apple"),
        (40., 42., "fence"),
        (43., 42., "fence"),
        (46., 42., "fence"),
        (-99., 19., "ore"),
        (-91., 21., "slate"),
        (-104., 25., "flag"),
    ] {
        place(x, z, &props[key], 1.);
    }
    // The arrival meadow, working farm and workshop have their own silhouettes.
    for h in crate::interior::buildings(world.journal.clinic) {
        let (x, z) = (h.door.x, h.door.y);
        if (cam.focus.x - x).abs() > 44. || (cam.focus.y - z).abs() > 44. {
            continue;
        }
        if h.style == "kincir" {
            place(x, z, assets.windmill.frame(time * 4.), 1.55);
        } else {
            place(x, z, &props[format!("front_{}", h.style).as_str()], 1.05);
        }
        if !matches!(h.id, 1 | 3 | 16) {
            place(x - 3.8, z + 0.6, &props["planter"], 0.88);
        }
        if matches!(h.id, 0 | 1 | 13 | 16) {
            continue;
        }
        place(
            x + 3.8,
            z + 0.5,
            &props[if h.service.is_some() { "sign" } else { "post" }],
            0.9,
        );
    }
    place(
        -2.4 + 0.8 * (time * 0.4).sin(),
        3.5,
        assets.hen.frame(time * 3.),
        0.85,
    );
    place(
        HOUSE_X - 6.,
        HOUSE_Z + 3.,
        assets.forge.frame(time * 5.),
        1.15,
    );
    let bank_cell = (cam.focus.y / 7.).floor() as i32;
    for k in bank_cell - 6..=bank_cell + 6 {
        let z = k as f32 * 7.;
        if z.abs() > crate::world::WORLD_LIMIT - 2. || (z - BRIDGE_Z).abs() < 5. {
            continue;
        }
        let side = if k % 2 == 0 { 1. } else { -1. };
        place(
            world.river.center_x + side * (world.river.half_width + 0.5),
            z,
            assets
                .river_reeds
                .frame(time * 2. + (k % 4).unsigned_abs() as f32),
            1.,
        );
    }
    for (index, &(_, _, x, z)) in crate::expedition::SITES.iter().enumerate() {
        district(assets, world, &mut place, index, x, z, &mut characters);
    }
    // Trees in peripheral groves leave the playable roads and riverbanks clear.
    for &(x, z) in &[
        (-260.0, -244.0),
        (-108.0, -252.0),
        (84.0, -252.0),
        (256.0, -228.0),
        (-260.0, 76.0),
        (272.0, 72.0),
        (-256.0, 256.0),
        (-116.0, 256.0),
        (88.0, 260.0),
        (256.0, 248.0),
    ] {
        for &(dx, dz) in &[(-4., 2.), (0., -3.), (3., 1.), (5., 5.), (-2., 6.)] {
            place(x + dx, z + dz, &assets.tree, 1.8);
        }
    }
    if world.journal.clinic {
        place(-181., 163., &assets.crystal, 0.55);
    }
    place(-8., -18.4, &assets.village_well, 1.35);
    place(24., -18.2, &assets.market_stall, 1.35);
    for (i, npc) in crate::systems::NPCS.iter().take(assets.npcs.len()).enumerate() {
        let t = world.state.time_of_day;
        let p = world.npc_pos_at(npc, t);
        let delta = 0.002;
        let velocity = world
            .npc_pos_at(npc, (t + delta).rem_euclid(1.0))
            .sub(world.npc_pos_at(npc, (t - delta).rem_euclid(1.0)));
        let moving = velocity.norm() > 1e-3;
        let direction = if moving {
            screen_direction(velocity.normalize_or_zero(), cam.yaw)
        } else {
            Direction::Down
        };
        characters.push(CharacterDraw {
            x: p.x,
            z: p.y,
            sheet: &assets.npcs[i],
            direction,
            moving,
            phase: i as f32 * 0.37,
        });
    }
    }
    for character in characters {
        place_character(stacks, cam, time, character);
    }
}

fn direction_from_screen(dir: Vec2) -> Direction {
    if dir.x.abs() >= dir.y.abs() {
        if dir.x >= 0.0 {
            Direction::Right
        } else {
            Direction::Left
        }
    } else if dir.y >= 0.0 {
        Direction::Down
    } else {
        Direction::Up
    }
}

fn screen_direction(world_dir: Vec2, yaw: f32) -> Direction {
    let (sin, cos) = yaw.sin_cos();
    direction_from_screen(Vec2::new(
        world_dir.x * cos - world_dir.y * sin,
        world_dir.x * sin + world_dir.y * cos,
    ))
}

fn place_character<'a>(
    stacks: &mut Vec<StackDraw<'a>>,
    cam: &Camera,
    time: f32,
    character: CharacterDraw<'a>,
) {
    let step = ((time + character.phase) * 8.0).floor() as usize;
    let sprite = if character.moving {
        character.sheet.walk(character.direction, step)
    } else {
        character.sheet.idle(character.direction, step)
    };
    push(
        stacks,
        cam,
        Vec2::new(character.x, character.z),
        SpriteStack {
            sprite,
            layers: 1,
            spacing: 0.0,
            scale: 1.0,
            base_shade: 1.0,
        },
        0.0,
        0.0,
        0.0,
    );
}

/// Sample only nearby landscape cells; scenery stays fixed as the camera rotates.
fn draw_frontier<'a>(
    stacks: &mut Vec<StackDraw<'a>>,
    cam: &Camera,
    assets: &'a Assets,
    world: &World,
) {
    let (cell, limit, sprite) = if world.in_abyss {
        (
            12.,
            crate::world::ABYSS_LIMIT,
            &assets.abyss_relic[world.depth],
        )
    } else {
        (8., crate::world::WORLD_LIMIT, &assets.tree)
    };
    let cx = (cam.focus.x / cell).floor() as i32;
    let cz = (cam.focus.y / cell).floor() as i32;
    for iz in cz - 4..=cz + 4 {
        for ix in cx - 4..=cx + 4 {
            let seed = (ix as u32).wrapping_mul(73856093) ^ (iz as u32).wrapping_mul(19349663);
            let x = (ix as f32 + 0.18 + (seed % 61) as f32 / 100.) * cell;
            let z = (iz as f32 + 0.18 + ((seed >> 9) % 61) as f32 / 100.) * cell;
            if x.abs().max(z.abs()) > limit - 2. {
                continue;
            }
            if world.in_abyss {
                if landscape::near_path(world.depth, Vec2::new(x, z), 3.2)
                    || landscape::STOPS[world.depth]
                        .iter()
                        .any(|&(_, a, b)| (a - x).hypot(b - z) < 10.)
                    || x.hypot(z + 20.) < 12.
                    || x.abs() < 6.
                    || (z - crate::expedition::PRISM.y).abs() < 4.
                    || Vec2::new(x, z).distance_to(crate::expedition::ARCH) < 5.
                {
                    continue;
                }
            } else if landscape::reserved(x, z)
                || crate::interior::buildings(world.journal.clinic)
                    .any(|b| (x - b.door.x).abs() < 5. && (z - b.door.y).abs() < 4.)
                || (x - world.river.center_x).abs() < world.river.half_width + 3.
                || VILLAGE_ROADS
                    .iter()
                    .any(|&(rx, rz, w, h)| (x - rx).abs() < w + 3. && (z - rz).abs() < h + 3.)
                || crate::expedition::SITES
                    .iter()
                    .any(|s| (x - s.2).abs() < 16. && (z - s.3).abs() < 14.)
                || world
                    .plots
                    .iter()
                    .any(|p| (x - p.x).abs() < 4. && (z - p.z).abs() < 4.)
                || Vec2::new(x, z).distance_to(Vec2::new(PORTAL_X, PORTAL_Z)) < 12.
                || Vec2::new(x, z).distance_to(Vec2::new(HOUSE_X, HOUSE_Z)) < 9.
            {
                continue;
            }
            if !world.in_abyss {
                let trees = ["oak", "maple", "cedar", "willow", "apple", "sakura"];
                let stones = ["boulder", "mossrock", "slate", "ore", "log", "bush"];
                let flora = [
                    "lavender",
                    "lilies",
                    "poppies",
                    "berries",
                    "toadstools",
                    "fern",
                    "sunflowers",
                ];
                let biome = ((ix.div_euclid(5) * 13 + iz.div_euclid(5) * 7).rem_euclid(6)) as usize;
                let feature = if seed % 5 < 3 {
                    trees[(biome + (seed % 2) as usize) % trees.len()]
                } else {
                    stones[(seed >> 4) as usize % stones.len()]
                };
                for (dx, dz, key, scale) in [
                    (0., 0., feature, 0.8 + (seed % 6) as f32 * 0.08),
                    (1.8, 0.35, flora[(seed >> 3) as usize % flora.len()], 0.94),
                    (
                        -1.7,
                        1.2,
                        stones[(seed >> 12) as usize % stones.len()],
                        0.65,
                    ),
                ] {
                    push(
                        stacks,
                        cam,
                        Vec2::new(x + dx, z + dz),
                        SpriteStack {
                            sprite: &assets.village[key],
                            layers: 1,
                            spacing: 0.,
                            scale,
                            base_shade: 1.,
                        },
                        0.,
                        0.,
                        0.,
                    );
                }
                if seed % 13 == 0 {
                    let t = world.elapsed * 1.45 + (seed % 512) as f32;
                    let offset = Vec2::new(x + 2.1 * t.sin(), z + 2.45 + 0.5 * t.cos());
                    push(
                        stacks,
                        cam,
                        offset,
                        SpriteStack {
                            sprite: if seed % 2 == 0 {
                                &assets.village["rabbit"]
                            } else {
                                assets.hen.frame(t * 2.)
                            },
                            layers: 1,
                            spacing: 0.,
                            scale: 0.87,
                            base_shade: 1.,
                        },
                        0.,
                        0.,
                        (t * 3.).sin().max(0.) * 2.,
                    );
                }
                continue;
            }
            for k in 0..3 {
                let offset = Vec2::new(x + [-2.2, 1.9, 2.6][k], z + [1.2, -1.8, 1.0][k]);
                if offset.x.abs() < 4. || landscape::near_path(world.depth, offset, 2.5) {
                    continue;
                }
                let obj = if k == 0 {
                    assets.depth_life[world.depth].frame(world.elapsed * 3.)
                } else {
                    sprite
                };
                push(
                    &mut *stacks,
                    cam,
                    offset,
                    SpriteStack {
                        sprite: obj,
                        layers: 1,
                        spacing: 0.,
                        scale: [0.53, 0.45, 0.33][k],
                        base_shade: 1.,
                    },
                    0.,
                    0.,
                    0.,
                );
            }
            let sprite = if world.in_abyss && seed % 4 == 0 {
                assets.depth_life[world.depth].frame(world.elapsed * 3. + ((seed >> 5) % 4) as f32)
            } else {
                sprite
            };
            push(
                stacks,
                cam,
                Vec2::new(x, z),
                SpriteStack {
                    sprite,
                    layers: 2,
                    spacing: 0.5,
                    scale: 0.8 + (seed % 9) as f32 * 0.08,
                    base_shade: 0.75,
                },
                0.,
                0.,
                0.,
            );
        }
    }
}

fn draw_abyss(canvas: &mut Canvas, cam: &Camera, floor: &crate::render::Sprite) {
    use crate::world::{ABYSS_ALTAR_Z, ABYSS_EXIT_Z, ABYSS_LIMIT};
    let projection = cam.projection();
    let (view_w, view_h) = (canvas.w as f32, canvas.h as f32);
    for y in 0..canvas.h as usize {
        for x in 0..canvas.w as usize {
            let local = projection.unapply(Vec2::new(
                x as f32 + 0.5 - view_w / 2.0,
                y as f32 + 0.5 - view_h / 2.0,
            ));
            let wx = cam.focus.x + local.x;
            let wz = cam.focus.y + local.y;
            let edge = wx.abs().max(wz.abs());
            let brick_x = wx + (wz.div_euclid(1.6) as i32 & 1) as f32 * 1.5;
            let color = if edge > ABYSS_LIMIT + 0.5 {
                [22, 20, 38, 255]
            } else if edge >= ABYSS_LIMIT {
                [103, 82, 131, 255]
            } else if wx.abs() < 2.4
                || ((0.0..=crate::expedition::ARCH.x).contains(&wx)
                    && (wz - crate::expedition::PRISM.y).abs() < 1.)
            {
                let seam = brick_x.rem_euclid(3.0);
                let row = wz.rem_euclid(1.6);
                if seam < 0.10 || row < 0.12 {
                    [49, 45, 63, 255]
                } else if row < 0.23 {
                    [107, 95, 108, 255]
                } else if (wx.abs() - 2.1).abs() < 0.10 {
                    [154, 135, 112, 255]
                } else {
                    [83, 74, 88, 255]
                }
            } else {
                let u = ((wx * 8.).floor() as i32).rem_euclid(floor.w as i32);
                let v = ((wz * 8.).floor() as i32).rem_euclid(floor.h as i32);
                floor.pixel(u as u32, v as u32)
            };
            canvas.set(x as i32, y as i32, color);
        }
    }
    for (z, color) in [
        (ABYSS_EXIT_Z, [106, 208, 194, 255]),
        (ABYSS_ALTAR_Z, [201, 133, 225, 255]),
    ] {
        let center = Vec2::new(0., z);
        canvas.draw_world_ellipse(cam, center, Vec2::new(2.8, 2.8), [63, 60, 79, 255], 1.);
        canvas.draw_world_ring(cam, center, 2.14, 2.22, [126, 112, 135, 255], 1.);
        canvas.draw_world_ring(cam, Vec2::new(0.0, z), 2.6, 2.8, color, 1.0);
        for k in 0..8 {
            let theta = k as f32 * std::f32::consts::FRAC_PI_4;
            let p = center.add(Vec2::new(theta.cos(), theta.sin()).scale(2.48));
            canvas.draw_world_rect(cam, p, Vec2::new(0.13, 0.13), color, 1.);
        }
    }
}

fn sort_stacks(stacks: &mut [StackDraw<'_>]) {
    stacks.sort_by(|a, b| {
        a.base_y
            .partial_cmp(&b.base_y)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
}

#[allow(clippy::too_many_arguments)]
fn push<'a>(
    list: &mut Vec<StackDraw<'a>>,
    cam: &Camera,
    pos: Vec2,
    stack: SpriteStack<'a>,
    angle: f32,
    flash: f32,
    bob: f32,
) {
    let (screen_x, screen_y) = cam.project(pos.x, pos.y);
    // Buang objek yang jauh di luar layar.
    if screen_x < -140.0
        || screen_x > cam.view_w + 140.0
        || screen_y < -200.0
        || screen_y > cam.view_h + 200.0
    {
        return;
    }
    list.push(StackDraw {
        base_x: screen_x,
        base_y: screen_y,
        stack,
        angle,
        flash,
        bob,
    });
}

/// Latar rumput dengan tekstur rumput dan bunga yang ikut berputar bersama dunia.
fn draw_grass(canvas: &mut Canvas, cam: &Camera, meadow: &crate::render::Sprite, light: f32) {
    let projection = cam.projection();
    let (view_w, view_h) = (canvas.w as f32, canvas.h as f32);

    for y in 0..canvas.h as usize {
        for x in 0..canvas.w as usize {
            let local = projection.unapply(Vec2::new(
                x as f32 + 0.5 - view_w / 2.0,
                y as f32 + 0.5 - view_h / 2.0,
            ));
            let wx = cam.focus.x + local.x;
            let wz = cam.focus.y + local.y;
            let tx = ((wx * 8.0).floor() as i32).rem_euclid(meadow.w as i32);
            let ty = ((wz * 8.0).floor() as i32).rem_euclid(meadow.h as i32);
            let grass = meadow.pixel(tx as u32, ty as u32);
            canvas.set(x as i32, y as i32, lit_color(grass, 1.0, light));
        }
    }
}

/// Garis-garis angin: partikel pendek yang melayang ke arah angin.
fn draw_wind(canvas: &mut Canvas, world: &World, cam: &Camera, light: f32) {
    let strength = world.wind.strength as f32;
    if strength < 0.1 {
        return;
    }
    let wind = Vec2::new(
        world.wind.direction.0[0] as f32,
        world.wind.direction.0[1] as f32,
    );
    // Arah angin di layar dari selisih dua titik proyeksi.
    let (x0, y0) = cam.project(0.0, 0.0);
    let (x1, y1) = cam.project(wind.x, wind.y);
    let screen_dir = Vec2::new(x1 - x0, y1 - y0).normalize_or_zero();
    let color = lit_color([235, 244, 225, 120], 1.0, light);

    for i in 0..14 {
        let base = Vec2::new((i * 37 % 34) as f32 - 17.0, (i * 23 % 26) as f32 - 13.0);
        let travel =
            (world.elapsed * (4.0 + strength * 8.0) + i as f32 * 13.0).rem_euclid(34.0) - 17.0;
        let pos = world.player.pos.add(base).add(wind.scale(travel));
        let (sx, sy) = cam.project(pos.x, pos.y);
        if !(0.0..cam.view_w).contains(&sx) || !(0.0..cam.view_h).contains(&sy) {
            continue;
        }
        let length = (1.0 + strength * 2.5).round() as i32;
        for step in 0..length {
            let px = sx.round() as i32 + (screen_dir.x * step as f32).round() as i32;
            let py = sy.round() as i32 + (screen_dir.y * step as f32).round() as i32;
            canvas.blend(px, py, color);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::{Sprite, VIEW_H, VIEW_W};

    fn dummy_stack(sprite: &Sprite, base_y: f32) -> StackDraw<'_> {
        StackDraw {
            base_x: 0.0,
            base_y,
            stack: SpriteStack {
                sprite,
                layers: 1,
                spacing: 1.0,
                scale: 1.0,
                base_shade: 1.0,
            },
            angle: 0.0,
            flash: 0.0,
            bob: 0.0,
        }
    }

    #[test]
    fn objek_diurutkan_berdasarkan_y_pangkal() {
        let sprite = Sprite {
            w: 1,
            h: 1,
            pixels: vec![[255, 255, 255, 255]],
        };
        let mut stacks = vec![
            dummy_stack(&sprite, 30.0),
            dummy_stack(&sprite, 5.0),
            dummy_stack(&sprite, 17.0),
        ];
        sort_stacks(&mut stacks);
        let order: Vec<f32> = stacks.iter().map(|item| item.base_y).collect();
        assert_eq!(order, vec![5.0, 17.0, 30.0]);
    }

    #[test]
    fn cuaca_terlihat_di_desa_dan_tidak_bocor_ke_ruang() {
        let mut w = World::new();
        let a = Assets::load();
        let mut c = Canvas::new(VIEW_W, VIEW_H);
        let mut frames = Vec::new();
        for code in 0..5 {
            w.weather.set_state(code);
            w.elapsed = 2.4;
            render(&w, &a, &mut c);
            assert!(!frames.contains(&c.pixels));
            frames.push(c.pixels.clone());
        }
        w.player.pos = Vec2::new(4., 0.);
        w.interact();
        assert!(w.room().is_some());
        render(&w, &a, &mut c);
        let room = c.pixels.clone();
        w.weather.set_state(2);
        render(&w, &a, &mut c);
        assert!(room == c.pixels);
    }

    #[test]
    fn render_mengisi_seluruh_framebuffer() {
        let world = World::new();
        let assets = Assets::load();
        let mut canvas = Canvas::new(VIEW_W, VIEW_H);
        render(&world, &assets, &mut canvas);
        assert!(canvas.pixels.as_chunks::<4>().0.iter().all(|p| p[3] == 255));
        // Pastikan ada variasi warna (bukan satu warna rata).
        let first = &canvas.pixels[0..4];
        assert!(canvas.pixels.as_chunks::<4>().0.iter().any(|p| p != first));
    }

    #[test]
    fn render_viewport_dinamis_menutup_layar() {
        let world = World::new();
        let assets = Assets::load();
        for (w, h) in [(400, 225), (180, 320), (640, 180)] {
            let mut canvas = Canvas::new(w, h);
            render(&world, &assets, &mut canvas);
            assert_eq!(canvas.pixels.len(), w * h * 4);
            assert!(canvas.pixels.as_chunks::<4>().0.iter().all(|p| p[3] == 255));
        }
    }

    #[test]
    fn arah_sprite_mengikuti_gerak_di_layar() {
        assert_eq!(screen_direction(Vec2::new(0.0, -1.0), 0.0), Direction::Up);
        assert_eq!(screen_direction(Vec2::new(0.0, 1.0), 0.0), Direction::Down);
        assert_eq!(screen_direction(Vec2::new(-1.0, 0.0), 0.0), Direction::Left);
        assert_eq!(screen_direction(Vec2::new(1.0, 0.0), 0.0), Direction::Right);
        assert_eq!(
            screen_direction(Vec2::new(1.0, 0.0), std::f32::consts::FRAC_PI_2),
            Direction::Down
        );
    }

    #[test]
    fn sungai_tergambar_biru_di_layar() {
        let mut world = World::new();
        world.player.pos = Vec2::new(crate::river::RIVER_CENTER_X + 4., 0.0);
        let assets = Assets::load();
        let mut canvas = Canvas::new(VIEW_W, VIEW_H);
        render(&world, &assets, &mut canvas);
        // River center is four units (40 pixels) west of the camera.
        let index = (90 * VIEW_W + 120) * 4;
        let pixel = &canvas.pixels[index..index + 4];
        assert!(
            pixel[2] > pixel[0] + 20,
            "air harus kebiruan, dapat {pixel:?}"
        );
    }
}
