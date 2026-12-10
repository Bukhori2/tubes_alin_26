"""Ekstrak Walk.webp menjadi frame pixel-art berpalet bersama.

- Latar abu-abu dihapus lewat flood-fill dari tepi (tidak ada piksel tertinggal).
- Semua frame memakai satu palet bersama agar animasi tidak berkedip.
- Frame diskalakan dan disejajarkan ke garis dasar kaki yang sama.
"""
from collections import deque
from pathlib import Path

from PIL import Image

SRC = r"C:\Users\muham\Downloads\Walk.webp"
OUT = Path(r"E:\D\Kuliah\ALIN PR\v-resonance\assets\characters\frames\walkref")
OUT.mkdir(parents=True, exist_ok=True)

CROP = (96, 72, 432, 473)      # area karakter di kanvas sumber
TARGET_H = 100                # tinggi karakter setelah diskalakan
CANVAS = (96, 112)             # kanvas frame
COLORS = 32
TOLERANCE = 36

im = Image.open(SRC)
frames = []
for i in range(im.n_frames):
    im.seek(i)
    frame = im.convert("RGBA")
    w, h = frame.size
    px = frame.load()
    bg = px[0, 0][:3]

    def close(color, bg=bg):
        return sum(abs(a - b) for a, b in zip(color, bg)) <= TOLERANCE * 3

    mask = bytearray(w * h)
    queue = deque()
    for x in range(w):
        queue.extend([(x, 0), (x, h - 1)])
    for y in range(h):
        queue.extend([(0, y), (w - 1, y)])
    while queue:
        x, y = queue.popleft()
        i2 = y * w + x
        if mask[i2] or not close(px[x, y][:3]):
            continue
        mask[i2] = 1
        for nx, ny in ((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)):
            if 0 <= nx < w and 0 <= ny < h and not mask[ny * w + nx]:
                queue.append((nx, ny))
    for y in range(h):
        for x in range(w):
            if mask[y * w + x]:
                px[x, y] = (0, 0, 0, 0)
    frames.append(frame.crop(CROP))

scale = TARGET_H / (CROP[3] - CROP[1])
tw = round((CROP[2] - CROP[0]) * scale)
small = [f.resize((tw, TARGET_H), Image.Resampling.BOX) for f in frames]

# Palet bersama dari gabungan semua frame.
sheet = Image.new("RGB", (tw * len(small), TARGET_H))
for idx, f in enumerate(small):
    sheet.paste(f.convert("RGB"), (idx * tw, 0))
palette_img = sheet.quantize(colors=COLORS, method=Image.Quantize.MEDIANCUT)

for idx, f in enumerate(small):
    alpha = f.getchannel("A").point(lambda v: 255 if v >= 100 else 0)
    rgb = f.convert("RGB").quantize(palette=palette_img).convert("RGB")
    out = Image.new("RGBA", CANVAS, (0, 0, 0, 0))
    out.alpha_composite(rgb.convert("RGBA"), ((CANVAS[0] - tw) // 2, CANVAS[1] - TARGET_H - 4))
    out.putalpha(Image.new("L", CANVAS, 0))
    composed = Image.new("RGBA", CANVAS, (0, 0, 0, 0))
    tmp = rgb.convert("RGBA")
    tmp.putalpha(alpha)
    composed.alpha_composite(tmp, ((CANVAS[0] - tw) // 2, CANVAS[1] - TARGET_H - 4))
    composed.save(OUT / f"walk_{idx + 1:02d}.png")

print(f"{len(small)} frame disimpan di {OUT} (karakter {tw}x{TARGET_H}, kanvas {CANVAS[0]}x{CANVAS[1]})")
