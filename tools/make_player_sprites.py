"""Sprite pemain 16x16 bergaya karakter pixie dari lembar referensi.

Desain: beanie hitam bertelinga kucing, rambut cokelat panjang, sweter hitam
berbintang, celana abu-abu. Tiga frame: idle, walk A, walk B.
Grid per piksel agar siluetnya terbaca di resolusi sekecil ini.
"""
from pathlib import Path

from PIL import Image

OUT = Path(r"E:\D\Kuliah\ALIN PR\v-resonance\assets\sprites")

LEGEND = {
    "H": (29, 26, 28, 255),      # beanie
    "h": (58, 51, 54, 255),      # highlight beanie
    "e": (201, 137, 154, 255),   # telinga dalam
    "R": (58, 42, 34, 255),      # rambut gelap
    "r": (90, 64, 50, 255),      # rambut sedang
    "S": (240, 200, 168, 255),   # kulit
    "s": (216, 168, 136, 255),   # bayangan kulit
    "E": (42, 32, 36, 255),      # mata
    "B": (216, 154, 160, 255),   # pipi
    "W": (36, 32, 38, 255),      # sweter
    "w": (61, 54, 64, 255),      # highlight sweter
    "*": (242, 209, 107, 255),   # bintang
    "P": (106, 100, 104, 255),   # celana
    "p": (74, 69, 72, 255),      # celana gelap
    "O": (42, 38, 40, 255),      # sepatu
}

HEAD = [
    "................",
    "..HH......HH....",
    ".HeeH....HeeH...",
    ".HHHHHHHHHHHH...",
    ".HhhhhhhhhhhH...",
    ".HHHHHHHHHHHH...",
    "..RRRRRRRRRR....",
    "..RSSSSSSSSR....",
    "..RSEESSEESR....",
    "..RSSSSSSSSR....",
    "..RSBSSSSBSR....",
    "..RRRSSSSRRR....",
    "...RWWWWWWR.....",
    "...WWW*WWWW.....",
]

FRAMES = {
    # kaki sejajar
    "player_idle": HEAD + [
        "....PP...PP.....",
        "....OO...OO.....",
    ],
    # kaki kiri maju
    "player_walk1": HEAD + [
        "...PP....PP.....",
        "...OO....OO.....",
    ],
    # kaki kanan maju
    "player_walk2": HEAD + [
        ".....PP..PP.....",
        ".....OO..OO.....",
    ],
}


def render(rows: list[str]) -> Image.Image:
    img = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    for y, row in enumerate(rows):
        assert len(row) == 16, f"baris {y} panjangnya {len(row)}"
        for x, ch in enumerate(row):
            if ch != ".":
                img.putpixel((x, y), LEGEND[ch])
    return img


for name, rows in FRAMES.items():
    render(rows).save(OUT / f"{name}.png")
    print("saved", OUT / f"{name}.png")
