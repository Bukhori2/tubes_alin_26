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


def make_meadow() -> None:
    import random
    rng = random.Random(42)
    img, d = new(96)
    d.rectangle((0, 0, 95, 95), fill="#749763")
    for _ in range(85):
        x, y = rng.randrange(96), rng.randrange(96)
        w, h = rng.randrange(4, 17), rng.randrange(2, 7)
        # Wrap patches on both axes for a seamless ground texture.
        for dx in (0, -96):
            for dy in (0, -96):
                d.ellipse((x+dx,y+dy,x+dx+w,y+dy+h), fill="#799b66")
    for _ in range(100):
        x, y = rng.randrange(1,93), rng.randrange(2,94)
        d.line((x,y-1,x+1,y), fill="#65895e")
        d.point((x+2,y-1), fill="#97ad75")
    for x,y in [(18,24),(22,27),(16,29),(66,71),(70,73)]:
        d.line((x,y,x,y+2), fill="#537e59")
        d.line((x-1,y,x+1,y), fill="#e8cb93")
        d.point((x,y-1), fill="#ffdfac")
    save(img, "meadow")


def make_tree() -> None:
    img, d = new(32)
    # Gnarled roots and overlapping leaf clusters lit from the upper left.
    d.polygon([(13,18),(18,17),(18,26),(21,30),(16,29),(12,31),(13,26)], fill="#584446")
    d.line([(14,26),(15,21),(10,17)], fill="#ae8056", width=2)
    for x,y,r in [(10,18,7),(21,17,8),(17,11,9),(8,12,6),(12,8,6),(20,8,6)]:
        d.ellipse((x-r,y-r,x+r,y+r),fill="#294e4d")
        d.ellipse((x-r,y-r,x+r-1,y+r-3),fill="#40765b")
        d.ellipse((x-r+1,y-r,x+2,y+1),fill="#639257")
    for x,y in [(6,10),(10,5),(14,4),(17,12),(22,6),(7,17),(23,16)]:
        d.line((x,y,x+2,y-1), fill="#a3b975")
    save(img, "tree")


def make_house() -> None:
    img, d = new(32)
    d.rectangle((5,14,27,30),fill="#624d4d")
    d.rectangle((7,15,25,28),fill="#e6c995")
    d.rectangle((22,3,25,11),fill="#9a7366")
    d.rectangle((21,2,26,4),fill="#655662")
    d.polygon([(1,15),(14,3),(18,3),(30,15),(30,17),(1,17)],fill="#623e48")
    d.polygon([(3,14),(15,4),(18,4),(28,14)],fill="#bd6651")
    for y in [8,11,14]:
        span=y-5
        d.line((16-span,y,17+span,y),fill="#944a47")
        for x in range(17-span,17+span,4):
            d.point((x,y-1),fill="#ec9c72")
    for x in (7,21):
        d.rectangle((x,19,x+4,24),fill="#765450")
        d.rectangle((x+1,20,x+3,22),fill="#ffd889")
        d.point((x+1,20),fill="#fff1bb")
        d.line((x-1,25,x+5,25),fill="#92735c")
    d.rectangle((13,19,18,29),fill="#79564d")
    d.line((14,20,14,28),fill="#ac785d")
    d.point((17,24),fill="#ffda85")
    d.rectangle((12,30,19,31),fill="#aaa196")
    save(img, "house")


def make_portal() -> None:
    img, d = new(32)
    arch=[(4,30),(4,14),(9,6),(15,3),(22,5),(28,13),(28,30)]
    d.line(arch,fill="#443e5a",width=5)
    d.line(arch,fill="#83829a",width=3)
    d.polygon([(7,29),(7,14),(12,8),(17,6),(22,9),(25,15),(25,29)],fill="#493966")
    d.ellipse((9,10,23,29),fill="#86599c")
    d.arc((10,12,23,26),45,270,fill="#c58bbb",width=2)
    d.arc((13,15,21,24),225,460,fill="#efd0cf")
    for x,y in [(4,16),(4,24),(10,7),(22,7),(28,16),(28,24)]:
        d.line((x,y,x,y+2),fill="#8eeee3")
    d.polygon([(15,2),(18,5),(15,8),(13,5)],fill="#c9fff2")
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
    make_meadow()
    make_tree()
    make_house()
    make_portal()
    make_crystal()
    make_potion()
    (OUT / "palette.json").write_text(json.dumps(PALETTE, indent=2), encoding="utf-8")
    print(f"{len(list(OUT.glob('*.png')))} sprite dibuat di {OUT}")


if __name__ == "__main__":
    main()
