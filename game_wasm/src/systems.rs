//! Sistem RPG V-Resonance: item, inventori, equipment, crafting, quest, NPC.
//!
//! Semua data katalog bersifat statis (const) dan diserialisasi ke JSON saat
//! simpan/muat. Wallet sumber daya kebun (gandum, benih, kristal, koin) tetap
//! tinggal di `GameState`; modul ini mengurus barang hasil dungeon & crafting.

use serde::{Deserialize, Serialize};

// ------------------------------------------------------------------ item

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Rarity {
    Common,
    Uncommon,
    Rare,
    Epic,
    Legendary,
}

impl Rarity {
    pub fn label(self) -> &'static str {
        match self {
            Rarity::Common => "Common",
            Rarity::Uncommon => "Uncommon",
            Rarity::Rare => "Rare",
            Rarity::Epic => "Epic",
            Rarity::Legendary => "Legendary",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ItemKind {
    Weapon,
    Armor,
    Accessory,
    Consumable,
    Material,
}

pub struct ItemDef {
    pub id: &'static str,
    pub name: &'static str,
    pub kind: ItemKind,
    pub rarity: Rarity,
    pub attack: i32,
    pub defense: i32,
    pub price: i32,
}

pub const CATALOG: &[ItemDef] = &[
    ItemDef { id: "rusty_sword", name: "Pedang Berkarat", kind: ItemKind::Weapon, rarity: Rarity::Common, attack: 1, defense: 0, price: 10 },
    ItemDef { id: "iron_blade", name: "Bilah Besi", kind: ItemKind::Weapon, rarity: Rarity::Uncommon, attack: 2, defense: 0, price: 25 },
    ItemDef { id: "crystal_saber", name: "Saber Kristal", kind: ItemKind::Weapon, rarity: Rarity::Rare, attack: 4, defense: 0, price: 60 },
    ItemDef { id: "emberfang", name: "Taring Bara", kind: ItemKind::Weapon, rarity: Rarity::Epic, attack: 6, defense: 0, price: 140 },
    ItemDef { id: "linen_tunic", name: "Tunik Linen", kind: ItemKind::Armor, rarity: Rarity::Common, attack: 0, defense: 1, price: 10 },
    ItemDef { id: "iron_armor", name: "Kuiras Besi", kind: ItemKind::Armor, rarity: Rarity::Uncommon, attack: 0, defense: 2, price: 30 },
    ItemDef { id: "frost_cloak", name: "Jubah Beku", kind: ItemKind::Armor, rarity: Rarity::Rare, attack: 0, defense: 3, price: 70 },
    ItemDef { id: "clover_charm", name: "Jimat Semanggi", kind: ItemKind::Accessory, rarity: Rarity::Common, attack: 0, defense: 0, price: 8 },
    ItemDef { id: "farmer_ring", name: "Cincin Petani", kind: ItemKind::Accessory, rarity: Rarity::Uncommon, attack: 0, defense: 1, price: 20 },
    ItemDef { id: "warrior_ring", name: "Cincin Pejuang", kind: ItemKind::Accessory, rarity: Rarity::Uncommon, attack: 1, defense: 0, price: 20 },
    ItemDef { id: "slime_charm", name: "Jimat Slime", kind: ItemKind::Accessory, rarity: Rarity::Rare, attack: 0, defense: 1, price: 35 },
    ItemDef { id: "potion", name: "Ramuan Nyawa", kind: ItemKind::Consumable, rarity: Rarity::Common, attack: 0, defense: 0, price: 8 },
    ItemDef { id: "starfruit_pie", name: "Pai Starfruit", kind: ItemKind::Consumable, rarity: Rarity::Uncommon, attack: 0, defense: 0, price: 18 },
    ItemDef { id: "wheat", name: "Gandum", kind: ItemKind::Material, rarity: Rarity::Common, attack: 0, defense: 0, price: 2 },
    ItemDef { id: "slime_jelly", name: "Jelly Slime", kind: ItemKind::Material, rarity: Rarity::Common, attack: 0, defense: 0, price: 3 },
    ItemDef { id: "crystal_shard", name: "Serpihan Kristal", kind: ItemKind::Material, rarity: Rarity::Uncommon, attack: 0, defense: 0, price: 6 },
];

pub fn item_def(id: &str) -> Option<&'static ItemDef> {
    CATALOG.iter().find(|def| def.id == id)
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemStack {
    pub id: String,
    pub count: i32,
}

// -------------------------------------------------------------- inventori

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Inventory {
    pub slots: Vec<ItemStack>,
}

impl Inventory {
    pub const CAPACITY: usize = 24;

    pub fn count(&self, id: &str) -> i32 {
        self.slots.iter().filter(|s| s.id == id).map(|s| s.count).sum()
    }

    /// Tambahkan item; mengembalikan sisa yang tidak tertampung.
    pub fn add(&mut self, id: &str, count: i32) -> i32 {
        if count <= 0 {
            return 0;
        }
        if let Some(slot) = self.slots.iter_mut().find(|s| s.id == id) {
            slot.count += count;
            return 0;
        }
        if self.slots.len() >= Self::CAPACITY {
            return count;
        }
        self.slots.push(ItemStack { id: id.to_string(), count });
        0
    }

    /// Buang item; `false` bila jumlahnya tidak cukup (tidak ada perubahan).
    pub fn remove(&mut self, id: &str, count: i32) -> bool {
        if count <= 0 || self.count(id) < count {
            return false;
        }
        let mut left = count;
        self.slots.retain_mut(|slot| {
            if slot.id != id || left == 0 {
                return true;
            }
            let take = left.min(slot.count);
            slot.count -= take;
            left -= take;
            slot.count > 0
        });
        true
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Equipment {
    pub weapon: Option<String>,
    pub armor: Option<String>,
    pub accessory: Option<String>,
}

impl Equipment {
    fn slot_for(kind: ItemKind) -> Option<fn(&mut Self) -> &mut Option<String>> {
        match kind {
            ItemKind::Weapon => Some(|e| &mut e.weapon),
            ItemKind::Armor => Some(|e| &mut e.armor),
            ItemKind::Accessory => Some(|e| &mut e.accessory),
            _ => None,
        }
    }

    pub fn attack_bonus(&self) -> i32 {
        [self.weapon.as_ref(), self.accessory.as_ref()]
            .into_iter()
            .flatten()
            .filter_map(|id| item_def(id))
            .map(|def| def.attack)
            .sum()
    }

    pub fn defense_bonus(&self) -> i32 {
        [self.armor.as_ref(), self.accessory.as_ref()]
            .into_iter()
            .flatten()
            .filter_map(|id| item_def(id))
            .map(|def| def.defense)
            .sum()
    }

    /// Pasang item; item lama dikembalikan ke inventori.
    pub fn equip(&mut self, id: &str, inventory: &mut Inventory) -> Result<(), &'static str> {
        let def = item_def(id).ok_or("Item tidak dikenal")?;
        let slot_fn = Self::slot_for(def.kind).ok_or("Item ini tidak bisa dipakai")?;
        if !inventory.remove(id, 1) {
            return Err("Item tidak ada di inventori");
        }
        let slot = slot_fn(self);
        if let Some(previous) = slot.take() {
            inventory.add(&previous, 1);
        }
        *slot = Some(id.to_string());
        Ok(())
    }
}

// ---------------------------------------------------------------- crafting

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Station {
    Workbench,
    Furnace,
    Altar,
}

impl Station {
    pub fn label(self) -> &'static str {
        match self {
            Station::Workbench => "Workbench",
            Station::Furnace => "Furnace",
            Station::Altar => "Altar",
        }
    }
}

/// Satu komponen biaya: id wallet ("coins" | "wheat" | "crystal" | "seeds")
/// atau id item inventori.
pub struct Recipe {
    pub id: &'static str,
    pub station: Station,
    pub cost: &'static [(&'static str, i32)],
    pub output: &'static str,
    pub output_count: i32,
}

