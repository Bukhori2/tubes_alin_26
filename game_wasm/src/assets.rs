//! Memuat sprite PNG yang ditanam ke dalam binary WASM saat kompilasi.

use crate::render::Sprite;

macro_rules! png_asset {
    ($file:literal) => {
        Sprite::from_png(include_bytes!(concat!("../../assets/sprites/", $file)))
            .expect(concat!("gagal memuat sprite ", $file))
    };
}

pub struct Animation([Sprite; 4]);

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
    pub player_idle: Sprite,
    pub player_walk1: Sprite,
    pub player_walk2: Sprite,
    pub slime_idle: Sprite,
    pub slime_hop: Sprite,
    pub market_stall: Sprite,
    pub village_lamp: Sprite,
    pub local_sage: Sprite,
    pub local_vendor: Sprite,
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
    pub house: Sprite,
    pub portal: Sprite,
    pub crystal: Sprite,
    pub herb: [Sprite; 4],
    pub tuber: [Sprite; 4],
    pub wheat: [Sprite; 4],
}

impl Assets {
    pub fn load() -> Self {
        Self {
            player_idle: png_asset!("player_idle.png"),
            player_walk1: png_asset!("player_walk1.png"),
            player_walk2: png_asset!("player_walk2.png"),
            slime_idle: png_asset!("slime_idle.png"),
            slime_hop: png_asset!("slime_hop.png"),
            market_stall: png_asset!("market_stall.png"),
            village_lamp: png_asset!("village_lamp.png"),
            local_sage: png_asset!("local_sage.png"),
            local_vendor: png_asset!("local_vendor.png"),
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
            house: png_asset!("house.png"),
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
