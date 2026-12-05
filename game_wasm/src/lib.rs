mod linalg;

use linalg::{trainer_can_see, Vec2};
use serde::{Deserialize, Serialize};
use std::f32::consts::PI;
use wasm_bindgen::prelude::*;

const WIDTH: usize = 240;
const HEIGHT: usize = 160;
const BTN_UP: u8 = 1 << 0;
const BTN_DOWN: u8 = 1 << 1;
const BTN_LEFT: u8 = 1 << 2;
const BTN_RIGHT: u8 = 1 << 3;

// Opsi 3: Custom Map Puzzle Lantai Es & Obstacle (0 = Rumput, 1 = Dinding, 2 = Lantai Es)
const MAP: [[u8; 15]; 10] = [
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
    [1, 0, 0, 2, 2, 2, 2, 1, 2, 2, 2, 2, 0, 0, 1],
    [1, 0, 0, 2, 2, 2, 2, 0, 2, 2, 2, 2, 0, 0, 1],
    [1, 0, 0, 2, 2, 1, 1, 0, 1, 1, 2, 2, 0, 0, 1],
    [1, 0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 0, 1],
    [1, 0, 0, 2, 2, 1, 2, 2, 2, 1, 2, 2, 0, 0, 1],
    [1, 0, 0, 2, 2, 2, 2, 2, 2, 2, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 1, 1, 0, 1, 1, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
];

#[allow(dead_code)]
#[derive(Serialize, Deserialize)]
pub struct SaveState {
    pub pos_x: f32,
    pub pos_y: f32,
    pub distance_walked: f32,
    pub map_id: String,
}

struct Trainer {
    pos: Vec2,
    dir: Vec2,
    p1: Vec2,
    p2: Vec2,
    heading_to_p2: bool,
    speed: f32,
    range: f32,
    fov_degrees: f32,
    spotted_player: bool,
    body_color: [u8; 4],
}

impl Trainer {
    fn new(
        p1: Vec2,
        p2: Vec2,
        speed: f32,
        range: f32,
        fov_degrees: f32,
        body_color: [u8; 4],
    ) -> Self {
        let initial_dir = p2.sub(p1).normalize();
        Self {
            pos: p1,
            dir: if initial_dir.norm() < 1e-6 {
                Vec2::new(-1.0, 0.0)
            } else {
                initial_dir
            },
            p1,
            p2,
            heading_to_p2: true,
            speed,
            range,
            fov_degrees,
            spotted_player: false,
            body_color,
        }
    }

    // Opsi 2: Patroli bolak-balik p1 <-> p2 dengan vektor selisih & normalisasi arah
    fn update_patrol(&mut self) {
        let target = if self.heading_to_p2 { self.p2 } else { self.p1 };
        let diff = target.sub(self.pos);
        let dist = diff.norm();
        if dist <= self.speed {
            self.pos = target;
            self.heading_to_p2 = !self.heading_to_p2;
            let next_target = if self.heading_to_p2 { self.p2 } else { self.p1 };
            let next_dir = next_target.sub(self.pos).normalize();
            if next_dir.norm() >= 1e-6 {
                self.dir = next_dir;
            }
        } else {
            let unit_dir = diff.normalize();
            self.dir = unit_dir;
            self.pos = self.pos.add(unit_dir.scale(self.speed));
        }
    }
}

fn rotate_vec(v: Vec2, radians: f32) -> Vec2 {
    let (c, s) = (radians.cos(), radians.sin());
    Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c)
}

#[wasm_bindgen]
pub struct GameEngine {
    buffer: Vec<u8>,
    player_pos: Vec2,
    player_vel: Vec2,
    trainers: Vec<Trainer>,
    spotted: bool,
    distance_walked: f32,
    input_mask: u8,
}

#[wasm_bindgen]
impl GameEngine {
    #[wasm_bindgen(constructor)]
    pub fn new(pos_x: f32, pos_y: f32) -> Self {
        let trainers = vec![
            // Trainer 1: Patroli horizontal koridor atas (FOV sempit 50°, jangkauan 72 px)
            Trainer::new(
                Vec2::new(48.0, 32.0),
                Vec2::new(176.0, 32.0),
                0.6,
                72.0,
                50.0,
                [40, 80, 220, 255],
            ),
            // Trainer 2: Patroli vertikal sisi kanan (FOV lebar 75°, jangkauan 64 px)
            Trainer::new(
                Vec2::new(192.0, 64.0),
                Vec2::new(192.0, 128.0),
                0.5,
                64.0,
                75.0,
                [145, 65, 215, 255],
            ),
        ];
        let mut engine = Self {
            buffer: vec![0; WIDTH * HEIGHT * 4],
            player_pos: Vec2::new(pos_x, pos_y),
            player_vel: Vec2::new(0.0, 0.0),
            trainers,
            spotted: false,
            distance_walked: 0.0,
            input_mask: 0,
        };
        engine.render();
        engine
    }

    pub fn set_input(&mut self, mask: u8) {
        self.input_mask = mask;
    }

