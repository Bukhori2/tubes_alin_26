//! Memuat sprite PNG yang ditanam ke dalam binary WASM saat kompilasi.

use crate::render::Sprite;

macro_rules! png_asset {
    ($file:literal) => {
        Sprite::from_png(include_bytes!(concat!("../../assets/sprites/", $file)))
            .expect(concat!("gagal memuat sprite ", $file))
    };
}

pub struct Animation([Sprite; 4]);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Up,
    Left,
    Down,
    Right,
}

impl Direction {
    fn row(self) -> usize {
        self as usize
    }
}

const LPC_FRAME: u32 = 64;
const LPC_IDLE_COLS: usize = 2;
const LPC_WALK_COLS: usize = 9;

pub struct LpcSheet {
    idle: [Vec<Sprite>; 4],
    walk: [Vec<Sprite>; 4],
}

impl LpcSheet {
    fn new(idle: Sprite, walk: Sprite) -> Self {
        Self {
            idle: slice_lpc_sheet(&idle, LPC_IDLE_COLS),
            walk: slice_lpc_sheet(&walk, LPC_WALK_COLS),
        }
    }

    pub fn idle(&self, direction: Direction, step: usize) -> &Sprite {
        let col = if step % 3 == 2 { 1 } else { 0 };
        &self.idle[direction.row()][col]
    }

    pub fn walk(&self, direction: Direction, step: usize) -> &Sprite {
        &self.walk[direction.row()][1 + step % 8]
    }
}

fn slice_lpc_sheet(strip: &Sprite, cols: usize) -> [Vec<Sprite>; 4] {
    assert_eq!(strip.w, LPC_FRAME * cols as u32);
    assert_eq!(strip.h, LPC_FRAME * 4);
    std::array::from_fn(|row| {
        (0..cols)
            .map(|col| {
                let mut pixels = Vec::with_capacity((LPC_FRAME * LPC_FRAME) as usize);
                for y in 0..LPC_FRAME {
                    let start = ((row as u32 * LPC_FRAME + y) * strip.w + col as u32 * LPC_FRAME)
                        as usize;
                    pixels.extend_from_slice(&strip.pixels[start..start + LPC_FRAME as usize]);
                }
                Sprite {
                    w: LPC_FRAME,
                    h: LPC_FRAME,
                    pixels,
                }
            })
            .collect()
    })
}

impl Animation {
    fn from_strip(strip: Sprite) -> Self {
        let w = strip.w / 4;
        assert_eq!(w * 4, strip.w);
        Self(std::array::from_fn(|frame| {
            let pixels = strip
                .pixels
                .chunks_exact(strip.w as usize)
                .flat_map(|row| {
                    row[frame * w as usize..(frame + 1) * w as usize]
                        .iter()
                        .copied()
                })
                .collect();
            Sprite {
                w,
                h: strip.h,
                pixels,
            }
        }))
    }

    pub fn frame(&self, time: f32) -> &Sprite {
        &self.0[(time.floor() as usize) % 4]
    }
}

pub struct Assets {
    pub lumi: crate::lumi::Lumi,
    pub residents: std::collections::HashMap<&'static str, crate::cast::Strip>,
    pub cast: crate::cast::Cast,
    pub npcs: [LpcSheet; 4],
    pub slime_idle: Sprite,
    pub slime_hop: Sprite,
    pub market_stall: Sprite,
    pub village_lamp: Sprite,
    pub monsters: [[Animation; 4]; 5],
    pub village_well: Sprite,
    pub abyss_floor: [Sprite; 5],
    pub abyss_relic: [Sprite; 5],
    pub windmill: Animation,
    pub produce_cart: Animation,
    pub hen: Animation,
    pub river_reeds: Animation,
    pub forge: Animation,
    pub depth_life: [Animation; 5],
    pub meadow: Sprite,
    pub tree: Sprite,
    pub village: std::collections::HashMap<&'static str, Sprite>,
    pub portal: Sprite,
    pub crystal: Sprite,
    pub herb: [Sprite; 4],
    pub tuber: [Sprite; 4],
    pub wheat: [Sprite; 4],
}

