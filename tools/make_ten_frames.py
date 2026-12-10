"""Bangun 10 frame idle & walk yang lebih halus.

Walk: siklus penuh = 4 pose asli + 4 pose cermin, sehingga kaki bergantian
kanan-kiri seperti berjalan sungguhan. Bintik piksel kecil yang terlepas dari
tubuh dibuang di setiap frame.
"""
import math
from collections import deque
from pathlib import Path

from PIL import Image

FRAMES = Path(r"E:\D\Kuliah\ALIN PR\v-resonance\assets\characters\frames")
OUT = FRAMES / "ten"
OUT.mkdir(parents=True, exist_ok=True)

CANVAS = (64, 108)
MIN_AREA = 20


def shift(img, dx=0, dy=0):
    out = Image.new("RGBA", CANVAS, (0, 0, 0, 0))
    out.alpha_composite(img, (dx, dy))
    return out


def remove_specks(img):
    w, h = img.size
    alpha = img.getchannel("A").point(lambda v: 255 if v > 40 else 0)
    px = alpha.load()
    seen = bytearray(w * h)
    out = img.copy()
    for y in range(h):
        for x in range(w):
            i = y * w + x
            if seen[i] or not px[x, y]:
                continue
            queue = deque([(x, y)])
            seen[i] = 1
            cells = [(x, y)]
            while queue:
                cx, cy = queue.popleft()
                for nx, ny in ((cx + 1, cy), (cx - 1, cy), (cx, cy + 1), (cx, cy - 1)):
                    if 0 <= nx < w and 0 <= ny < h:
                        j = ny * w + nx
                        if not seen[j] and px[nx, ny]:
                            seen[j] = 1
                            queue.append((nx, ny))
                            cells.append((nx, ny))
            if len(cells) < MIN_AREA:
                for cx, cy in cells:
                    out.putpixel((cx, cy), (0, 0, 0, 0))
    return out


idle_base = Image.open(FRAMES / "idle_1.png").convert("RGBA")
walk_poses = [Image.open(FRAMES / f"walk_{i}.png").convert("RGBA") for i in range(1, 5)]

for i in range(10):
    phase = 2 * math.pi * i / 10
    dy = -round(1.0 * (1 - math.cos(phase)))
    dx = round(math.sin(phase) * 0.6)
    remove_specks(shift(idle_base, dx, dy)).save(OUT / f"idle_{i + 1:02d}.png")

# Siklus 8 langkah: 4 pose asli lalu 4 cerminnya (kaki kiri maju).
mirror = lambda img: img.transpose(Image.Transpose.FLIP_LEFT_RIGHT)
keys = [*walk_poses, *(mirror(p) for p in walk_poses)]

for i in range(10):
    key = round(i * len(keys) / 10) % len(keys)
    phase = 2 * math.pi * i / 10
    dy = -1 if math.sin(phase * 2) > 0.3 else 0
    remove_specks(shift(keys[key], 0, dy)).save(OUT / f"walk_{i + 1:02d}.png")

print("10 frame idle & walk (smooth) dibuat di", OUT)