    pub fn get_buffer_ptr(&self) -> *const u8 {
        self.buffer.as_ptr()
    }

    pub fn is_spotted(&self) -> bool {
        self.spotted
    }

    pub fn get_pos_x(&self) -> f32 {
        self.player_pos.x
    }

    pub fn get_pos_y(&self) -> f32 {
        self.player_pos.y
    }

    pub fn get_distance_walked(&self) -> f32 {
        self.distance_walked
    }

    pub fn set_distance_walked(&mut self, distance: f32) {
        if distance.is_finite() && distance >= 0.0 {
            self.distance_walked = distance;
        }
    }

    pub fn update(&mut self) {
        let mut input = Vec2::new(0.0, 0.0);
        if self.input_mask & BTN_UP != 0 {
            input.y -= 1.0;
        }
        if self.input_mask & BTN_DOWN != 0 {
            input.y += 1.0;
        }
        if self.input_mask & BTN_LEFT != 0 {
            input.x -= 1.0;
        }
        if self.input_mask & BTN_RIGHT != 0 {
            input.x += 1.0;
        }

        let tile = self.tile_at(self.player_pos.x + 8.0, self.player_pos.y + 8.0);
        if tile == 2 {
            if input.norm() > 0.0 {
                let target = input.normalize().scale(1.6);
                self.player_vel = self.player_vel.add(target.sub(self.player_vel).scale(0.1));
            }
        } else {
            self.player_vel = input.normalize().scale(1.5);
        }

        let mut next = self.player_pos.add(self.player_vel);
        if self.hits_wall(next.x, self.player_pos.y) {
            self.player_vel = self.player_vel.slide_along_wall(Vec2::new(1.0, 0.0));
            next.x = self.player_pos.x;
        }
        if self.hits_wall(next.x, next.y) {
            self.player_vel = self.player_vel.slide_along_wall(Vec2::new(0.0, 1.0));
            next.y = self.player_pos.y;
        }
        self.distance_walked += next.sub(self.player_pos).norm();
        self.player_pos = next;

        let mut any_spotted = false;
        for trainer in &mut self.trainers {
            trainer.update_patrol();
            trainer.spotted_player = trainer_can_see(
                trainer.pos,
                trainer.dir,
                self.player_pos,
                trainer.range,
                trainer.fov_degrees,
            );
            if trainer.spotted_player {
                any_spotted = true;
            }
        }
        self.spotted = any_spotted;
        self.render();
    }

    fn tile_at(&self, px: f32, py: f32) -> u8 {
        let tx = (px.floor() as i32).div_euclid(16).clamp(0, 14) as usize;
        let ty = (py.floor() as i32).div_euclid(16).clamp(0, 9) as usize;
        MAP[ty][tx]
    }

    fn is_solid(&self, px: f32, py: f32) -> bool {
        self.tile_at(px, py) == 1
    }

    fn hits_wall(&self, x: f32, y: f32) -> bool {
        let min_x = x + 2.0;
        let max_x = x + 13.9;
        let min_y = y + 2.0;
        let max_y = y + 13.9;
        self.is_solid(min_x, min_y)
            || self.is_solid(max_x, min_y)
            || self.is_solid(min_x, max_y)
            || self.is_solid(max_x, max_y)
    }

    fn set_pixel(&mut self, px: i32, py: i32, rgba: [u8; 4]) {
        if px >= 0 && px < WIDTH as i32 && py >= 0 && py < HEIGHT as i32 {
            let idx = ((py as usize) * WIDTH + (px as usize)) * 4;
            self.buffer[idx..idx + 4].copy_from_slice(&rgba);
        }
    }

    fn draw_rect(&mut self, x: i32, y: i32, w: i32, h: i32, rgba: [u8; 4]) {
        for dy in 0..h {
            for dx in 0..w {
                self.set_pixel(x + dx, y + dy, rgba);
            }
        }
    }

    // Opsi 4: Visualisasi garis vektor langsung di framebuffer (algoritma Bresenham)
    fn draw_line(&mut self, mut x0: i32, mut y0: i32, x1: i32, y1: i32, rgba: [u8; 4]) {
        let dx = (x1 - x0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let dy = -(y1 - y0).abs();
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;

        loop {
            self.set_pixel(x0, y0, rgba);
            if x0 == x1 && y0 == y1 {
                break;
            }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x0 += sx;
            }
            if e2 <= dx {
                err += dx;
                y0 += sy;
            }
        }
    }

