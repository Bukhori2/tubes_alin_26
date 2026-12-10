"""Salin referensi menjadi pixel-art setia mungkin tanpa mengarang detail.

Adaptive threshold (menangani pencahayaan tidak rata) -> median denoise ->
perkecil dengan area averaging agar ketebalan goresan asli terjaga.
Tidak ada thinning, tidak ada penambahan bentuk buatan.
"""
from __future__ import annotations

import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageFilter

SRC = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(r"C:\Users\muham\Downloads\763008361913675972.jpg")
OUT_DIR = Path(__file__).resolve().parents[1] / "assets" / "characters"
OUT_DIR.mkdir(parents=True, exist_ok=True)
INK = (44, 45, 49, 255)


def adaptive_ink(gray: Image.Image, delta: int = 10) -> np.ndarray:
    g = np.asarray(gray).astype(int)
    local = np.asarray(gray.filter(ImageFilter.GaussianBlur(15))).astype(int)
    return g < (local - delta)


def to_rgba(mask: np.ndarray) -> Image.Image:
    rgba = np.zeros((*mask.shape, 4), dtype=np.uint8)
    rgba[mask] = INK
    return Image.fromarray(rgba, "RGBA")


def main() -> None:
    gray = Image.open(SRC).convert("L")

    for delta, suffix in ((10, ""), (25, "_strict")):
        ink = adaptive_ink(gray, delta)
        clean = Image.fromarray((ink * 255).astype(np.uint8)).filter(ImageFilter.MedianFilter(3))
        width = max(1, round(gray.width * 128 / gray.height))
        small = clean.resize((width, 128), Image.Resampling.BOX)
        mask = np.asarray(small) > 48
        out = OUT_DIR / f"hero_copy_128{suffix}.png"
        to_rgba(mask).save(out)
        print(f"{out.name} : {width}x128, {int(mask.sum())} piksel tinta (delta {delta})")

    # Pratinjau ASCII versi halus agar kepadatan goresan bisa diperiksa.
    preview = Image.open(OUT_DIR / "hero_copy_128.png").getchannel("A").resize(
        (48, 64), Image.Resampling.BOX
    )
    p = np.asarray(preview) > 40
    for row in p:
        print("".join("#" if v else "." for v in row))


if __name__ == "__main__":
    main()
