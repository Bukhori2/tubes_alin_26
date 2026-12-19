# Panduan Modifikasi Sprite V-Resonance

Dokumen ini menjelaskan cara mengganti atau menambah sprite di V-Resonance,
baik sprite dunia biasa maupun karakter LPC.

## 1. Arsitektur aset singkat

- Semua sprite yang dipakai engine ada di `assets/sprites/`.
- PNG **ditanam ke binary WASM saat kompilasi** lewat macro `png_asset!` di
  `game_wasm/src/assets.rs` (`include_bytes!(concat!("../../assets/sprites/", ...))`).
  Artinya: setelah mengganti PNG, kamu **wajib build ulang** paket WASM:
  ```bash
  cd game_wasm
  cargo test
  wasm-pack build --target web --out-dir ../public/pkg
  ```
- Server (`cargo run` di `server/`) menyajikan `public/` dan `assets/`. File
  sprite di `assets/sprites/` juga dipakai HUD/frontend lewat URL
  `/assets/sprites/<nama>.png`.
- Format yang diterima `Sprite::from_png`: **PNG RGBA 8-bit** (transparansi
  memakai alpha, bukan indexed palette). PNG non-RGBA8 akan ditolak dengan pesan
  `butuh PNG RGBA8`.
- Setelah build, refresh browser dengan hard reload (Ctrl+Shift+R) agar WASM
  baru tidak tertahan cache.

## 2. Mengetahui sprite mana yang dipakai

| Jenis | Contoh field di `Assets` | Sumber PNG | Dirender sebagai |
| --- | --- | --- | --- |
| Karakter humanoid | `player`, `npcs[4]` | `assets/sprites/lpc/<nama>_<idle/walk>.png` | `LpcSheet`, frame 64×64, 4 arah |
| Sprite tunggal objek | `house`, `tree`, `portal`, `crystal` | `assets/sprites/<nama>.png` | `SpriteStack` (stacking) |
| Animasi strip 4 kolom | `windmill`, `hen`, `forge`, `depth_life` | `assets/sprites/<nama>.png` | `Animation::from_strip` |
| Monster/cahaya kedalaman | `monsters[5][4]` | `assets/sprites/beast_<depth>_<role>.png` | strip 4 frame |
| Tanaman 4 tahap | `herb[4]`, `tuber[4]`, `wheat[4]` | `assets/sprites/herb_0.png` ... | sprite per tahap |
| UI/HUD | `hud.js`, `index.html` | `assets/sprites/ui_*.png` | `<img>` HTML |

Referensi lengkap field dan nama file ada di `game_wasm/src/assets.rs`.

## 3. Mengganti sprite biasa (non-LPC)

1. Siapkan PNG RGBA 8-bit dengan **nama file yang sama** (misalnya
   `assets/sprites/tree.png`).
2. Jaga ukuran agar proporsi dan posisi pivot tetap cocok. Pivot selalu di
   tengah sprite; `base_y` adalah dasar sprite dan lapisan stacking digeser ke
   atas.
3. Untuk sprite yang dianimasikan sebagai strip, PNG harus punya **4 kolom
   sama lebar** (mis. 4 frame berturut-turut horizontal). `Animation::from_strip`
   memotong `w / 4` untuk tiap frame.
4. Untuk sprite yang dirender `SpriteStack`, jumlah lapisan, jarak antar-lapis,
   dan skala diatur di `game_wasm/src/scene.rs` (konstanta `layers`, `spacing`,
   `scale`, `base_shade` pada tiap `SpriteStack { ... }`).
5. Jalankan:
   ```bash
   cd game_wasm && cargo test
   wasm-pack build --target web --out-dir ../public/pkg
   ```
6. Jika menambah sprite baru, tambahkan field di `struct Assets`, isi dengan
   `png_asset!("nama.png")`, lalu pakai di `scene.rs`. Jika menghapus sprite
   lama, hapus juga field/konstantanya agar tidak ada aset yang tertanam sia-sia.

### Palet dan Aseprite

- Sprite lama dibuat oleh `tools/gen_sprites.py` (Pillow, kanvas 16×16/32×32,
  palet di `assets/sprites/palette.json`).
- Kamu bisa mengedit PNG langsung di Aseprite/GIMP/Photoshop, atau mengubah
  generator Python lalu jalankan:
  ```bash
  python3 tools/gen_sprites.py
  ```
  (jalankan dari root repo; hasilnya menimpa `assets/sprites/*.png`).

## 4. Mengganti / menambah karakter LPC

Karakter humanoid memakai layout **Universal LPC Spritesheet**:

- Frame 64×64.
- Sheet `idle`: 2 kolom × 4 baris (`128×256`).
- Sheet `walk`: 9 kolom × 4 baris (`576×256`).
- Baris = arah: `0 up`, `1 left`, `2 down`, `3 right`.
- Siklus animasi di engine: walk memakai kolom `1..8` pada 8 FPS; idle memakai
  siklus `[0, 0, 1]`.

### Mengubah resep karakter

Semua karakter dibentuk oleh `tools/build_lpc_characters.py` dari layer PNG
generator LPC (body, head, hair, baju, celana, sepatu, cape). Resep ada di
`CHARACTERS` pada script tersebut. Contoh satu layer:

```python
Layer("torso/clothes/longsleeve/longsleeves/male", 35, "cloth", "blue")
```

