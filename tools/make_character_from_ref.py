"""Ubah gambar referensi karakter menjadi sprite pixel-art.

Mendeteksi dua kasus:
- Lineart / sketsa monokrom: putih dijadikan transparan, garis gelap jadi tinta.
- Gambar berwarna: latar dihapus flood-fill dari tepi, subjek diperkecil dan
  warna dikuantisasi ke palet terbatas.

Hasil PNG siap dikonversi ke .aseprite lewat CLI Aseprite.
"""
from __future__ import annotations

import colorsys
import sys
from collections import Counter, deque
from pathlib import Path

from PIL import Image

SRC = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(r"C:\Users\muham\Downloads\763008361913675972.jpg")
OUT_DIR = Path(__file__).resolve().parents[1] / "assets" / "characters"
OUT_DIR.mkdir(parents=True, exist_ok=True)
TARGET_HEIGHT = 48
COLORS = 16
TOLERANCE = 36
INK = (44, 45, 49)


def mean_saturation(img: Image.Image) -> float:
    sample = img.convert("RGB").resize((64, 64))
    total = 0.0
    count = 0
    for r, g, b in sample.getdata():
        _, s, _ = colorsys.rgb_to_hsv(r / 255, g / 255, b / 255)
        total += s
        count += 1
    return total / count


def process_lineart(img: Image.Image) -> Image.Image:
    gray = img.convert("L")
    # Auto-level: rentang 40..250 dipetakan ke 0..255, lalu diinversi jadi alpha.
    alpha = gray.point(lambda v: max(0, min(255, int((250 - v) * 255 / (250 - 40)))))
    ink = Image.new("RGBA", img.size, (*INK, 255))
    ink.putalpha(alpha)
    bbox = alpha.getbbox()
    if bbox:
        ink = ink.crop(bbox)
    ratio = TARGET_HEIGHT / ink.height
    target_w = max(1, round(ink.width * ratio))
    small = ink.resize((target_w, TARGET_HEIGHT), Image.Resampling.LANCZOS)
    # Posterisasi alpha agar terlihat seperti pixel-art, bukan blur.
    px = small.load()
    for y in range(small.height):
        for x in range(small.width):
            r, g, b, a = px[x, y]
            px[x, y] = (r, g, b, 0 if a < 40 else 255 if a > 140 else 160)
    return small


def close(c1: tuple[int, int, int], c2: tuple[int, int, int], tol: int = TOLERANCE) -> bool:
    return sum(abs(a - b) for a, b in zip(c1, c2)) <= tol * 3


def process_color(img: Image.Image) -> Image.Image:
    w, h = img.size
    px = img.load()
    border = (
        [px[x, 0] for x in range(w)] + [px[x, h - 1] for x in range(w)]
        + [px[0, y] for y in range(h)] + [px[w - 1, y] for y in range(h)]
    )
    bg = Counter(border).most_common(1)[0][0]

    is_bg = bytearray(w * h)
    queue: deque[tuple[int, int]] = deque()
    for x in range(w):
        queue.extend([(x, 0), (x, h - 1)])
    for y in range(h):
        queue.extend([(0, y), (w - 1, y)])
    while queue:
        x, y = queue.popleft()
        index = y * w + x
        if is_bg[index] or not close(px[x, y], bg):
            continue
        is_bg[index] = 1
        for nx, ny in ((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)):
            if 0 <= nx < w and 0 <= ny < h and not is_bg[ny * w + nx]:
                queue.append((nx, ny))

    subject = [i for i in range(w * h) if not is_bg[i]]
    if subject:
        xs = [i % w for i in subject]
        ys = [i // w for i in subject]
        bbox = (min(xs), min(ys), max(xs) + 1, max(ys) + 1)
    else:
        bbox = (0, 0, w, h)

    rgba = img.convert("RGBA")
    data = rgba.load()
    for y in range(h):
        for x in range(w):
            if is_bg[y * w + x]:
                data[x, y] = (0, 0, 0, 0)
    rgba = rgba.crop(bbox)

    ratio = TARGET_HEIGHT / rgba.height
    target_w = max(1, round(rgba.width * ratio))
    small = rgba.resize((target_w, TARGET_HEIGHT), Image.Resampling.BOX)
    alpha = small.getchannel("A")
    rgb = small.convert("RGB").quantize(colors=COLORS, method=Image.Quantize.MEDIANCUT).convert("RGB")
    result = rgb.convert("RGBA")
    result.putalpha(alpha)
    return result


def main() -> None:
    img = Image.open(SRC).convert("RGB")
    saturation = mean_saturation(img)
    mode = "lineart" if saturation < 0.12 else "warna"
    result = process_lineart(img) if mode == "lineart" else process_color(img)
    out_png = OUT_DIR / "hero_reference_pixel.png"
    result.save(out_png)
    print(f"Sumber    : {SRC} ({img.width}x{img.height})")
    print(f"Mode      : {mode} (saturasi rata-rata {saturation:.3f})")
    print(f"Hasil     : {out_png} ({result.width}x{result.height})")


if __name__ == "__main__":
    main()
