"""False fronts and railroad buildings. The front of a stack looks toward +y.

The repeating planks are cut from a seeded palette. All front-painted details
extend at least five voxels into the wall so they survive the low camera angle.
"""
import math
import random

from stack import Stack


INK = "#211a27"
IRON = "#362630"
WOOD = "#794237"
RUST = "#a95637"
OCHRE = "#de8c49"
GILT = "#ffca76"
FIRE = "#ffec98"
POST = ("#38232a", "#63332b", "#af5b38")
PALE = ("#6d3932", "#bf7148", "#f4af64")
RED = ("#491e28", "#8d3026", "#ca522e")
SIDING = ("#864032", "#9d4c32", "#ae5938", "#a24e32")
SLATE = ("#352633", "#412d38", "#543339", "#63403e")

# Block letters, seven high. The large sign also gets a drop shadow.
TYPE = {
    "A": (14,17,17,31,17,17,17), "B": (30,17,17,30,17,17,30),
    "D": (30,17,17,17,17,17,30), "E": (31,16,16,30,16,16,31),
    "G": (14,17,16,23,17,17,14), "H": (17,17,17,31,17,17,17),
    "L": (16,16,16,16,16,16,31), "N": (17,25,25,21,19,19,17),
    "O": (14,17,17,17,17,17,14), "P": (30,17,17,30,16,16,16),
    "R": (30,17,17,30,20,18,17), "S": (15,16,16,14,1,1,30),
    "T": (31,21,4,4,4,4,14), " ": (0,0,0,0,0,0,0),
}


