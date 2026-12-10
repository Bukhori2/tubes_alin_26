"""Hasilkan rencana MCP untuk membangun file animasi 10 frame."""
import json
from pathlib import Path

BASE = "E:/D/Kuliah/ALIN PR/v-resonance/assets/characters"
FRAMES = f"{BASE}/frames/ten"

steps = []


def build(name, layer, duration, tag, count=10):
    sprite = f"{BASE}/pixie_{name}_smooth.aseprite"
    steps.append({
        "tool": "create_canvas",
        "args": {"width": 64, "height": 108, "filename": sprite},
    })
    steps.append({
        "tool": "import_image_as_layer",
        "args": {
            "filename": sprite,
            "image_path": f"{FRAMES}/{name}_01.png",
            "layer_name": layer,
            "frame_index": 1,
            "x": 0,
            "y": 0,
        },
    })
    steps.append({
        "tool": "add_frames",
        "args": {"filename": sprite, "count": count - 1},
    })
    for frame in range(2, count + 1):
        steps.append({
            "tool": "import_image_as_layer",
            "args": {
                "filename": sprite,
                "image_path": f"{FRAMES}/{name}_{frame:02d}.png",
                "layer_name": layer,
                "frame_index": frame,
                "x": 0,
                "y": 0,
            },
        })
    steps.append({
        "tool": "set_frame_duration_all",
        "args": {"filename": sprite, "duration_ms": duration},
    })
    steps.append({
        "tool": "set_tag",
        "args": {"filename": sprite, "name": tag, "from_frame": 1, "to_frame": count},
    })
    steps.append({
        "tool": "export_animation",
        "args": {
            "filename": sprite,
            "output_filename": f"{BASE}/pixie_{name}_smooth_4x.gif",
            "tag": tag,
            "scale": 4,
        },
    })


build("idle", "IDLE", 120, "idle")
build("walk", "WALK", 80, "walk")
steps.append({
    "tool": "get_sprite_info",
    "args": {"filename": f"{BASE}/pixie_idle_smooth.aseprite"},
    "maxChars": 900,
})

plan = {
    "command": [
        "C:\\Users\\muham\\AppData\\Roaming\\Python\\Python314\\Scripts\\uv.exe",
        "run", "-m", "aseprite_mcp",
    ],
    "cwd": "C:\\Users\\muham\\Downloads\\aseprite-mcp",
    "env": {"ASEPRITE_PATH": "C:\\Users\\muham\\Downloads\\aseprite\\build\\bin\\aseprite.exe"},
    "steps": steps,
}
out = Path(__file__).with_name("mcp_plan_anims10.json")
out.write_text(json.dumps(plan, indent=2), encoding="utf-8")
print("plan ditulis:", out, f"({len(steps)} langkah)")

