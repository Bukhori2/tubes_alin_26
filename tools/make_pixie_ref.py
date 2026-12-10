"""Potong referensi pixie ke ukuran kecil agar bisa dibaca sebagai teks."""
from PIL import Image

SRC = r"C:\Users\muham\Downloads\pixie.jpg"
OUT = r"E:\D\Kuliah\ALIN PR\v-resonance\assets\characters\pixie_ref_48.png"
TARGET_WIDTH = 48
COLORS = 10

im = Image.open(SRC).convert("RGBA")
w, h = im.size
px = im.load()
bg = (246, 244, 245)
for y in range(h):
    for x in range(w):
        r, g, b, a = px[x, y]
        if abs(r - bg[0]) + abs(g - bg[1]) + abs(b - bg[2]) < 90:
            px[x, y] = (0, 0, 0, 0)

th = round(h * TARGET_WIDTH / w)
small = im.resize((TARGET_WIDTH, th), Image.Resampling.BOX)
alpha = small.getchannel("A").point(lambda v: 255 if v >= 128 else 0)
rgb = small.convert("RGB").quantize(colors=COLORS, method=Image.Quantize.MEDIANCUT).convert("RGB")
out = rgb.convert("RGBA")
out.putalpha(alpha)
out.save(OUT)
print("saved", OUT, TARGET_WIDTH, th)
