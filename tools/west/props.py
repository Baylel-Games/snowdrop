"""Original desert flora and frontier props. Slice heights assume the 14° side view."""

from math import atan2, cos, hypot, pi, sin, tau
from random import Random

from stack import Stack


# The wheel rims and thin beams must span several texels in depth to remain
# continuous at the low camera angle. A ribbon follows a line in the x,z plane.
def ribbon(s, a, b, y, color, depth=5):
    x0, z0 = a
    x1, z1 = b
    n = max(1, round(2 * max(abs(x1 - x0), abs(z1 - z0))))
    for i in range(n + 1):
        x = round(x0 + (x1 - x0) * i / n)
        z = round(z0 + (z1 - z0) * i / n)
        s.box(x, y, z, x, y + depth - 1, z, color)


def saguaro():
    s = Stack(44, 24, 50)
    rng = Random(107)
    green = ['#1b2430', '#243331', '#374c3f', '#556748', '#99934a', '#ecaa54']

    def stalk(x, y, base, tip, width):
        for z in range(base, tip + 1):
            radius = width - max(0, z + 2 - tip) * .85
            for dx in range(-width, width + 1):
                if abs(dx) > radius:
                    continue
                span = round((radius * radius - dx * dx) ** .5) + 1
                col = 2 if dx % 2 == 0 else 1
                if dx == -width or z == tip:
                    col = 5
                elif dx < -1:
                    col += 1
                elif dx > width - 2:
                    col = 0
                if rng.randrange(19) == 0:
                    col += 1
                if z < 9:
                    col -= 1
                s.box(x + dx, y - span, z, x + dx, y + span, z, green[min(5, max(0, col))])

    for sign, length, base, top, y in [(-1, 15, 23, 40, -2), (1, 16, 15, 31, 1)]:
        for shift in range(3, length + 1):
            z = base + round(5 * (shift / length) ** 4)
            for offset, col in [(-2, 0), (-1, 1), (0, 2), (1, 3), (2, 4)]:
                s.box(sign * shift, y - 3, z + offset, sign * shift, y + 3, z + offset, green[col])
        stalk(sign * length, y, base + 2, top, 3)
        s.ell(sign * length, y, base + 3, 3, 4, 2, green[1])
    stalk(0, 0, 0, 48, 5)
    # A bent spur on the near face and a few small blooms.
    for i in range(10):
        s.ell(-i / 2, i, 9 + i / 2, 2, 3, 2, green[1])
    stalk(-5, 8, 14, 23, 3)
    for x, z in [(-16, 41), (-14, 41), (14, 32), (1, 49)]:
        s.box(x - 1, -3, z - 1, x, 3, z, '#b83c28')
        s.box(x, -3, z, x, 3, z, '#ff9c4a')
    return s


def yucca():
    s = Stack(40, 32, 22)
    rng = Random(82)
    shades = ['#212531', '#413939', '#635340', '#997133', '#ce9747', '#ffcd71']
    # Flower spike with the last desiccated seed pods.
    ribbon(s, (0, 0), (-2, 20), -2, shades[2])
    for z in range(12, 21, 2):
        x = -2 if z >= 16 else -1
        ribbon(s, (x, z), (x + (1 if z % 4 else -2), z + 1), -2, shades[4])
    for i in range(39):
        a = i * 2.4
        length = rng.uniform(8, 18)
        height = rng.randint(4, 14)
        shade = rng.randint(0, 2)
        for j in range(21):
            f = j / 20
            x = round(cos(a) * length * f)
            y = round(sin(a) * length * f * .72)
            z = round(height * (1.3 * f - .3 * f * f))
            c = shade + (1 if f > .55 else 0) + (2 if f > .88 else 0)
            s.box(x, y - 2, z, x + int(f < .7), y + 2, z, shades[c])
    return s


