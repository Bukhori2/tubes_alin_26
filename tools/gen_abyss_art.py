"""Paint the Abyss material tiles, landmark silhouettes, and village props."""
from pathlib import Path
import math
import random
from PIL import Image, ImageDraw

OUT = Path(__file__).resolve().parents[1] / "assets" / "sprites"
PALETTES = [
    ("#293d3e","#394d46","#43574b","#657456","#97ad77","#f3c784"),
    ("#20394c","#2b4656","#345362","#477687","#76bdc3","#c3fff0"),
    ("#45323e","#593c42","#67464a","#815451","#c77251","#ffd88f"),
    ("#37485e","#465970","#526983","#7990a3","#add0d4","#e6fbec"),
    ("#292638","#383247","#443a53","#635571","#9988ae","#e1b7e3"),
]

def floor_tile(i):
    rng=random.Random(442+i)
    edge,base,mid,shade,bright,glint=PALETTES[i]
    im=Image.new("RGBA",(128,128),base); d=ImageDraw.Draw(im)
    # A toroidal set of fissures and inclusions keeps the edges of a repeated tile continuous.
    for _ in range(54):
        x,y=rng.randrange(128),rng.randrange(128)
        w,h=rng.randint(5,17),rng.randint(2,7)
        for dx in (-128,0):
            for dy in (-128,0):
                a,b=x+dx,y+dy
                d.polygon([(a,b+2),(a+3,b),(a+w,b),(a+w-2,b+h),(a+1,b+h)],fill=mid)
    for _ in range(8):
        x,y=rng.randrange(128),rng.randrange(128)
        pts=[(x,y)]
        for _ in range(5):
            x+=rng.randint(2,6);y+=rng.randint(-3,4);pts.append((x,y))
        for ox in (0,-128):
            for oy in (-128,0,128):
                line=[(a+ox,b+oy) for a,b in pts]
                d.line(line,fill=edge,width=2);d.line(line[2:4],fill=shade)
                if i==2:d.line(line[1:3],fill=bright)
    for _ in range(20):
        x,y=rng.randrange(2,120),rng.randrange(7,120)
        if i==0:
            d.line([(x,y),(x+2,y-3),(x+3,y-1)],fill=shade)
            d.point((x+4,y-3),fill=bright)
        elif i==3:
            d.line((x,y,x+6,y-3),fill=shade);d.point((x+7,y-3),fill=bright)
        else:
            d.line((x,y,x+2,y),fill=shade);d.point((x+1,y-1),fill=mid)
    im.save(OUT/f"abyss_floor_{i}.png")

def landmark(i):
    edge,base,mid,shade,bright,glint=PALETTES[i]
    im=Image.new('RGBA',(32,32));d=ImageDraw.Draw(im)
    d.ellipse((2,26,30,31),fill=edge)
    if i==0:
        for x,y,r in [(9,19,6),(21,10,9),(25,22,5)]:
            d.polygon([(x-2,y),(x+2,y),(x+3,28),(x,29)],fill='#bea888')
            d.polygon([(x-r,y),(x-r+2,y-5),(x,y-8),(x+r-1,y-3),(x+r,y+1),(x+1,y+3)],fill='#995b63',outline=edge)
            d.line((x-r+2,y,x+r-2,y+1),fill='#eda87d');d.rectangle((x-2,y-5,x,y-4),fill='#ffe2aa')
    elif i in (1,3):
        for x,y,w,h in [(7,28,4,12),(16,28,6,25),(24,29,4,17)]:
            d.polygon([(x-w,y-3),(x-w,y-h+5),(x+1,y-h),(x+w,y-h+4),(x+w,y-3),(x,y)],fill=bright,outline=edge)
            d.polygon([(x+1,y-h+2),(x+w-1,y-h+5),(x+w-1,y-4),(x,y-2)],fill=shade)
            d.line((x-w+2,y-h+5,x+1,y-h+2),fill=glint)
    elif i==2:
        for x,y,w,h in [(8,27,6,11),(18,26,8,22),(25,29,5,10)]:
            d.polygon([(x-w,y),(x-w+3,y-h),(x+w-2,y-h),(x+w,y-2)],fill=shade,outline=edge)
            d.ellipse((x-w+2,y-h-2,x+w-2,y-h+3),fill=bright,outline=edge)
            d.line([(x,y-h+3),(x+2,y-h+7),(x,y-1)],fill='#e99560')
    else:
        for x,y,w,h in [(8,27,5,14),(19,28,7,26),(26,29,3,11)]:
            d.polygon([(x-w,y),(x-2,y-h),(x+2,y-h-1),(x+w,y-1)],fill=mid,outline=edge)
            d.line([(x-1,y-h+4),(x+2,y-h+8),(x-1,y-h+11),(x,y-h+14)],fill=glint)
    im.save(OUT/f"abyss_relic_{i}.png")