pub const RECIPES: &[Recipe] = &[
    Recipe { id: "r_potion", station: Station::Altar, cost: &[("wheat", 2), ("crystal", 1)], output: "potion", output_count: 1 },
    Recipe { id: "r_iron_blade", station: Station::Workbench, cost: &[("crystal", 5), ("slime_jelly", 2)], output: "iron_blade", output_count: 1 },
    Recipe { id: "r_warrior_ring", station: Station::Workbench, cost: &[("crystal", 4), ("slime_jelly", 1)], output: "warrior_ring", output_count: 1 },
    Recipe { id: "r_farmer_ring", station: Station::Workbench, cost: &[("wheat", 6), ("crystal", 3)], output: "farmer_ring", output_count: 1 },
    Recipe { id: "r_iron_armor", station: Station::Workbench, cost: &[("coins", 20), ("crystal", 4)], output: "iron_armor", output_count: 1 },
    Recipe { id: "r_pie", station: Station::Altar, cost: &[("wheat", 3), ("crystal", 2)], output: "starfruit_pie", output_count: 1 },
    Recipe { id: "r_slime_charm", station: Station::Altar, cost: &[("slime_jelly", 3), ("crystal", 2)], output: "slime_charm", output_count: 1 },
    Recipe { id: "r_crystal_saber", station: Station::Furnace, cost: &[("crystal", 8), ("coins", 30)], output: "crystal_saber", output_count: 1 },
];

