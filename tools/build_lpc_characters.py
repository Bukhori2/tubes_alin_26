"""Compose LPC character spritesheets for V-Resonance.

Uses layer sheets and palette definitions from the Universal LPC Spritesheet
Character Generator (https://liberatedpixelcup.github.io/Universal-LPC-Spritesheet-Character-Generator/).
Each character is built from body/head/hair/clothes/feet layers composited in
z-order, recolored using the generator palettes, and written as idle + walk
sheets (64x64 frames, rows = up/left/down/right).

Example:
    python3 tools/build_lpc_characters.py --lpc-repo /path/to/generator-clone
"""
from __future__ import annotations

import argparse
import json
import urllib.request
from dataclasses import dataclass
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "assets" / "sprites" / "lpc"
RAW_BASE = "https://raw.githubusercontent.com/LiberatedPixelCup/Universal-LPC-Spritesheet-Character-Generator/master/"
ANIMATIONS = ("idle", "walk")


@dataclass(frozen=True)
class Layer:
    path: str
    z: int
    material: str | None = None
    palette: str | None = None


# Resep karakter: same palette materials as the generator.
CHARACTERS: dict[str, list[Layer]] = {
    "player": [
        Layer("body/bodies/male", 10, "body", "light"),
        Layer("legs/pants/male", 20, "cloth", "brown"),
        Layer("feet/boots/basic/male", 25, "cloth", "leather"),
        Layer("torso/clothes/longsleeve/longsleeves/male", 35, "cloth", "blue"),
        Layer("head/heads/human/male", 100, "body", "light"),
        Layer("hair/plain/adult", 120, "hair", "chestnut"),
    ],
    "mira": [
        Layer("body/bodies/female", 10, "body", "amber"),
        Layer("legs/pants/thin", 20, "cloth", "brown"),
        Layer("feet/boots/basic/thin", 25, "cloth", "leather"),
        Layer("torso/clothes/longsleeve/longsleeves/female", 35, "cloth", "tan"),
        Layer("head/heads/human/female", 100, "body", "amber"),
        Layer("hair/long/adult", 120, "hair", "light_brown"),
    ],
    "toran": [
        Layer("body/bodies/muscular", 10, "body", "taupe"),
        Layer("legs/pants/male", 20, "cloth", "charcoal"),
        Layer("feet/boots/basic/male", 25, "cloth", "leather"),
        Layer("torso/chainmail/male", 50, "metal", "iron"),
        Layer("head/heads/human/male", 100, "body", "taupe"),
        Layer("hair/unkempt/adult", 120, "hair", "dark_brown"),
    ],
    "sela": [
        Layer("body/bodies/female", 10, "body", "light"),
        Layer("legs/armour/plate/thin", 20, "metal", "steel"),
        Layer("feet/boots/revised/thin", 25, "cloth", "leather"),
        Layer("torso/chainmail/female", 50, "metal", "steel"),
        Layer("head/heads/human/female", 100, "body", "light"),
        Layer("hair/swoop/adult", 120, "hair", "blonde"),
    ],
    "nyx": [
        Layer("cape/solid/bg", 5, "cloth", "purple"),
        Layer("body/bodies/female", 10, "body", "taupe"),
        Layer("legs/pants/thin", 20, "cloth", "black"),
        Layer("feet/boots/revised/thin", 25, "cloth", "black"),
        Layer("torso/clothes/longsleeve/longsleeves/female", 35, "cloth", "purple"),
        Layer("cape/solid/fg", 85, "cloth", "purple"),
        Layer("head/heads/human/female", 100, "body", "taupe"),
        Layer("hair/long/adult", 120, "hair", "raven"),
    ],
}

DEFAULT_PALETTE = {
    "body": "light",
    "hair": "orange",
    "cloth": "white",
    "metal": "steel",
}


def hex_to_rgb(value: str) -> tuple[int, int, int]:
    value = value.lstrip("#")
    return tuple(int(value[i : i + 2], 16) for i in (0, 2, 4))  # type: ignore[return-value]


def load_palette(repo: Path | None, cache: Path, material: str, name: str) -> list[tuple[int, int, int]]:
    rel = f"palette_definitions/{material}/{material}_ulpc.json"
    path = (repo / rel) if repo is not None else None
    if path is not None and path.exists():
        data = json.loads(path.read_text())
    else:
        cached = cache / rel
        if not cached.exists():
            cached.parent.mkdir(parents=True, exist_ok=True)
            urllib.request.urlretrieve(RAW_BASE + rel, cached)
        data = json.loads(cached.read_text())
    return [hex_to_rgb(c) for c in data[name]]


