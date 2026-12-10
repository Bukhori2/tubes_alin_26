# V-Resonance
## Game Design Document (GDD)

**Versi:** 1.0 (draft)
**Genre:** Action dungeon crawler + farming/life sim
**Platform target:** Web browser (desktop & mobile) dengan HTML5/WebGL; build PC opsional
**Mode:** Single-player, co-op 2-4 pemain
**Rating target:** E10+ / 7+

---

## 1. Ringkasan Eksekutif

V-Resonance adalah game yang menggabungkan keseruan bertarung dan loot dari action dungeon crawler dengan ketenangan mengelola kebun, desa, dan hubungan sosial ala farming sim.

Pemain mewarisi sebuah kebun terbengkalai di atas jaringan gua kuno yang penuh monster dan harta. Siang hari mereka merawat kebun dan desa; malam hari mereka turun ke kedalaman untuk berburu loot dan bahan langka. Kedua sisi saling menyuapi: hasil dungeon mempercepat kerja kebun, dan hasil kebun mendukung petualangan.

**Tagline:** *"Tanam benihmu. Turun ke kedalaman. Kembali sebelum fajar."*

---

## 2. Pilar Desain

1. **Ritme siang-malam yang bermakna** - setiap waktu harus terasa berharga dan pilihan pemain benar-benar berpengaruh.
2. **Dua sisi, satu ekonomi** - farming dan combat bukan dua game terpisah, tapi satu lingkaran produksi.
3. **Loot yang membangun rumahmu** - setiap barang berharga punya kegunaan di luar dungeon.
4. **Dunia yang hidup dan hangat** - NPC, desa, dan musim membuat pemain betah.
5. **Mudah dimainkan, dalam kalau mau** - bisa santai, tapi punya kedalaman untuk yang mengejar.

---

## 3. Target Audiens

- Penggemar Stardew Valley, Animal Crossing, My Time at Portia (sisi santai).
- Penggemar Minecraft Dungeons, Hades, Diablo ringan (sisi action).
- Pemain muda sampai dewasa, cocok untuk dimainkan bersama keluarga/co-op.

---

## 4. Core Loop

### Loop harian (10-20 menit)
1. Bangun di pondok.
2. Cek kebun, panen, siram, tanam.
3. Urus ternak & kerajinan.
4. Bicara/selesaikan quest desa.
5. Pilih: lanjut berkebun, berdagang, atau masuk dungeon.
6. Jelajahi dungeon, lawan musuh, ambil loot.
7. Pulang, olah loot (crafting/enchanting).
8. Tidur, simpan progres, hari berikutnya.

### Loop menengah (mingguan musiman)
- Naikkan level alat & gear.
- Buka kedalaman dungeon baru.
- Upgrade rumah/base.
- Bangun relasi NPC dan buka resep/event.

### Loop panjang (satu tahun in-game)
- Selesaikan cerita utama.
- Kumpulkan set legendaris.
- Capai "master farm" / "penjelajah terdalam".
- Nikahkan NPC atau capai ending tertentu.

---

## 5. Sistem Utama

### 5.1 Waktu & Energi
- Satu hari in-game = 15 menit real-time (bisa dikonfigurasi).
- Jam: 06.00 bangun, 02.00 paksa tidur.
- **Energi** dipakai untuk kerja berat (menebang, menambang, bertarung).
- **Stamina combat** terpisah untuk dash/roll/skill.
- Makanan memulihkan energi; potion memulihkan HP.

### 5.2 Pertanian
- **Jenis tanah:** tanah biasa, tanah subur (dari pupuk dungeon), tanah sihir.
- **Tanaman:**
  - Pangan: wortel, gandum, labu, jagung (jual + bahan masak).
  - Herbal: daun buff, akar regen, bunga enchant.
  - **Tanaman sihir:** tumbuh dari seed hasil dungeon, menghasilkan kristal/material.
