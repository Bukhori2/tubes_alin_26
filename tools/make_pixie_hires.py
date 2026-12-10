"""Versi resolusi tinggi referensi pixie agar detail wajah terlihat.

Menghasilkan dua ukuran: 128 px dan 192 px lebar, latar transparan,
palet 32/48 warna. Hasil diimpor ke Aseprite lewat MCP.
"""
from PIL import Image

SRC = r"C:\Users\muham\Downloads\pixie.jpg"
OUT_DIR = r"E:\D\Kuliah\ALIN PR\v-resonance\assets\characters"
VARIANTS = [(256, 64), (384, 96)]

im = Image.open(SRC).convert("RGBA")
w, h = im.size
px = im.load()
bg = (246, 244, 245)
for y in range(h):
    for x in range(w):
        r, g, b, a = px[x, y]
        if abs(r - bg[0]) + abs(g - bg[1]) + abs(b - bg[2]) < 90:
            px[x, y] = (0, 0, 0, 0)

for width, colors in VARIANTS:
    height = round(h * width / w)
    small = im.resize((width, height), Image.Resampling.BOX)
    alpha = small.getchannel("A").point(lambda v: 255 if v >= 100 else 0)
    rgb = small.convert("RGB").quantize(colors=colors, method=Image.Quantize.MEDIANCUT).convert("RGB")
    out = rgb.convert("RGBA")
    out.putalpha(alpha)
    path = rf"{OUT_DIR}\pixie_ref_{width}.png"
    out.save(path)
    print("saved", path, width, height)
