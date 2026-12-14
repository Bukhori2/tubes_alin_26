"""Original pixel-art scenery. Run from any directory to rebuild the PNGs and index."""
from pathlib import Path
import random
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / 'assets' / 'village'
OUT.mkdir(exist_ok=True)
ink='#302d40'
wood='#99604c'
oak='#cf9060'
gold='#ffcc78'
cream='#ffe5ad'
moss='#619862'
aqua='#6ad1bf'
stone='#828798'
objects={}
def new(w,h):
    global im,d
    im=Image.new('RGBA',(w,h))
    d=ImageDraw.Draw(im)
def box(x,y,w,h,c,b=None):d.rectangle((x,y,x+w-1,y+h-1),fill=c,outline=b)
def line(pts,c,w=1):d.line(pts,fill=c,width=w)
def oval(x,y,w,h,c,b=None):d.ellipse((x,y,x+w-1,y+h-1),fill=c,outline=b)
def poly(points,c,b=ink):d.polygon(points,fill=c,outline=b)
def save(key):
    im.save(OUT/(key+'.png'))
    objects[key]=im
def use(name,x,y):
    obj=objects[name]
    im.alpha_composite(obj,(x-obj.width//2,y-obj.height))
def shadow(x,y,w,h=4):oval(x,y,w,h,(26,27,47,90))
def plants():
    for i,(name,dark,mid,hi) in enumerate([
        ('cedar','#254b50','#357168','#77a775'),('oak','#325455','#568850','#9db753'),
        ('maple','#7b4146','#bf6344','#eeab55'),('sakura','#794956','#ce8186','#f4bda6'),
        ('willow','#315659','#498575','#8fc576'),('apple','#284d4e','#488655','#8eba64')]):
        new(42,52);shadow(5,45,33,7)
        poly([(11,48),(18,40),(19,21),(23,21),(24,40),(30,48),(21,46)],wood)
        line([(19,42),(21,29),(12,21)],oak,2)
        if i==0:
            for y,r in [(39,19),(30,15),(22,12),(15,8)]:
                poly([(21,y-17),(21-r,y),(21,y-2),(21+r,y)],dark)
                poly([(21,y-15),(22-r,y-3),(21,y-6),(18+r,y-3)],mid,None)
                line([(21,y-13),(23-r,y-4)],hi,2)
        else:
            for x,y,r in [(13,26,11),(29,24,11),(21,14,13),(10,17,8),(24,23,10)]:
                oval(x-r,y-r,2*r,2*r,dark,ink)
                oval(x-r+1,y-r+1,2*r-2,2*r-6,mid)
                oval(x-r+3,y-r+2,r+1,r-3,hi)
                line([(x-2,y-1),(x+1,y-3),(x+4,y-2)],hi)
            if i==4:
                for x in (5,8,13,18,25,29,33,36):
                    line([(x,22),(x,35+x%6)],mid,2);line([(x,29),(x,33+x%5)],hi)
            if i==5:
                for x,y in [(7,19),(16,12),(24,18),(32,26),(20,28)]:
                    oval(x-1,y-1,4,4,'#df6452','#843f41');d.point((x,y),cream)
        save(name)
    for i,name in enumerate(['boulder','mossrock','slate','ore']):
        new(26,19);shadow(1,14,25)
        poly([(1,14),(4,6),(10,2),(19,3),(24,13),(19,17),(6,17)],'#51536a')
        poly([(3,13),(5,6),(14,5),(18,14),(7,15)],stone,None)
        poly([(5,7),(10,3),(18,4),(15,8)],['#b2adb0','#88ad67','#a1abbf','#a98076'][i],None)
        if i==1:line([(4,10),(8,8),(12,10),(16,7),(21,9)],moss,3)
        if i==2:line([(4,11),(13,12),(21,10)],ink)
        if i==3:
            for x,y in [(7,10),(13,7),(18,12)]:line([(x,y),(x+2,y-2)],gold,2)
        save(name)
    for name,c in [('poppies','#ef785d'),('lilies',cream),('lavender','#c496e6'),('sunflowers',gold),('fern','#8dc166'),('berries','#e55369')]:
        new(20,17);shadow(1,13,18)
        for x,y in [(3,8),(10,3),(16,6),(7,10)]:
            line([(10,15),(x,y)],'#3e6b56',2)
            line([(x,11),(x-2,8)],moss,2)
            oval(x-2,y-2,5,5,c);d.point((x,y),wood)
        save(name)
    new(20,16);shadow(0,12,20)
    for x,h in [(5,7),(13,11)]:
        box(x-1,14-h,3,h,cream);oval(x-5,10-h,11,6,'#d56749',ink);d.point((x-1,12-h),cream)
    save('toadstools')
    new(29,16);shadow(0,11,29);box(4,5,21,9,wood,ink);oval(1,5,10,10,oak,ink);oval(4,8,4,4,wood)
    line([(13,7),(17,7),(21,2)],oak,2);save('log')
    new(26,24);shadow(0,19,26);oval(2,5,21,18,'#437055',ink);oval(3,5,18,12,moss);oval(8,1,13,10,'#92ad56');save('bush')

def furnishings():
    for name in ['barrel','crate','hay','chest','basket','planter']:
        new(21,21);shadow(0,17,21)
        if name=='barrel':
            oval(3,10,15,10,wood,ink);box(3,5,15,11,wood,ink);oval(3,1,15,8,oak,ink)
            for y in (9,15):box(3,y,15,2,stone)
        elif name=='crate':
            box(2,3,17,16,wood,ink);box(4,5,13,12,'#704746',oak);line([(5,6),(15,15)],oak,2)
        elif name=='chest':
            box(1,6,19,13,wood,ink);box(1,5,19,7,oak,ink);box(8,9,5,5,gold,ink)
        elif name=='hay':
            box(1,4,19,15,'#c2974c',wood);box(3,4,15,4,gold)
            for x in [5,14]:box(x,4,2,15,wood)
        else:
            poly([(2,10),(18,10),(16,19),(5,19)],'#c38054')
            for x,y in [(5,8),(10,4),(15,6)]:
                oval(x-3,y-3,7,7,moss if name=='planter' else '#da674d',ink)
                d.point((x-1,y-1),gold)
        save(name)
    for name in ('fence','bench','sign','flag','post'):
        new(32,26);shadow(2,22,28)
        for x in ([4,24] if name in ('bench','fence') else [14]):box(x,6,4,18,wood,ink)
        if name in ('bench','fence'):
            for y in [8,16]:box(1,y,30,5,oak,ink)
            if name=='bench':box(0,14,32,4,'#e3ab73',ink)
        if name=='sign':
            poly([(4,4),(24,4),(30,9),(24,13),(4,13)],oak);line([(9,8),(21,8)],wood)
        if name=='flag':poly([(14,3),(30,3),(26,8),(30,13),(14,13)],'#cf6954');box(18,6,4,4,gold)
        if name=='post':box(10,3,12,10,'#ae5647',ink);line([(13,7),(18,7)],cream)
        save(name)
    for i,name in enumerate(['bookcase','potions','pantry','seedrack','mineralrack']):
        new(38,37);box(0,0,38,37,wood,ink);box(3,3,32,30,'#493746')
        for y in (11,21,31):
            for x in range(5,34,5):
                c=[aqua,oak,'#c76b67',gold,'#93a75d',stone][(x//5+y+i)%6]
                if not i: box(x,y-5-x%4,4,6+x%4,c);d.point((x+1,y-2),cream)
                elif i==1:box(x+1,y-7,2,4,cream);oval(x,y-5,4,6,c)
                elif i==2:oval(x,y-5,5,6,oak);box(x,y-5,5,1,cream)
                elif i==3:box(x,y-3,5,4,wood);line([(x+2,y-3),(x,y-7)],moss,2)
                else:poly([(x,y),(x+1,y-7),(x+4,y-3),(x+3,y)],c,None)
            box(2,y+1,34,2,oak)
        save(name)
    new(34,42);box(1,2,32,39,wood,ink);box(4,5,26,32,cream);box(6,6,22,9,'#fff2d3',oak);box(4,17,26,19,'#548f8b',ink);box(5,19,24,3,'#a5d2ab');save('bed')
    new(32,38);box(2,5,28,32,'#76646a',ink);box(0,9,32,5,oak,ink);box(7,17,18,18,ink)
    poly([(9,32),(11,22),(14,26),(17,18),(20,27),(23,24),(23,32)],'#e56641',None)
    oval(13,26,6,7,gold);box(4,2,4,7,cream);oval(4,0,4,3,gold);save('hearth')
    new(31,23);box(2,2,27,20,'#624443',ink);box(5,4,21,15,'#e7c094')
    line([(7,17),(12,10),(16,13),(22,6)],'#977252',2);oval(18,7,4,4,'#a3564a');save('mapboard')
    new(30,26);box(3,7,24,16,ink);box(5,9,20,12,'#6b7c83')
    poly([(1,3),(29,3),(22,10),(8,10)],'#93979b');box(7,13,16,4,wood);save('anvil')
    new(35,30);box(2,5,30,23,'#e1b475',ink)
    for x in (6,16,26):box(x,5,2,23,wood)
    for y in (10,18):box(2,y,30,2,wood)
    save('grainbin')
    new(28,24);oval(1,15,26,8,wood,ink);oval(4,13,20,6,gold,ink);poly([(7,12),(14,0),(21,12),(14,16)],aqua);line([(14,3),(14,12)],cream);save('resonator')

themes=['pondok','pasar','bengkel','kebun','ekspedisi','herbal','penginapan','apotek','kincir','kedai']
colors=['#b75d46','#b96d43','#567284','#648659','#4b8188','#977097','#bc7955','#48867a','#9d7652','#ae5155']
def facade(i):
    new(64,60);c=colors[i];shadow(3,51,58,9)
    box(7,25,50,31,'#e5bd8b',ink);box(7,50,50,6,'#72636a',ink)
    for x in (8,22,39,53):box(x,26,3,25,wood)
    for x in (12,43):
        box(x,34,9,11,gold,ink);box(x+4,34,1,11,wood);box(x,39,9,1,wood);box(x-1,45,11,2,wood)
    box(26,34,12,22,'#583e43',ink);box(28,36,8,19,wood);box(34,45,2,2,cream)
    box(23,55,18,3,'#ad9482',ink)
    box(45,5,8,17,'#836363',ink);box(44,4,10,4,stone,ink)
    poly([(1,28),(11,10),(48,8),(62,28),(62,32),(1,32)],c)
    for y in (15,20,25,30):
        left=16-y//2
        line([(left,y),(48+(y-8)//2,y)],'#69454a')
        for x in range(left+1,46+y//2,7):line([(x,y-1),(x+3,y-1)],'#d49468')
    poly([(16,29),(31,9),(47,29)],wood);poly([(21,27),(31,15),(42,27)],'#e3b889',None)
    oval(28,19,7,7,gold,ink)
    if i in (1,3,5,7,9):
        for x in range(8,56,4):box(x,29,4,5,c if x%8 else cream)
    if i==7:box(29,18,5,9,moss);box(27,20,9,5,moss)
    if i==2:box(10,4,7,9,stone,ink)
    if i==4:line([(32,2),(32,12)],ink,2);box(33,2,10,5,aqua)
    save('front_'+themes[i])

def room(i):
    new(320,180);r=random.Random(i+11);c=colors[i]
    box(0,0,320,180,'#211f31')
    box(15,9,290,158,'#594048',ink)
    for j in range(13):
        y=49+8*j
        for x in range(22-(j%2)*18,296,36):
            if i in (2,5,7):
                tiles={2:('#686579','#797386'),5:('#748c79','#85977d'),7:('#9ca5a0','#b2b9aa')}
                for k in (0,18):
                    box(x+k,y,17,7,tiles[i][r.randrange(2)])
                    box(x+k+1,y,15,1,'#cbc1a4')
                continue
            box(x,y,35,7,r.choice(['#a97155','#a26950','#ad7556','#9f694e']))
            box(x+5,y+3,14,1,'#986148')
    wall=['#c5936b','#dbac74','#857687','#acb880','#b79169','#85b19a','#c98972','#98bfbd','#d5b47c','#ab725c'][i]
    box(17,10,286,42,wall,ink)
    for x in range(21,300,12):line([(x,13),(x,49)],'#b38162')
    for x in (16,66,121,194,249,297):box(x,11,6,42,wood,ink)
    box(15,9,290,6,oak,ink);box(17,46,285,7,wood,ink)
    for x in (77,207):
        box(x,18,35,26,ink);box(x+2,20,31,22,'#6faaa3')
        box(x+2,20,31,8,'#a6cfc4')
        for k in range(5):oval(x+2+5*k,31-k%2*3,9,9,'#739557')
        box(x+16,18,3,26,wood);box(x,29,35,2,wood);box(x-2,42,39,3,oak,ink)
        for off in (0,29):box(x+off,18,6,24,c);box(x+off,32,6,2,gold)
    box(16,10,8,151,wood,ink);box(296,10,8,151,wood,ink)
    box(0,0,15,180,'#211f31');box(305,0,15,180,'#211f31')
    for x in (16,180):box(x,153,124,12,wood,ink);box(x,153,124,3,oak)
    box(140,152,40,14,'#d49c68');line([(155,156),(160,160),(165,156)],cream,2)
    box(103,83,114,55,c,ink);box(106,86,108,49,c,cream)
    for x in range(108,213,8):
        for y in (90,130):box(x,y,3,2,gold)
    if i in (3,5,7):
        for dx,dy in [(0,6),(0,-6),(7,0),(-7,0)]:oval(156+dx,106+dy,9,9,cream)
        oval(156,106,9,9,gold)
    elif i in (2,4,8):
        for dx,dy in [(18,0),(0,14),(13,9),(-13,9)]:line([(160-dx,110-dy),(160+dx,110+dy)],cream,2)
        oval(156,106,9,9,gold,ink)
    else:
        for k in (12,18,24):line([(160-k,110),(160,110-k//2),(160+k,110),(160,110+k//2),(160-k,110)],cream)
    shelf,side,feature=[
        ('bookcase','bed','resonator'),('pantry','grainbin','basket'),('mineralrack','hearth','anvil'),
        ('seedrack','grainbin','planter'),('bookcase','chest','mapboard'),('seedrack','planter','potions'),
        ('pantry','bed','hearth'),('potions','bed','potions'),('pantry','grainbin','hay'),('pantry','barrel','basket')][i]
    use(shelf,46,59);use('mapboard' if i!=2 else 'hearth',159,45)
    use('hearth' if i in (0,2,6,9) else shelf,271,58)
    use(side,48,109);use('planter',78,75);use('planter',240,72)
    use('chest',48,140);use('barrel',74,138);use('crate',266,138)
    use(['bench','basket','anvil','seedrack','bookcase','potions','bed','potions','grainbin','bench'][i],264,111);use('basket' if i%2 else 'planter',285,133)
    for x in (123,193):box(x,63,5,13,wood,ink)
    box(119,56,82,16,wood,ink);box(119,54,82,11,oak,ink)
    use(feature,159,63)
    for x in (125,191):
        box(x,54,3,7,cream);oval(x,51,3,4,gold)
    save('room_'+themes[i])

def shrines():
    # Five local materials, three different silhouettes per depth.
    for i,(deep,mid,bright,glint) in enumerate([
        ('#432f3b','#875040','#91b654','#e8fa91'),
        ('#1d4266','#287d9e','#49dce8','#ddffff'),
        ('#432433','#9f4936','#fa7735','#ffe975'),
        ('#2b3d65','#6e92b7','#b0edfa','#ffffff'),
        ('#30203e','#6d4b95','#cd86e4','#fbd2ff')]):
        for j in range(3):
            new(46,49);shadow(1,42,44,7)
            for y,w in [(40,38),(36,32)]:
                box(23-w//2,y,w,6,deep,ink);box(24-w//2,y+1,w-2,2,mid)
                box(24-w//2,y+1,5,1,bright)
            if j==0:
                oval(5,5,36,36,mid,ink);oval(10,10,26,26,bright,ink)
                oval(12,12,22,24,deep,ink);box(5,22,36,15,mid,ink)
                box(12,21,22,16,deep);box(14,20,18,17,ink)
                for x in [6,34]:
                    box(x,22,5,14,mid,ink);box(x+1,23,1,11,bright)
                    box(x-2,21,9,4,bright,ink)
                for x,y in [(9,13),(16,7),(27,7),(34,13)]:
                    box(x,y,4,4,deep,ink);box(x+1,y+1,2,2,bright)
                for x in [18,22,26]:
                    box(x,18,2,17,mid);box(x,18,1,17,bright)
                poly([(23,0),(29,7),(23,14),(17,7)],bright)
                box(22,4,2,5,glint)
                if i==0:
                    for x,y in [(4,10),(11,4),(30,11),(36,17),(5,30)]:
                        oval(x,y,7,5,bright,deep);box(x+3,y+3,1,6,bright)
                if i==1:
                    for x in range(16,32,4):
                        box(x,19,4,21,bright);box(x,22+x%7,1,11,glint)
                    oval(12,36,24,5,glint)
            if j==1:
                for x,y in [(6,15),(30,15),(16,2)]:
                    poly([(x,y+9),(x+5,y),(x+10,y+9),(x+8,36),(x+2,36)],mid)
                    poly([(x+1,y+9),(x+5,y+2),(x+5,34),(x+3,34)],bright,bright)
                    box(x+2,y+9,6,2,glint)
                if i==4:
                    oval(5,7,36,24,None,bright);oval(12,1,22,37,None,glint)
                    oval(15,11,16,16,deep,ink);oval(20,16,6,6,glint)
                if i==0:
                    for x,y in [(1,18),(28,19),(11,5)]:
                        box(x+7,y+6,5,37-y-6,cream,deep)
                        oval(x,y,18,12,mid,ink);box(x+1,y+9,16,3,bright)
                        box(x+5,y+3,3,2,glint);box(x+12,y+6,2,2,glint)
            if j==2:
                for x in (8,30):
                    box(x,13,8,24,mid,ink);box(x+1,15,2,19,bright)
                    for y in (11,27,33):box(x-1,y,10,4,deep,ink)
                box(4,7,38,6,mid,ink);box(6,8,34,2,bright)
                for x in (16,22,28):
                    box(x,13,1,9,glint)
                    poly([(x,16),(x+3,23),(x,29),(x-3,23)],bright)
                    box(x,20,1,4,glint)
                if i==2:
                    for x in (8,29):
                        poly([(x,11),(x+2,3),(x+4,6),(x+6,0),(x+10,11)],bright)
                        oval(x+3,6,4,5,glint)
            for x in (12,22,32):box(x,42,2,2,bright)
            save('shrine'+str(i)+str(j))

def landmarks():
    pale='#cac9bb';dark='#595570';grey='#8a8999';pine='#245451'
    for i in range(3):
        new(20,23)
        shadow(0,19,20);box(1,17,18,4,dark,ink);box(2,17,15,1,pale)
        if i==1:
            box(7,2,6,16,grey,ink);box(3,6,14,6,grey,ink);box(8,3,3,14,pale);box(4,7,11,3,pale)
        else:
            oval(3,2,14,14,grey,ink);box(3,9,14,9,grey,ink)
            oval(4,3,11,12,pale);box(4,8,11,9,pale)
            if i==0:
                box(7,7,5,1,dark);box(9,5,1,6,dark)
            else:poly([(9,4),(12,8),(9,11),(6,8)],dark,dark)
            for x,y,w in [(6,12,7),(7,14,5)]:box(x,y,w,1,grey)
        for x,y in [(1,17),(16,16),(14,18),(3,18)]:
            box(x,y,3,2,moss);box(x+1,y-1,1,1,cream if i else gold)
        save('grave'+str(i))
    new(36,46);shadow(1,41,35)
    for y,w,col in [(36,34,dark),(31,28,grey),(27,20,dark)]:
        box((36-w)//2,y,w,6,col,ink);box((36-w)//2+1,y+1,w-3,1,pale)
    poly([(10,27),(12,8),(18,0),(24,8),(26,27)],grey)
    poly([(12,26),(13,9),(18,2),(18,26)],pale,pale)
    poly([(18,8),(23,15),(18,22),(13,15)],dark)
    poly([(18,10),(21,15),(18,19),(15,15)],aqua,dark)
    box(17,13,2,3,cream);box(9,24,18,4,grey,ink)
    for x in [3,8,26,30]:box(x,34,2,5,cream);box(x,32,2,2,gold)
    save('memorial')
    new(30,46);shadow(4,41,22)
    box(12,32,6,11,wood,ink)
    for i in range(4):
        y=24-6*i;r=13-i*2
        poly([(15-r,y+11),(15-r+4,y),(15,y-5),(15+r-4,y),(15+r,y+11),(15,y+15)],pine)
        poly([(16-r,y+10),(16-r+4,y),(15,y-3),(17,y+4),(12,y+10)],'#3d8064','#3d8064')
        box(13-r//3,y+3,3,3,'#83af64')
    save('cypress')
    new(32,18);box(0,6,32,2,dark);box(0,13,32,2,ink)
    for x in range(3,32,6):
        box(x,3,2,14,ink);poly([(x-1,4),(x+1,0),(x+2,4)],gold);box(x,4,1,9,grey)
    save('ironrail')
    new(18,31);box(2,8,14,22,dark,ink);box(3,9,8,19,grey);box(1,26,16,5,grey,ink)
    box(0,7,18,5,grey,ink);box(1,8,15,1,pale);box(4,1,10,6,gold,ink);box(6,2,5,4,cream)
    save('gatepost')
    new(46,32);shadow(0,27,46)
    poly([(1,28),(15,3),(32,2),(45,26),(30,30)],'#dc874f')
    poly([(1,28),(15,3),(30,30)],'#ffcf82')
    poly([(8,28),(15,12),(22,29)],dark)
    line([(20,3),(33,27)],cream,2);line([(28,3),(40,26)],'#aa5949',2)
    save('tent')
    new(18,22);shadow(0,18,18)
    box(1,16,16,4,wood,ink)
    poly([(3,16),(2,9),(6,10),(9,1),(12,10),(15,7),(14,16)],'#f37633')
    oval(6,9,6,8,gold);box(8,12,2,4,cream);save('campfire')
    new(18,15);shadow(0,12,18);oval(3,5,13,9,cream,ink);oval(1,7,4,4,'#fffbea',ink)
    for x in [9,13]:box(x,0,3,7,cream,ink)
    oval(8,4,10,8,cream,ink);box(14,7,1,2,ink);save('rabbit')
    for i in range(2):
        new(16,16)
        if i==0:
            for a,b in [((7,0),(7,15)),((1,4),(14,11)),((1,11),(14,4))]:line([a,b],'#abecff',2)
            box(6,6,4,4,cream)
        else:
            for y,w in [(4,12),(8,15),(12,10)]:
                line([(1,y),(w,y),(w,y-2),(w-2,y-2)],'#96dfcd',2)
        im.save(ROOT/'assets/sprites'/('ui_wind.png' if i else 'ui_snow.png'))

if __name__=='__main__':
    plants()
    furnishings()
    landmarks()
    shrines()
    for index in range(len(themes)):
        facade(index)
        room(index)
    (ROOT/'game_wasm/src/village_assets.rs').write_text(
        '// Generated by tools/gen_village.py.\n['+
        ',\n'.join(f'    ("{key}", png_asset!("../village/{key}.png"))' for key in objects)+'\n]\n',encoding='utf8')
    print(len(objects),'sprites')