pub fn recipes_at(station: Station) -> impl Iterator<Item = &'static Recipe> {
    RECIPES.iter().filter(move |recipe| recipe.station == station)
}

// ------------------------------------------------------------------- quest

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuestEvent {
    Kill,
    Harvest,
    Crystal,
    Craft,
    Talk,
    Explore,
}

pub struct QuestDef {
    pub id: &'static str,
    pub title: &'static str,
    pub event: QuestEvent,
    pub target: &'static str,
    pub count: u32,
    pub coins: i32,
    pub item: Option<&'static str>,
}

pub const QUESTS: &[QuestDef] = &[
    QuestDef { id: "q_harvest", title: "Panen pertama", event: QuestEvent::Harvest, target: "wheat", count: 5, coins: 30, item: None },
    QuestDef { id: "q_kill", title: "Bersihkan slime", event: QuestEvent::Kill, target: "slime", count: 3, coins: 20, item: Some("potion") },
    QuestDef { id: "q_crystal", title: "Kumpulkan kristal", event: QuestEvent::Crystal, target: "crystal", count: 5, coins: 0, item: Some("warrior_ring") },
    QuestDef { id: "q_craft", title: "Coba crafting", event: QuestEvent::Craft, target: "any", count: 1, coins: 15, item: None },
    QuestDef { id: "q_talk", title: "Kenali warga", event: QuestEvent::Talk, target: "npc", count: 2, coins: 10, item: None },
    QuestDef { id: "q_explore", title: "Dengar gema", event: QuestEvent::Explore, target: "echo", count: 1, coins: 10, item: None },
];

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuestProgress {
    pub id: String,
    pub progress: u32,
    pub done: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct QuestLog {
    pub entries: Vec<QuestProgress>,
}

impl QuestLog {
    pub fn new() -> Self {
        Self {
            entries: QUESTS
                .iter()
                .map(|def| QuestProgress { id: def.id.to_string(), progress: 0, done: false })
                .collect(),
        }
    }

    /// Catat kejadian; mengembalikan definisi quest yang baru selesai.
    pub fn record(&mut self, event: QuestEvent, target: &str, n: u32) -> Vec<&'static QuestDef> {
        let mut finished = Vec::new();
        for def in QUESTS {
            if def.event != event || (def.target != "any" && def.target != target) {
                continue;
            }
            let index = match self.entries.iter().position(|entry| entry.id == def.id) {
                Some(index) => index,
                None => {
                    self.entries.push(QuestProgress { id: def.id.to_string(), progress: 0, done: false });
                    self.entries.len() - 1
                }
            };
            if self.entries[index].done {
                continue;
            }
            self.entries[index].progress = (self.entries[index].progress + n).min(def.count);
            if self.entries[index].progress >= def.count {
                self.entries[index].done = true;
                finished.push(def);
            }
        }
        finished
    }

    pub fn progress_of(&self, id: &str) -> (u32, bool) {
        self.entries
            .iter()
            .find(|entry| entry.id == id)
            .map(|entry| (entry.progress, entry.done))
            .unwrap_or((0, false))
    }

    /// Ringkasan untuk HUD: quest aktif pertama yang belum selesai.
    pub fn active_summary(&self) -> String {
        for def in QUESTS {
            let (progress, done) = self.progress_of(def.id);
            if !done {
                return format!("{} · {}/{}", def.title, progress, def.count);
            }
        }
        "Semua quest selesai!".to_string()
    }
}

// --------------------------------------------------------------------- NPC

pub struct NpcDef {
    pub abyss_depth: Option<usize>,
    pub id: &'static str,
    pub name: &'static str,
    pub faction: &'static str,
    pub greeting: &'static str,
    pub x: f32,
    pub z: f32,
}