impl Assets {
    pub fn load() -> Self {
        Self {
            lumi: crate::lumi::Lumi::load(),
            cast: crate::cast::Cast::load(),
            residents: crate::cast::residents(),
            npcs: [
                LpcSheet::new(
                    png_asset!("lpc/mira_idle.png"),
                    png_asset!("lpc/mira_walk.png"),
                ),
                LpcSheet::new(
                    png_asset!("lpc/toran_idle.png"),
                    png_asset!("lpc/toran_walk.png"),
                ),
                LpcSheet::new(
                    png_asset!("lpc/sela_idle.png"),
                    png_asset!("lpc/sela_walk.png"),
                ),
                LpcSheet::new(
                    png_asset!("lpc/nyx_idle.png"),
                    png_asset!("lpc/nyx_walk.png"),
                ),
            ],
            slime_idle: png_asset!("slime_idle.png"),
            slime_hop: png_asset!("slime_hop.png"),
            market_stall: png_asset!("market_stall.png"),
            village_lamp: png_asset!("village_lamp.png"),
            monsters: [
                [
                    Animation::from_strip(png_asset!("beast_0_0.png")),
                    Animation::from_strip(png_asset!("beast_0_1.png")),
                    Animation::from_strip(png_asset!("beast_0_2.png")),
                    Animation::from_strip(png_asset!("beast_0_3.png")),
                ],
                [
                    Animation::from_strip(png_asset!("beast_1_0.png")),
                    Animation::from_strip(png_asset!("beast_1_1.png")),
                    Animation::from_strip(png_asset!("beast_1_2.png")),
                    Animation::from_strip(png_asset!("beast_1_3.png")),
                ],
                [
                    Animation::from_strip(png_asset!("beast_2_0.png")),
                    Animation::from_strip(png_asset!("beast_2_1.png")),
                    Animation::from_strip(png_asset!("beast_2_2.png")),
                    Animation::from_strip(png_asset!("beast_2_3.png")),
                ],
                [
                    Animation::from_strip(png_asset!("beast_3_0.png")),
                    Animation::from_strip(png_asset!("beast_3_1.png")),
                    Animation::from_strip(png_asset!("beast_3_2.png")),
                    Animation::from_strip(png_asset!("beast_3_3.png")),
                ],
                [
                    Animation::from_strip(png_asset!("beast_4_0.png")),
                    Animation::from_strip(png_asset!("beast_4_1.png")),
                    Animation::from_strip(png_asset!("beast_4_2.png")),
                    Animation::from_strip(png_asset!("beast_4_3.png")),
                ],
            ],
            village_well: png_asset!("village_well.png"),
            abyss_floor: [
                png_asset!("abyss_floor_0.png"),
                png_asset!("abyss_floor_1.png"),
                png_asset!("abyss_floor_2.png"),
                png_asset!("abyss_floor_3.png"),
                png_asset!("abyss_floor_4.png"),
            ],
            abyss_relic: [
                png_asset!("abyss_relic_0.png"),
                png_asset!("abyss_relic_1.png"),
                png_asset!("abyss_relic_2.png"),
                png_asset!("abyss_relic_3.png"),
                png_asset!("abyss_relic_4.png"),
            ],
            windmill: Animation::from_strip(png_asset!("windmill.png")),
            produce_cart: Animation::from_strip(png_asset!("produce_cart.png")),
            hen: Animation::from_strip(png_asset!("hen.png")),
            river_reeds: Animation::from_strip(png_asset!("river_reeds.png")),
            forge: Animation::from_strip(png_asset!("forge.png")),
            depth_life: [
                Animation::from_strip(png_asset!("spore_log.png")),
                Animation::from_strip(png_asset!("cascade.png")),
                Animation::from_strip(png_asset!("brazier.png")),
                Animation::from_strip(png_asset!("ice_chimes.png")),
                Animation::from_strip(png_asset!("orbit_stones.png")),
            ],
            meadow: png_asset!("meadow.png"),
            tree: png_asset!("tree.png"),
            village: include!("village_assets.rs").into_iter().collect(),
            portal: png_asset!("portal.png"),
            crystal: png_asset!("crystal.png"),
            herb: [
                png_asset!("herb_0.png"),
                png_asset!("herb_1.png"),
                png_asset!("herb_2.png"),
                png_asset!("herb_3.png"),
            ],
            tuber: [
                png_asset!("tuber_0.png"),
                png_asset!("tuber_1.png"),
                png_asset!("tuber_2.png"),
                png_asset!("tuber_3.png"),
            ],
            wheat: [
                png_asset!("wheat_0.png"),
                png_asset!("wheat_1.png"),
                png_asset!("wheat_2.png"),
                png_asset!("wheat_3.png"),
            ],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn marked_strip(cols: usize) -> Sprite {
        let w = LPC_FRAME * cols as u32;
        let h = LPC_FRAME * 4;
        let mut pixels = vec![[0, 0, 0, 0]; (w * h) as usize];
        for row in 0..4u32 {
            for col in 0..cols as u32 {
                let color = [col as u8, row as u8, 0, 255];
                for y in row * LPC_FRAME..(row + 1) * LPC_FRAME {
                    for x in col * LPC_FRAME..(col + 1) * LPC_FRAME {
                        pixels[(y * w + x) as usize] = color;
                    }
                }
            }
        }
        Sprite { w, h, pixels }
    }

    #[test]
    fn sheet_lpc_dipotong_per_arah_dan_siklus_frame() {
        let sheet = LpcSheet::new(marked_strip(LPC_IDLE_COLS), marked_strip(LPC_WALK_COLS));
        let directions = [
            Direction::Up,
            Direction::Left,
            Direction::Down,
            Direction::Right,
        ];
        for (row, direction) in directions.into_iter().enumerate() {
            assert_eq!(sheet.idle(direction, 0).pixel(0, 0), [0, row as u8, 0, 255]);
            assert_eq!(sheet.idle(direction, 1).pixel(0, 0), [0, row as u8, 0, 255]);
            assert_eq!(sheet.idle(direction, 2).pixel(0, 0), [1, row as u8, 0, 255]);
            assert_eq!(sheet.idle(direction, 3).pixel(0, 0), [0, row as u8, 0, 255]);
            for step in 0..8 {
                let frame = sheet.walk(direction, step);
                assert_eq!(frame.w, LPC_FRAME);
                assert_eq!(frame.h, LPC_FRAME);
                assert_eq!(
                    frame.pixel(0, 0),
                    [1 + step as u8, row as u8, 0, 255],
                    "walk step {step} arah {row}"
                );
            }
        }
    }

    #[test]
    fn sprite_lpc_npc_berisi_semua_frame() {
        let sheet = LpcSheet::new(
            Sprite::from_png(include_bytes!("../../assets/sprites/lpc/mira_idle.png"))
                .expect("idle"),
            Sprite::from_png(include_bytes!("../../assets/sprites/lpc/mira_walk.png"))
                .expect("walk"),
        );
        for direction in [
            Direction::Up,
            Direction::Left,
            Direction::Down,
            Direction::Right,
        ] {
            for step in 0..8 {
                let frame = sheet.walk(direction, step);
                assert_eq!((frame.w, frame.h), (LPC_FRAME, LPC_FRAME));
                assert!(frame.pixels.iter().any(|p| p[3] > 0));
            }
            assert!(sheet.idle(direction, 0).pixels.iter().any(|p| p[3] > 0));
            assert!(sheet.idle(direction, 2).pixels.iter().any(|p| p[3] > 0));
        }
    }
}
