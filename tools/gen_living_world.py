"""Four-frame RGBA strips for ambient life in the village and Abyss."""
from pathlib import Path
from math import sin, cos, pi
from PIL import Image, ImageDraw

OUT = Path(__file__).resolve().parents[1] / 'assets' / 'sprites'
INK = '#393847'
WOOD = '#996c50'
GOLD = '#f2c87e'
TEAL = '#71c6bd'

def mill(d,f):
    d.polygon([(9,36),(13,13),(24,13),(29,36)],fill='#bba184',outline=INK)
    d.polygon([(10,15),(17,6),(23,7),(28,16)],fill='#935654',outline=INK)
    d.rectangle((17,28,21,36),fill='#554654')
    d.rectangle((15,20,18,23),fill='#e5c47d')
    for x,y in [(11,32),(24,29),(14,26),(21,18)]:d.line((x,y,x+2,y),fill='#947d71')
    for n in range(4):
        t=(f/4+n)*pi/2
        def pt(r,w):return (round(19+r*cos(t)-w*sin(t)),round(16+r*sin(t)+w*cos(t)))
        d.polygon([pt(3,0),pt(14,0),pt(14,4),pt(7,4)],fill='#ead6aa',outline='#61544e')
        d.line([pt(9,0),pt(9,3)],fill='#b5a081')
    d.ellipse((17,14,21,18),fill=WOOD,outline=INK)

def cart(d,f):
    for x in (8,26):d.ellipse((x-4,28,x+4,36),fill='#66565b',outline=INK);d.point((x,32),fill=GOLD)
    d.polygon([(4,22),(29,22),(28,30),(8,30)],fill=WOOD,outline=INK)
    d.line((7,25,28,25),fill='#c79161');d.line((28,27,36,23),fill=WOOD,width=2)
    for x,y,c in [(9,20,'#dd915a'),(14,19,'#eeaa66'),(21,20,'#ae6861'),(26,19,'#aac277'),(18,16,'#a1bd75')]:
        d.ellipse((x-3,y-3,x+3,y+3),fill=c,outline='#695e50');d.point((x,y-3),fill='#607c52')
    d.line((5,23,5,8),fill=WOOD,width=2);d.polygon([(6,8),(16,8+f%2),(12,11),(6,12)],fill='#d28865')

def chicken(d,f):
    y=24+(f%2); d.ellipse((11,y,26,y+8),fill='#e8cba1',outline=INK)
    d.polygon([(13,y+4),(7,y),(8,y-4),(15,y)],fill='#bd865b',outline=INK)
    h=y+(3 if f==2 else -3)
    d.ellipse((22,h,29,h+6),fill='#ead8b4',outline=INK);d.point((27,h+2),fill=INK)
    d.line((24,h-1,27,h-1),fill='#b45752',width=2);d.line((29,h+4,31,h+4),fill='#edb865')
    for x in [15,21]:d.line((x,y+8,x+(1 if f%2 else -1),y+10),fill='#9e7149')

def reeds(d,f):
    lean=[0,1,2,1][f]
    for x,h in [(7,11),(11,17),(15,13),(20,20),(24,14),(28,10)]:
        d.line([(x,36),(x-1,31),(x+lean+1,36-h)],fill='#6c8d67',width=2)
        d.line((x+lean+1,36-h,x+lean+1,31-h),fill='#977554',width=2)
        d.line([(x,35),(x+2,31),(x+5,28)],fill='#9eb687')

def furnace(d,f):
    d.rectangle((9,19,27,34),fill='#776466',outline=INK)
    d.polygon([(10,19),(14,13),(23,13),(27,19)],fill='#95817d',outline=INK)
    d.rectangle((17,5,22,15),fill='#7f7175',outline=INK);d.line((16,5,23,5),fill='#b69c90',width=2)
    d.rectangle((14,23,22,32),fill='#453941')
    d.polygon([(15,31),(15,28),(17,25-f%2),(18,28),(21,24+f%3),(21,31)],fill='#fbb567')
    d.ellipse((17+f,2-f%3,20+f,4-f%3),fill='#b2aa9f')
    for x in (8,20):d.line((x,34,x+8,34),fill='#ae9282')

