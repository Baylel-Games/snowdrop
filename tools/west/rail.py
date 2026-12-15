"""The evening train. Stack origins sit midway between rails at y ±14.

The engine and coach are each 160 units long, the coal tender 80. The
smokestack ends at (+44, 0, 54). The headlight shines from (+62, 0, 39).
"""

import math
import random

from stack import Stack
from town import Face, FIRE

BLACK = "#181824"
DARK = "#292534"
BLUE = "#423642"
IRON = "#6d5150"
RIM = "#c17a51"
BRASS = "#df9043"
GOLD = "#ffca62"
RUST = "#682c2d"
RED = "#9c3d2c"
SCARLET = "#d4572c"


def chassis(s, half):
    s.box(-half,-3,8,half-1,3,10,BLACK)
    s.box(-half+5,-15,10,half-6,15,12,DARK)
    f = Face(s,16)
    f.ledge(-half+5,half-6,10,(BLACK,BLUE,IRON))
    for x in range(-half+7,half-6,7):
        f.fill(x,11,x,11,RIM)


def wheel(f, x, r, driving=False, phase=0):
    """Broad tires with red spokes, polished crank pins and iron rims."""
    for z in range(2*r+1):
        for dx in range(-r*2,r*2+1):
            dy = (z-r)*1.467
            d = math.hypot(dx,dy)/1.467
            if d > r+.4:
                continue
            c = BLACK
            if d > r-.45:
                c = IRON if dy > -dx else DARK
            elif d > r-1.25:
                c = SCARLET if driving else BLUE
            # Five spokes stay below half the frame count to avoid reverse motion.
            elif abs(math.sin((math.atan2(dy,dx)+phase)*2.5))*d < (2.1 if driving else 1.15):
                c = RED if driving else BLUE
            if d < 1.85:
                c = IRON
            if d < .95:
                c = GOLD if driving else RIM
            f.fill(x+dx,z,x+dx,z,c)


def truck(s, x):
    s.box(x-13,-11,5,x+13,11,10,BLACK)
    f = Face(s,16)
    for dx in (-9,9):
        wheel(f,x+dx,4)
    g = Face(s,21)
    g.ledge(x-12,x+12,6,(BLACK,BLUE,IRON))
    for dx in (-9,9):
        g.fill(x+dx-2,3,x+dx+2,7,DARK)
        g.fill(x+dx-1,4,x+dx+1,5,IRON)
        g.fill(x+dx,5,x+dx+1,5,RIM)
    g.fill(x-4,5,x+4,7,BLACK)
    g.fill(x-4,6,x+4,6,IRON)


def ring(s, x, z, r, palette):
    for u in range(-r,r+1):
        d = round(math.sqrt(r*r-u*u))
        c = palette[round((1+u/r)*(len(palette)-1)/2)]
        s.box(x+u,-d,z,x+u,d,z,c)


