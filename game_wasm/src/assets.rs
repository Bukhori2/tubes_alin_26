//! Memuat sprite PNG yang ditanam ke dalam binary WASM saat kompilasi.

use crate::render::Sprite;

macro_rules! png_asset {
    ($file:literal) => {
        Sprite::from_png(include_bytes!(concat!("../../assets/sprites/", $file)))
            .expect(concat!("gagal memuat sprite ", $file))
    };
}

pub struct Assets {
    pub player_idle: Sprite,
    pub player_walk1: Sprite,
    pub player_walk2: Sprite,
    pub slime_idle: Sprite,
    pub slime_hop: Sprite,
    pub tree: Sprite,
    pub house: Sprite,
    pub portal: Sprite,
    pub crystal: Sprite,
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
            tree: png_asset!("tree.png"),
            house: png_asset!("house.png"),
            portal: png_asset!("portal.png"),
            crystal: png_asset!("crystal.png"),
            wheat: [
                png_asset!("wheat_0.png"),
                png_asset!("wheat_1.png"),
                png_asset!("wheat_2.png"),
                png_asset!("wheat_3.png"),
            ],
        }
    }
}