def shrine(d,f,kind):
    edge,base,lit,shine=[
        ('#424653','#786659','#9ab887','#f6d38c'),
        ('#37475d','#627a86','#6ab9cc','#cbfff1'),
        ('#4d3845','#8b5651','#e98753','#ffe2a1'),
        ('#434f65','#7891a0','#a3d3d6','#eafff0'),
        ('#423c56','#766981','#a58cbb','#eacefa')][kind]
    d.ellipse((3,31,33,36),fill=edge)
    if kind==0: # hollow nurse log with shelf fungi and drifting spores
        d.polygon([(3,26),(24,20),(31,23),(31,30),(9,35),(3,32)],fill=base,outline=edge)
        d.ellipse((3,25,13,35),fill='#b68e69',outline=edge);d.ellipse((6,28,11,33),fill='#554a4e')
        for x,y in [(13,22),(21,18),(26,20)]:
            d.line((x,y,x,y+5),fill='#c3ab87',width=2);d.ellipse((x-4,y-2,x+4,y+1),fill=lit)
        for i in range(3):d.point((12+i*6+(f+i)%3,17-i*2-(i+f)%4),fill=shine)
    elif kind==1: # water falling from a natural stone arch
        d.polygon([(4,31),(8,13),(14,7),(23,8),(29,16),(33,32),(25,32),(23,19),(17,14),(13,17),(11,31)],fill=base,outline=edge)
        d.line([(8,18),(13,10),(20,10)],fill=lit,width=2)
        d.ellipse((8,29,30,35),fill=lit,outline=edge)
        for i,x in enumerate((16,19,22)):
            d.line((x,14+i,x,31),fill=lit);y=17+(f*3+i*4)%11;d.line((x,y,x,y+2),fill=shine)
    elif kind==2: # brazier with animated fire
        d.rectangle((15,26,21,34),fill=base,outline=edge)
        d.polygon([(6,20),(30,20),(25,28),(12,28)],fill=base,outline=edge)
        d.polygon([(10,21),(11,15),(15,11+f%2),(16,16),(20,5+f),(23,15),(26,12),(26,21)],fill=lit)
        d.polygon([(15,21),(18,12+f%3),(21,18),(23,15),(22,21)],fill=shine)
        d.point((20+f,4-f%3),fill=lit)
    elif kind==3: # ice chimes suspended from a lintel
        for x in (6,29):d.polygon([(x-2,34),(x,12),(x+3,11),(x+3,34)],fill=base,outline=edge)
        d.line((4,12,33,9),fill=lit,width=3)
        for i,x in enumerate((12,18,24)):
            shift=(0,1,0,-1)[(f+i)%4];d.line((x,12,x+shift,17),fill=shine)
            d.polygon([(x+shift-2,17),(x+shift+2,17),(x+shift,26-i*2)],fill=lit);d.point((x+shift-1,18),fill=shine)
    else: # fragments orbit above an inscribed plinth
        d.polygon([(6,31),(14,27),(26,27),(31,31),(23,35),(10,35)],fill=base,outline=edge)
        for i in range(3):
            t=f*pi/6+i*2*pi/3;x=round(18+9*cos(t));y=round(17+4*sin(t))
            d.polygon([(x,y-5),(x+3,y),(x,y+4),(x-2,y)],fill=lit,outline=edge);d.point((x,y-2),fill=shine)
        d.line((13,31,21,31),fill=lit)

def strip(name,draw):
    atlas=Image.new('RGBA',(40*4,40))
    for f in range(4):
        tile=Image.new('RGBA',(40,40));draw(ImageDraw.Draw(tile),f);atlas.paste(tile,(40*f,0))
    atlas.save(OUT/(name+'.png'))

if __name__=='__main__':
    for name,draw in [('windmill',mill),('produce_cart',cart),('hen',chicken),('river_reeds',reeds),('forge',furnace)]:strip(name,draw)
    for i,name in enumerate(['spore_log','cascade','brazier','ice_chimes','orbit_stones']):strip(name,lambda d,f:shrine(d,f,i))
