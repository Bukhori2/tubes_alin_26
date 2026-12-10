"""Konversi pixie.jpg tanpa lubang di dalam karakter.

Latar dihapus HANYA dari area yang terhubung ke tepi gambar (flood fill),
jadi piksel terang di dalam karakter (wajah, mata, pakaian) tetap utuh.
Mendukung latar kotak-kotak (checker) dengan dua warna dominan di tepi.
"""
from collections import Counter, deque

from PIL import Image

SRC = r"C:\Users\muham\Downloads\pixie.jpg"
OUT_DIR = r"E:\D\Kuliah\ALIN PR\v-resonance\assets\characters"
VARIANTS = [(256, 64), (384, 96)]
TOLERANCE = 40

im = Image.open(SRC).convert("RGBA")
w, h = im.size
px = im.load()

border = (
    [px[x, 0][:3] for x in range(w)] + [px[x, h - 1][:3] for x in range(w)]
    + [px[0, y][:3] for y in range(h)] + [px[w - 1, y][:3] for y in range(h)]
)
bg_colors = [c for c, _ in Counter(border).most_common(2)]


def is_bg(color):
    return any(sum(abs(a - b) for a, b in zip(color, bg)) <= TOLERANCE * 3 for bg in bg_colors)


is_bg_mask = bytearray(w * h)
queue = deque()
for x in range(w):
    queue.append((x, 0))
    queue.append((x, h - 1))
for y in range(h):
    queue.append((0, y))
    queue.append((w - 1, y))
while queue:
    x, y = queue.popleft()
    i = y * w + x
    if is_bg_mask[i] or not is_bg(px[x, y][:3]):
        continue
    is_bg_mask[i] = 1
    for nx, ny in ((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)):
        if 0 <= nx < w and 0 <= ny < h and not is_bg_mask[ny * w + nx]:
            queue.append((nx, ny))

removed = sum(is_bg_mask)
for y in range(h):
    for x in range(w):
        if is_bg_mask[y * w + x]:
            px[x, y] = (0, 0, 0, 0)

print(f"latar terdeteksi {bg_colors}, {removed} piksel dihapus ({removed / (w * h):.1%})")

for width, colors in VARIANTS:
    height = round(h * width / w)
    small = im.resize((width, height), Image.Resampling.BOX)
    alpha = small.getchannel("A")
    rgb = small.convert("RGB").quantize(colors=colors, method=Image.Quantize.MEDIANCUT).convert("RGB")
    out = rgb.convert("RGBA")
    out.putalpha(alpha)
    path = rf"{OUT_DIR}\pixie_fixed_{width}.png"
    out.save(path)
    print("saved", path, width, height)