class Face:
    """Paint a vertical facade with the origin at ground level."""

    def __init__(self, stack, y):
        self.s = stack
        self.y = y

    def fill(self, left, bottom, right, top, color):
        self.s.box(left, self.y - 5, bottom, right, self.y, top, color)

    def stroke(self, left, bottom, right, top, color):
        for dy in range(6):
            y = self.y - dy
            self.s.line(left, y, bottom, right, y, top, color)

    def text(self, x, z, word, color, scale=1, spacing=1):
        w = 5 * scale + spacing
        x -= (len(word)*w - spacing)//2
        for ch in word:
            for row, bits in enumerate(TYPE[ch]):
                for col in range(5):
                    if bits & (16 >> col):
                        px = x + col*scale
                        self.fill(px, z+6-row, px+scale-1, z+6-row, color)
            x += w

    def ledge(self, left, right, z, colors=POST):
        for i, c in enumerate(colors):
            self.fill(left, z+i, right, z+i, c)

    def post(self, x, bottom, top, colors=POST, wide=3):
        a = x - wide//2
        self.fill(a, bottom, a+wide-1, top, colors[1])
        self.fill(a, bottom, a, top, colors[0])
        self.fill(a+wide-1, bottom, a+wide-1, top, colors[2])

    def lamp(self, x, z):
        self.fill(x-2, z-3, x+2, z+3, INK)
        self.fill(x-3, z+2, x+3, z+2, IRON)
        self.fill(x-1, z+4, x+1, z+4, RUST)
        self.fill(x-1, z-2, x+1, z+1, "#ff9f3c")
        self.fill(x, z-1, x, z+1, FIRE)
        self.fill(x-1, z-4, x+1, z-4, OCHRE)

    def sash(self, x, z, r=8, h=16, lit=True, double=False):
        """A narrow reveal around the glass, a deep sill and two sashes."""
        self.fill(x-r-2,z-1,x+r+2,z+h+2,INK)
        self.fill(x-r-1,z,x+r+1,z+h+1,WOOD)
        self.fill(x-r,z,x+r,z+h,INK)
        colors = (("#ffce69","#ffa73f","#f27b2f","#d54e20","#872b24") if lit
                  else ("#543642","#482e3c","#362535","#2f2133","#211d2d"))
        for i in range(1, h):
            self.fill(x-r+1,z+i,x+r-1,z+i,colors[i*5//h])
        self.fill(x-r+1,z+1,x-r+1,z+h-1,colors[2])
        self.fill(x+r-2,z+1,x+r-1,z+h-1,colors[3])
        if lit:
            self.fill(x-r+2,z+3,x-r+3,z+4,"#ffe18a")
            self.fill(x+2,z+1,x+4,z+1,"#e46d2f")
        self.fill(x-r,z+h//2,x+r,z+h//2,IRON)
        if double:
            for dx in (-r//2, r//2):
                self.fill(x+dx,z,x+dx,z+h,IRON)
            self.post(x,z,z+h)
        else:
            self.fill(x,z,x,z+h,IRON)
        self.ledge(x-r-3,x+r+3,z-2,(INK, OCHRE))
        self.ledge(x-r-3,x+r+3,z+h+1,(INK, WOOD, OCHRE))

    def door(self, x, z, speakeasy=False):
        r = 13 if speakeasy else 9
        self.fill(x-r-3,z,x+r+3,z+26,INK)
        for i in (-1, 1):
            self.post(x+i*(r+2),z,z+25,PALE)
        self.ledge(x-r-4,x+r+4,z+25,PALE)
        if speakeasy:
            self.fill(x-r,z+1,x+r,z+23,"#602329")
            self.fill(x-r+1,z+1,x+r-1,z+21,"#a1381f")
            for i in (-1, 1):
                # The two swinging doors curve away from the centre.
                for n in range(1, r):
                    u = x+i*n
                    t = z+14+round(3*math.sin(math.pi*n/r))+n//5
                    self.fill(u,z+4,u,t,WOOD if n % 3 else "#49212a")
                    self.fill(u,t,u,t,OCHRE)
                    self.fill(u,z+5,u,z+5,RUST)
                self.post(x+i*2,z+4,z+18)
                self.post(x+i*(r-1),z+4,z+19)
            self.fill(x-r+1,z+20,x+r-1,z+20,INK)
            self.fill(x-r+1,z+21,x+r-1,z+23,"#ef6e21")
            for t in range(x-r+4,x+r,5):
                self.fill(t,z+21,t,z+23,IRON)
        else:
            self.fill(x-r+1,z+1,x+r-1,z+23,"#693432")
            self.sash(x,z+11,6,10)
            for offset in (-6,1):
                self.fill(x+offset,z+2,x+offset+5,z+8,"#3e252a")
                self.fill(x+offset,z+2,x+offset+5,z+2,RUST)
            self.fill(x+6,z+9,x+7,z+9,GILT)


def wall(s, radius, rear, front, lo, hi, palette, vertical=False):
    rand = random.Random(radius+hi)
    s.box(-radius,rear,lo,radius,front,hi,IRON)
    f = Face(s,front)
    if vertical:
        for x in range(-radius,radius-3,4):
            f.fill(x,lo,x+2,hi,rand.choice(palette))
            z = rand.randint(lo,hi-4)
            f.fill(x+1,z,x+1,z+rand.randrange(1,5),palette[0])
    else:
        for z in range(lo,hi-1,3):
            x = -radius
            while x < radius:
                w = min(radius-x,rand.randint(19,47))
                f.fill(x,z,x+w-1,z+1,rand.choice(palette))
                n = rand.randrange(w)
                f.fill(x+n,z+1,x+min(w-1,n+rand.randint(2,8)),z+1,palette[-1])
                x += w+1
    for x in (-radius+2,radius-2):
        f.post(x,lo,hi,PALE,5)
    return f


def platform(s, r, front, deck, door, z=4, stair=20):
    """Raised timber platform with plank ends and broad steps."""
    s.box(-r,front,0,r,deck-3,z-1,INK)
    rand = random.Random(r)
    for x in range(-r,r,6):
        s.box(x,front,z,x+4,deck,z,rand.choice(SIDING))
    f = Face(s,deck)
    f.ledge(-r,r,z-2)
    for x in range(-r+2,r,22):
        f.post(x,0,z-2,POST,4)
    for k in range(z):
        start = deck+1+3*k
        s.box(door-stair,start,0,door+stair,start+2,z-k-1,WOOD)
        s.box(door-stair,start,z-k-1,door+stair,start+2,z-k-1,PALE[1])


def roof(s, r, back, front, eave, rise):
    """Long ridge and a run of individually streaked standing-seam sheets."""
    rand = random.Random(r)
    mid = (back+front)//2
    for i in range(rise+1):
        a = back + (mid-back)*i//(rise+1)
        b = front - (front-mid)*i//(rise+1)
        z = eave+i
        s.box(-r,a,z,r,b,z,SLATE[0])
        for x in range(-r,r,9):
            s.box(x,mid,z,min(r,x+7),b,z,SLATE[1+((x*13)%7>3)])
            s.box(x,b-3,z,x,b,z,SLATE[3])
            if x+7 <= r and rand.random() < 0.3:
                u = x+rand.randint(2,6)
                s.box(u,b-2,z,u+1,b,z,rand.choice(SLATE))
    s.box(-r-1,mid-2,eave+rise+1,r+1,mid+2,eave+rise+1,RUST)
    Face(s,front).ledge(-r,r,eave-2,(INK,WOOD,OCHRE))


def chimney(s, x, y, z, h):
    for i in range(h):
        s.box(x-4,y-4,z+i,x+4,y+4,z+i,WOOD if i % 3 else IRON)
        s.box(x+3,y,z+i,x+4,y+4,z+i,RUST)
    s.box(x-5,y-5,z+h,x+5,y+5,z+h+1,IRON)
    s.box(x-5,y-5,z+h+2,x+5,y+5,z+h+2,OCHRE)
    s.box(x-3,y-3,z+h+2,x+3,y+3,z+h+2,INK)


def crate(f, x, z, r):
    f.fill(x-r,z,x+r,z+2*r,INK)
    f.fill(x-r+1,z+1,x+r-1,z+2*r-1,WOOD)
    for dx in range(-r+3,r,3):
        f.fill(x+dx,z+1,x+dx,z+2*r-1,IRON)
    f.stroke(x-r+1,z+1,x+r-1,z+2*r-1,PALE[1])
    f.fill(x-r,z+2*r,x+r,z+2*r,OCHRE)
    f.fill(x+r,z,x+r,z+2*r,RUST)


def saloon():
    s = Stack(180,88,91)
    f = wall(s,79,-37,6,0,67,SIDING)
    platform(s,82,6,30,0)
    # A dark apron under the upper balcony.
    f.fill(-73,26,73,34,"#58252a")
    f.door(0,5,True)
    for k in (-1,1):
        f.sash(k*40,11,13,16,True,True)
        f.sash(k*65,11,6,16,k<0)
        f.lamp(k*21,22)
        f.sash(k*63,41,7,17,k>0)
        f.sash(k*30,41,8,17,k<0)
        f.post(k*47,36,64,PALE)
    f.door(0,36)
    # Upper-storey porch and turned posts, cut brackets, spindle balustrade.
    s.box(-84,6,34,84,31,35,WOOD)
    b = Face(s,32)
    b.ledge(-85,85,33,RED)
    b.ledge(-85,85,35,PALE)
    for x in range(-78,80,5):
        b.fill(x,38,x,44,WOOD)
        b.fill(x-1,40,x+1,42,POST[0])
    b.ledge(-83,83,44)
    for x in (-79,-48,-18,18,48,79):
        b.post(x,5,33,POST,4)
        b.post(x,38,47,PALE,4)
        b.ledge(x-3,x+3,5)
        b.ledge(x-3,x+3,30)
        b.fill(x-3,47,x+3,47,WOOD)
        b.fill(x-2,48,x+2,48,OCHRE)
        for k in (-1,1):
            b.stroke(x+k*2,26,x+k*8,32,RUST)
            b.stroke(x+k*2,27,x+k*8,33,POST[0])
    # Raised false front with a double cornice and a gilt inset panel.
    s.box(-82,-39,65,82,10,66,SLATE[1])
    f = Face(s,12)
    f.ledge(-84,84,63)
    f.ledge(-85,85,66,PALE)
    for r,z0,z1 in ((80,69,76),(67,76,80),(52,80,83),(33,83,85),(19,85,87)):
        f.fill(-r,z0,r,z1,RED[1])
        f.ledge(-r-2,r+2,z1-1,PALE)
    f.fill(-53,68,53,81,INK)
    f.fill(-52,69,52,80,OCHRE)
    f.fill(-51,70,51,79,"#612128")
    f.text(1,70,"SALOON",INK,2,3)
    f.text(0,71,"SALOON","#ffdc87",2,3)
    for k in (-1,1):
        for dx in range(-5,6):
            delta = max(0,3-abs(dx))
            u = k*61+dx
            f.fill(u,74-delta,u,74+delta,GILT)
        for x in (74,46):
            f.post(k*x,69,77 if x==74 else 79,RED)
        f.post(79*k,68,80,PALE,5)
        f.fill(79*k-3,81,79*k+3,81,GILT)
        f.fill(79*k-1,82,79*k+1,83,RUST)
    f.fill(-4,88,4,88,GILT)
    f.fill(-1,89,1,90,OCHRE)
    chimney(s,-58,-24,67,13)
    crate(Face(s,22),-69,5,7)
    crate(Face(s,25),-57,5,5)
    return s


def telegraph():
    s = Stack(136,86,75)
    f = wall(s,54,-38,7,0,39,("#715157","#754449","#944b3f","#a85c44"))
    platform(s,57,7,30,22,4,14)
    f.door(22,5)
    f.sash(-22,12,16,16,True,True)
    f.lamp(5,22)
    # Mail slot, and a weathered notice pinned to the right of the door.
    f.fill(-38,6,-18,9,WOOD)
    f.fill(-36,7,-20,8,INK)
    f.fill(-36,9,-20,9,OCHRE)
    f.fill(37,13,47,24,IRON)
    f.fill(38,14,46,24,"#ebac69")
    f.fill(39,22,45,23,"#6b3830")
    f.fill(40,18,44,20,WOOD)
    f.fill(41,17,43,21,IRON)
    f.fill(40,15,44,15,WOOD)
    roof(s,59,-42,29,36,13)
    chimney(s,34,-23,41,20)
    # Board hangs out over the porch, supported on diagonal braces.
    b = Face(s,29)
    for x in (-52,52):
        b.post(x,5,39,POST,4)
        b.ledge(x-3,x+3,31,POST)
        b.ledge(x-3,x+3,5,POST)
        b.stroke(x,25,round(x*.8),34,WOOD)
        b.stroke(x,26,round(x*.8),35,RUST)
    b.fill(-45,34,45,47,INK)
    b.fill(-44,35,44,46,OCHRE)
    b.fill(-43,36,43,45,"#25303b")
    b.text(0,37,"TELEGRAPH","#ffd286",1,3)
    for k in (-1,1):
        for dx in (-2,-1,0,1,2):
            x = 39*k+dx
            b.fill(x,38+abs(dx),x,42-abs(dx),OCHRE)
    # The house mast. A loose wire dips from the insulators into the roof.
    m = Face(s,-5)
    m.post(-45,44,71,POST,4)
    for z in (60,67):
        m.ledge(-66,-24,z,(INK, WOOD))
        for x in (-63,-56,-49,-41,-34,-27):
            m.fill(x-1,z+2,x+1,z+4,IRON)
            m.fill(x,z+4,x+1,z+4,"#ccb698")
    for i in range(2):
        x0,z0 = -27,64 + i*7
        end = -6 + 16*i
        for x in range(x0+1,end+1):
            t = (x+27)/(end+27)
            z = round((64 + i*7)*(1-t) + 52*t - 3*math.sin(math.pi*t))
            m.stroke(x-1,z0,x,z,INK)
            z0 = z
        m.post(end,47,52,POST)
        m.fill(end-1,53,end+1,53,INK)
    crate(Face(s,23),-44,5,6)
    return s


def chapel():
    s = Stack(116,88,113)
    chalk = ("#bd795c","#ca8760","#df9666","#dfa474")
    f = wall(s,47,-39,14,0,40,chalk)
    platform(s,39,14,30,0,4,25)
    # Shingle roof in two planes and the small returns under each eave.
    rand = random.Random(317)
    trim = Face(s,19)
    for i in range(32):
        r = 47-round(46*i/31)
        z = 40+i
        s.box(-r,-39,z,r,14,z,chalk[i%4] if i%3 else PALE[0])
        for k in (-1,1):
            x = k*(r+4)
            s.box(x-3,-43,z,x+3,18,z+1,SLATE[0])
            for y in range(-43,19,7):
                s.box(x-2,y,z+1,x+2,y+5,z+1,rand.choice(SLATE))
            trim.fill(x-3,z,x+3,z,INK)
            trim.fill(x-1,z,x+1,z,GILT)
    f.door(0,5)
    # Leaded lancet windows and a rose over the entrance.
    for k in (-1,1):
        x = k*31
        for i in range(25):
            r = 6 - max(0,i-18)
            z = i+12
            f.fill(x-r-2,z,x+r+2,z,POST[0])
            f.fill(x-r-1,z,x+r+1,z,INK)
            if i%6:
                c = ("#f3953a","#aa3524","#ffb33a","#de532e")[min(3,i//6)]
                f.fill(x-r,z,x+r,z,c)
                f.fill(x,z,x,z,IRON)
                if r > 3 and i%6 in (2,3,4):
                    for dx in (-3,3):
                        f.fill(x+dx,z,x+dx,z,"#ffe487")
        f.ledge(x-9,x+9,10,PALE)
        f.lamp(16*k,23)
    for dz in range(-9,10):
        for x in range(-13,14):
            d = math.hypot(x,dz*1.46)
            if d > 13:
                continue
            a = math.atan2(dz*1.46,x)
            c = IRON
            if 10.5 < d < 12:
                c = OCHRE
            elif 3 < d < 9 and abs(math.sin(a*4)) > .28:
                c = "#ffb838" if d<6 else "#ef5b19"
            elif d <= 2:
                c = FIRE
            f.fill(x,45+dz,x,45+dz,c)
    # Open belfry and bell rope silhouetted against the sky.
    s.box(-14,-29,66,14,-3,69,SLATE[0])
    b = Face(s,-2)
    b.ledge(-15,15,67,PALE)
    for k in (-1,1):
        b.post(k*11,70,83,PALE,4)
        b.stroke(k*10,74,k*5,81,WOOD)
    b.fill(-3,75,3,78,WOOD)
    b.fill(2,75,3,78,OCHRE)
    b.fill(-4,74,4,75,RUST)
    b.fill(-5,73,5,73,OCHRE)
    b.fill(-1,72,1,72,INK)
    b.fill(-1,79,1,81,IRON)
    b.ledge(-15,15,81,PALE)
    for i in range(17):
        r = round(14*(1-i/17)**1.35)
        z = i+84
        s.box(-r,-16-r,z,r,-16+r,z,SLATE[1])
        s.box(0,-16,z,r,-16+r,z,SLATE[3])
        s.box(r,-16,z,r,-16+r,z,OCHRE)
    f = Face(s,-12)
    f.post(0,99,112,POST)
    f.fill(-6,107,6,108,WOOD)
    f.fill(-6,109,6,109,OCHRE)
    return s


def depot():
    s = Stack(200,96,79)
    f = wall(s,87,-42,7,0,39,("#7b3b32","#9b4134","#b94932","#c75a38"),True)
    platform(s,98,7,31,-29,5,16)
    f.door(-29,6)
    f.sash(-63,13,12,16,True,True)
    f.sash(4,13,12,16,True,True)
    f.lamp(-45,24)
    # A sliding freight door with iron hangers and cross bracing.
    f.fill(29,6,76,31,INK)
    for x in range(31,74,4):
        f.fill(x,7,x+2,29,WOOD if x%3 else RUST)
    for x in (31,53,74):
        f.post(x,7,29,PALE)
        f.fill(x-2,30,x+2,32,INK)
    f.ledge(30,75,28)
    f.ledge(30,75,7)
    f.ledge(22,79,32,(INK,SLATE[-1]))
    for z in (9,10):
        f.stroke(32,z,52,z+18,PALE[1])
        f.stroke(54,z+18,73,z,PALE[1])
    roof(s,97,-47,33,38,16)
    chimney(s,58,-26,45,20)
    chimney(s,-76,-26,45,20)
    b = Face(s,31)
    for x in (-86,-45,-12,24,83):
        b.post(x,6,35,POST,4)
        b.ledge(x-3,x+3,32)
        b.ledge(x-3,x+3,6)
        for k in (-1,1):
            b.stroke(x,25,x+10*k,35,POST[0])
            b.stroke(x,26,x+10*k,36,RUST)
    b.ledge(-96,96,34)
    b.lamp(24,28)
    b.lamp(-86,28)
    # Gable with a station clock and a cut lettering panel.
    wall(s,19,-16,16,44,60,SIDING)
    for i in range(14):
        r = 25-round(i*24/13)
        s.box(-r,-21,60+i,r,16,60+i,RED[1] if i%2 else WOOD)
        g = Face(s,17)
        g.fill(-r-3,60+i,-r,61+i,GILT)
        g.fill(r,60+i,r+3,61+i,GILT)
    c = Face(s,22)
    for z in range(-8,9):
        for x in range(-11,12):
            d = math.hypot(x,z*1.46)
            if d <= 11:
                c.fill(x,z+58,x,z+58,INK if d>9 else "#f5b25c")
    c.stroke(0,58,4,60,IRON)
    c.stroke(0,58,-5,61,IRON)
    c.fill(-1,57,1,59,INK)
    for i in range(12):
        angle = math.pi*i/6
        x,z = round(8*math.cos(angle)),58+round(5*math.sin(angle))
        c.fill(x,z,x,z,IRON if i%3==0 else WOOD)
    b.fill(-44,35,44,49,INK)
    b.fill(-43,36,43,48,PALE[2])
    b.fill(-42,37,42,47,"#39242a")
    b.text(0,39,"LAST BEND","#ffe4a0",1,3)
    for k in (-1,1):
        b.fill(38*k-1,41,38*k+1,43,OCHRE)
    crate(Face(s,22),68,6,7)
    crate(Face(s,26),53,6,6)
    crate(Face(s,24),65,21,5)
    crate(Face(s,24),-73,6,5)
    return s


def water_tower():
    s = Stack(82,74,102)
    # Four splayed timbers, platforms and pairs of struts.
    for side in (-1,1):
        f = Face(s,23*side)
        for k in (-1,1):
            for z in range(55):
                x = k*(25-z//10)
                f.post(x,z,z,POST,5)
            for base in (1,25):
                for j in range(3):
                    f.stroke(k*22,base+j,-k*22,base+j+21,POST[j])
        for z in (0,23,47):
            f.ledge(-26,26,z)
            for x in (-21,21):
                f.fill(x,z+1,x+1,z+1,INK)
    s.box(-32,-32,50,32,32,52,WOOD)
    Face(s,33).ledge(-33,33,50)
    # Copper-banded cylindrical water butt, with weathered vertical staves.
    rand = random.Random(773)
    for x in range(-29,30):
        d = round(math.sqrt(29**2-x*x))
        c = SIDING[(x//4)%4] if x%4 else POST[0]
        if x < -16:
            c = POST[1] if x%4 else POST[0]
        if x > 23:
            c = PALE[1] if x%4 else RUST
        s.box(x,-d,53,x,d,83,c)
        z = rand.randrange(54,73)
        if x%4 != 0:
            s.box(x,d-5,z,x,d,z+rand.randrange(2,9),POST[1])
        for z in (54,61,73,80):
            s.box(x,-d-1,z,x,d+1,z+1,INK)
            s.box(x,d-4,z+1,x,d+1,z+1,SLATE[-1])
            if x%7 == 0:
                s.box(x,d-4,z+1,x,d+1,z+1,OCHRE)
    for i in range(16):
        r = 34-2*i
        for x in range(-r,r+1):
            d = round(math.sqrt(r*r-x*x))
            c = SLATE[round(1.5+1.5*x/r)]
            s.box(x,-d,i+84,x,d,i+84,c)
    s.box(-2,-3,100,2,3,101,OCHRE)
    # Ladder and trackside filling spout.
    f = Face(s,33)
    for x in (-21,-14):
        f.fill(x,3,x+1,85,IRON)
    for z in range(5,85,3):
        f.fill(-20,z,-14,z,PALE[1])
    f.fill(24,48,39,50,INK)
    f.fill(35,42,39,48,IRON)
    f.fill(34,41,40,42,INK)
    f.stroke(22,58,38,50,INK)
    return s


def build(add):
    for make in (saloon, telegraph, chapel, depot, water_tower):
        add(make.__name__, make(), glow=[FIRE])
