"""Ekstrak lineart pixel-art tajam dari sketsa monokrom.

Alur: Otsu threshold -> median denoise -> perkecil ke tinggi target ->
Zhang-Suen thinning (garis 1 piksel) -> PNG tinta hitam transparan.
"""
from __future__ import annotations

import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageFilter

SRC = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(r"C:\Users\muham\Downloads\763008361913675972.jpg")
OUT_DIR = Path(__file__).resolve().parents[1] / "assets" / "characters"
OUT_DIR.mkdir(parents=True, exist_ok=True)
TARGET_HEIGHT = 64


def otsu(gray: np.ndarray) -> int:
    hist = np.bincount(gray.ravel(), minlength=256).astype(float)
    total = hist.sum()
    cum = np.cumsum(hist)
    cum_mean = np.cumsum(hist * np.arange(256))
    mean = cum_mean[-1]
    weight_bg = cum / total
    weight_fg = 1 - weight_bg
    with np.errstate(divide="ignore", invalid="ignore"):
        between = (mean * weight_bg - cum_mean) ** 2 / (weight_bg * weight_fg)
    between[np.isnan(between)] = 0
    return int(np.argmax(between))


def zhang_suen(ink: np.ndarray) -> np.ndarray:
    img = ink.copy()
    changed = True
    while changed:
        changed = False
        for step in (0, 1):
            p = np.pad(img, 1)
            P2, P3, P4 = p[:-2, 1:-1], p[:-2, 2:], p[1:-1, 2:]
            P5, P6, P7 = p[2:, 2:], p[2:, 1:-1], p[2:, :-2]
            P8, P9 = p[1:-1, :-2], p[:-2, :-2]
            B = (P2.astype(int) + P3 + P4 + P5 + P6 + P7 + P8 + P9)
            seq = [P2, P3, P4, P5, P6, P7, P8, P9, P2]
            A = np.zeros_like(B)
            for i in range(8):
                A += (~seq[i] & seq[i + 1]).astype(int)
            if step == 0:
                cond = ~(P2 & P4 & P6) & ~(P4 & P6 & P8)
            else:
                cond = ~(P2 & P4 & P8) & ~(P2 & P6 & P8)
            remove = img & (B >= 2) & (B <= 6) & (A == 1) & cond
            if remove.any():
                img &= ~remove
                changed = True
    return img


def main() -> None:
    img = Image.open(SRC).convert("L")
    gray = np.asarray(img)
    threshold = otsu(gray)
    ink = gray < threshold

    # Buang noise kecil sebelum diperkecil.
    cleaned = Image.fromarray((ink * 255).astype(np.uint8)).filter(ImageFilter.MedianFilter(3))
    ink_img = cleaned.resize(
        (max(1, round(img.width * TARGET_HEIGHT / img.height)), TARGET_HEIGHT),
        Image.Resampling.BOX,
    )
    ink = np.asarray(ink_img) > 96
    ink = zhang_suen(ink)

    rgba = np.zeros((*ink.shape, 4), dtype=np.uint8)
    rgba[ink] = (44, 45, 49, 255)
    out = Image.fromarray(rgba, "RGBA")
    out_path = OUT_DIR / "hero_lineart_clean.png"
    out.save(out_path)
    print(f"Threshold Otsu : {threshold}")
    print(f"Hasil lineart  : {out_path} ({out.width}x{out.height}, {int(ink.sum())} piksel tinta)")


if __name__ == "__main__":
    main()