def window(f, x, base, lit, passenger=False):
    f.fill(x-6,base-1,x+6,base+12,BLACK)
    f.fill(x-5,base,x+5,base+11,RUST)
    light = ("#ffce65","#fc942e","#d65124")
    dim = ("#593846","#40303c","#2b2535")
    colors = light if lit else dim
    for z in range(11):
        f.fill(x-4,base+z,x+4,base+z,colors[z//4])
    f.fill(x-4,base,x-4,base+10,colors[2])
    f.fill(x-4,base+8,x+4,base+8,DARK)
    f.fill(x-6,base-1,x+6,base-1,BRASS)
    if passenger == 2:
        f.fill(x-2,base+1,x+2,base+2,DARK)
        f.fill(x-3,base,x+3,base+1,DARK)
        f.fill(x-1,base+3,x+1,base+5,DARK)
        f.fill(x-2,base+4,x+2,base+4,DARK)
    elif passenger:
        f.fill(x-2,base+3,x+1,base+5,DARK)
        f.fill(x-1,base+5,x+1,base+6,DARK)
        f.fill(x-3,base+5,x+2,base+5,BLACK)
        f.fill(x-1,base+2,x+1,base+3,DARK)
        f.fill(x-3,base,x+2,base+1,DARK)


def engine(phase=0):
    s = Stack(160,48,54)
    chassis(s,80)
    s.box(64,-18,8,79,18,12,None)
    s.box(-41,-13,12,50,13,22,BLACK)
    # Smokebox and riveted boiler with polished brass bands.
    for z in range(17,36):
        d = round(math.sqrt(81-(z-26)**2)*1.43)
        c = (BLACK,DARK,BLUE,IRON,BLUE)[(z-17)//4]
        s.box(-42,-d,z,36,d,z,c)
        s.box(37,-d,z,53,d,z,DARK if z < 32 else BLUE)
        for x in (-30,-13,11,34,51):
            s.box(x-1,-d-1,z,x+1,d+1,z,BLACK)
            s.box(x,-d-1,z,x,d+1,z,BRASS if z>23 else RUST)
            if z in (29,30):
                s.box(x,-d-1,z,x,d+1,z,GOLD)
    f = Face(s,16)
    f.fill(-43,21,49,21,BLACK)
    f.fill(-43,22,49,22,IRON)
    f.fill(-34,28,47,28,RIM)
    for x in (-30,-13,11,34,47):
        f.fill(x-1,27,x,29,DARK)
        f.fill(x,28,x,29,GOLD)
    # Sand box, steam dome and bell.
    brass = (RUST,RED,BRASS,GOLD,BRASS)
    metal = (BLACK,DARK,BLUE,IRON,RIM)
    for x in (-23,11):
        for j,r in enumerate((9,9,7,7,7,8,7,6,4)):
            ring(s,x,34+j,r,brass if j in (1,5,7,8) else metal)
    s.box(-9,-4,35,-1,4,36,BLACK)
    for z,r in ((37,4),(38,3),(39,2),(40,2)):
        ring(s,-5,z,r,brass)
    s.box(-5,-1,41,-5,2,42,BLACK)
    # Flared spark arrestor with a copper lip.
    for i,r in enumerate((6,6,5,5,5,6,7,8,9,10,11,12,12,11,9,8,8,8,8)):
        ring(s,44,35+i,r,brass if i in (0,11,16) else metal)
    ring(s,44,53,6,(BLACK,))
    # Forward lamp sits in front of the stack.
    s.box(55,-5,32,58,5,39,BLACK)
    s.box(55,-5,36,62,5,42,DARK)
    s.box(55,-6,42,63,6,42,BRASS)
    s.box(57,-3,43,60,3,43,RIM)
    s.box(61,-5,36,63,5,41,BRASS)
    s.box(62,-4,37,63,4,40,FIRE)
    # Tapered pilot and valve boxes.
    s.box(57,-17,9,69,17,12,RED)
    for i in range(9):
        u = 77-i
        s.box(u-8,-15,i+1,u,15,i+1,BLACK)
        for dx in (-7,-4,-1):
            s.box(u+dx,11,i+1,u+dx+1,16,i+1,RED)
    f.fill(66,1,78,2,SCARLET)
    f.fill(67,9,71,11,RUST)
    f.fill(58,12,69,12,BRASS)
    for x in (34,52):
        wheel(f,x,5)
    # Enclosed driver's cab and rear steps.
    s.box(-72,-16,13,-37,16,39,RUST)
    f.fill(-71,15,-38,37,RED)
    f.ledge(-73,-36,23,(DARK,BRASS))
    f.ledge(-72,-37,37,(DARK,BRASS))
    for x in (-63,-46):
        window(f,x,25,True,x==-46)
    for x in (-71,-54,-38):
        f.fill(x,14,x,37,RUST)
        f.fill(x+1,14,x+1,37,SCARLET)
    s.box(-77,-19,39,-32,19,40,BLACK)
    s.box(-76,-16,41,-33,16,41,IRON)
    s.box(-75,-11,42,-34,11,42,BLUE)
    f.ledge(-77,-32,39,(BLACK,RIM))
    for z in (3,6,9):
        f.fill(-75,z,-66,z,IRON)
    f.fill(-75,3,-74,24,DARK)
    f.fill(-67,3,-66,10,DARK)
    # Main wheels, piston casing and connecting rods are nearest to the eye.
    s.box(-62,-11,8,18,11,17,BLACK)
    dx = round(-5*math.sin(phase))
    z = 9-round(3*math.cos(phase))
    for x in (-48,-16,15):
        wheel(f,x,9,True,phase)
    g = Face(s,21)
    g.fill(-51+dx,z-1,18+dx,z+1,DARK)
    g.fill(-51+dx,z+1,18+dx,z+1,RIM)
    g.fill(-51+dx,z,18+dx,z,IRON)
    g.stroke(15+dx,z,43+dx,11,DARK)
    g.stroke(15+dx,z+1,43+dx,12,RIM)
    for x in (-48,-16,15):
        g.fill(x+dx-2,z-1,x+dx+2,z+1,BLUE)
        g.fill(x+dx-1,z,x+dx+1,z,GOLD)
    g.fill(35,10,56,17,BLACK)
    g.fill(36,12,55,16,BLUE)
    g.fill(36,15,55,15,IRON)
    for x in (37,52):
        g.fill(x,11,x+1,16,BRASS)
    return s


def tender():
    s = Stack(80,48,36)
    chassis(s,40)
    truck(s,-17)
    truck(s,17)
    s.box(-34,-16,13,33,16,25,BLACK)
    f = Face(s,16)
    f.fill(-32,14,31,24,RUST)
    f.fill(-31,15,30,23,DARK)
    f.fill(-31,15,30,15,BRASS)
    f.text(0,16,"LB",GOLD,2,3)
    for k in (-1,1):
        f.stroke(15*k,19,27*k,19,BRASS)
        f.fill(21*k-1,18,21*k+1,20,BRASS)
    f.ledge(-35,34,24,(BLACK,IRON))
    rng = random.Random(127)
    for i in range(100):
        x,y = rng.randrange(-27,27),rng.randrange(-9,9)
        s.ell(x,y,30-abs(x)//6,rng.randint(3,6),4,rng.randint(2,4),
              rng.choice((BLACK,DARK,BLUE)))
    return s


def carriage():
    s = Stack(160,48,48)
    chassis(s,80)
    truck(s,-46)
    truck(s,46)
    s.box(-66,-16,13,66,16,38,RUST)
    f = Face(s,16)
    f.fill(-65,14,65,37,RED)
    for x in range(-63,66,4):
        f.fill(x,14,x,20,RUST)
    f.ledge(-67,67,13,(BLACK,BRASS))
    f.ledge(-67,67,20,(BLACK,BRASS))
    f.ledge(-67,67,36,(RUST,BRASS))
    for i in range(8):
        x = i*16-56
        window(f,x,23,i not in (2,5,6),{1:1,4:2,7:1}.get(i,0))
        f.fill(x-8,16,x-8,35,RUST)
        f.fill(x-7,16,x-7,35,SCARLET)
        f.fill(x-2,17,x+2,17,BRASS)
    # Open end platforms below the curved eaves, clerestory above.
    for k in (-1,1):
        x = 74*k
        f.fill(x-1,13,x,37,BLACK)
        f.fill(x,13,x,37,IRON)
        f.fill(x-2,23,x+2,23,BRASS)
        f.stroke(65*k,10,x,10,IRON)
        f.stroke(66*k,7,x,7,IRON)
        f.stroke(67*k,4,x,4,IRON)
        f.stroke(68*k,4,65*k,11,BLACK)
    s.box(-77,-19,38,77,19,39,BLACK)
    s.box(-76,-16,40,76,16,40,RIM)
    s.box(-74,-13,41,74,13,41,BLUE)
    s.box(-65,-8,42,65,8,44,BLACK)
    for x in range(-62,63,7):
        s.box(x,3,42,x+4,8,43,RIM if x%3 else RUST)
    s.box(-68,-11,45,68,11,45,IRON)
    s.box(-65,-8,46,65,8,46,BLUE)
    return s


def build(add):
    # One turn per 83 px of travel at 166 px/s.
    add("engine",[engine(math.tau*i/12) for i in range(12)],glow=[FIRE],fps=24)
    add("tender",tender())
    add("carriage",carriage())