- Argumen 1: path layer relatif ke `spritesheets/` di repo generator.
- Argumen 2: `zPos` (urutan komposisi; makin besar makin depan).
- Argumen 3: material palet (`body`, `hair`, `cloth`, `metal`) atau `None`.
- Argumen 4: nama palet tujuan (mis. `light`, `amber`, `chestnut`,
  `light_brown`, `blue`, `tan`, `steel`, `iron`, `purple`, `black`).

Untuk menambah karakter baru:

1. Tambahkan entri di `CHARACTERS` (mis. `"pedagang": [...]`).
2. Jalankan script untuk membangun ulang sheet ke `assets/sprites/lpc/`.
   Cara paling praktis memakai clone repo generator:
   ```bash
   # sekali saja (sparse checkout, hanya folder yang dibutuhkan)
   git clone --depth 1 --filter=blob:none --sparse \
     https://github.com/LiberatedPixelCup/Universal-LPC-Spritesheet-Character-Generator.git /tmp/ulpc
   cd /tmp/ulpc
   git sparse-checkout set --no-cone sheet_definitions palette_definitions \
     spritesheets/body spritesheets/head spritesheets/hair spritesheets/torso \
     spritesheets/legs spritesheets/feet spritesheets/cape spritesheets/shadow

   # kembali ke root repo V-Resonance
   python3 tools/build_lpc_characters.py --lpc-repo /tmp/ulpc
   ```
   Tanpa `--lpc-repo`, script mengunduh file layer/palet yang diperlukan dari
   GitHub ke `.lpc-cache/` (sudah di-ignore git).
3. Daftarkan sheet baru di `game_wasm/src/assets.rs`:
   ```rust
   npcs: [ LpcSheet::new(
       png_asset!("lpc/mira_idle.png"),
       png_asset!("lpc/mira_walk.png"),
   ), ... ]
   ```
   lalu pakai di `scene.rs` (lihat `CharacterDraw` dan `place_character`).
4. Atur skala visual di `scene.rs`:
   - Pemain: `scale: 0.46` (konten sprite LPC ±49 px → ±22 px di layar).
   - NPC utama: `scale: 0.41`; NPC dekoratif: 0.34–0.37.
   Ubah angka ini bila sprite baru terlihat terlalu besar/kecil.
5. Build ulang WASM seperti di bagian 1.

### Tentang palet dan lisensi

- Palet warna diambil dari `palette_definitions/<material>/<material>_ulpc.json`
  di repo generator. Script me-recolor pixel yang warna RGB-nya cocok persis
  dengan palet default material (`body` = `light`, `hair` = `orange`,
  `cloth` = `white`, `metal` = `steel`).
- Lisensi aset LPC bervariasi (OGA-BY 3.0, CC-BY-SA 3.0/4.0, GPL 3.0, CC0).
  **Wajib mencantumkan atribusi**; script menulis daftar kredit ke
  `assets/sprites/lpc/CREDITS.md`. Jika menambah/mengganti layer, jalankan
  ulang script dan pastikan CREDITS.md tetap lengkap.

## 5. Resolusi dinamis dan viewport

- Canvas game sekarang menutup penuh viewport (tanpa border/letterbox).
- `fitCanvas()` di `public/index.html` menghitung resolusi internal dari rasio
  jendela: sisi pendek 180 px, sisi panjang mengikuti rasio (dibatasi 720 px),
  lalu memanggil `engine.resize(width, height)`.
- Di Rust, `Camera` membawa `view_w`/`view_h` dan `scene::render` memakai
  `canvas.w`/`canvas.h`, jadi dunia dan HUD mengikuti ukuran viewport.
- Renderer opsional Godot Web tetap memakai buffer 320×180 (canvas di-stretch
  penuh oleh CSS).

## 6. Checklist setelah modifikasi

```bash
# 1. (opsional) bangun ulang aset LPC
python3 tools/build_lpc_characters.py --lpc-repo /tmp/ulpc

# 2. tes engine
cd game_wasm
cargo test

# 3. build paket WASM ke public/pkg
wasm-pack build --target web --out-dir ../public/pkg

# 4. jalankan game
cd ../server
cargo run
# buka http://localhost:3000
```

## 7. Troubleshooting

- **Error `butuh PNG RGBA8`**: ekspor ulang PNG sebagai RGBA 8-bit.
- **Sprite tidak berubah setelah edit**: build WASM belum dijalankan, atau cache
  browser. Hard reload.
- **Karakter LPC tampak besar/kecil/tergeser**: sesuaikan `scale` di
  `scene.rs`; posisi dasar mengikuti tepi bawah frame 64×64.
- **Karakter menghadap arah salah**: arah dihitung dari `journal.facing`
  (atau kecepatan NPC) lalu diputar oleh `cam.yaw` di `screen_direction`.
  Pastikan baris sheet memang `up, left, down, right`.
- **Animasi karakter tidak jalan**: pastikan `LpcSheet::walk/idle` menerima
  `Direction` yang benar dan time step (`world.elapsed * 8.0`) mengalir saat
  update game.
- **Warna hasil recolor salah/berbau**: pastikan `material` dan `palette` pada
  `Layer` sesuai definisi layer; pixel yang tidak cocok palet default tidak
  akan berubah.
