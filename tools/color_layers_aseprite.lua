-- File kerja warna resolusi tinggi: layer warna asli + interpretasi hangat.
local base = "E:/D/Kuliah/ALIN PR/v-resonance/assets/characters/hero_color_256.png"
local warm = "E:/D/Kuliah/ALIN PR/v-resonance/assets/characters/hero_color_256_warm.png"
local out = "E:/D/Kuliah/ALIN PR/v-resonance/assets/characters/hero_color_work.aseprite"

local spr = app.open(base)
app.activeLayer.name = "WARNA_ASLI"

local spr2 = app.open(warm)
local warmImage = spr2.cels[1].image:clone()
spr2:close()

local layer = spr:newLayer()
layer.name = "WARNA_HANGAT"
spr:newCel(layer, 1, warmImage, Point(0, 0))

spr:saveAs(out)
