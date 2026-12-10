"""Potong pose dari lembar karakter menjadi frame animasi sejajar.

Idle: pose depan + variasi napas (geser 1 px).
Walk: empat pose berjalan.
Semua ditempel ke kanvas seragam dengan alas kaki di garis dasar yang sama.
"""
from pathlib import Path

from PIL import Image

SHEET = Path(r"E:\D\Kuliah\ALIN PR\v-resonance\assets\characters\pixie_fixed_384.png")
OUT = Path(r"E:\D\Kuliah\ALIN PR\v-resonance\assets\characters\frames")
OUT.mkdir(parents=True, exist_ok=True)

CANVAS_W, CANVAS_H = 64, 108
BASELINE = CANVAS_H - 2

# bbox (x, y, w, h) pada pixie_fixed_384.png
IDLE_BASE = (141, 49, 56, 106)
WALK = [
    (139, 171, 53, 99),
    (198, 171, 54, 99),
    (257, 171, 57, 100),
    (320, 171, 54, 99),
]

sheet = Image.open(SHEET).convert("RGBA")


def place(bbox, dy=0):
    x, y, w, h = bbox
    pose = sheet.crop((x, y, x + w, y + h))
    frame = Image.new("RGBA", (CANVAS_W, CANVAS_H), (0, 0, 0, 0))
    px = (CANVAS_W - w) // 2
    py = BASELINE - h - dy
    frame.alpha_composite(pose, (px, py))
    return frame


files = []
files.append(OUT / "idle_1.png")
place(IDLE_BASE).save(files[-1])
files.append(OUT / "idle_2.png")
place(IDLE_BASE, dy=1).save(files[-1])
for i, bbox in enumerate(WALK, 1):
    files.append(OUT / f"walk_{i}.png")
    place(bbox).save(files[-1])

for f in files:
    print(f.name, Image.open(f).size)
