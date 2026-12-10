-- Membuat file kerja Aseprite berlayer untuk karakter V-Resonance.
-- Layer REF berisi lineart referensi (transparan), di atasnya layer untuk
-- pewarnaan manual: OUTLINE, BASE, SHADOW, HIGHLIGHT, FX.
local src = "E:/D/Kuliah/ALIN PR/v-resonance/assets/characters/hero_line_128.png"
local out = "E:/D/Kuliah/ALIN PR/v-resonance/assets/characters/hero_work.aseprite"

local spr = app.open(src)
local ref = app.activeLayer
ref.name = "REF"
ref.opacity = 120

-- Palet V-Resonance (permukaan hangat, kedalaman hangat-misterius).
local hex = {
  "5a8f4a","3f6b35","6b4a2f","4d3420","e8b890","4a3328","4a6fa5","33517d",
  "f2d16b","5a4030","7ac74f","a8e07a","4f8c33","22301c","d9a94a","8a6a2a",
  "4f8f4a","356b34","7a5230","5a3a20","8a6238","b4553f","8a3a2c","e6d3a8",
  "8a8f98","5f646c","8a5fb0","c79ae8","6fe3d4","3aa89c","e0556a","c9a15a",
  "d8e8ea"
}
local pal = Palette(#hex)
for i, h in ipairs(hex) do
  local r = tonumber(h:sub(1, 2), 16)
  local g = tonumber(h:sub(3, 4), 16)
  local b = tonumber(h:sub(5, 6), 16)
  pal:setColor(i - 1, Color{ r = r, g = g, b = b })
end
spr:setPalette(pal)

for _, name in ipairs({ "OUTLINE", "BASE", "SHADOW", "HIGHLIGHT", "FX" }) do
  local layer = spr:newLayer()
  layer.name = name
end

spr:saveAs(out)