def load_sheet(
    repo: Path | None,
    cache: Path,
    layer_path: str,
    animation: str,
    material: str | None,
    palette: str | None,
) -> Image.Image:
    rel = f"spritesheets/{layer_path}/{animation}.png"
    source = (repo / rel) if repo is not None else None
    if source is not None and source.exists():
        image = Image.open(source).convert("RGBA")
    else:
        cached = cache / rel
        if not cached.exists():
            cached.parent.mkdir(parents=True, exist_ok=True)
            urllib.request.urlretrieve(RAW_BASE + rel, cached)
        image = Image.open(cached).convert("RGBA")
    if material and palette:
        base = DEFAULT_PALETTE[material]
        if base != palette:
            src = load_palette(repo, cache, material, base)
            dst = load_palette(repo, cache, material, palette)
            mapping = dict(zip(src, dst))
            pixels = image.load()
            for y in range(image.height):
                for x in range(image.width):
                    r, g, b, a = pixels[x, y]
                    if a:
                        mapped = mapping.get((r, g, b))
                        if mapped:
                            pixels[x, y] = (*mapped, a)
    return image


def compose(character: str, layers: list[Layer], animation: str, repo: Path | None, cache: Path) -> Image.Image:
    images = [
        (
            layer.z,
            layer,
            load_sheet(repo, cache, layer.path, animation, layer.material, layer.palette),
        )
        for layer in layers
    ]
    expected = images[0][2].size
    for _, layer, image in images:
        if image.size != expected:
            raise ValueError(
                f"{character}/{animation}: {layer.path} berukuran {image.size}, harus {expected}"
            )
    canvas = Image.new("RGBA", expected, (0, 0, 0, 0))
    for _, _, image in sorted(images, key=lambda item: item[0]):
        canvas = Image.alpha_composite(canvas, image)
    return canvas


def parse_credits(repo: Path, layers: list[Layer]) -> list[str]:
    definitions_dir = repo / "sheet_definitions"
    if not definitions_dir.is_dir():
        return []
    needed = {layer.path for layer in layers}
    entries: dict[str, str] = {}
    for file in sorted(definitions_dir.rglob("*.json")):
        try:
            data = json.loads(file.read_text())
        except (OSError, json.JSONDecodeError):
            continue
        for credit in data.get("credits", []):
            path = credit.get("file", "")
            if not any(path and (p == path or p.startswith(path + "/") or path.startswith(p + "/")) for p in needed):
                continue
            authors = ", ".join(credit.get("authors", []))
            licenses = ", ".join(credit.get("licenses", []))
            urls = " ".join(credit.get("urls", []))
            key = f"{path}|{authors}|{licenses}"
            entries[key] = f"- `{path}` — {authors} — {licenses} — {urls}"
    return [entries[key] for key in sorted(entries)]


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--lpc-repo", type=Path, default=None, help="Path to a clone of the LPC generator repository")
    parser.add_argument("--cache", type=Path, default=ROOT / ".lpc-cache")
    args = parser.parse_args()
    repo: Path | None = args.lpc_repo
    if repo is None:
        args.cache.mkdir(parents=True, exist_ok=True)
    OUT.mkdir(parents=True, exist_ok=True)

    credits: list[str] = []
    for character, layers in CHARACTERS.items():
        for animation in ANIMATIONS:
            sheet = compose(character, layers, animation, repo, args.cache)
            sheet.save(OUT / f"{character}_{animation}.png")
        # Report the pixel bounding box of the down-facing idle frame.
        idle = compose(character, layers, "idle", repo, args.cache)
        crop = idle.crop((0, 128, 64, 192))  # row 2 = down, frame 0
        bbox = crop.getbbox()
        print(f"{character}: idle {idle.size} bbox(down,0)={bbox}")
        if repo is not None:
            credits.extend(parse_credits(repo, layers))

        # Drop the unused frame 0 column of walk sheets? Keep standard layout.
    if credits:
        lines = [
            "# LPC Sprite Credits",
            "",
            "Sprites composed from the Universal LPC Spritesheet Character Generator",
            "(https://liberatedpixelcup.github.io/Universal-LPC-Spritesheet-Character-Generator/).",
            "Assets are licensed under the licenses listed per layer below.",
            "",
            *sorted(set(credits)),
            "",
        ]
        (OUT / "CREDITS.md").write_text("\n".join(lines))


if __name__ == "__main__":
    main()
