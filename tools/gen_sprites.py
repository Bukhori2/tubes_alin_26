"""Generator sprite pixel-art V-Resonance.

Semua sprite digambar pada kanvas kecil (16x16 / 32x32) dengan palet terbatas,
lalu disimpan sebagai PNG RGBA. Format ini bisa langsung dibuka di Aseprite
untuk dirapikan manual, dan dipakai apa adanya oleh prototipe web (Three.js
dengan NearestFilter agar tetap tajam).
"""
from __future__ import annotations

import json
from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "assets" / "sprites"
OUT.mkdir(parents=True, exist_ok=True)

# Palet V-Resonance (permukaan hangat, kedalaman hangat-misterius)
PALETTE = {
    "grass": "#5a8f4a",
    "grass_dark": "#3f6b35",
    "soil": "#6b4a2f",
    "soil_dark": "#4d3420",
    "skin": "#e8b890",
    "hair": "#4a3328",
    "cloth": "#4a6fa5",
    "cloth_dark": "#33517d",
    "accent": "#f2d16b",
    "boot": "#5a4030",
    "slime": "#7ac74f",
    "slime_light": "#a8e07a",
    "slime_dark": "#4f8c33",
    "eye": "#22301c",
    "wheat": "#d9a94a",
    "wheat_dark": "#8a6a2a",
    "leaf": "#4f8f4a",
    "leaf_dark": "#356b34",
    "trunk": "#7a5230",
    "trunk_dark": "#5a3a20",
    "wood": "#8a6238",
    "roof": "#b4553f",
    "roof_dark": "#8a3a2c",
    "wall": "#e6d3a8",
    "stone": "#8a8f98",
    "stone_dark": "#5f646c",
    "portal": "#8a5fb0",
    "portal_light": "#c79ae8",
    "crystal": "#6fe3d4",
    "crystal_dark": "#3aa89c",
    "potion": "#e0556a",
    "cork": "#c9a15a",
    "glass": "#d8e8ea",
}


def new(size: int) -> tuple[Image.Image, ImageDraw.ImageDraw]:
    img = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    return img, ImageDraw.Draw(img)


def rect(d: ImageDraw.ImageDraw, box, color: str) -> None:
    d.rectangle(box, fill=PALETTE[color])


def save(img: Image.Image, name: str) -> None:
    img.save(OUT / f"{name}.png")


def make_player() -> None:
    for frame, leg_offset in (("idle", 0), ("walk1", 1), ("walk2", -1)):
        img, d = new(16)
        # kepala
        rect(d, (5, 2, 10, 6), "skin")
        rect(d, (5, 2, 10, 3), "hair")
        rect(d, (4, 3, 4, 5), "hair")
        rect(d, (11, 3, 11, 5), "hair")
        d.point((7, 5), fill=PALETTE["eye"])
        d.point((9, 5), fill=PALETTE["eye"])
        # badan
        rect(d, (4, 7, 11, 12), "cloth")
        rect(d, (4, 7, 11, 8), "cloth_dark")
        rect(d, (7, 9, 8, 10), "accent")
        # lengan
        rect(d, (3, 8, 3, 11), "skin")
        rect(d, (12, 8, 12, 11), "skin")
        # kaki
        rect(d, (5 + leg_offset, 12, 7 + leg_offset, 15), "boot")
        rect(d, (9 - leg_offset, 12, 11 - leg_offset, 15), "boot")
        save(img, f"player_{frame}")


def make_slime() -> None:
    for frame, squash in (("idle", 0), ("hop", 2)):
        img, d = new(16)
        y0 = 9 - squash
        d.ellipse((2, y0, 13, 15), fill=PALETTE["slime"])
        d.ellipse((4, y0 - 3, 11, y0 + 4), fill=PALETTE["slime_light"])
        d.ellipse((3, y0 + 2, 12, 14), fill=PALETTE["slime"])
        d.point((6, y0 + 4), fill=PALETTE["eye"])
        d.point((10, y0 + 4), fill=PALETTE["eye"])
        rect(d, (5, 15, 10, 15), "slime_dark")
        save(img, f"slime_{frame}")