pub const NPCS: &[NpcDef] = &[
    NpcDef { abyss_depth: None, id: "mira", name: "Mira", faction: "Hollowmere", greeting: "Hasil panenmu selalu laku di kiosku.", x: 24.0, z: -16.0 },
    NpcDef { abyss_depth: None, id: "toran", name: "Toran", faction: "Hollowmere", greeting: "Bawa kristal, aku akan menempa gear untukmu.", x: 52.0, z: -20.0 },
    NpcDef { abyss_depth: None, id: "sela", name: "Sela", faction: "Kekaisaran", greeting: "Gerbang kedalaman tidak untuk orang sembarangan.", x: -84.0, z: 40.0 },
    NpcDef { abyss_depth: None, id: "nyx", name: "Nyx", faction: "Abbys", greeting: "Permukaan masih hangat... aku merindukannya.", x: -112.0, z: 12.0 },
    NpcDef { abyss_depth: None, id: "herbalist", name: "Rani · Peramu herba", faction: "Hollowmere", greeting: "Petik daun setelah embun surut. Daun yang kering lebih awet di tas.", x: -196., z: 176. },
    NpcDef { abyss_depth: None, id: "potter", name: "Banu · Perajin gerabah", faction: "Hollowmere", greeting: "Dengar bunyi kendi ini? Tanah yang matang berdenting jernih.", x: 12., z: -8. },
    NpcDef { abyss_depth: None, id: "beekeeper", name: "Ayu · Peternak lebah", faction: "Hollowmere", greeting: "Lebahku mengikuti bunga di pinggir kebun. Jalan pelan supaya mereka tenang.", x: 176., z: 184. },
    NpcDef { abyss_depth: None, id: "baker", name: "Ratih · Pembuat roti", faction: "Hollowmere", greeting: "Roti pagi ini pakai gandum lembah. Mira selalu menyisakan sekarung untukku.", x: 118., z: -8. },
    NpcDef { abyss_depth: None, id: "cartographer", name: "Lintang · Pembuat peta", faction: "Ekspedisi", greeting: "Aku menandai tikungan sungai dulu. Setelah itu jalan pulang mudah digambar.", x: -187., z: -148. },
    NpcDef { abyss_depth: None, id: "climber", name: "Dara · Pemandu tebing", faction: "Ekspedisi", greeting: "Simpul delapan ini mudah diperiksa bahkan saat tanganku dingin.", x: -196., z: -157. },
    NpcDef { abyss_depth: Some(2), id: "geologist", name: "Giri · Ahli batuan", faction: "Ekspedisi", greeting: "Lihat rongga ungu di batu ini. Di luar dingin, di dalamnya masih hangat.", x: -16., z: 30. },
    NpcDef { abyss_depth: None, id: "signaler", name: "Suri · Pemberi sinyal", faction: "Ekspedisi", greeting: "Satu lambaian untuk rombongan datang. Dua untuk jalan yang tertutup.", x: -203., z: -145. },
    NpcDef { abyss_depth: Some(3), id: "listener", name: "Nada · Pendengar gema", faction: "Gema Abyss", greeting: "Lonceng es itu menjawab selangkah lebih lambat. Dengarkan sesudah bunyinya reda.", x: 22., z: 27. },
    NpcDef { abyss_depth: Some(1), id: "ferryman", name: "Arun · Pengemudi perahu", faction: "Gema Abyss", greeting: "Perhatikan bayang dayung di air. Arus di tepi lebih kuat dari kelihatannya.", x: 19., z: 31. },
    NpcDef { abyss_depth: Some(0), id: "gardener", name: "Spora · Penjaga jamur", faction: "Gema Abyss", greeting: "Padamkan lampu sebentar. Tudung jamur ini menyimpan cahayanya sendiri.", x: -18., z: 22. },
    NpcDef { abyss_depth: Some(4), id: "archivist", name: "Tala · Arsiparis bintang", faction: "Gema Abyss", greeting: "Bintang di buku ini kupetakan dari pantulannya di langit-langit gua.", x: 6., z: -42. },
    NpcDef { abyss_depth: None, id: "jati", name: "Pak Jati · Penjaga makam", faction: "Hollowmere", greeting: "Saat gelap, ikuti lentera di tanduk rusa. Ia menjaga jalan ke makam.", x: -16., z: 27. },
    NpcDef { abyss_depth: None, id: "laras", name: "Laras · Florista", faction: "Hollowmere", greeting: "Kamboja putih untuk Taman Kenangan. Ambil setangkai saat lewat.", x: 130., z: -8. },
    NpcDef { abyss_depth: None, id: "bayu", name: "Bayu · Kurir", faction: "Hollowmere", greeting: "Kirimanku hari ini menuju pasar di timur. Cari gerobak bunga Laras.", x: 5., z: -11. },
    NpcDef { abyss_depth: None, id: "darto", name: "Pak Darto · Nelayan", faction: "Hollowmere", greeting: "Dari tepi sini kau bisa melihat kristal hanyut. Tunggu di hilir.", x: -30., z: -4. },
    NpcDef { abyss_depth: Some(0), id: "rima", name: "Bu Rima · Ahli jamur", faction: "Ekspedisi", greeting: "Jamur jingga tumbuh di kayu tua. Hindari kepulan hijau katak.", x: -29., z: -25. },
    NpcDef { abyss_depth: Some(0), id: "wira", name: "Wira · Penebang", faction: "Ekspedisi", greeting: "Kayu berlubang ini tempat kumbang bersembunyi. Tunggu ia kelelahan.", x: -24., z: 28. },
    NpcDef { abyss_depth: Some(0), id: "pipit", name: "Pipit · Pedagang bibit", faction: "Ekspedisi", greeting: "Kukumpulkan benih di bawah jamur payung. Simpan di tempat teduh.", x: 17., z: 28. },
    NpcDef { abyss_depth: Some(0), id: "kirana", name: "Kirana · Pemanah", faction: "Ekspedisi", greeting: "Begitu arah terjangan tampak, bergeraklah menyamping.", x: 6., z: 35. },
    NpcDef { abyss_depth: Some(1), id: "bima", name: "Bima · Penyelam", faction: "Ekspedisi", greeting: "Di dasar mata air ada batu yang memantulkan cahaya dua kali.", x: -26., z: -33. },
    NpcDef { abyss_depth: Some(1), id: "intan", name: "Intan · Pemotong permata", faction: "Ekspedisi", greeting: "Prisma kepiting paling rapuh setelah ia selesai menyerang.", x: -27., z: 16. },
    NpcDef { abyss_depth: Some(1), id: "sena", name: "Sena · Tabib", faction: "Ekspedisi", greeting: "Isi bekalmu sebelum ke altar. Ramuan bisa menyelamatkanmu.", x: 30., z: 31. },
    NpcDef { abyss_depth: Some(1), id: "lira", name: "Lira · Pemain harpa", faction: "Ekspedisi", greeting: "Dengar nada tinggi itu? Ubur-ubur sedang membidikmu.", x: 7., z: 34. },
    NpcDef { abyss_depth: Some(2), id: "diah", name: "Diah · Pengawas tungku", faction: "Ekspedisi", greeting: "Tunggu bara redup sebelum mendekati tungku raksasa.", x: -29., z: -7. },
    NpcDef { abyss_depth: Some(2), id: "bram", name: "Bram · Penambang", faction: "Ekspedisi", greeting: "Ikuti bekas roda troli ke tambang. Hindari jalur salamander.", x: -22., z: 36. },
    NpcDef { abyss_depth: Some(2), id: "aska", name: "Aska · Medis", faction: "Ekspedisi", greeting: "Jangan habiskan stamina di pinggir gua. Sisakan untuk mengelak.", x: 6., z: 34. },
    NpcDef { abyss_depth: Some(2), id: "raka", name: "Raka · Penjaga menara", faction: "Ekspedisi", greeting: "Saat tandukku berbunyi, jauhi jalur gulungan armadilo.", x: 23., z: -35. },
    NpcDef { abyss_depth: Some(3), id: "damar", name: "Damar · Penjerat", faction: "Ekspedisi", greeting: "Jejak yang berakhir mendadak berarti lynx sudah melompat.", x: -29., z: -30. },
    NpcDef { abyss_depth: Some(3), id: "sekar", name: "Sekar · Penjaga lilin", faction: "Ekspedisi", greeting: "Cahaya lilin menandai jalan pulang dari aula.", x: -25., z: 24. },
    NpcDef { abyss_depth: Some(3), id: "nila", name: "Nila · Pembawa genta", faction: "Ekspedisi", greeting: "Satu bunyi untuk datang, dua untuk kembali. Dengarkan gemanya.", x: 28., z: 33. },
    NpcDef { abyss_depth: Some(3), id: "tara", name: "Tara · Kesatria", faction: "Ekspedisi", greeting: "Lantai licin membuat langkahmu panjang. Berhentilah lebih awal.", x: 6., z: 34. },
    NpcDef { abyss_depth: Some(4), id: "astri", name: "Astri · Astronom", faction: "Ekspedisi", greeting: "Cari rasi bercabang di atas observatorium. Itu tanda Rootwarden.", x: -6., z: -42. },
    NpcDef { abyss_depth: Some(4), id: "jalu", name: "Jalu · Pemandu", faction: "Ekspedisi", greeting: "Jalur tengah lebih aman untuk memulihkan stamina.", x: -30., z: 0. },
    NpcDef { abyss_depth: Some(4), id: "awan", name: "Resi Awan · Peramal", faction: "Ekspedisi", greeting: "Peti yang bergerak sendiri punya gigi. Mundur saat tutupnya terbuka.", x: 6., z: 34. },
    NpcDef { abyss_depth: Some(4), id: "maya", name: "Maya · Penenun", faction: "Ekspedisi", greeting: "Benang perak membuat ujung jubah tetap tampak di balik kabut.", x: 25., z: 28. },
];

