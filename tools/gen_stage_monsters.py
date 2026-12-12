"""Draw one animated monster lineup for each Abyss layer, in combat-role order."""
from pathlib import Path
from PIL import Image, ImageDraw

OUT = Path(__file__).resolve().parents[1] / "assets" / "sprites"
PALETTES = [
    ("#303b39","#665140","#92714e","#85a96a","#d4dd8d","#ffcf84"),
    ("#2c354c","#405872","#55859a","#77c8d1","#c3fff1","#f9d88e"),
    ("#382f42","#564450","#84534f","#c96949","#ffba64","#ffeaa0"),
    ("#37394f","#546582","#7995a9","#abd4d7","#eaffea","#9eeafd"),
    ("#2f293d","#493b58","#685378","#9983aa","#d4b6d9","#f4ce8a"),
]

def paint(depth,role,frame):
    boss=role==3
    im=Image.new("RGBA",(40,36) if boss else (28,24))
    d=ImageDraw.Draw(im)
    ink,low,mid,accent,light,eye=PALETTES[depth]
    breath=[0,1,1,0][frame]
    def poly(points,c):d.polygon(points,fill=c,outline=ink)
    def oval(box,c):d.ellipse(box,fill=c,outline=ink)
    def limb(points,c,width=2):
        d.line(points,fill=ink,width=width+2)
        d.line(points,fill=c,width=width)
    def shard(x,y,h,w=3):
        poly([(x-w,y-2),(x,y-h),(x+w,y-3),(x+1,y)],accent)
        d.line((x,y-h+2,x-1,y-3),fill=light)
    def eyes(x,y):
        d.line((x,y,x+2,y),fill=eye)
    if role==0: # forward-leaning charge; keep the head and feet readable
        step=[-1,0,1,0][frame]
        for x in (7,17):limb([(x,16),(x+step,21),(x+step+2,21)],low)
        oval((3,9+breath,20,18),mid)
        poly([(13,10),(18,7+breath),(22,10),(25,12),(24,16),(16,16)],mid)
        eyes(20,11+breath)
        if depth==0:
            for x in (16,20):
                limb([(x,10),(x-1,5),(x+2,2)],accent,1)
                d.line((x-1,6,x-4,4),fill=light)
            d.line([(4,12),(1,10),(2,7)],fill=accent,width=2)
        elif depth==1:
            for x,h in [(5,6),(10,9),(15,6)]:shard(x,12,h)
            poly([(22,12),(27,8),(24,14)],light)
        elif depth==2:
            for x in (5,10,14):
                poly([(x-2,12),(x+1,4+breath),(x+3,8),(x+4,12)],accent)
                d.point((x+1,8),fill=eye)
            limb([(4,14),(1,13),(1,7+breath)],accent,1)
        elif depth==3:
            poly([(15,10),(13,4),(20,8)],light)
            poly([(23,15),(24,20),(26,14)],light)
            d.line([(4,12),(8,9),(14,10)],fill=light,width=2)
        else:
            poly([(4,15),(0,18),(3,12),(0,9),(9,10)],accent)
            poly([(16,10),(20,3),(21,9)],low)
            d.line([(17,13),(19,11),(23,12)],fill=light)
    elif role==1: # suspended ranged creatures, five different wing / bell profiles
        lift=[0,2,3,1][frame]
        for flip in (False,True):
            def wing(points,c):poly([(27-x if flip else x,y) for x,y in points],c)
            if depth in (0,3):
                wing([(13,13),(7,5+lift),(1,3+lift),(2,12),(8,17),(13,15)],accent)
                wing([(11,15),(6,14),(4,20-lift),(10,18)],mid)
                d.point((22 if flip else 5,9+lift),fill=light)
            elif depth in (1,4):
                wing([(12,12),(6,7+lift),(1,9+lift),(4,7),(8,3+lift),(13,7)],accent)
                limb([(20 if flip else 7,13),(19 if flip else 8,18),(17 if flip else 10,20-lift)],light,1)
            else:
                wing([(13,13),(7,7),(2,3+lift),(4,10),(0,8+lift),(5,17),(11,15)],accent)
        oval((10,8,17,17+breath),mid);eyes(12,11)
        if depth==0:
            d.ellipse((8,6,19,11),fill=accent,outline=ink);d.point((12,7),fill=eye)
        elif depth==1:shard(14,13,9)
        elif depth==2:d.line((14,7,15,3+breath),fill=eye,width=2)
        elif depth==3:d.line((14,16,14,21),fill=light)
        else:oval((11,8,17,14),eye);d.point((14,11),fill=ink)
    elif role==2: # defensive stance with broad armor and low center of gravity
        for x in (4,20):limb([(x,17),(x-1,21),(x+3,21)],low)
        oval((2,7+breath,25,21),mid)
        if depth==0:
            oval((1,3+breath,26,14),accent)
            for x,y in [(7,8),(16,5),(21,9)]:d.line((x,y,x+2,y),fill=light)
        elif depth==1:
            for x,h in [(7,10),(14,14),(21,9)]:shard(x,16,h,5)
        elif depth==2:
            for x in (6,14,21):
                poly([(x-4,8+breath),(x,5),(x+3,8),(x+2,15),(x-2,17)],low)
                d.line((x+2,9,x+1,13),fill=accent)
        elif depth==3:
            poly([(3,10),(9,4),(19,3),(25,10),(22,17),(14,14),(6,17)],accent)
            d.line([(6,10),(11,7),(19,6)],fill=light)
        else:
            for x in (5,13,21):
                poly([(x-3,17),(x-2,6),(x+1,3+breath),(x+4,8),(x+2,16)],low)
                d.line([(x,8),(x+2,10),(x,12)],fill=light)
        eyes(10,17);eyes(16,17)
    elif depth==0: # branching tree spirit
        for x,sign in [(11,-1),(29,1)]:
            limb([(x,17),(x+sign*5,12),(x+sign*6,3+breath)],mid)
            limb([(x+sign*5,11),(x+sign*9,8)],accent)
            oval((x-4,4,x+3,9),accent)
        poly([(11,14),(19,8),(29,14),(26,25),(31,33),(22,30),(18,34),(13,29),(7,32),(12,22)],mid)
        d.line([(19,20),(21,23),(18,28)],fill=accent);eyes(14,16);eyes(22,16)
    elif depth==1: # reclining sphinx with a faceted headdress
        oval((8,18,34,30),mid)
        limb([(31,24),(37,19),(35,12+breath)],accent)
        for x in (10,22):limb([(x,22),(x-2,31),(x-7,31)],light,3)
        poly([(5,11),(10,5),(21,6),(24,12),(21,24),(15,18),(8,24)],accent)
        poly([(9,10),(20,10),(18,17),(14,20),(10,16)],mid)
        shard(14,9,8,3);eyes(10,12);eyes(16,12)
    elif depth==2:
        for x in (8,30):oval((x-6,12+breath,x+6,25),low);oval((x-6,22,x+4,31),mid)
        for x in (15,23):limb([(x,24),(x,32),(x+3,32)],low,4)
        poly([(9,13),(16,8),(26,9),(31,15),(26,27),(14,27)],mid)
        oval((14,4+breath,25,14),low);eyes(16,9);eyes(21,9)
        d.polygon([(16,16),(21,18),(23,15),(22,21),(18,24)],fill=eye)
    elif depth==3:
        poly([(18,3+breath),(23,5),(29,14),(25,16),(34,27),(25,24),(23,31),(17,27),(10,33-breath),(11,24),(4,27),(11,13)],accent)
        poly([(13,12),(18,7),(23,12),(21,17),(16,17)],low)
        eyes(16,12);eyes(20,12)
        for x in (6,30):shard(x,16+breath,9)
        d.line([(15,19),(19,23),(17,27)],fill=light,width=2)
    else:
        for x,sign in [(11,-1),(28,1)]:
            limb([(x,17),(x+sign*5,8),(x+sign*6,2)],accent)
            limb([(x+sign*4,9),(x,4)],mid,1)
        poly([(7,15),(14,9),(26,9),(33,15),(29,23),(34,33),(22,29),(18,34),(13,28),(5,33),(10,22)],low)
        poly([(13,13),(19,9),(26,13),(23,21),(19,24),(15,20)],accent)
        eyes(15,15);eyes(21,15)
        d.polygon([(19,17),(21,20),(19,23+breath),(17,20)],fill=eye)
    return im

if __name__=='__main__':
    for layer in range(5):
        for role in range(4):
            frames=[paint(layer,role,f) for f in range(4)]
            w,h=frames[0].size
            strip=Image.new('RGBA',(4*w,h))
            for i,im in enumerate(frames):strip.paste(im,(i*w,0))
            strip.save(OUT/f'beast_{layer}_{role}.png')
