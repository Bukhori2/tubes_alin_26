# V-Resonance

Prototipe web game V-Resonance: pixel-art 2D sebagai billboard di dunia 3D,
menggabungkan kebun (santai) dan dungeon/combat.

## Menjalankan

Butuh server lokal (modul ES tidak bisa dibuka lewat `file://`):

```powershell
cd "E:\D\Kuliah\ALIN PR\v-resonance"
python -m http.server 8000
```

Lalu buka http://localhost:8000 di browser modern.

## Kontrol

| Tombol | Aksi |
| --- | --- |
| WASD / panah | Bergerak |
| Spasi / J | Menyerang |
| E | Menanam / memanen / mulai gelombang kedalaman |
| Q | Minum ramuan |
| Drag mouse | Memutar kamera 3D |
| Scroll | Zoom |

## Struktur

```text
v-resonance/
├── index.html              # HUD + import map Three.js
├── src/
│   ├── main.js             # game loop: kebun, combat, waktu, simpan/muat
│   └── sprites.js          # helper tekstur pixel + billboard
├── assets/sprites/         # sprite PNG hasil generator
├── tools/gen_sprites.py    # generator sprite (Pillow)
├── vendor/                 # Three.js
└── docs/                   # GDD, World Bible, daftar item & crafting
```

## Catatan

- Sprite dibuat dengan palet terbatas dan bisa dibuka di Aseprite
  (`C:\Users\muham\Downloads\aseprite\build\bin\aseprite.exe`) untuk dirapikan.
- Ini prototipe inti; konten penuh mengikuti dokumen di `docs/`.
