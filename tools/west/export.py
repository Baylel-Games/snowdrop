"""Generate the level's isolated native art folder and the exact same art in a browser pack."""
import json
import math
from pathlib import Path
import struct
import numpy as np
from PIL import Image, ImageDraw
from stack import Stack, rgba
import mount, town, props, rail

ROOT = Path(__file__).resolve().parents[2]
ART = ROOT / 'out' / 'west'
files = {}
objects = []
sprites = []


def emit(name, data):
    path = ART / name
    path.parent.mkdir(parents=True, exist_ok=True)
    if isinstance(data, Image.Image):
        data.save(path, compress_level=6)
    else:
        path.write_text(json.dumps(data, separators=(',', ':')), encoding='utf8')
    files['assets/' + name] = path.read_bytes()


def add(name, layers, glow=(), sway=0., fps=1):
    frames = layers if isinstance(layers, list) else [layers]
    s = frames[0]
    paths = []
    for i, frame in enumerate(frames):
        assert frame.px.shape == s.px.shape
        paths.append(f'sheets/{name}-{i}.png')
        emit(paths[-1], Image.fromarray(np.concatenate(frame.px, axis=1)))
    paint = dict(emissive=[rgba(c)[:3] for c in glow], blink=[], frames=paths, parts=[])
    objects.append(dict(id=name, w=s.w, h=s.d, count=s.h, view=256, pos=[0,0],
                        shadowSlice=0, lightScale=2 if glow else 1, loop=len(frames)/fps,
                        fps=fps, rate=1, sway=sway, parts=[], paints=[paint]))


def sprite(name, frames, pivot, anims, **options):
    w, h = frames[0][0].size
    atlas = Image.new("RGBA", (w*len(frames[0]),h*len(frames)))
    for y, row in enumerate(frames):
        for x, frame in enumerate(row):
            atlas.paste(frame,(x*w,y*h))
    file = f'sprites/{name}.png'
    emit(file,atlas)
    sprites.append(dict(id=name,file=file,frameW=w,frameH=h,pivot=pivot,anims=anims,**options))


def characters():
    mount.build(add)
    birds = []
    for wing in [-4,-3,-1,1,3,2,0,-2]:
        im = Image.new('RGBA',(18,12))
        d = ImageDraw.Draw(im)
        d.polygon([(0,5+wing),(5,5+wing//2),(9,6),(13,5+wing//2),(17,5+wing),
                   (13,7+wing//2),(9,8),(5,7+wing//2)],fill='#281627')
        birds.append(im)
    sprite('bird',[birds], [9,6],dict(fly=dict(row=0,frames=8,fps=8,loop=True)),shadow=0)
    dust = Image.new('RGBA',(26,20))
    for y in range(20):
        for x in range(26):
            d = math.hypot((x-13)/13, (y-10)/10) + math.sin(.51*x+.3*y)*.085 + math.cos(y*.96)*.08
            if d<1:
                dust.putpixel((x,y),(255,255,255,int(max(0,6-int(d*6))*32)))
    sprite('dust',[[dust]],[13,10],dict(puff=dict(row=0,frames=1)),additive=True)
    ember = Image.new('RGBA',(2,1),'white')
    sprite('ember',[[ember]],[1,0],dict(fly=dict(row=0,frames=1)),additive=True,glow=True)


def details():
    # A red wax seal and old paper, seen above the grass.
    s = Stack(22,12,10)
    s.box(-10,-5,0,9,4,9,'#592a23')
    s.box(-9,-5,1,8,4,8,'#ffde87')
    for x in range(-9,9):
        z = 3+round(abs(x+.5)*.49)
        s.box(x,-4,z,x,4,z,'#98502b')
        s.box(x,-4,8,x,4,8,'#fff8be')
    s.box(-2,-4,3,1,5,5,'#be2922')
    add('mail',s,glow=['#fff8be'])
    track = Stack(96,44,3)
    for x in range(-48,48,12):
        track.box(x,-21,0,x+6,21,0,'#331c26')
    for y in [-14,14]:
        track.box(-48,y-2,1,47,y+2,1,'#29212c')
        track.box(-48,y-2,2,47,y+2,2,'#b67b50')
    add('track',track)


if __name__ == '__main__':
    town.build(add)
    props.build(add)
    rail.build(add)
    details()
    characters()
    emit('objects.json',dict(refs=[],background=[28,15,32],objects=objects))
    emit('sprites/sprites.json',dict(sheets=sprites))
    pack = ROOT/'target'/'west.pack'
    pack.parent.mkdir(exist_ok=True)
    with pack.open('wb') as out:
        out.write(struct.pack('<I', len(files)))
        for key, data in files.items():
            for chunk in (key.encode('utf8'), data):
                out.write(struct.pack('<I',len(chunk)))
                out.write(chunk)
    print(f'{len(objects)} stacks, {len(sprites)} sprite sheets, {pack.stat().st_size:,} bytes in {pack}')

