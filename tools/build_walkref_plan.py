"""Hasilkan rencana MCP untuk animasi walk 17 frame dari Walk.webp."""
import json
from pathlib import Path

BASE = "E:/D/Kuliah/ALIN PR/v-resonance/assets/characters"
FRAMES = f"{BASE}/frames/walkref"
SPRITE = f"{BASE}/pixie_walk_ref.aseprite"
COUNT = 17

steps = [
    {"tool": "create_canvas", "args": {"width": 96, "height": 112, "filename": SPRITE}},
    {
        "tool": "import_image_as_layer",
        "args": {
            "filename": SPRITE,
            "image_path": f"{FRAMES}/walk_01.png",
            "layer_name": "WALK",
            "frame_index": 1,
            "x": 0,
            "y": 0,
        },
    },
    {"tool": "add_frames", "args": {"filename": SPRITE, "count": COUNT - 1}},
]
for frame in range(2, COUNT + 1):
    steps.append({
        "tool": "import_image_as_layer",
        "args": {
            "filename": SPRITE,
            "image_path": f"{FRAMES}/walk_{frame:02d}.png",
            "layer_name": "WALK",
            "frame_index": frame,
            "x": 0,
            "y": 0,
        },
    })
steps += [
    {"tool": "set_frame_duration_all", "args": {"filename": SPRITE, "duration_ms": 125}},
    {"tool": "set_tag", "args": {"filename": SPRITE, "name": "walk", "from_frame": 1, "to_frame": COUNT}},
    {
        "tool": "export_animation",
        "args": {
            "filename": SPRITE,
            "output_filename": f"{BASE}/pixie_walk_ref_4x.gif",
            "tag": "walk",
            "scale": 4,
        },
    },
    {"tool": "get_sprite_info", "args": {"filename": SPRITE}, "maxChars": 900},
]

plan = {
    "command": [
        "C:\\Users\\muham\\AppData\\Roaming\\Python\\Python314\\Scripts\\uv.exe",
        "run", "-m", "aseprite_mcp",
    ],
    "cwd": "C:\\Users\\muham\\Downloads\\aseprite-mcp",
    "env": {"ASEPRITE_PATH": "C:\\Users\\muham\\Downloads\\aseprite\\build\\bin\\aseprite.exe"},
    "steps": steps,
}
out = Path(__file__).with_name("mcp_plan_walkref.json")
out.write_text(json.dumps(plan, indent=2), encoding="utf-8")
print("plan ditulis:", out, f"({len(steps)} langkah)")