def paint(name,rows,palette):
    im=Image.new('RGBA',(max(map(len,rows)),len(rows))); d=ImageDraw.Draw(im)
    for y,row in enumerate(rows):
        for x,c in enumerate(row):
            if c!='.':d.point((x,y),fill=palette[c])
    im.save(OUT/(name+'.png'))

def actors():
    colors=dict(a='#302d43',b='#6e4858',c='#ae6871',d='#dfa47b',e='#ffdb9b',f='#5d5269',g='#bed5bf',h='#68a8a1',i='#ebffff')
    paint('abyss_charger',[
      '......aa......aa....','.....abda....ada....','....abcdaaaabdba....','..aabccdddddcbaaa...',
      '.abbbccdddcccbbdba..','abffbbccbbccbbbdda..','abfffbbabccbaeddeda.','abbffbbaabcbaadddda.',
      '.abbffbbbccccbbddba.','..abbfbbbccbbcbbaaa.','..abbbbaabbbba.ea...','..afbaa..abffa......','..aaa.....aaaa......'],colors)
    paint('abyss_moth',[
      'aa...............aa','aha.....a.a.....aha','ahha....g.g....ahha','ahgha..aabaa..ahgha','ahgghhaabbaaahhggha',
      '.ahighhbdddbhhigha.','.aahgggbdedbggghaa.','..aaahhabebahhaaa..','..ahhgabbebbaghha..','..ahgabaabaabagha..','...aha...a...aha...',
      '....aa.......aa....'],colors)
    paint('abyss_guard',[
      '.........aaa........','......aahgggaaa.....','....aahggiggghhaa...','...ahgghhaahghhgha..',
      '..ahghhabccbahghhha.','.ahghafbcddcbahhggha','.aahafbbceecbbahhhaa','..aaabbbbaabbbbaaaa.',
      '..abhabbbaabbbaahba.','..agbahbbddbbahbaga.','...aabbaahhaabbbaa..','....afbaa..aabfa....','....aaaa....aaaa....'],colors)
    paint('abyss_warden',[
      '...aa...............aa...','...aga....aa.aa....aga...','..agga....agaga....agga..','..ahhgaa.aagagaa.aaghha..',
      '...ahhggagggggggagghha...','....aahgghhhighhgghaa....','.....abffhggggghffba.....','...aabbbbaahhhaabbbbaa...',
      '..abccbbbieabaeibbbccba..','.abcccbbbaadddaabbbcccba.','abcccffbbaabbbaabbffcccba','abbffabbbbcdddcbbbafffbba',
      '.abfa.abccceecccba.afbba.','..aa..abccbeebccba..aaa..','......aabbbddbbbaa.......','.....aafbbbaabbbfaa......',
      '.....afhbaa..aabhfa......','....ahhgaa....aaghha.....','....aaaaaa....aaaaaa.....'],colors)

def well():
    im=Image.new('RGBA',(24,28));d=ImageDraw.Draw(im)
    d.ellipse((1,22,23,27),fill='#495455')
    d.rectangle((3,19,20,24),fill='#697775');d.ellipse((3,15,20,22),fill='#b3b19a',outline='#484758')
    d.ellipse((6,17,17,20),fill='#476169');d.line((8,18,12,18),fill='#83bebe')
    for x in [4,18]:d.rectangle((x,5,x+1,20),fill='#966d52')
    d.line((11,6,11,17),fill='#ddc197')
    d.polygon([(0,8),(7,1),(17,1),(23,8),(22,10),(1,10)],fill='#b26b54',outline='#634955')
    d.line((4,7,19,7),fill='#e9a765');im.save(OUT/'village_well.png')

def crops():
    for name in ['herb','tuber']:
        for stage in range(4):
            im=Image.new('RGBA',(20,20));d=ImageDraw.Draw(im)
            d.ellipse((3,16,17,19),fill='#655447')
            for branch in range(2+stage):
                x,y=[(6,12),(12,11),(4,8),(15,7),(9,4)][branch]
                d.line((10,17,x,y),fill='#487055',width=2)
                d.polygon([(x,y),(x-3,y-1),(x-4,y-4),(x-1,y-3)],fill='#8dbb7b')
                d.polygon([(x,y),(x+3,y-4),(x+4,y-4),(x+3,y-1)],fill='#638d65')
                if name=='herb' and stage>=2:
                    d.rectangle((x-1,y-4,x+1,y-2),fill='#bc8fb9')
                    d.point((x,y-5),fill='#ffe4dc')
            if name=='tuber' and stage>=2:
                for x,y in [(6,15),(13,16)][:stage-1]:
                    d.ellipse((x-3,y-3,x+3,y+2),fill='#cf8059',outline='#87544c')
                    d.point((x-1,y-2),fill='#f2c387')
            im.save(OUT/f'{name}_{stage}.png')

if __name__=='__main__':
    for i in range(5):floor_tile(i);landmark(i)
    actors();well();crops()