pub fn npc_def(id: &str) -> Option<&'static NpcDef> {
    NPCS.iter().find(|npc| npc.id == id)
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Relations {
    pub affinity: Vec<(String, i32)>,
}

impl Relations {
    pub fn get(&self, id: &str) -> i32 {
        self.affinity
            .iter()
            .find(|(key, _)| key == id)
            .map(|(_, value)| *value)
            .unwrap_or(0)
    }

    pub fn add(&mut self, id: &str, delta: i32) -> i32 {
        if let Some((_, value)) = self.affinity.iter_mut().find(|(key, _)| key == id) {
            *value += delta;
            *value
        } else {
            self.affinity.push((id.to_string(), delta));
            delta
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn katalog_unik_dan_inventori_menumpuk() {
        let mut seen = std::collections::HashSet::new();
        for def in CATALOG {
            assert!(seen.insert(def.id), "id duplikat: {}", def.id);
        }
        let mut inventory = Inventory::default();
        assert_eq!(inventory.add("crystal_shard", 3), 0);
        assert_eq!(inventory.add("crystal_shard", 2), 0);
        assert_eq!(inventory.count("crystal_shard"), 5);
        assert_eq!(inventory.slots.len(), 1);
        assert!(inventory.remove("crystal_shard", 5));
        assert!(inventory.slots.is_empty());
        assert!(!inventory.remove("crystal_shard", 1));
    }

    #[test]
    fn equipment_memberi_bonus_dan_menukar_item_lama() {
        let mut inventory = Inventory::default();
        inventory.add("iron_blade", 1);
        inventory.add("rusty_sword", 1);
        let mut equipment = Equipment::default();
        equipment.equip("rusty_sword", &mut inventory).unwrap();
        assert_eq!(equipment.attack_bonus(), 1);
        equipment.equip("iron_blade", &mut inventory).unwrap();
        assert_eq!(equipment.attack_bonus(), 2);
        assert_eq!(inventory.count("rusty_sword"), 1, "item lama kembali ke inventori");
    }

    #[test]
    fn quest_selesai_memberi_definisi() {
        let mut log = QuestLog::new();
        assert!(log.record(QuestEvent::Harvest, "wheat", 3).is_empty());
        let finished = log.record(QuestEvent::Harvest, "wheat", 2);
        assert_eq!(finished.len(), 1);
        assert_eq!(finished[0].id, "q_harvest");
        assert!(log.progress_of("q_harvest").1);
        assert!(log.record(QuestEvent::Harvest, "wheat", 1).is_empty());
    }

    #[test]
    fn semua_resep_memakai_item_dikenal() {
        for recipe in RECIPES {
            assert!(item_def(recipe.output).is_some(), "output tak dikenal: {}", recipe.output);
            for (id, _) in recipe.cost {
                let wallet = matches!(*id, "coins" | "wheat" | "crystal" | "seeds");
                assert!(wallet || item_def(id).is_some(), "biaya tak dikenal: {id}");
            }
        }
    }

    #[test]
    fn hubungan_npc_bertambah_dan_tersimpan() {
        let mut relations = Relations::default();
        assert_eq!(relations.add("mira", 2), 2);
        assert_eq!(relations.add("mira", 1), 3);
        assert_eq!(relations.get("mira"), 3);
        assert_eq!(relations.get("toran"), 0);
    }
}
