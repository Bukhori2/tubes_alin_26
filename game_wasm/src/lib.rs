mod linalg;

use linalg::{trainer_can_see, Vec2};
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

const WIDTH: usize = 240;
const HEIGHT: usize = 160;
const BTN_UP: u8 = 1 << 0;
const BTN_DOWN: u8 = 1 << 1;
const BTN_LEFT: u8 = 1 << 2;
const BTN_RIGHT: u8 = 1 << 3;
const WIND_FORCE: Vec2 = Vec2 { x: 0.75, y: 0.0 };

// 0 = Rumput, 1 = Dinding, 2 = Lantai Es, 3 = Zona Arus Sungai / Angin
const MAP: [[u8; 15]; 10] = [
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 2, 2, 2, 2, 2, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 2, 2, 2, 2, 2, 0, 0, 1, 1, 0, 0, 1],
    [1, 0, 0, 2, 2, 2, 2, 2, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 1, 1, 0, 3, 3, 3, 3, 3, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 3, 3, 3, 3, 3, 0, 0, 0, 1],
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

#[wasm_bindgen]
pub struct GameEngine {
    buffer: Vec<u8>,
    player_pos: Vec2,
    player_vel: Vec2,
    trainer_pos: Vec2,
    trainer_dir: Vec2,
    spotted: bool,
    distance_walked: f32,
    input_mask: u8,
}

#[wasm_bindgen]
impl GameEngine {
    #[wasm_bindgen(constructor)]
    pub fn new(pos_x: f32, pos_y: f32) -> Self {
        let mut engine = Self {
            buffer: vec![0; WIDTH * HEIGHT * 4],
            player_pos: Vec2::new(pos_x, pos_y),
            player_vel: Vec2::new(0.0, 0.0),
            trainer_pos: Vec2::new(176.0, 96.0),
            trainer_dir: Vec2::new(-1.0, 0.0),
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

    pub fn is_in_wind_zone(&self) -> bool {
        self.tile_at(self.player_pos.x + 8.0, self.player_pos.y + 8.0) == 3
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
        } else if tile == 3 {
            self.player_vel = input.normalize().scale(1.5).add(WIND_FORCE);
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

        self.spotted = trainer_can_see(
            self.trainer_pos,
            self.trainer_dir,
            self.player_pos,
            72.0,
            60.0,
        );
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

    fn draw_rect(&mut self, x: i32, y: i32, w: i32, h: i32, rgba: [u8; 4]) {
        for dy in 0..h {
            for dx in 0..w {
                let (px, py) = (x + dx, y + dy);
                if px >= 0 && px < WIDTH as i32 && py >= 0 && py < HEIGHT as i32 {
                    let idx = ((py as usize) * WIDTH + (px as usize)) * 4;
                    self.buffer[idx..idx + 4].copy_from_slice(&rgba);
                }
            }
        }
    }

    fn render(&mut self) {
        for ty in 0..10 {
            for tx in 0..15 {
                let c = match MAP[ty][tx] {
                    1 => [45, 90, 55, 255],
                    2 => [165, 225, 250, 255],
                    3 => [55, 165, 225, 255],
                    _ => [130, 200, 100, 255],
                };
                let (bx, by) = (tx as i32 * 16, ty as i32 * 16);
                self.draw_rect(bx, by, 16, 16, c);
                if MAP[ty][tx] == 3 {
                    let foam = [215, 245, 255, 255];
                    self.draw_rect(bx + 3, by + 7, 6, 2, foam);
                    self.draw_rect(bx + 8, by + 5, 2, 2, foam);
                    self.draw_rect(bx + 10, by + 7, 2, 2, foam);
                    self.draw_rect(bx + 8, by + 9, 2, 2, foam);
                }
            }
        }
        let (tx, ty) = (self.trainer_pos.x as i32, self.trainer_pos.y as i32);
        self.draw_rect(tx + 2, ty + 2, 12, 12, [40, 80, 220, 255]);
        // Indikator arah hadap Trainer
        let face_x = tx + 7 + (self.trainer_dir.x * 4.0) as i32;
        let face_y = ty + 7 + (self.trainer_dir.y * 4.0) as i32;
        self.draw_rect(face_x, face_y, 2, 2, [255, 235, 120, 255]);

        if self.spotted {
            self.draw_rect(tx + 6, ty - 12, 4, 8, [255, 50, 50, 255]);
            self.draw_rect(tx + 6, ty - 2, 4, 2, [255, 50, 50, 255]);
        }
        self.draw_rect(
            self.player_pos.x as i32 + 2,
            self.player_pos.y as i32 + 2,
            12,
            12,
            [225, 55, 55, 255],
        );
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
    fn test_wind_zone_vector_addition() {
        let grass_engine = GameEngine::new(32.0, 112.0);
        assert!(!grass_engine.is_in_wind_zone());

        // Tile (7, 7) -> koordinat piksel (112.0, 112.0) berada di Zona Arus Sungai (tile 3)
        let mut engine = GameEngine::new(112.0, 112.0);
        assert!(engine.is_in_wind_zone());

        // Tanpa input: pemain terdorong vektor arus konstan w = (0.75, 0.0)
        engine.set_input(0);
        engine.update();
        assert!((engine.get_pos_x() - 112.75).abs() < 1e-4);
        assert!((engine.get_pos_y() - 112.0).abs() < 1e-4);

        // Melawan arus: v = (-1.5, 0.0) + (0.75, 0.0) = (-0.75, 0.0)
        engine.set_input(BTN_LEFT);
        engine.update();
        assert!((engine.get_pos_x() - 112.0).abs() < 1e-4);

        // Searah arus: v = (1.5, 0.0) + (0.75, 0.0) = (2.25, 0.0)
        engine.set_input(BTN_RIGHT);
        engine.update();
        assert!((engine.get_pos_x() - 114.25).abs() < 1e-4);
    }
}
