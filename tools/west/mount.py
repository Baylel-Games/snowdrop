"""Animated horizontal slices for the horse, tack and rider."""
from math import ceil, cos, sin, tau
import numpy as np
from stack import Stack
from rider import (FORE, HIND, INK, BLACK, SHADE, DARK, BAY, SORREL, AMBER,
                   GOLD, CREAM, BLUE, TEAL, SKY, RED, SCARLET)


def pose(i, run):
    s = Stack(96, 36, 48)
    # Work in the same side-elevation coordinates as the leg keys plus a
    # transverse axis y. At this tilt one horizontal slice rises 1.467 pixels.
    def blob(p, radius, color):
        x, y, v = p
        rx, ry, rv = radius
        s.ell(x-48, y, (69-v)/1.467, rx, ry, max(0.65, rv/1.467), color)

    def box(a, b, color):
        x, y, v = a
        u, w, t = b
        s.box(x-48, y, (69-v)/1.467, u-48, w, (69-t)/1.467, color)

    def tube(a, b, radius, color, end=None):
        # A tapered sweep of elliptical cross-sections, including both caps.
        n = max(1, ceil(max(abs(v-u) for u, v in zip(a,b))))
        for j in range(n+1):
            f = j/n
            p = tuple(u + (v-u)*f for u,v in zip(a,b))
            r = tuple(u + (v-u)*f for u,v in zip(radius,end)) if end else radius
            blob(p,r,color)

    phase = tau * i/12
    bob = (0,1,2,1,0,0,1,2,1,-1,-2,-2)[i] if run else 0
    nod = round(-1.6*sin(phase)) if run else round(1.3*sin(phase))
    seat = (0,0,1,1,0,-1,-1,0,0,0,-1,-1)[i] if run else 0
    lean = 3 + round(cos(phase)) if run else 0
    # Barrel and rib cage.
    blob((46,0,40+bob),(19,8.5,8.7),DARK)
    blob((46,0,38+bob),(19,8.5,6.8),BAY)
    blob((32,0,38+bob),(8.5,8.5,7.8),BAY)
    blob((60,0,38+bob),(8,7.8,8.4),BAY)
    for sign in (-1,1):
        for front in (False,True):
            n = (i-3*front-2*(sign>0)) % 12
            if run:
                upper, knee, ankle = (FORE if front else HIND)[n]
            elif front:
                upper, knee, ankle = ((59,45),(58,55),(56,65)) if sign<0 else ((62,45),(64,55),(64,65))
            else:
                upper, knee, ankle = ((39,46),(34,55),(37,65)) if sign<0 else ((36,46),(27,55),(26,65))
            hip = (61 if front else 31,sign*4,38+bob)
            joint = (upper[0],sign*5,upper[1]+round(0.55*bob))
            bend = (knee[0],sign*5,knee[1])
            foot = (ankle[0],sign*5,ankle[1])
            toe = (2,2,2,2,1,-1,-2,-2,-2,-1,0,1)[n] if run else 2
            hoof = (ankle[0]+toe,sign*5,ankle[1]+3)
            # Thigh, cannon, pastern, sock and hoof.
            tube(joint,bend,(4,3.8,4),DARK,(2.3,2.4,2.2))
            tube(bend,foot,(2.38,2.6,2),SHADE,(2.32,2.5,1.95))
            blob(bend,(2.6,2.9,2.35),DARK)
            tube(foot,hoof,(2.75,2.65,2.35), '#e9b878' if sign>0 else BAY)
            blob(hoof,(3.05,2.65,2.1),INK)
            tube(hip,joint,(6.4,4.7,6.7),BAY,(4.1,3.7,3.8))
            hx,_,hv = hip
            tube((hx-1,sign*7,hv-3),(joint[0]+1,sign*7,joint[2]-2),
                 (3,1.8,3),SORREL,(1.3,1.1,1.3))
    # Tail. The tip lashes across the horse's centre plane.
    flow = round(3*cos(phase))
    root = (27,0,35+bob)
    mid = (15 if run else 21,1,39+bob+flow if run else 44)
    tip = (5 if run else 14+flow,4*sin(phase),42+bob+flow if run else 55)
    tube(root,mid,(3,3.8,3),INK,(4,4,4))
    tube(mid,tip,(4,4,4),INK,(2.4,2.6,1.6))
    for side in (-1,1):
        tube((mid[0],mid[1]+side*2,mid[2]),(tip[0]+1,tip[1]+side*2,tip[2]+side*4),
             (2.6,2,2),BLACK,(1.3,1.8,1.5))
    # Arch of the neck, tousled mane and long nose.
    head = 75 + (2 if run else 0)
    h = 20 + nod + bob
    tube((61,0,37+bob),(head-2,0,h+5),(7.7,7.3,7.6),BAY,(5,4.6,5))
    tube((57,0,32+bob),(head-1,0,h+1),(5,3.5,3.7),INK,(4,3.4,2.65))
    for j in range(4):
        x = 63+j*3
        y = 28-2*j+bob+nod*j/4
        tube((x,0,y),(x-6,-1,y-1+sin(phase+j)),(2,3.4,2),BLACK,(1.8,2.7,1.1))
    blob((head+1,0,h+5),(5.4,5.3,5.8),SORREL)
    tube((head+3,0,h+5),(head+9,0,h+12),(4.1,4.25,4.6),BAY,(3,3.25,3))
    tube((head+4,0,h+2),(head+11,0,h+11),(1.6,2.45,1.9),CREAM)
    blob((head+10,0,h+13),(3,3.6,2.9),BLACK)
    for sign in (-1,1):
        ear = (-3 if run or i<2 else -1)
        tube((head,sign*2,h+2),(head+ear,sign*4,h-5),
             (2.55,2.5,2.6),DARK,(1.95,2.25,1.75))
        blob((head+4,sign*4,h+5),(1.9,2.9,1.9),INK)
        box((head+4,sign*5,h+4),(head+4,sign*7,h+4),CREAM)
        # Bridle, brass rings and reins.
        tube((head-1,sign*4,h+1),(head+6,sign*4,h+12),(1,1.9,1),BLACK)
        tube((head+6,sign*4,h+12),(head+11,sign*2,h+9),(1,1.35,1),SHADE)
        blob((head+6,sign*4,h+12),(1.6,1.7,1.5),GOLD)
        hand = (58+int(run),sign*4,26+seat+bob)
        droop = (71,sign*7,(34 if run else 37)+bob)
        tube(hand,droop,(1,2,1.15),INK)
        tube(droop,(head+6,sign*4,h+12),(1,2,1.15),INK)

    # Saddle blanket, leather straps, saddlebags and rolled bed.
    blob((46,0,35+bob),(11,10,5),BLUE)
    blob((46,0,32+bob),(10,8,4),SHADE)
    tube((36,-7,31+bob),(36,7,31+bob),(2.8,1.7,2.6),'#d9aa77')
    for sign in (-1,1):
        box((35,sign*3,28+bob),(37,sign*4,32+bob),BLACK)
        box((37,sign*8,34+bob),(53,sign*10,41+bob),BLUE)
        box((38,sign*9,39+bob),(53,sign*11,40+bob),TEAL)
        box((40,sign*9,39+bob),(44,sign*11,39+bob),CREAM)
        box((34,sign*9,34+bob),(41,sign*12,40+bob),SHADE)
        box((34,sign*10,34+bob),(41,sign*13,37+bob),'#954633')
        box((37,sign*10,35+bob),(38,sign*13,35+bob),GOLD)
        # Bent knee and spur on each side.
        knee = (52,sign*11,35+bob)
        boot = (49,sign*12,43+bob)
        tube((46,sign*4,30+bob),knee,(3.4,3.5,3.5),BLUE)
        tube(knee,boot,(2.65,2.7,2.5),INK)
        tube(boot,(54,sign*12,45+bob),(2.2,2.7,2),BLACK)
        box((47,sign*12,45+bob),(52,sign*14,45+bob),AMBER)
        box((47,sign*13,40+bob),(48,sign*14,44+bob),'#c89357')

    # Duster, its two flapping tails, shoulders, forearms, hands.
    top = 19 + seat + bob
    hx = 47 + lean
    tube((45,0,30+bob),(hx,0,top),(5,5.7,4.5),BLUE,(4.6,6.9,4))
    blob((45,0,28+bob),(5.6,6.2,2.3),SHADE)
    for sign in (-1,1):
        loose = (30 if run else 35,sign*8,(30 if run else 34)+bob+sin(phase+sign))
        tube((43,sign*3,28+bob),loose,(3,4,3.8),BLUE,(2.5,3,1.4))
        shoulder = (hx,sign*5,top+1)
        elbow = (hx+1,sign*7,top+6)
        hand = (58+int(run),sign*4,26+seat+bob)
        tube(shoulder,elbow,(2.9,2.75,3.1),BLUE)
        tube(elbow,hand,(2.3,2.6,2.4),TEAL,(1.7,2,2))
        blob(hand,(2.3,2.5,2.2),AMBER)
        box((hx-2,sign*5,top-1),(hx+1,sign*7,top-1),SKY)
    # Face, dark beard and a two-tailed knotted scarf.
    blob((hx,0,top-7),(4.1,4.3,5.7),BLACK)
    box((hx+1,-3,top-10),(hx+4,3,top-5),AMBER)
    box((hx+3,-3,top-8),(hx+4,3,top-8),INK)
    box((hx+4,-2,top-7),(hx+5,2,top-6),GOLD)
    box((hx+4,-2,top-5),(hx+4,2,top-5),SHADE)
    blob((hx,0,top-1.6),(5,6.2,2.75),SCARLET)
    blob((hx+4,0,top),(2,3.6,3),RED)
    for sign in (-1,1):
        last = (hx-2,sign*2,top-2)
        for j in range(1,7):
            point = (hx-2-j*(5 if run else 4),sign*(3+j)+2*sin(phase-j*0.7),
                     top-2+j*(0.6 if run else 1.12)+2.4*sin(phase-j)+sign*j*0.31)
            tube(last,point,(2.4,2.75,2.2-j*0.1),SCARLET if sign==1 else RED)
            last = point
    # A rolled brim, crown, leather hat band and pinch.
    hat = top-12
    blob((hx,0,hat),(11,10.6,1.8),INK)
    for sign in (-1,1):
        blob((hx,sign*8,hat-1),(7,2.8,1.5),SHADE)
    blob((hx,0,hat-2),(5.6,5.5,3.1),DARK)
    blob((hx,0,hat-1),(6.1,5.8,1.25),BLACK)
    blob((hx,0,hat-3.5),(4.2,3.9,1.4),SHADE)
    for sign in (-1,1):
        box((hx+3,sign*4,hat-1),(hx+4,sign*6,hat-1),GOLD)

    # Colour the actual voxel rims so the model keeps its contrast when it
    # turns. Exposed top facets catch the sunset, undersides fall into shade.
    filled = s.px[...,3] != 0
    high = filled & ~np.roll(filled,-1,axis=0)
    low = filled & ~np.roll(filled,1,axis=0) & ~high
    high[-1] = filled[-1]
    low[0] = filled[0] & ~high[0]
    rgb = s.px[...,:3]
    rgb[high] = np.minimum(rgb[high]*[1.31,1.31,1.02]+[24,15,4],255)
    rgb[low] = rgb[low]*[0.69,0.65,0.79]
    return s


def build(add):
    add('mount_run',[pose(i,True) for i in range(12)],fps=12)
    add('mount_idle',[pose(i,False) for i in range(12)],fps=6)
