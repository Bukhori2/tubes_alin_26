//! Menyusun seluruh dunia menjadi satu frame framebuffer.
//!
//! Urutan gambar: permukaan datar (rumput, jalan, lantai kedalaman, tanah
//! kebun) → efek di tanah (cincin serangan) → objek bertumpuk yang diurutkan
//! berdasarkan y pangkal (lapisan paling bawah), bukan lapisan teratas.

use crate::assets::Assets;
use crate::math::Vec2;
use crate::render::{
    lit_color, Camera, Canvas, Rgba, SpriteStack, Style, PX_PER_UNIT, VIEW_H, VIEW_W, Y_SQUASH,
};
use crate::world::{World, HOUSE_X, HOUSE_Z, PORTAL_X, PORTAL_Z, TREE_SPOTS};

const GRASS: Rgba = [90, 143, 74, 255];
const GRASS_ALT: Rgba = [82, 132, 67, 255];
const PATH: Rgba = [138, 106, 72, 255];
const DUNGEON: Rgba = [58, 50, 72, 255];
const SOIL: Rgba = [107, 74, 47, 255];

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
        push(
            &mut stacks,
            &cam,
            Vec2::new(plot.x, plot.z),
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
        push(
            &mut stacks,
            &cam,
            Vec2::new(enemy.x, enemy.z),
            SpriteStack {
                sprite,
                layers: 5,
                spacing: 1.2,
                scale: 1.4,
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
    let (sin, cos) = cam.yaw.sin_cos();
    let center_x = VIEW_W as f32 / 2.0;
    let center_y = VIEW_H as f32 / 2.0;
    let base = lit_color(GRASS, 1.0, light);
    let alternate = lit_color(GRASS_ALT, 1.0, light);
    for y in 0..VIEW_H {
        let dz = (y as f32 + 0.5 - center_y) / (cam.zoom * PX_PER_UNIT * Y_SQUASH);
        for x in 0..VIEW_W {
            let dx = (x as f32 + 0.5 - center_x) / (cam.zoom * PX_PER_UNIT);
            let wx = cam.focus.x + dx * cos + dz * sin;
            let wz = cam.focus.y - dx * sin + dz * cos;
            let tile = ((wx / 4.0).floor() as i32 + (wz / 4.0).floor() as i32) & 1;
            canvas.set(x as i32, y as i32, if tile == 0 { base } else { alternate });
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
}
