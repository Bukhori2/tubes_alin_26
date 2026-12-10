"""Versi resolusi tinggi berwarna dari referensi karakter.

- Warna asli dipertahankan (kuantisasi ringan) dengan alpha dari luminance.
- Varian pewarnaan hangat interpretatif (gradien tinta -> emas).
Sumber referensi hampir monokrom, jadi varian hangat adalah interpretasi.
"""
from __future__ import annotations

import sys
from pathlib import Path

import numpy as np
from PIL import Image

SRC = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(r"C:\Users\muham\Downloads\763008361913675972.jpg")
OUT_DIR = Path(__file__).resolve().parents[1] / "assets" / "characters"
OUT_DIR.mkdir(parents=True, exist_ok=True)

# Gradien hangat V-Resonance: tinta gelap -> cokelat -> emas gading.
WARM_STOPS = [
    (0.00, (44, 45, 49)),
    (0.35, (90, 58, 48)),
    (0.60, (138, 98, 56)),
    (0.85, (201, 161, 90)),
    (1.00, (242, 209, 107)),
]


def alpha_from_luminance(gray: Image.Image) -> Image.Image:
    g = np.asarray(gray).astype(float)
    a = np.clip((248 - g) * 255 / (248 - 30), 0, 255).astype(np.uint8)
    return Image.fromarray(a, "L")


def warm_gradient(lum: np.ndarray) -> np.ndarray:
    t = np.clip(lum.astype(float) / 255.0, 0, 1)
    out = np.zeros((*t.shape, 3), dtype=np.uint8)
    for (t0, c0), (t1, c1) in zip(WARM_STOPS, WARM_STOPS[1:]):
        band = (t >= t0) & (t <= t1)
        k = np.zeros_like(t)
        k[band] = (t[band] - t0) / (t1 - t0)
        for ch in range(3):
            out[..., ch] = np.where(band, (c0[ch] + (c1[ch] - c0[ch]) * k).astype(np.uint8), out[..., ch])
    return out


def main() -> None:
    img = Image.open(SRC).convert("RGB")
    lum = img.convert("L")
    alpha_full = alpha_from_luminance(lum)

    for height in (256, 384):
        width = max(1, round(img.width * height / img.height))
        alpha = alpha_full.resize((width, height), Image.Resampling.BOX)

        # A) warna asli
        rgb = img.resize((width, height), Image.Resampling.BOX)
        rgb = rgb.quantize(colors=64, method=Image.Quantize.MEDIANCUT).convert("RGB")
        out = rgb.convert("RGBA")
        out.putalpha(alpha)
        out.save(OUT_DIR / f"hero_color_{height}.png")

        # B) pewarnaan hangat interpretatif
        small_lum = np.asarray(lum.resize((width, height), Image.Resampling.BOX))
        warm = Image.fromarray(warm_gradient(small_lum), "RGB").convert("RGBA")
        warm.putalpha(alpha)
        warm.save(OUT_DIR / f"hero_color_{height}_warm.png")
        print(f"{width}x{height}: hero_color_{height}.png + hero_color_{height}_warm.png")


if __name__ == "__main__":
    main()
