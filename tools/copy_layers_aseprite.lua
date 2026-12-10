-- File kerja salinan referensi: dua varian tracing + palet V-Resonance.
local soft = "E:/D/Kuliah/ALIN PR/v-resonance/assets/characters/hero_copy_128.png"
local strict = "E:/D/Kuliah/ALIN PR/v-resonance/assets/characters/hero_copy_128_strict.png"
local out = "E:/D/Kuliah/ALIN PR/v-resonance/assets/characters/hero_copy_work.aseprite"

local spr = app.open(soft)
local softLayer = app.activeLayer
softLayer.name = "REF_HALUS"
softLayer.opacity = 150

local spr2 = app.open(strict)
local strictImage = spr2.cels[1].image:clone()
spr2:close()

local strictLayer = spr:newLayer()
strictLayer.name = "REF_KETAT"
local cel = spr:newCel(strictLayer, 1, strictImage, Point(0, 0))
cel.opacity = 200

local hex = {
  "5a8f4a","3f6b35","6b4a2f","4d3420","e8b890","4a3328","4a6fa5","33517d",
  "f2d16b","5a4030","7ac74f","a8e07a","4f8c33","22301c","d9a94a","8a6a2a",
  "4f8f4a","356b34","7a5230","5a3a20","8a6238","b4553f","8a3a2c","e6d3a8",
  "8a8f98","5f646c","8a5fb0","c79ae8","6fe3d4","3aa89c","e0556a","c9a15a",
  "d8e8ea"
}
local pal = Palette(#hex)
for i, h in ipairs(hex) do
  pal:setColor(i - 1, Color{
    r = tonumber(h:sub(1, 2), 16),
    g = tonumber(h:sub(3, 4), 16),
    b = tonumber(h:sub(5, 6), 16),
  })
end
spr:setPalette(pal)

spr:saveAs(out)