def make_wheat() -> None:
    for stage in range(4):
        img, d = new(16)
        base = 13
        if stage == 0:
            rect(d, (7, 11, 8, 13), "leaf")
        elif stage == 1:
            rect(d, (7, 8, 8, 13), "leaf")
            rect(d, (5, 9, 6, 10), "leaf_dark")
        elif stage == 2:
            rect(d, (7, 5, 8, 13), "leaf")
            rect(d, (4, 7, 6, 8), "leaf")
            rect(d, (9, 9, 11, 10), "leaf_dark")
        else:
            rect(d, (7, 3, 8, 13), "wheat_dark")
            rect(d, (5, 3, 10, 7), "wheat")
            rect(d, (6, 2, 9, 3), "wheat_dark")
            rect(d, (4, 9, 6, 10), "leaf")
            rect(d, (9, 8, 11, 9), "leaf")
        d.line((4, base + 1, 11, base + 1), fill=PALETTE["soil_dark"])
        save(img, f"wheat_{stage}")


def make_tree() -> None:
    img, d = new(32)
    rect(d, (14, 20, 18, 31), "trunk")
    rect(d, (14, 20, 15, 31), "trunk_dark")
    d.ellipse((6, 6, 26, 22), fill=PALETTE["leaf_dark"])
    d.ellipse((8, 4, 24, 18), fill=PALETTE["leaf"])
    d.ellipse((10, 6, 18, 13), fill="#6aa85a")
    save(img, "tree")


def make_house() -> None:
    img, d = new(32)
    rect(d, (6, 14, 25, 30), "wall")
    rect(d, (6, 14, 25, 15), "wood")
    # atap
    d.polygon([(3, 14), (16, 4), (29, 14)], fill=PALETTE["roof"])
    d.polygon([(3, 14), (16, 4), (16, 14)], fill=PALETTE["roof_dark"])
    # pintu dan jendela
    rect(d, (13, 21, 18, 30), "wood")
    rect(d, (8, 18, 11, 21), "accent")
    rect(d, (20, 18, 23, 21), "accent")
    save(img, "house")


def make_portal() -> None:
    img, d = new(32)
    rect(d, (4, 12, 8, 30), "stone")
    rect(d, (24, 12, 28, 30), "stone")
    d.arc((4, 6, 28, 26), start=180, end=360, fill=PALETTE["stone"], width=4)
    d.ellipse((9, 10, 23, 28), fill=PALETTE["portal"])
    d.ellipse((12, 13, 20, 25), fill=PALETTE["portal_light"])
    for y in range(14, 25, 3):
        d.line((13, y, 19, y - 2), fill=PALETTE["portal"])
    save(img, "portal")


def make_crystal() -> None:
    img, d = new(8)
    d.polygon([(4, 0), (7, 3), (4, 7), (1, 3)], fill=PALETTE["crystal"])
    d.polygon([(4, 0), (7, 3), (4, 3)], fill=PALETTE["crystal_dark"])
    save(img, "crystal")


def make_potion() -> None:
    img, d = new(8)
    rect(d, (2, 3, 5, 6), "glass")
    rect(d, (2, 4, 5, 6), "potion")
    rect(d, (3, 1, 4, 2), "cork")
    d.point((3, 4), fill="#ffffff")
    save(img, "potion")


def main() -> None:
    make_player()
    make_slime()
    make_wheat()
    make_tree()
    make_house()
    make_portal()
    make_crystal()
    make_potion()
    (OUT / "palette.json").write_text(json.dumps(PALETTE, indent=2), encoding="utf-8")
    print(f"{len(list(OUT.glob('*.png')))} sprite dibuat di {OUT}")


if __name__ == "__main__":
    main()