    fn render(&mut self) {
        for ty in 0..10 {
            for tx in 0..15 {
                let c = match MAP[ty][tx] {
                    1 => [45, 90, 55, 255],
                    2 => [165, 225, 250, 255],
                    _ => [130, 200, 100, 255],
                };
                self.draw_rect(tx as i32 * 16, ty as i32 * 16, 16, 16, c);
            }
        }

        // Render seluruh NPC Trainer beserta garis vektor arah hadap & batas FOV
        for i in 0..self.trainers.len() {
            let pos = self.trainers[i].pos;
            let dir = self.trainers[i].dir;
            let range = self.trainers[i].range;
            let fov_deg = self.trainers[i].fov_degrees;
            let spotted = self.trainers[i].spotted_player;
            let body_color = self.trainers[i].body_color;

            let (tx, ty) = (pos.x as i32, pos.y as i32);
            let (cx, cy) = (tx + 8, ty + 8);

            // Garis kerucut batas sudut pandang (FOV)
            let half_rad = fov_deg * 0.5 * PI / 180.0;
            let left_ray = rotate_vec(dir, -half_rad).scale(range * 0.65);
            let right_ray = rotate_vec(dir, half_rad).scale(range * 0.65);
            let fov_color = if spotted {
                [255, 75, 75, 255]
            } else {
                [245, 195, 85, 255]
            };
            self.draw_line(
                cx,
                cy,
                cx + left_ray.x.round() as i32,
                cy + left_ray.y.round() as i32,
                fov_color,
            );
            self.draw_line(
                cx,
                cy,
                cx + right_ray.x.round() as i32,
                cy + right_ray.y.round() as i32,
                fov_color,
            );

            // Garis vektor satuan arah hadap Trainer
            let dir_end = dir.scale(24.0);
            self.draw_line(
                cx,
                cy,
                cx + dir_end.x.round() as i32,
                cy + dir_end.y.round() as i32,
                [255, 245, 130, 255],
            );

            // Badan Trainer & titik mata arah hadap
            self.draw_rect(tx + 2, ty + 2, 12, 12, body_color);
            let face_x = tx + 7 + (dir.x * 4.0) as i32;
            let face_y = ty + 7 + (dir.y * 4.0) as i32;
            self.draw_rect(face_x, face_y, 2, 2, [255, 235, 120, 255]);

            if spotted {
                self.draw_rect(tx + 6, ty - 12, 4, 8, [255, 50, 50, 255]);
                self.draw_rect(tx + 6, ty - 2, 4, 2, [255, 50, 50, 255]);
            }
        }

        // Badan pemain
        let (px, py) = (self.player_pos.x as i32, self.player_pos.y as i32);
        self.draw_rect(px + 2, py + 2, 12, 12, [225, 55, 55, 255]);

        // Garis vektor kecepatan pemain (Opsi 4)
        if self.player_vel.norm() > 0.05 {
            let (pcx, pcy) = (px + 8, py + 8);
            let vel_end = self.player_vel.scale(12.0);
            let (vx, vy) = (
                pcx + vel_end.x.round() as i32,
                pcy + vel_end.y.round() as i32,
            );
            self.draw_line(pcx, pcy, vx, vy, [60, 245, 255, 255]);
            self.draw_rect(vx - 1, vy - 1, 2, 2, [255, 255, 255, 255]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_distance_walked_tracking() {
        let mut engine = GameEngine::new(32.0, 112.0);
        assert!((engine.get_distance_walked() - 0.0).abs() < 1e-4);

        engine.set_distance_walked(10.0);
        assert!((engine.get_distance_walked() - 10.0).abs() < 1e-4);

        engine.set_input(BTN_RIGHT);
        engine.update();
        assert!((engine.get_distance_walked() - 11.5).abs() < 1e-4);

        engine.set_input(0);
        engine.update();
        assert!((engine.get_distance_walked() - 11.5).abs() < 1e-4);
    }

    #[test]
    fn test_trainer_patrol_and_direction_normalization() {
        let mut engine = GameEngine::new(32.0, 112.0);
        let initial_x = engine.trainers[0].pos.x;
        engine.update();
        assert!(engine.trainers[0].pos.x > initial_x);
        assert!((engine.trainers[0].dir.norm() - 1.0).abs() < 1e-4);
        assert!((engine.trainers[0].dir.x - 1.0).abs() < 1e-4);

        // Jalankan cukup banyak frame agar Trainer 0 mencapai p2 dan berbalik arah
        for _ in 0..260 {
            engine.update();
        }
        assert!(engine.trainers[0].dir.x < -0.9);
    }

    #[test]
    fn test_custom_ice_map_and_two_trainers() {
        let engine = GameEngine::new(32.0, 112.0);
        assert!(engine.trainers.len() >= 2);
        assert!((engine.trainers[0].fov_degrees - engine.trainers[1].fov_degrees).abs() > 1.0);
        // Spawn default aman di rumput (0) dan tidak ada tile 3 (Opsi 1 dihapus)
        assert_eq!(engine.tile_at(32.0 + 8.0, 112.0 + 8.0), 0);
        let has_tile_3 = MAP.iter().flatten().any(|&t| t == 3);
        assert!(!has_tile_3);
    }

    #[test]
    fn test_vector_line_visualization_draws_pixels() {
        let mut engine = GameEngine::new(32.0, 112.0);
        let color = [255, 0, 255, 255];
        engine.draw_line(10, 10, 20, 10, color);
        let idx = (10 * WIDTH + 15) * 4;
        assert_eq!(&engine.buffer[idx..idx + 4], &color);
    }
}
