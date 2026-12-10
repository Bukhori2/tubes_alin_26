//! Menyusun seluruh dunia menjadi satu frame framebuffer.
//!
//! Urutan gambar: permukaan datar (rumput, jalan, lantai kedalaman, tanah
//! kebun) → efek di tanah (cincin serangan) → objek bertumpuk yang diurutkan
//! berdasarkan y pangkal (lapisan paling bawah), bukan lapisan teratas.

use crate::assets::Assets;
use crate::math::Vec2;
use crate::render::{lit_color, Camera, Canvas, Rgba, SpriteStack, Style, VIEW_H, VIEW_W};
use crate::river::BRIDGE_Z;
use crate::world::{World, HOUSE_X, HOUSE_Z, PORTAL_X, PORTAL_Z, TREE_SPOTS};

const GRASS: Rgba = [90, 143, 74, 255];
const GRASS_ALT: Rgba = [82, 132, 67, 255];
const PATH: Rgba = [138, 106, 72, 255];
const DUNGEON: Rgba = [58, 50, 72, 255];
const SOIL: Rgba = [107, 74, 47, 255];
const WATER: Rgba = [64, 120, 190, 255];
const WATER_LIGHT: Rgba = [116, 176, 224, 255];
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

pub fn render(world: &World, assets: &Assets, canvas: &mut Canvas) {
    let cam = Camera {
        focus: world.player.pos,
        yaw: world.cam_yaw,
        zoom: world.zoom,
    };
    let light = world.light();

    // Permukaan tanah.
    draw_grass(canvas, &cam, light);
    canvas.draw_world_rect(&cam, Vec2::new(3.0, 0.0), Vec2::new(1.8, 13.0), PATH, light);
    canvas.draw_world_ellipse(
        &cam,
        Vec2::new(PORTAL_X, PORTAL_Z),
        Vec2::new(11.0, 11.0),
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
    }

    // Sungai di atas permukaan tanah: pita air + garis arus bergerak.
    let river = &world.river;
    canvas.draw_world_rect(
        &cam,
        Vec2::new(river.center_x, 0.0),
        Vec2::new(river.half_width, 45.0),
        WATER,
        light,
    );
    for i in 0..6 {
        let z = (i as f32 * 9.0 + world.elapsed * river.flow_speed * 2.0).rem_euclid(54.0) - 27.0;
        canvas.draw_world_rect(
            &cam,
            Vec2::new(river.center_x, z),
            Vec2::new(river.half_width * 0.4, 0.8),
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

    // Efek serangan di permukaan tanah.
    if world.attack_flash > 0.0 {
        let alpha = (world.attack_flash * 0.6 * 255.0) as u8;
        canvas.draw_world_ring(
            &cam,
            world.player.pos,
            1.2,
            3.0,
            [255, 242, 204, alpha],
            light,
        );
    }

    // Objek bertumpuk (sprite stacking).
    let mut stacks: Vec<StackDraw> = Vec::with_capacity(48);

    for &(x, z) in TREE_SPOTS.iter() {
        push(
            &mut stacks,
            &cam,
            Vec2::new(x, z),
            SpriteStack {
                sprite: &assets.tree,
                layers: 10,
                spacing: 2.0,
                scale: 2.2,
                base_shade: 0.45,
            },
            0.0,
            0.0,
            0.0,
        );
    }

    push(
        &mut stacks,
        &cam,
        Vec2::new(HOUSE_X, HOUSE_Z),
        SpriteStack {
            sprite: &assets.house,
            layers: 10,
            spacing: 2.2,
            scale: 2.4,
            base_shade: 0.5,
        },
        0.0,
        0.0,
        0.0,
    );

    let portal_pulse = 1.0 + (world.elapsed * 2.0).sin() * 0.04;
    push(
        &mut stacks,
        &cam,
        Vec2::new(PORTAL_X, PORTAL_Z),
        SpriteStack {
            sprite: &assets.portal,
            layers: 8,
            spacing: 1.8,
            scale: 1.9 * portal_pulse,
            base_shade: 0.55,
        },
        0.0,
        0.0,
        0.0,
    );

    for plot in &world.plots {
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
                sprite: &assets.wheat[stage],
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

    let hopping = (world.elapsed * 6.0).sin() > 0.0;
    for enemy in &world.enemies {
        let sprite = if hopping {
            &assets.slime_hop
        } else {
            &assets.slime_idle
        };
        let (layers, scale) = if enemy.boss { (9, 2.6) } else { (5, 1.4) };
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
            0.0,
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
    {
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

    let player_sprite = if world.player.moving {
        if ((world.player.anim_timer * 7.0) as i32) % 2 == 0 {
            &assets.player_walk1
        } else {
            &assets.player_walk2
        }
    } else {
        &assets.player_idle
    };
    push(
        &mut stacks,
        &cam,
        world.player.pos,
        SpriteStack {
            sprite: player_sprite,
            layers: 6,
            spacing: 1.4,
            scale: 1.5,
            base_shade: 0.6,
        },
        0.0,
        0.0,
        0.0,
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

    // Partikel angin digambar paling atas.
    draw_wind(canvas, world, &cam, light);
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
        || screen_x > VIEW_W as f32 + 140.0
        || screen_y < -200.0
        || screen_y > VIEW_H as f32 + 200.0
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

/// Latar rumput dengan pola kotak yang ikut berputar bersama dunia.
fn draw_grass(canvas: &mut Canvas, cam: &Camera, light: f32) {
    let projection = cam.projection();
    let base = lit_color(GRASS, 1.0, light);
    let alternate = lit_color(GRASS_ALT, 1.0, light);
    for y in 0..VIEW_H {
        for x in 0..VIEW_W {
            let local = projection.unapply(Vec2::new(
                x as f32 + 0.5 - VIEW_W as f32 / 2.0,
                y as f32 + 0.5 - VIEW_H as f32 / 2.0,
            ));
            let wx = cam.focus.x + local.x;
            let wz = cam.focus.y + local.y;
            let tile = ((wx / 4.0).floor() as i32 + (wz / 4.0).floor() as i32) & 1;
            canvas.set(x as i32, y as i32, if tile == 0 { base } else { alternate });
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
        if !(0.0..VIEW_W as f32).contains(&sx) || !(0.0..VIEW_H as f32).contains(&sy) {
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
    use crate::render::Sprite;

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
    fn sungai_tergambar_biru_di_layar() {
        let mut world = World::new();
        world.player.pos = Vec2::new(-5.0, 0.0);
        let assets = Assets::load();
        let mut canvas = Canvas::new(VIEW_W, VIEW_H);
        render(&world, &assets, &mut canvas);
        // Titik tengah sungai (x = -9) relatif pemain (-5) -> 40 px ke kiri.
        let index = (90 * VIEW_W + 120) * 4;
        let pixel = &canvas.pixels[index..index + 4];
        assert!(
            pixel[2] > pixel[0] + 20,
            "air harus kebiruan, dapat {pixel:?}"
        );
    }
}