def sage():
    s = Stack(34, 26, 13)
    rng = Random(247)
    colors = ['#392b32', '#464439', '#706344', '#898153', '#bb984d', '#dda456']
    for _ in range(27):
        x = rng.randint(-13, 12)
        y = rng.randint(-9, 8)
        z = rng.randint(7, 11) - abs(x) // 3
        ribbon(s, (x // 5, 0), (x, z), y - 2, colors[0])
        s.ell(x, y, z - 2, 3, 4, 2, colors[1])
        for _ in range(8):
            dx, dz = rng.randint(-2, 2), rng.randint(-2, 1)
            c = max(1, min(5, 3 + dz - dx // 2))
            s.box(x + dx, y - 2, z + dz, x + dx + 1, y + 2, z + dz, colors[c])
    return s


def grass():
    s = Stack(24, 18, 10)
    rng = Random(947)
    colors = ['#553639', '#814933', '#b77635', '#d38c37', '#e4aa54', '#f7cb6b']
    for _ in range(28):
        x = rng.randrange(-8, 7)
        y = rng.randint(-7, 6)
        top = rng.randint(3, 9)
        bend = rng.uniform(-3, 4)
        tone = rng.randrange(0, 3)
        for z in range(top + 1):
            dx = x + round(bend * (z / top) ** 1.65)
            c = colors[tone + int(3 * z / top)]
            s.box(dx, y - 2, z, dx, y + 2, z, c)
    return s


def rock():
    s = Stack(54, 38, 21)
    palette = ['#352635', '#4b2d35', '#6b3631', '#874533', '#ae5836', '#d87946', '#eda158']
    # Chisel broad facets out of rounded blocks, then expose seams of shale.
    for cx, cy, rx, ry, h in [(-6, -2, 17, 15, 20), (12, 2, 13, 13, 13),
                               (-18, 9, 8, 7, 8), (1, 13, 7, 5, 5), (21, -6, 5, 6, 5)]:
        for x in range(-rx, rx + 1):
            for y in range(-ry, ry + 1):
                u, v = x / rx, y / ry
                edge = max(abs(u), abs(v), .74 * abs(u - v), .81 * abs(u + v))
                if edge >= 1:
                    continue
                cap = min(.91 + .16 * u - .07 * v, 3.1 * (1 - edge), 1.31 - .72 * v - .49 * u)
                z = round(h * cap)
                band = 2 if u > .5 else (4 if u < -.5 else 3)
                s.box(cx + x, cy + y, 0, cx + x, cy + y, z, palette[band - 1])
                for k in range(z + 1):
                    seam = (k + (x // 6)) % 6
                    i = band - int(k < 5) - int(seam == 0) + int(seam == 5)
                    if z - k <= 1:
                        i += 1 + int(v < .4)
                    s.dot(cx + x, cy + y, k, palette[max(0, min(i, 6))])
    return s


def snag():
    s = Stack(120, 52, 71)
    bark = ['#231d29', '#342431', '#4b2c2d', '#714036', '#995534', '#dc8d46']
    # Build in linked, tapering sections so the limbs have scars and elbows.
    def limb(y, *knots):
        for (x0, z0, r0), (x1, z1, r1) in zip(knots, knots[1:]):
            n = max(1, abs(x0 - x1), abs(z0 - z1))
            for i in range(n + 1):
                t = i / n
                x, z = round(x0 * (1 - t) + x1 * t), round(z0 * (1 - t) + z1 * t)
                r = round(r0 * (1 - t) + r1 * t)
                for dx in range(-r, r + 1):
                    c = 1 + int(dx < 0) - int(dx > 1)
                    if dx == -r and r > 0:
                        c = 4
                    if (z + x + dx * 2) % 9 == 0:
                        c += 1
                    s.box(x + dx, y - r - 2, z - r // 2, x + dx, y + r + 2, z + r // 2, bark[c])

    limb(-7, (2, 17, 3), (14, 28, 3), (25, 30, 2), (32, 39, 2),
         (33, 48, 1), (44, 56, 1), (46, 61, 0))
    limb(-7, (33, 46, 1), (26, 54, 1), (27, 60, 0), (24, 65, 0))
    limb(-7, (38, 52, 1), (49, 53, 0), (57, 57, 0))
    limb(-7, (32, 39, 1), (43, 40, 1), (50, 45, 0), (53, 50, 0))
    limb(-7, (44, 40, 0), (51, 41, 0), (58, 39, 0))
    limb(-7, (22, 30, 1), (21, 36, 1), (23, 41, 0))
    limb(-7, (11, 25, 1), (22, 23, 0), (29, 25, 0))
    limb(-3, (-5, 30, 3), (-16, 36, 2), (-25, 46, 2), (-39, 48, 1),
         (-46, 54, 1), (-54, 56, 0))
    limb(-3, (-38, 48, 1), (-48, 48, 1), (-58, 43, 0))
    limb(-3, (-25, 45, 2), (-28, 55, 1), (-26, 59, 0), (-30, 66, 0))
    limb(-3, (-28, 54, 1), (-34, 56, 0), (-38, 63, 0))
    limb(-3, (-15, 36, 2), (-29, 35, 1), (-37, 39, 1), (-45, 37, 0))
    limb(-3, (-28, 35, 1), (-31, 29, 0), (-39, 26, 0))
    limb(-3, (-46, 54, 0), (-45, 60, 0))
    limb(0, (0, 0, 7), (4, 14, 5), (-5, 29, 4), (0, 36, 3), (-4, 48, 2),
         (4, 56, 2), (4, 62, 1), (14, 68, 0), (16, 70, 0))
    limb(0, (-4, 47, 2), (-13, 54, 1), (-11, 60, 1), (-17, 67, 0))
    limb(0, (-10, 52, 1), (-18, 54, 0), (-21, 58, 0))
    limb(0, (2, 55, 1), (11, 55, 1), (18, 59, 0))
    limb(0, (4, 62, 1), (1, 69, 0))
    limb(5, (3, 16, 2), (-6, 21, 2), (-17, 22, 1), (-23, 27, 0))
    limb(5, (-14, 22, 1), (-18, 17, 0))
    for end, y in [(-17, 4), (14, -4), (18, 5), (-12, -9)]:
        limb(y, (1, 7, 3), (end // 2, 2, 2), (end, 0, 1))
    return s


wood = ['#221b28', '#372330', '#5a3430', '#845037', '#b26b40', '#e89a52']
iron = ['#211e2b', '#443441', '#625157', '#aa8570']


def fence():
    s = Stack(60, 12, 17)
    for z in [4, 11]:
        s.box(-30, -5, z, 29, 0, z + 2, wood[1])
        s.box(-30, -5, z + 2, 29, 0, z + 2, wood[4])
        for x, length in [(-24, 7), (-6, 15), (16, 5)]:
            s.box(x, -5, z + 1, x + length, 0, z + 1, wood[2])
    s.box(-30, -3, 0, -25, 4, 15, wood[2])
    s.box(-29, -3, 16, -26, 4, 16, wood[4])
    s.box(-30, 0, 0, -30, 4, 15, wood[4])
    s.box(-26, 0, 0, -25, 4, 15, wood[1])
    for z in [5, 12]:
        s.box(-28, 1, z, -28, 4, z, iron[3])
    return s


def pole():
    s = Stack(48, 12, 78)
    s.box(-3, -4, 0, 3, 3, 76, wood[1])
    s.box(-3, -4, 0, -3, 3, 76, wood[4])
    s.box(-2, -4, 0, -1, 3, 76, wood[2])
    s.box(2, -4, 0, 3, 3, 76, wood[0])
    s.box(-3, -4, 77, 3, 3, 77, wood[3])
    for z in [64, 70]:
        for sign in (-1, 1):
            ribbon(s, (0, z-6), (sign*13, z), -4, iron[0])
        s.box(-23, 0, z-1, 22, 5, z, wood[1])
        s.box(-23, 0, z, 22, 5, z, wood[3])
        for pin in (-20, -14, -8, 8, 14, 20):
            s.box(pin, 0, z + 1, pin, 5, z + 3, iron[1])
            s.box(pin - 1, 0, z + 2, pin + 1, 5, z + 2, '#4d5650')
            s.box(pin - 1, 0, z + 3, pin, 5, z + 3, '#90a080')
    for z in range(17, 62, 5):
        x = -6 if z % 2 else 5
        s.box(x, -3, z, 0, 1, z, iron[0])
    s.box(-3, 0, 9, 3, 3, 10, wood[4])
    return s


def barrel():
    s = Stack(20, 20, 16)
    for z in range(16):
        radius = 9 - round(((z - 7) / 6) ** 2)
        hoop = z in (1, 4, 11, 14)
        for x in range(-radius, radius + 1):
            y = round((radius ** 2 - x ** 2) ** .5)
            shade = 3 - x // 4 - int(x % 3 == 2) - int(z < 5)
            color = wood[max(1, min(5, shade))]
            if hoop:
                color = iron[min(3, max(0, 1 - x // 4))]
                y += 1
            if z == 15:
                color = wood[2 if x % 4 else 1]
            s.box(x, -y, z, x, y, z, color)
            if z == 15:
                s.box(x, y-2, z, x, y, z, wood[4])
    return s


def lantern():
    s = Stack(30, 14, 37)
    s.box(-9, -4, 0, -5, 4, 35, wood[2])
    s.box(-9, -4, 0, -9, 4, 35, wood[4])
    s.box(-5, -4, 0, -5, 4, 35, wood[0])
    s.box(-9, -4, 36, -5, 4, 36, wood[4])
    ribbon(s, (-5, 27), (1, 33), -3, wood[1], 6)
    s.box(-13, -3, 32, 13, 3, 33, wood[1])
    s.box(-13, -3, 33, 13, 3, 33, wood[3])
    for z in [2, 5, 30, 34]:
        s.box(-10, -5, z, -4, 4, z, iron[1])
    s.box(8, -3, 28, 8, 3, 32, iron[0])
    s.box(4, -4, 22, 12, 4, 28, iron[0])
    for z in [22, 28]:
        s.box(3, -5, z, 13, 5, z, iron[1])
        s.box(4, -5, z, 7, 5, z, '#b47735')
    s.box(6, -4, 29, 10, 4, 29, iron[0])
    s.box(5, -4, 23, 11, 4, 27, '#ff962d')
    s.box(6, -4, 24, 10, 4, 26, '#ffcb52')
    s.box(7, -4, 24, 9, 4, 26, '#fff3ac')
    return s


def cross():
    s = Stack(22, 10, 23)
    s.box(-2, -4, 0, 2, 3, 22, wood[1])
    s.box(-2, 0, 0, -2, 3, 22, wood[3])
    s.box(0, 0, 3, 0, 3, 11, wood[2])
    s.box(-10, 0, 14, 10, 4, 16, wood[2])
    s.box(-10, 0, 16, 10, 4, 16, wood[3])
    s.box(0, 1, 15, 0, 4, 15, iron[3])
    s.box(-2, -4, 22, 1, 3, 22, wood[3])
    for x, z in [(-6, 1), (-3, 2), (4, 1), (7, 0)]:
        s.ell(x, 0, 0, 3, 4, z + 1, wood[1])
    return s


def wagon():
    s = Stack(108, 44, 44)
    # Tongue, axles and bed, with iron shoes and turned-up ends.
    s.box(-53, -3, 6, 12, 3, 7, wood[2])
    s.box(-53, -3, 7, -46, 3, 7, iron[1])
    for x in [-23, 25]:
        s.box(x - 1, -19, 8, x + 1, 19, 10, wood[0])
    s.box(-33, -14, 10, 38, 14, 13, wood[0])
    s.box(-36, -14, 13, 42, 14, 15, wood[2])
    for level in range(3):
        z = 16 + level * 3
        s.box(-32 - level, -14, z, 40 + level, 14, z + 2, wood[2])
        s.box(-32 - level, -14, z + 1, 40 + level, 14, z + 2, wood[3])
        for x in [-27, -2, 28]:
            s.box(x, 8, z + 1, x + 9, 14, z + 1, wood[4])
    s.box(-36, -15, 24, 44, 15, 25, wood[4])
    for x in [-31, -15, 1, 17, 33, 39]:
        s.box(x - 1, 9, 13, x + 1, 15, 24, wood[1])
        s.box(x, 9, 14, x + 1, 15, 22, wood[2])
        for z in (14, 23):
            s.box(x, 9, z, x, 15, z, iron[3])
    # Linen drapes between five hoops. Vary the curve, light and the hem.
    canvas = ['#573035', '#774335', '#9d6242', '#b8814e', '#d2a864', '#f4cc88', '#ffe4a0']
    for x in range(-34, 43):
        t = (x + 34) % 19
        sag = sin(pi * t / 19)
        for y in range(-15, 16):
            top = 43 - round(sag * 2 + 11 * (1 - (1 - (y / 15) ** 2) ** .5))
            hem = 25 - round(sag * 1.5)
            for z in range(hem, top + 1):
                stripe = (z - hem) / (top - hem + 1)
                shade = 1 + (z - hem) // 4 + int(t < 6)
                if y < 0:
                    shade += 1
                if z == top:
                    shade += 1
                if t == 0:
                    shade = 1
                if t == 1:
                    shade += 1
                if z == hem or round((1 - stripe) * 5) == t - 10:
                    shade -= 1
                if x < -31 or x > 40:
                    shade -= 1
                s.dot(x, y, z, canvas[min(6, max(0, shade))])
    # Draped rope, a roll of bedding, and a travel trunk at the rear.
    for x in range(-14, 20):
        z = 24 - round(4 * sin(pi * (x + 14) / 33))
        s.box(x, 13, z, x, 17, z, wood[5])
    s.box(43, -10, 14, 51, 10, 20, wood[1])
    s.box(43, -10, 20, 51, 10, 21, iron[2])
    s.box(47, -10, 14, 48, 10, 21, wood[4])
    s.box(-40, -8, 17, -34, 8, 20, wood[3])
    s.box(-40, -8, 20, -34, 8, 21, wood[1])
    s.box(-37, -8, 17, -37, 8, 21, iron[0])
    for x in [-23, 25]:
        for side in (-1, 1):
            y = 16 if side == 1 else -21
            radius = 14
            for i in range(12):
                a = i * tau / 12
                ribbon(s, (x, 9), (x + 12 * cos(a), 9 + 8 * sin(a)), y, wood[2])
            for dx in range(-radius, radius + 1):
                for dz in range(-9, 10):
                    dist = hypot(dx, dz * 1.5)
                    if 11.1 <= dist <= 14.45:
                        c = iron[0] if dist >= 13.3 else wood[4 if dx < 0 else 3]
                        s.box(x + dx, y, 9 + dz, x + dx, y + 4, 9 + dz, c)
            s.box(x - 3, y, 7, x + 3, y + 5, 11, wood[1])
            s.box(x - 2, y, 8, x + 2, y + 5, 10, wood[4])
            s.box(x - 1, y, 9, x + 1, y + 5, 9, iron[0])
    return s


def windmill(frame):
    s = Stack(92, 48, 114)
    # Tapered trestle, cross bracing, service ladder and maintenance deck.
    for sign in (-1, 1):
        y = 9 if sign == 1 else -14
        for z in range(83):
            x = round(20 - 17 * z / 82)
            for i in (-1, 1):
                s.box(i * x - 1, y, z, i * x + 1, y + 4, z, wood[1])
                s.box(i * x - 1, y, z, i * x - 1, y + 4, z, wood[3])
        for z in range(0, 68, 17):
            x = round(20 - 17 * z / 82)
            for side in (-1, 1):
                ribbon(s, (-x*side, z), ((x-4)*side, z+17), y, wood[1])
            s.box(-x+3, y, z+17, x-3, y+4, z+17, wood[2])
    for x in (-5, 1):
        s.box(x, 0, 0, x, 4, 65, iron[0])
    for z in range(2, 65, 3):
        s.box(-5, 0, z, 1, 4, z, iron[1])
    s.box(-13, -17, 63, 13, 14, 64, wood[1])
    s.box(-13, -17, 65, 13, 14, 65, wood[3])
    s.box(-2, -3, 70, 2, 18, 88, iron[0])
    # Twelve paddles advance exactly one tooth every six frames.
    center = 87
    step = tau / 12
    for i in range(12):
        angle = step * (i + frame / 6)
        ribbon(s, (0, center), (34 * cos(angle), center + 23 * sin(angle)), 16, iron[0])
    for x in range(-38, 39):
        for dz in range(-26, 27):
            z = center + dz
            r = hypot(x, dz * 1.467)
            arc = (atan2(dz * 1.467, x) / step - frame / 6) % 1
            if 30 < r <= 31.7 or 20 < r < 21.3:
                s.box(x, 16, z, x, 20, z, iron[0])
            if 14 < r <= 38 and arc < .48 + .16 * r / 38:
                color = ['#322439', '#5d4344', '#956141', '#cf8350'][int((arc / .65) * 4)]
                if r > 35:
                    color = '#90392a'
                if r > 37:
                    color = '#eaac63'
                s.box(x, 16, z, x, 21, z, color)
    for r, color in [(6, iron[0]), (4, wood[4]), (2, iron[0])]:
        for x in range(-r, r+1):
            dz = round((r*r - x*x)**.5 / 1.467)
            s.box(x, 16, center-dz, x, 21, center+dz, color)
    return s


def wire():
    # Span the outermost left ceramic insulators on poles placed 235px apart.
    # Both curves start at x=-118, so this stack's pivot is 98px past a pole.
    s = Stack(236, 8, 74)
    for i in range(236):
        x = i - 118
        bend = 4 * (i / 235) * (1 - i / 235)
        for top, slack in [(73, 7), (67, 10)]:
            z = top - round(slack * bend)
            s.box(x, -2, z, x, 2, z, '#2b1d2b')
    return s


def local():
    # A storekeeper facing down the trail, with thumb hooked into his belt.
    palette = dict(K='#201828', B='#3c2330', W='#753e30', T='#b97346', G='#f3b966',
                   S='#fbac62', A='#b75b3e', D='#253042', V='#3a5159', R='#ac3024',
                   C='#dfad71', H='#ffe09c')
    rows = [
        '......GGGGGGG....',
        '.....GTWWWTWWB...',
        '.....GTKBBBBBB...',
        '...TTBBBBBBBBBTT.',
        '.GGWWWWWWWBBBBBBW',
        '....BWBWBBBBK....',
        '....GAKSAATBK....',
        '...GSAAAASKKK....',
        '....BKKKABBB.....',
        '.....TKKKBA......',
        '....RRWWRRB......',
        '...CVDHRDVCCT....',
        '..HCVKCRDDHCCT...',
        '..CCDKGDVDKCCT...',
        '..TCDDKDVDKTCC...',
        '..CTDKGDVDKTCB...',
        '..CSBKKDDSSTB....',
        '...BBWGGWBBA.....',
        '....DVDKKVVK.....',
        '....VDDKKDDK.....',
        '....VDDK.DVDK....',
        '....VDK..KDDK....',
        '...KDDK..KVDD....',
        '...BWBK...BWBB...',
        '...BWBK...KWBK...',
        '...BWKK...KWBK...',
        '..TWBBK...BWWBK..',
        '.BKKKKK...KKKKKB.',
    ]
    s = Stack(24, 16, len(rows))
    for z, row in enumerate(reversed(rows)):
        for i, pixel in enumerate(row):
            if pixel != '.':
                depth = 6 if z >= 23 else 4
                s.box(i-8, -depth, z, i-8, depth, z, palette[pixel])
    return s


def fire(frame):
    s = Stack(38, 26, 23)
    t = frame * tau / 8
    for i in range(13):
        a = i * tau / 13
        x, y = round(15 * cos(a)), round(10 * sin(a))
        s.ell(x, y, 0, 3, 3, 2 + i%2, '#4b2d35')
        s.ell(x - 1, y - 1, 2, 2, 3, 1, '#b25c38')
    s.ell(0, 0, 2, 12, 9, 2, '#fa4114')
    for sign in [-1, 1]:
        for i in range(-12, 13):
            y = round(i * sign * .55)
            z = 4 - abs(i) // 5
            s.box(i, y - 3, z - 1, i, y + 3, z + 1, wood[1])
            if i % 4:
                s.box(i, y - 3, z + 1, i, y + 3, z + 1, '#d34420')
    # Four tongues of flame lean downwind at different phases. Only
    # the gold cores are emissive so the red perimeter stays visible.
    for n, (x, y, h) in enumerate([(0, -4, 14), (6, 0, 9), (-5, 3, 10), (1, 5, 8)]):
        phase = t + n * 2.2
        height = h + round(2 * sin(phase))
        for j in range(height):
            f = j / height
            cx = x + round(f * (2 * cos(phase + 6 * f) - 3))
            r = round((1 - f) * 4)
            for dx in range(-r, r+1):
                intensity = 1 - (abs(dx) / 5 + f)
                col = '#ed4417'
                if intensity >= .2:
                    col = '#ff801b'
                if intensity >= .35:
                    col = '#ffbf36'
                if intensity >= .58:
                    col = '#fff6a2'
                s.box(cx+dx, y-2, 4+j, cx+dx, y+2, 4+j, col)
    for i in range(4):
        k = (frame + 3*i) % 8
        x = round((-8, 5, -4, 0)[i] - k * .8 + sin(t+i))
        z = 9 + k + i*2
        s.box(x, -2, z, x, 2, z, '#ffbf36' if k <= 4 else '#ed4417')
    return s


def build(add):
    add('cactus', saguaro())
    add('yucca', yucca(), sway=.21)
    add('sage', sage(), sway=.23)
    add('grass', grass(), sway=.63)
    add('rock', rock())
    add('snag', snag())
    add('fence', fence())
    add('pole', pole())
    add('wagon', wagon())
    add('barrel', barrel())
    add('lantern', lantern(), glow=['#fff3ac', '#ffcb52'])
    add('cross', cross())
    add('windmill', [windmill(i) for i in range(6)], fps=6)
    add('wire', wire())
    add('local', local())
    add('fire', [fire(i) for i in range(8)], fps=10, glow=['#ffbf36', '#fff6a2'])
