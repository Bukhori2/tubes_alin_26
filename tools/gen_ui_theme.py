"""Generate the HUD theme assets: a 9-patch panel and small pixel icons.

The icons are described as 8x8 character grids so they stay crisp and easy to
edit by hand. Output goes straight to assets/sprites/ as RGBA PNGs.
"""

from pathlib import Path

from PIL import Image

OUT = Path(__file__).resolve().parents[1] / "assets" / "sprites"

PALETTE = {
    ".": (0, 0, 0, 0),
    "r": (224, 85, 106, 255),   # merah
    "R": (138, 42, 58, 255),    # merah gelap
    "l": (242, 160, 168, 255),  # merah terang
    "y": (242, 209, 107, 255),  # emas
    "Y": (176, 138, 42, 255),   # emas gelap
    "w": (255, 242, 176, 255),  # emas terang
    "c": (244, 234, 210, 255),  # krem
    "d": (42, 28, 16, 255),     # tinta
    "p": (230, 211, 168, 255),  # perkamen
    "b": (122, 82, 48, 255),    # coklat
    "u": (122, 162, 247, 255),  # biru
}

ICONS = {
    "ui_heart": [
        ".rr..rr.",
        "rlrrrrlr",
        "rllrrllr",
        "rrrrrrrr",
        ".rrrrrr.",
        "..rrrR..",
        "...rR...",
        "........",
    ],
    "ui_bolt": [
        "....yy..",
        "...yy...",
        "..yy....",
        ".yyyyy..",
        "...yy...",
        "..yy....",
        ".yy.....",
        "........",
    ],
    "ui_clock": [
        "..cccc..",
        ".c....c.",
        "c...d..c",
        "c...d..c",
        "c...dd.c",
        "c......c",
        ".c....c.",
        "..cccc..",
    ],
    "ui_sun": [
        "...y....",
        ".y.y.y..",
        "..yyy...",
        "yyywyyy.",
        "yywwwyy.",
        "..yyy...",
        ".y.y.y..",
        "...y....",
    ],
    "ui_rain": [
        "..ccc...",
        ".ccccc..",
        "ccccccc.",
        "........",
        ".u..u...",
        "..u..u..",
        ".u..u...",
        "........",
    ],
    "ui_storm": [
        "..ccc...",
        ".ccccc..",
        "ccccccc.",
        "...y....",
        "..yyy...",
        ".yyyyy..",
        "...yy...",
        "..yy....",
    ],
    "ui_coin": [
        "..YYYY..",
        ".YyyyyY.",
        "YywwwwyY",
        "YywwwwyY",
        "YywwwwyY",
        "YywwwwyY",
        ".YyyyyY.",
        "..YYYY..",
    ],
    "ui_scroll": [
        ".bbbbbb.",
        "bppppppb",
        "bplllppb",
        "bppppppb",
        "bplllppb",
        "bppppppb",
        "bplllppb",
        ".bbbbbb.",
    ],
    "ui_save": [
        "bbbbbbbb",
        "bpuuuupb",
        "bpuuuupb",
        "bppppppb",
        "bppppppb",
        "bpyyyypb",
        "bpyyyypb",
        "bbbbbbbb",
    ],
}


def draw_icon(rows):
    """Draw one icon from a character grid."""
    height = len(rows)
    width = len(rows[0])
    image = Image.new("RGBA", (width, height), (0, 0, 0, 0))
    pixels = image.load()
    for y, row in enumerate(rows):
        if len(row) != width:
            raise ValueError(f"baris {y} tidak selebar {width}: {row!r}")
        for x, key in enumerate(row):
            pixels[x, y] = PALETTE[key]
    return image


def draw_panel(size=16):
    """Draw a 9-patch panel: outline, chunky border, bevel, and translucent fill."""
    outline = (26, 18, 11, 255)
    border = (122, 82, 48, 255)
    highlight = (185, 138, 78, 255)
    shadow = (58, 36, 20, 255)
    fill = (20, 16, 12, 232)
    nail = (242, 209, 107, 255)

    image = Image.new("RGBA", (size, size), fill)
    pixels = image.load()
    for y in range(size):
        for x in range(size):
            edge = min(x, y, size - 1 - x, size - 1 - y)
            if edge == 0:
                pixels[x, y] = outline
            elif edge in (1, 2):
                pixels[x, y] = border
            elif edge == 3:
                if y == 3 or x == 3:
                    pixels[x, y] = highlight
                elif y == size - 4 or x == size - 4:
                    pixels[x, y] = shadow
    for x, y in ((2, 2), (size - 3, 2), (2, size - 3), (size - 3, size - 3)):
        pixels[x, y] = nail
    return image


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    draw_panel().save(OUT / "ui_panel.png")
    for name, rows in ICONS.items():
        draw_icon(rows).save(OUT / f"{name}.png")
    print(f"{len(ICONS) + 1} aset tema UI ditulis ke {OUT}")


if __name__ == "__main__":
    main()