- **Sistem kualitas:** normal, silver, gold, star (dipengaruhi pupuk, musim, alat).
- **Penyiraman:** manual atau sprinkler (di-craft dari loot).
- **Cuaca:** hujan otomatis menyiram; badai bisa merusak tanaman tanpa pelindung.

### 5.3 Ternak & Makhluk
- Hewan biasa: ayam, sapi, kambing (telur, susu, wol).
- **Makhluk dungeon jinak:** slime (jelly), golem kecil (bijih), phoenix (bara api untuk enchant).
- Kandang bisa di-upgrade dengan material dungeon.

### 5.4 Dungeon
- **Struktur:** gua berlapis (*floor*), tiap lapisan 3-7 ruangan + boss/elit.
- **Generasi prosedural** dengan "tema" per kedalaman (akar, kristal, lava, es, bayangan).
- **Bioma kedalaman:** Root Hollow (1-10), Crystal Depths (11-25), Ember Vault (26-40), Frost Crypt (41-55), Shadow Below (56+).
- **Elemen acak:** ruangan harta, ruangan jebakan, altar, ruang istirahat, event NPC hilang.
- **Checkpoint:** lift/portal tiap 5 lapisan.
- **Death:** kehilangan sebagian loot (bukan permanen), footprint di dunia tidak hilang.

### 5.5 Combat
- **Kelas senjata:** pedang cepat, kapak berat, palu area, busur jarak jauh, tongkat sihir.
- **Kemampuan:** dash/roll (i-frame), satu skill senjata, satu skill artefak.
- **Arketipe musuh:** melee, ranged, caster, elite shield, summoner, boss.
- **Element:** api, es, listrik, racun, suci - dengan kelemahan/kelebihan.
- **Status effect:** burn, freeze, stun, poison, shield, haste.
- **Dificulty scaling:** jumlah pemain, kedalaman, dan minggu in-game.

### 5.6 Loot & Itemisasi
- **Rarity:** Common, Uncommon, Rare, Epic, Legendary.
- **Stats:** damage, defense, kecepatan, crit, elemental, utilitas.
- **Enchantment:** maksimal 2-3 slot, dengan level.
- **Set bonus:** 2/4 potong memberi efek khusus.
- **Loot tables:** bergantung kedalaman, boss, keberuntungan, dan luck buff.

### 5.7 Crafting & Upgrading
- **Stasiun:** meja crafting, tungku (forge), meja enchant, dapur, altar.
- **Forge:** menaikkan level gear dengan bijih + kristal.
- **Enchant:** menggabungkan dua enchant atau menambahkan acak.
- **Memasak:** resep memberi buff sementara untuk dungeon.
- **Kerajinan lain:** sprinkler, alat tingkat lanjut, dekorasi.

### 5.8 Desa & NPC
- **Populasi awal:** 8 NPC, tumbuh sampai 14.
- **Hubungan:** 0-10 hati, event per level, hadiah ulang tahun.
- **Peran NPC:** pedagang, pandai besi, penyihir, tabib, kapten penjaga, anak misterius dari dungeon.
- **Quest garis & sampingan:** sebagian membuka resep atau kedalaman baru.
- **Pernikahan (opsional):** NPC tertentu bisa dinikahi, memberi bonus pasif.
- **Reputasi desa:** memengaruhi harga dan akses.

### 5.9 Rumah & Base
- **Tingkat rumah:** Pondok -> Rumah -> Manor -> Estate.
- **Upgrade:** dapur, workshop, kandang, portal dungeon pribadi, gudang, kebun atap.
- **Dekorasi:** furnitur & tema, opsional butuh crafting.
- **Portal pribadi:** masuk dungeon tanpa harus jalan ke pintu gua.

### 5.10 Progresi
- **Skill tree karakter:** Perebut (combat), Petani (kebun), Penjelajah (dungeon), Sosial (desa).
- **Level karakter:** XP dari combat & aktivitas.
- **Tool tiers:** kayu -> batu -> tembaga -> besi -> emas -> kristal -> mitos.
- **Mastery dungeon:** streak tanpa mati memberi bonus loot.

