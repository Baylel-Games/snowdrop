"""Voxel drawing primitives. An asset is a set of bottom-up horizontal slices."""
from functools import lru_cache
import math
import numpy as np
from PIL import Image, ImageColor


@lru_cache(None)
def rgba(color):
    if color is None:
        return (0, 0, 0, 0)
    if isinstance(color, str):
        return ImageColor.getcolor(color, 'RGBA')
    return (*color, 255) if len(color) == 3 else color


class Stack:
    def __init__(self, w, d, h):
        self.w, self.d, self.h = w, d, h
        self.px = np.zeros((h, d, w, 4), dtype=np.uint8)

    def dot(self, x, y, z, color):
        i, j, k = round(x) + self.w // 2, round(y) + self.d // 2, round(z)
        if 0 <= i < self.w and 0 <= j < self.d and 0 <= k < self.h:
            self.px[k, j, i] = rgba(color)

    def box(self, x1, y1, z1, x2, y2, z2, color):
        x1, x2 = sorted((round(x1) + self.w // 2, round(x2) + self.w // 2))
        y1, y2 = sorted((round(y1) + self.d // 2, round(y2) + self.d // 2))
        z1, z2 = sorted((round(z1), round(z2)))
        self.px[max(0,z1):max(0,z2+1), max(0,y1):max(0,y2+1), max(0,x1):max(0,x2+1)] = rgba(color)

    def line(self, x1, y1, z1, x2, y2, z2, color, r=0):
        dx, dy, dz = x2-x1, y2-y1, z2-z1
        n = max(1, math.ceil(max(abs(dx),abs(dy),abs(dz))))
        for i in range(n+1):
            t = i/n
            x, y, z = x1+t*dx, y1+t*dy, z1+t*dz
            if r:
                self.box(x-r,y-r,z-r,x+r,y+r,z+r,color)
            else:
                self.dot(x,y,z,color)

    def ell(self, x, y, z, rx, ry, rz, color):
        x += self.w // 2
        y += self.d // 2
        rx, ry, rz = max(rx,.5), max(ry,.5), max(rz,.5)
        i,j,k = max(0,int(x-rx)),max(0,int(y-ry)),max(0,int(z-rz))
        sub = self.px[k:max(0,int(z+rz)+1),j:max(0,int(y+ry)+1),i:max(0,int(x+rx)+1)]
        a,b,c = np.ogrid[:sub.shape[0],:sub.shape[1],:sub.shape[2]]
        sub[((c+i-x)/rx)**2+((b+j-y)/ry)**2+((a+k-z)/rz)**2<=1] = rgba(color)

    def preview(self):
        height = math.ceil(self.h * 1.467)
        half = math.ceil(self.d * .242 / 2)
        out = np.zeros((height + half*2, self.w, 4), dtype=np.uint8)
        for layer in range(height):
            for dy in range(-half,half):
                y = math.floor((dy+.5)/.242) + self.d//2
                if 0 <= y < self.d:
                    row = self.px[int(layer/1.467),y]
                    mask = row[:,3] > 0
                    out[height-layer+dy+half-1, mask] = row[mask]
        return Image.fromarray(out)