---

## 6. Ekonomi & Keseimbangan

### Sumber uang
- Menjual hasil kebun & ternak.
- Menjual loot dungeon yang tidak dipakai.
- Hadiah quest dan festival.
- Kontrak borongan (order board) dengan batas waktu.

### Pengeluaran
- Bibit, pakan, upgrade alat.
- Upgrade rumah & kandang.
- Crafting/enchanting.
- Hadiah NPC, perbaikan gear.
- Tiket masuk area dungeon khusus.

### Prinsip keseimbangan
- Tidak ada sumber uang tak terbatas tanpa effort (anti exploit).
- Harga jual menurun bila terlalu banyak menjual jenis yang sama (opsional, untuk menjaga variasi).
- Harga dungeon loot stabil tapi dibatasi slot inventaris.

### Komposisi 50/50
- Waktu pemain dirancang seimbang: ~50% aktivitas santai (kebun, desa, crafting) dan ~50% combat/eksplorasi dungeon.
- Kedua sisi sama kuat: masing-masing punya progresi, konten, dan hadiah sendiri - tidak ada yang sekadar "pendukung".
- Mode **Santai** dan **Petualang** menggeser rasio ini (misal 70/30 atau 30/70) tanpa mengubah konten.
- Setiap sesi idealnya menyentuh kedua sisi: misi harian mendorong pemain bertani sekaligus bertarung.

---

## 7. Struktur Konten

| Elemen | MVP | Versi 1.0 |
|---|---|---|
| Kedalaman dungeon | 2 tema | 5 tema, 60+ lapisan |
| Tanaman | 8 | 30+ |
| Hewan | 3 | 8 + 5 makhluk |
| Senjata | 6 | 60+ |
| Armor | 3 | 30+ |
| Enchantment | 10 | 50+ |
| Boss | 1 | 6 + 1 final |
| NPC | 5 | 14 |
| Quest cerita | 5 | 40+ |
| Resep masak | 5 | 40+ |

---

## 8. Cerita & Latar

**Latar:** Desa Hollowmere di tepi hutan tua. Di bawah kebun tua keluarga pemain terdapat gerbang kuno menuju "The Hollow".

**Premis:** Kakek pemain menghilang misterius 20 tahun lalu. Warisan yang ditinggalkan: kebun, surat, dan kunci gua. Pemain menemukan rahasia di balik kedalaman dan trah penjaga.

**Struktur naratif:** Prolog -> Babak 1 (bertahan) -> Babak 2 (menyelidiki) -> Babak 3 (menghadapi "Rootwarden") -> Ending (2 variasi berdasarkan pilihan).

**Tema:** warisan keluarga, keseimbangan alam dan kegelapan, komunitas.

---

## 9. Seni & Audio

### Visual
- **Gaya:** sprite pixel-art 2D (billboard) ditempatkan di dunia 3D - kamera bisa diputar, di-zoom, dan dimiringkan, tapi karakter, tanaman, dan musuh tetap sprite 2D yang selalu menghadap kamera.
- **Dunia 3D:** terrain low-poly/voxel, air, pencahayaan dinamis, bayangan, dan kedalaman ruangan gua memberi sensasi ruang 3D.
- **Palet kebun:** hijau hangat, kuning matahari, cokelat kayu.
- **Palet dungeon:** ungu-kebiruan, bara oranye, kristal cyan.
- **Transisi:** langit berubah saat sore, lentera menyala, aura dungeon makin kuat.
- **Performa web:** sprite atlas, texture packing, LOD untuk dungeon jauh, target 60 fps di browser modern.

### Audio
- Musik adaptif: tema kebun ringan (akustik, ukulele, flute), tema dungeon gelap (string, perkusi).
- SFX: panen, air, ayam, langkah, serangan dengan "juice".
- Voice: bukan full voice acting, tapi bleep/expresi pendek.

---

## 10. UI/UX

- **HUD:** jam, hari, tanggal, energi, HP, stamina, hotbar (5 slot), minimap.
- **Menu:** inventaris grid, status kebun, quest log, peta, relasi NPC, skill tree, codex.
- **Kontrol:** keyboard+mouse, gamepad penuh.
- **Aksesibilitas:** skala UI, mode warna-cerek, remap tombol, difficulty dynamic, mode santai (tanpa kehilangan loot saat mati).

---

## 11. Co-op

- Drop-in/drop-out, 2-4 pemain.
- Satu "host dunia"; progres dibagi bersama.
- Peran bebas: semua bisa bertani dan bertarung.
- Item dibagi dengan aturan *loot instancing* (tiap pemain dapat loot sendiri dari boss).
- Mini-game festival bisa dimainkan bersama.

---

## 12. Peta Pengembangan

1. **Prototipe (2-3 bulan):** grid kebun, satu dungeon, combat dasar, loot.
2. **MVP (6 bulan):** loop harian lengkap, 5 NPC, 2 tema dungeon, save system.
3. **Vertical slice (8 bulan):** polish, 1 boss, cerita babak 1, UI final sebagian.
4. **Beta tertutup (12 bulan):** keseimbangan ekonomi, co-op.
5. **Rilis 1.0 (15-18 bulan):** konten penuh, dukungan bahasa (ID, EN, JP, dll).

---

## 13. Teknologi (rekomendasi)

- **Target web:** HTML5 + WebAssembly, aset sprite dimuat dari folder statis.
- **Engine/stack:** Rust dikompilasi ke WebAssembly (`wasm-bindgen`/`wasm-pack`) untuk seluruh logika game dan render sprite stacking ke framebuffer; frontend tipis HTML/Canvas untuk menampilkan frame, HUD, dan input.
- **Arsitektur:** data-driven (JSON) untuk item, tanaman, resep, dan musuh; state simpanan diserialisasi JSON dari engine.
- **Generasi dungeon:** seeded random, room templates + connective corridors.
- **Save:** server Axum + SQLite (akun dengan hash Argon2id, simpanan JSON berversi); localStorage sebagai cadangan opsional.
- **Mod support (opsional):** expose data pak (item/tanaman/resep) untuk komunitas.

---

## 14. Risiko & Mitigasi

| Risiko | Mitigasi |
|---|---|
| Dua genre terasa terpisah | Ekonomi silang wajib; loot punya kegunaan farming, hasil kebun dipakai dungeon |
| Content bloat | MVP kecil dulu, fokus kualitas loop |
| Keseimbangan ekonomi | Playtest rutin, dataran angka, tuning musiman |
| Scope creep co-op | Co-op setelah single-player stabil |
| Burnout pemain | Difficulty modes, konten musiman, variasi event |

---

## 15. Metrik Keberhasilan (internal)

- Waktu sesi rata-rata 45-90 menit.
- Retensi D7 dan D30 sehat.
- Pemain menyentuh kedua sisi (kebun & dungeon) dalam satu sesi.
- Skor kepuasan co-op tinggi.

---

## 16. Lampiran: Contoh Ringkas Satu Hari Bermain

> Pagi: memanen 6 labu dan memberi makan ayam. Bicara dengan Mira sang pandai besi, yang meminta 3 bijih kristal. Siang: menanam bibit herbal hasil dungeon. Sore: masuk gua bersama satu teman co-op, menyapu Crystal Depths, mendapat kapak Epic dan 2 kristal. Malam: mem-back ke forge, menaikkan kapak, memberi bijih ke Mira, menerima resep barunya. Tidur dengan energi tersisa, siap untuk labu berikutnya.

---

*Dokumen ini adalah draf hidup. Bagian bisa dipangkas atau diperluas sesuai arahan kreatif.*
