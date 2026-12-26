"""Builds the places one can find in the woods, as `objects_blender.py` builds the other objects.

    blender -b --factory-startup --python places_blender.py -- OUT [NAME ...]"""

import math
import pathlib
import random
import sys

sys.path.insert(0, str(pathlib.Path(__file__).parent))
import objects_blender as ob
from objects_blender import NEWER, OLD, Vector, box, material, mesh, pole, prism, steel, wood


# ---- What they are made of

GREY = dict(dark=(88, 76, 63), light=(146, 131, 112), name="old")
RUSTED = ((88, 56, 41), (140, 124, 110))
rusted = lambda: material("rust", *RUSTED, (1.1, 1.1, 1.1), 1.5, speck=0.35)
painted = lambda: material("rust1", (118, 74, 52), (176, 168, 152), (0.7, 0.7, 0.4), 3.0, speck=0.3)
concrete = lambda: material("slab", (112, 104, 92), (172, 166, 154), (1.2, 1.2, 1.2), 1.0, speck=0.3)
brick = lambda k: material(f"stone{k}", *(((112, 76, 54), (158, 118, 88)), ((122, 96, 70), (170, 140, 108)), ((98, 68, 52), (140, 104, 82)))[k], (3, 3, 3), 1.0, speck=0.3)


def vine(a, b, slack, r=0.045, m=None):
    """A bare stem from one point to another, never straight."""
    a, b = Vector(a), Vector(b)
    m = m or material("bark", (58, 48, 40), (104, 90, 76), (6, 6, 6), 1.2)
    n = 12
    waves = [(Vector([random.uniform(-1, 1) for _ in range(3)]) * slack / (1 + q), random.uniform(0, 6)) for q in range(3)]
    p = [a.lerp(b, k / n) + sum((w * math.sin(k / n * 4 * (q + 1) + c) * math.sin(math.pi * k / n) for q, (w, c) in enumerate(waves)), Vector()) for k in range(n + 1)]
    for k in range(n):
        pole(p[k], p[k + 1], r * (1 - 0.05 * k), m, r2=r * (0.95 - 0.05 * k), sides=4)


def cushions(a, b, wide, every=0.5, much=0.8, high=0.2):
    """Moss that has grown thick on something from one point to another."""
    a, b = Vector(a), Vector(b)
    m = material("moss", (34, 40, 20), (78, 84, 42), (5, 5, 5), 1.6, speck=0.5)
    n = max(1, round((b - a).length / every))
    for k in range(n):
        if random.random() < much:
            c = a.lerp(b, (k + random.uniform(0.2, 0.8)) / n)
            w = random.uniform(0.6, 1.25)
            rubble((c.x + random.uniform(-0.1, 0.1) * wide, c.y + random.uniform(-0.1, 0.1) * wide, c.z - high * 0.45), random.uniform(0, 9), (wide * w * 0.85, wide * w * random.uniform(0.6, 1.0), high * random.uniform(1.0, 1.7), 0.0), m, out=(0, 0, 1))


def beam(a, b, wide, deep, m, up=(0, 0, 1), **k):
    """A square piece from one point to another."""
    a, b = Vector(a), Vector(b)
    d = (b - a).normalized()
    side = d.cross(Vector(up))
    side = side.normalized() if side.length > 1e-3 else Vector((1, 0, 0))
    top = side.cross(d)
    v = [p + side * (s * wide / 2) + top * (t * deep / 2) for p in (a, b) for s in (-1, 1) for t in (-1, 1)]
    k.setdefault("local", [Vector((s * wide / 2, t * deep / 2, z)) for z in (0, (b - a).length) for s in (-1, 1) for t in (-1, 1)])
    k.setdefault("along", 2)
    return mesh(v, [(0, 1, 3, 2), (4, 6, 7, 5), (0, 4, 5, 1), (2, 3, 7, 6), (0, 2, 6, 4), (1, 5, 7, 3)], m, **k)


def angle_iron(a, b, w, m, up=(0, 0, 1), thick=0.05):
    """Two flanges at a right angle."""
    a, b = Vector(a), Vector(b)
    d = (b - a).normalized()
    side = d.cross(Vector(up))
    side = side.normalized() if side.length > 1e-3 else Vector((1, 0, 0))
    top = side.cross(d)
    beam(a, b, w, thick, m, up)
    beam(a + side * (w / 2) + top * (w / 2), b + side * (w / 2) + top * (w / 2), thick, w, m, up)


# ---- The fire tower. `fire_tower_walk` is where one can go on it, for the game.

FLIGHTS, RISE, RUN = 5, 9.0, 6.6
CAB = FLIGHTS * RISE
FOOT_HALF, TOP_HALF, CAB_HALF = 8.0, 4.4, 4.6
LANE, WIDE = 1.45, 2.5
half = lambda z: FOOT_HALF + (TOP_HALF - FOOT_HALF) * z / CAB


def flight(i):
    """Where a flight begins and ends, and its lane."""
    s = 1 if i % 2 == 0 else -1
    # The last one is steeper, so that there is room in the cab where it ends.
    end = RUN / 2 - (1.4 if i + 1 == FLIGHTS else 0)
    return (-s * RUN / 2, i * RISE), (s * end, (i + 1) * RISE), -s * LANE


def fire_tower():
    m, paint = rusted(), painted()
    corners = [(-1, -1), (1, -1), (1, 1), (-1, 1)]
    at = lambda c, z: Vector((c[0] * half(z), c[1] * half(z), z))
    levels = [2.5] + [RISE * k for k in range(1, FLIGHTS + 1)]
    for c in corners:
        # Legs, on concrete
        a, b = at(c, 2.5), at(c, CAB)
        beam(a, b, 0.54, 0.07, m, (c[0], c[1], 0))
        beam(a, b, 0.07, 0.54, m, (c[0], c[1], 0))
        angle_iron(a, b, 0.48, m, (c[0], 0, 0.2))
        p = at(c, 1.2)
        box((2.7, 2.7, 3.4), (p.x, p.y, 0.8), concrete(), turn=(random.uniform(-0.03, 0.03), random.uniform(-0.03, 0.03), 0), bevel=0.16, segments=2)
        box((0.9, 0.9, 0.1), (a.x, a.y, 2.54), m, bevel=0.01)
        for s in (-1, 1):
            for t in (-1, 1):
                pole((a.x + s * 0.34, a.y + t * 0.34, 2.5), (a.x + s * 0.34, a.y + t * 0.34, 2.72), 0.05, m, sides=6)
    for n in range(4):
        c, d = corners[n], corners[(n + 1) % 4]
        out = Vector((c[0] + d[0], c[1] + d[1], 0)).normalized()
        for k in range(FLIGHTS):
            z0, z1 = levels[k], levels[k + 1]
            # The way in is at the front of the lowest storey.
            way_in = k == 0 and n == 3
            angle_iron(at(c, z1), at(d, z1), 0.26, m)
            if way_in:
                for q, r in ((c, d), (d, c)):
                    angle_iron(at(q, z1), at(q, z1 - 3.4) * 0.72 + at(r, z1 - 3.4) * 0.28 + Vector((0, 0, 3.3)), 0.14, m, out)
                continue
            angle_iron(at(c, z0), at(d, z1), 0.24, m, out)
            angle_iron(at(d, z0) - out * 0.12, at(c, z1) - out * 0.12, 0.24, m, out)
            x = at(c, z0).lerp(at(d, z1), half(z0) / (half(z0) + half(z1)))
            box((0.55 if out.x == 0 else 0.07, 0.07 if out.x == 0 else 0.55, 0.55), x, m, bevel=0)
            # Plates where they meet
            for q in (c, d):
                e = at(q, z1) + (at(d if q == c else c, z1) - at(q, z1)).normalized() * 0.32
                box((0.7 if out.x == 0 else 0.06, 0.06 if out.x == 0 else 0.7, 0.62), e + out * 0.04, m, bevel=0)
    grate = material("rust2", (74, 48, 36), (122, 92, 70), (2, 2, 2), 1.2, speck=0.3)
    # Stairs: two sides, treads that one sees through between, and rails
    for i in range(FLIGHTS):
        (x0, z0), (x1, z1), y = flight(i)
        s = 1 if x1 > x0 else -1
        steps = 12
        for t in (-1, 1):
            e = y + t * WIDE / 2
            beam((x0, e, z0 + 0.02), (x1, e, z1 - 0.1), 0.07, 0.62, m)
            for h, r in ((3.2, 0.06), (1.7, 0.045)):
                pole((x0, e, z0 + h), (x1, e, z1 + h), r, m, sides=6)
            for k in range(4):
                u = (k + 0.35) / 3.7
                q = (x0 + (x1 - x0) * u, e, z0 + (z1 - z0) * u)
                pole(q, (q[0], e, q[2] + 3.2), 0.05, m, sides=6)
        for k in range(steps):
            u = (k + 1) / steps
            z = z0 + (z1 - z0) * u
            x = x0 + (x1 - x0) * (u - 0.5 / steps)
            for g in range(3):
                box((0.17, WIDE - 0.05, 0.07), (x + s * (g - 1) * 0.23, y, z - 0.04), grate, bevel=0, along=1)
            box((0.05, WIDE - 0.05, 0.16), (x - s * 0.33, y, z - 0.07), grate, bevel=0, along=1)
        if i + 1 == FLIGHTS:
            continue
        # The landing between this flight and the next
        a, b = sorted((x1, x1 + s * 3.0))
        yy = LANE + WIDE / 2
        n = 14
        for k in range(n):
            box((3.0 / n - 0.045, 2 * yy, 0.09), (a + (k + 0.5) * 3.0 / n, 0, z1 - 0.05), grate, bevel=0, along=1)
        for v in (-yy, yy):
            beam((a, v, z1 - 0.2), (b, v, z1 - 0.2), 0.07, 0.34, m)
        for x in (a, b):
            beam((x, -yy, z1 - 0.2), (x, yy, z1 - 0.2), 0.07, 0.34, m)
        far = x1 + s * 3.0
        # Struts to the frame, and beams across it that carry the landing
        for v in (-yy, yy):
            h = half(z1)
            beam((x1, v, z1 - 0.42), (x1, math.copysign(h, v), z1 - 0.1), 0.12, 0.2, m)
            angle_iron((far, v, z1 - 0.35), (s * half(z1 - 3), v, z1 - 3.0), 0.12, m, (0, 1, 0))
            for x in (a + 0.05, (a + b) / 2, b - 0.05):
                pole((x, v, z1), (x, v, z1 + 3.4), 0.05, m, sides=6)
            for h, r in ((3.4, 0.06), (1.8, 0.045)):
                pole((a, v, z1 + h), (b, v, z1 + h), r, m, sides=6)
        for v in (-yy / 3, yy / 3):
            pole((far, v, z1), (far, v, z1 + 3.4), 0.05, m, sides=6)
        for h, r in ((3.4, 0.06), (1.8, 0.045)):
            pole((far, -yy, z1 + h), (far, yy, z1 + h), r, m, sides=6)
    cab(m, paint)


def hatch():
    """The hole in the floor of the cab: its lowest and highest x and y."""
    (x0, _), (x1, _), y = flight(FLIGHTS - 1)
    s = 1 if x1 > x0 else -1
    a, b = sorted((x0 + s * 0.2, x1))
    return a, b, y - WIDE / 2 - 0.05, y + WIDE / 2 + 0.05


def cab(m, paint):
    h, z = CAB_HALF, CAB
    a, b, c, d = hatch()
    boards = wood(0, **GREY)
    n = 18
    for k in range(n):
        w = 2 * h / n
        y = -h + (k + 0.5) * w
        spans = [(-h, h)] if y + w / 2 < c or y - w / 2 > d else [(-h, a), (b, h)]
        for p, q in spans:
            if q - p > 0.1:
                box((q - p, w - 0.03, 0.14), ((p + q) / 2, y, z - 0.07), boards, bevel=0.012)
    for y in (-h + 0.1, -h / 3, h / 3, h - 0.1):
        if not c < y < d:
            beam((-h, y, z - 0.35), (h, y, z - 0.35), 0.14, 0.4, m)
    for x in (-h, h):
        beam((x, -h, z - 0.35), (x, h, z - 0.35), 0.14, 0.45, m)
    # A rail along the hole, but not where one comes up
    s = 1 if flight(FLIGHTS - 1)[1][0] > 0 else -1
    inner = c if abs(c) < abs(d) else d
    start = a if s > 0 else b
    for hh, r in ((3.0, 0.06), (1.6, 0.045)):
        pole((a, inner, z + hh), (b - 0.1 if s > 0 else b, inner, z + hh), r, m, sides=6)
        pole((start, c, z + hh), (start, d, z + hh), r, m, sides=6)
    for x in (a, (a + b) / 2, b - 0.1):
        pole((x, inner, z), (x, inner, z + 3.0), 0.05, m, sides=6)
    # The parapet: sheets with a bent edge, some of the paint left, and a sill to lay a rifle on
    top = z + 3.35
    for k in range(4):
        w = k * math.pi / 2
        turn = lambda x, y: (x * math.cos(w) - y * math.sin(w), x * math.sin(w) + y * math.cos(w))
        for j in range(3):
            x = -h + (j + 0.5) * 2 * h / 3
            box((2 * h / 3, 0.06, 3.5), (*turn(x, -h), z + 1.55), paint, turn=(0, 0, w), bevel=0, along=2)
            for q in range(5):
                for e in (z + 0.0, z + 3.05):
                    p = turn(-h + (j + (q + 0.5) / 5) * 2 * h / 3, -h - 0.05)
                    box((0.07, 0.05, 0.07), (*p, e), m, turn=(0, 0, w), bevel=0.01)
        # Where the paint has flaked off, in large and small patches with drips
        flakes = material("rust4", (66, 40, 30), (112, 72, 54), (2.5, 2.5, 1.2), 1.6, speck=0.4)
        for q in range(16):
            big = q < 4
            size = random.uniform(0.75, 1.25) if big else random.uniform(0.1, 0.38)
            cx = -h + 1.3 + q * (2 * h - 2.6) / 3 + random.uniform(-0.4, 0.4) if big else random.uniform(-h + 0.4, h - 0.4)
            cz = z + random.uniform(0.9, 2.2)
            rim = []
            for g in range(18):
                e = g / 18 * math.tau
                k = size * (0.85 + 0.16 * math.sin(3 * e + q) + 0.1 * math.sin(5 * e + 2 * q) + random.uniform(-0.06, 0.06))
                u, y = cx + k * math.cos(e), cz + k * math.sin(e) * (1.35 if math.sin(e) < 0 else 0.9)
                rim.append((*turn(max(-h + 0.06, min(h - 0.06, u)), -h - 0.055), max(z - 0.12, min(z + 3.2, y))))
            mesh([(*turn(cx, -h - 0.055), cz)] + rim, [(0, g + 1, (g + 1) % 18 + 1) for g in range(18)], flakes)
        box((2 * h + 0.2, 0.44, 0.1), (*turn(0, -h), top), wood(0 if k % 2 == 0 else 1, **GREY), turn=(0, 0, w), bevel=0.03, along=0)
        for x in (-h + 0.12,):
            p = turn(x, -h + 0.12)
            box((0.4, 0.4, 7.9 - 3.4), (*p, z + 3.4 + 2.25), m, bevel=0.02)
        p = turn(0, -h + 0.08)
        box((0.28, 0.2, 4.5), (*p, z + 3.4 + 2.25), m, bevel=0.01)
        a_, b_ = turn(-h, -h + 0.12), turn(h, -h + 0.12)
        beam((*a_, z + 7.85), (*b_, z + 7.85), 0.2, 0.3, m)
        # The roof: four slopes of sheets, over rafters
        e = h + 0.95
        v = [(*turn(-e, -e), z + 7.7), (*turn(e, -e), z + 7.7), (0, 0, z + 10.4)]
        lid = mesh([Vector(q) for q in v] + [Vector(q) - Vector((0, 0, 0.09)) for q in v], [(0, 1, 2), (5, 4, 3), (0, 3, 4, 1), (1, 4, 5, 2), (2, 5, 3, 0)], material("rust3", (96, 56, 38), (140, 116, 96), (1.2, 1.2, 1.2), 1.4, speck=0.3))
        for j in range(-3, 4):
            x = j * e / 3.5
            up = 1 - abs(x) / e
            q0, q1 = Vector((*turn(x, -e), z + 7.76)), Vector((*turn(x, -e + e * up), z + 7.76 + 2.7 * up))
            if up > 0.1:
                beam(q0, q1, 0.09, 0.1, m)
        beam((*turn(-e, -e), z + 7.76), (0, 0, z + 10.46), 0.24, 0.1, m)
        beam((*turn(-e, -e), z + 7.6), (0, 0, z + 10.28), 0.14, 0.24, wood(0, **GREY))
    pole((0, 0, z + 10.3), (0, 0, z + 12.6), 0.06, m, r2=0.03, sides=6)
    # What the watchman left: the stand of the fire finder, a stool and a crate
    x, y = -s * 0.2, -inner / abs(inner) * 2.5
    pole((x, y, z), (x, y, z + 2.9), 0.16, wood(2, **OLD), sides=8)
    pole((x, y, z + 2.9), (x, y, z + 3.0), 1.0, m, sides=24)
    pole((x, y, z + 3.0), (x, y, z + 3.04), 0.86, material("map", (170, 156, 122), (204, 192, 160), (2, 2, 2), 0.9, speck=0.2), sides=24)
    beam((x - 0.8, y, z + 3.12), (x + 0.8, y, z + 3.12), 0.06, 0.14, m)


def fire_tower_walk():
    """Flat pieces one can be on, with room for the shoulders: four corners each, in feet."""
    out = []
    r = 0.62
    for i in range(FLIGHTS):
        (x0, z0), (x1, z1), y = flight(i)
        s = 1 if x1 > x0 else -1
        if i == 0:
            # From the ground in front of the lowest step.
            out.append([(x0 - s * 3.4, y - r, 0), (x0, y - r, 0), (x0, y + r, 0), (x0 - s * 3.4, y + r, 0)])
        out.append([(x0, y - r, z0), (x1, y - r, z1), (x1, y + r, z1), (x0, y + r, z0)])
        if i + 1 < FLIGHTS:
            e = LANE + r
            out.append([(x1, -e, z1), (x1 + s * 2.2, -e, z1), (x1 + s * 2.2, e, z1), (x1, e, z1)])
        else:
            h = CAB_HALF - 1.0
            a, b, c, d = hatch()
            # Beyond the head of the stairs, and beside the hole.
            out.append([(x1, -h, z1), (s * h, -h, z1), (s * h, h, z1), (x1, h, z1)])
            t = -1 if y > 0 else 1
            inner = (c if y > 0 else d) + t * 0.9
            out.append([(-s * h, inner, z1), (s * h, inner, z1), (s * h, t * h, z1), (-s * h, t * h, z1)])
    return out


# ---- The farmhouse. Its porch looks to -y, its ridge runs along x and its chimney is at -x.

LX, FRONT, BACK, FLOOR = 13.0, -8.0, 8.0, 1.42
PORCH, LEAN = -14.4, 15.5
EAVE, RIDGE = 10.2, 15.6
planks = lambda along: material(f"planks{'' if along == 0 else along}", *(((86, 60, 45), (150, 118, 94)) if along == 0 else ((90, 80, 69), (164, 148, 130))), (2.4, 2.4, 0.35), 1.3, speck=0.45)
# Zinc above, more rust below, and most of it on the porch
tin = lambda k=0: material(f"tin{k}", *(((98, 78, 67), (142, 141, 140)), ((74, 48, 38), (128, 104, 91)), ((68, 43, 35), (114, 85, 73)))[k], (0.5, 0.25, 0.5), 2.2, speck=0.35)
# Openings: along the wall from where to where, and how high over the floor.
DOOR, WINDOW = (0.0, 7.1), (2.7, 6.5)
FRONT_HOLES = [(-1.9, 1.9, *DOOR), (-9.2, -6.2, *WINDOW), (6.2, 9.2, *WINDOW)]
MIDDLE_HOLES = [(-7.6, -3.8, *DOOR), (5.0, 8.8, *DOOR)]
BACK_HOLES = [(-9.0, -6.2, *WINDOW), (-1.9, 1.9, *DOOR), (6.4, 9.2, *WINDOW)]
LEFT_HOLES = [(-6.6, -4.0, *WINDOW), (4.0, 6.6, *WINDOW), (10.0, 12.6, *WINDOW)]
RIGHT_HOLES = [(-5.6, -2.6, *WINDOW), (2.6, 5.6, *WINDOW), (10.0, 12.6, *WINDOW)]
WALL_HOLES = [(-6.4, -2.6, *DOOR)]


def height(y):
    """Of the roof over a place."""
    if y < FRONT:
        return EAVE - 0.55 + (y - FRONT) * 0.27
    if y > BACK:
        return EAVE - (y - BACK) * 0.2
    return RIDGE - (RIDGE - EAVE) * abs(y) / BACK


def boarded(along, at, a, b, top, holes, out, inner=False, batten=True):
    """A wall of upright boards with battens over their gaps, from a to b along x (0) or y (1). `top`:
    how high it is at a place. Some boards are short, slipped or gone."""
    m = planks(along)
    place = lambda u, d, z: (u, at + d, z) if along == 0 else (at + d, u, z)
    n = round((b - a) / 0.86)
    w = (b - a) / n
    edges = sorted({q for h in holes for q in h[:2]})
    for k in range(n):
        u = a + (k + 0.5) * w
        spans = [(FLOOR - (0.35 if not inner else 0), top(u))]
        for h in holes:
            if h[0] - 0.05 < u < h[1] + 0.05:
                lo, hi = FLOOR + h[2], FLOOR + h[3]
                spans = [q for s_, e in spans for q in ((s_, min(e, lo)), (max(s_, hi), e))]
        for z0, z1 in spans:
            if z1 - z0 < 0.15:
                continue
            z1 -= random.uniform(0, 0.10)
            low = random.random()
            z0 += 0.0 if low > 0.10 or z1 - z0 < 5 or inner else random.uniform(0.2, 0.7)
            tilt = random.uniform(-0.004, 0.004) if random.random() > 0.06 else random.uniform(-0.02, 0.02)
            size = (w - 0.035, 0.11, z1 - z0) if along == 0 else (0.11, w - 0.035, z1 - z0)
            box(size, place(u, random.uniform(-0.02, 0.02), (z0 + z1) / 2), m, turn=(tilt, 0, 0) if along else (0, tilt, 0), bevel=0, along=2)
            if batten and random.random() > 0.05 and not any(abs(u + w / 2 - e) < 0.25 for e in edges):
                size = (0.17, 0.07, z1 - z0) if along == 0 else (0.07, 0.17, z1 - z0)
                box(size, place(u + w / 2, out * 0.09, (z0 + z1) / 2), m, bevel=0, along=2)
    # Frames, with what is left of the sashes
    for h in holes:
        lo, hi = FLOOR + h[2], FLOOR + h[3]
        size = lambda x, d, z: (x, d, z) if along == 0 else (d, x, z)
        for u in h[:2]:
            box(size(0.3, 0.42, hi - lo + 0.3), place(u, out * 0.04, (lo + hi) / 2), wood(2, **GREY), bevel=0.02)
        mid = (h[0] + h[1]) / 2
        box(size(h[1] - h[0] + 0.7, 0.46, 0.34), place(mid, out * 0.05, hi + 0.1), wood(along, **GREY), bevel=0.02)
        if h[2] > 0:
            box(size(h[1] - h[0] + 0.8, 0.66, 0.14), place(mid, out * 0.1, lo - 0.04), wood(along, **GREY), bevel=0.02)
            if random.random() < 0.7:
                # The upper sash hangs on, without its glass.
                z = hi - 0.85
                for du, dz, x, y in ((0, 0.72, h[1] - h[0] - 0.3, 0.1), (0, -0.72, h[1] - h[0] - 0.3, 0.12), (0, 0, 0.07, 1.4), (0, 0, h[1] - h[0] - 0.3, 0.06)):
                    box(size(x, 0.08, y), place(mid + du, 0, z + dz), wood(along if x > 0.2 else 2, **GREY), bevel=0)


def brickwork(x0, x1, y0, y1, z0, z1, row=0.27, long=0.74, rough=0.03):
    """Bricks all around a block, with worn mortar."""
    mortar = material("chink", (128, 114, 96), (164, 150, 130), (3, 3, 3), 1.0)
    box((x1 - x0 - 0.07, y1 - y0 - 0.07, z1 - z0 - 0.02), ((x0 + x1) / 2, (y0 + y1) / 2, (z0 + z1) / 2), mortar, bevel=0)
    for j in range(max(1, round((z1 - z0) / row))):
        z = z0 + (j + 0.5) * row
        for along, a, b, faces in ((0, x0, x1, (y0, y1)), (1, y0, y1, (x0, x1))):
            n = max(1, round((b - a) / long))
            w = (b - a) / n
            for f in faces:
                inward = 1 if f == faces[0] else -1
                for k in range(n + j % 2):
                    p, q = max(a, a + (k - 0.5 * (j % 2)) * w), min(b, a + (k + 1 - 0.5 * (j % 2)) * w)
                    if q - p < 0.1 or random.random() < rough * 0.6:
                        continue
                    # One raised face, so that it takes a single piece of the skin
                    deep, tilt = random.uniform(0, min(rough, 0.045)), random.uniform(-0.012, 0.012)
                    v = []
                    for out, less in ((0.05, 0.012), (-0.02 + deep, 0.045)):
                        for u, h in ((p + less, -1), (q - less, -1), (q - less, 1), (p + less, 1)):
                            at = [u, f + inward * out]
                            v.append((*(at[::-1] if along else at), z + h * (row / 2 - less) + tilt * h))
                    o = mesh(v, [(4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)], brick(random.choice((0, 1, 1, 2))))
                    if o.data.polygons[0].normal[1 - along] * inward > 0:
                        o.data.flip_normals()


def sheets(x0, x1, y0, y1, lift=0.0, m=None, gone=(), ends=None):
    """Tin on a slope: overlapping sheets with ridges that run down it."""
    m = m or [tin()]
    n = round((x1 - x0) / 2.1)
    w = (x1 - x0) / n
    z0, z1 = ends or (height(y0), height(y1 - 1e-4))
    d = Vector((0, y1 - y0, z1 - z0))
    up = Vector((0, -d.z, d.y)).normalized()
    if up.z < 0:
        up = -up
    for k in range(n):
        if k in gone:
            continue
        a, b = x0 + k * w - 0.05, x0 + (k + 1) * w + 0.05
        slip = Vector((0, 0, 0)) if random.random() > 0.15 else d.normalized() * random.uniform(-0.14, 0.14)
        tilt = random.uniform(-0.03, 0.03)
        waves = 14
        v = []
        for e, base in ((0, Vector((0, y0, z0))), (1, Vector((0, y1, z1)))):
            for i in range(waves + 1):
                x = a + (b - a) * i / waves
                h = 0.05 * math.cos(i * math.pi) + 0.03 * (k % 2) + lift + tilt * (i / waves - 0.5) * (1 - e) + (random.uniform(0, 0.10) if e == (0 if z0 < z1 else 1) and random.random() < 0.12 else 0)
                v.append(Vector((x, 0, 0)) + base + slip + up * (0.12 + h))
        c = waves + 1
        v += [p - up * 0.03 for p in v]
        f = [(i, i + 1, i + 1 + c, i + c) for i in range(waves)] + [(i + 2 * c, i + 3 * c, i + 1 + 3 * c, i + 1 + 2 * c) for i in range(waves)]
        f += [(i, i + 2 * c, i + 1 + 2 * c, i + 1) for i in range(waves)] + [(i + c, i + 1 + c, i + 1 + 3 * c, i + 3 * c) for i in range(waves)]
        mesh(v, f, random.choice(m), along=1)


def farmhouse():
    grey = lambda along: wood(along, **GREY)
    # Brick piers, sills and the floor
    for x in (-LX + 0.6, -LX / 3, LX / 3, LX - 0.6):
        for y in (PORCH + 0.7, FRONT, 0, BACK, LEAN - 0.6):
            if x in (-LX / 3, LX / 3) and y in (0, BACK):
                continue
            brickwork(x - 0.7, x + 0.7, y - 0.6, y + 0.6, -0.55, FLOOR - 0.42, rough=0.06)
    for y in (PORCH + 0.35, FRONT, 0, BACK, LEAN):
        box((2 * LX, 0.34, 0.44), (0, y, FLOOR - 0.32), grey(0), bevel=0.02)
    for x in (-LX, LX):
        box((0.34, LEAN - PORCH, 0.44), (x, (LEAN + PORCH) / 2, FLOOR - 0.34), grey(1), bevel=0.02)
    n = 34
    for k in range(n):
        w = 2 * LX / n
        x = -LX + (k + 0.5) * w
        y0 = PORCH + (random.uniform(-0.15, 0.2) if random.random() > 0.35 else random.uniform(0.2, 1.1))
        # The porch has lost a board or two.
        if k in (24, 9):
            y0 = PORCH + random.uniform(3.0, 5.5)
        box((w - 0.04, FRONT - y0, 0.13), (x, (FRONT + y0) / 2, FLOOR - 0.065 + random.uniform(-0.01, 0.015)), grey(1), turn=(random.uniform(-0.012, 0.012), random.uniform(-0.04, 0.04), 0), bevel=0)
    # Steps before the door, a little out of place
    for k, (y, z) in enumerate(((PORCH - 0.55, 0.92), (PORCH - 1.5, 0.46))):
        box((4.6, 1.0, 0.16), (0.06 * k, y, z), grey(0), turn=(0, 0.012 * (1 - 2 * k), 0.02), bevel=0.02)
    for x in (-2.0, 2.0):
        box((0.18, 1.9, 0.5), (x, PORCH - 0.95, 0.42), grey(1), turn=(0.42, 0, 0), bevel=0.02)
    # Walls
    boarded(0, FRONT, -LX, LX, lambda u: height(FRONT) - 0.3, FRONT_HOLES, -1)
    boarded(0, LEAN, -LX, LX, lambda u: height(LEAN) - 0.05, BACK_HOLES, 1)
    boarded(1, -LX, FRONT, LEAN, lambda u: height(u) - 0.08, LEFT_HOLES, -1)
    boarded(1, LX, FRONT, LEAN, lambda u: height(u) - 0.08, RIGHT_HOLES, 1)
    for x in (-LX, LX):
        for y in (FRONT, BACK, LEAN):
            box((0.42, 0.42, height(y) - FLOOR), (x, y, (height(y) + FLOOR) / 2 - 0.1), grey(2), bevel=0.02)
    # Porch: posts, a beam and what is left of the rail
    edge = PORCH + 0.45
    for x, lean in ((-LX + 0.3, 0.0), (-4.3, 0.012), (4.3, -0.02), (LX - 0.3, 0.015)):
        z = height(edge) - 0.45
        box((0.42, 0.42, z - FLOOR), (x, edge, (z + FLOOR) / 2), grey(2), turn=(0, lean, 0), bevel=0.03)
    box((2 * LX, 0.36, 0.46), (0, edge, height(edge) - 0.3), grey(0), bevel=0.02)
    # Its ends are closed under the roof, and a seam runs across the gables
    for x in (-LX, LX):
        n = 7
        for k in range(n):
            y = edge + (k + 0.5) * (FRONT - edge) / n
            low = height(edge) - 0.45 + random.uniform(-0.05, 0.12)
            box((0.1, (FRONT - edge) / n - 0.04, height(y) - 0.1 - low), (x, y, (height(y) - 0.1 + low) / 2), planks(1), bevel=0, along=2)
        box((0.09, BACK - FRONT, 0.24), (x + math.copysign(0.14, x), 0, EAVE - 0.4), grey(1), bevel=0)
    # A pole that leans on the corner
    pole((-LX - 3.0, edge - 1.0, 0.0), (-LX + 0.15, edge - 0.25, FLOOR + 2.9), 0.09, grey(2), sides=7, rough=0.1, rings=3)
    beam((LX - 0.5, edge, FLOOR + 3.0), (6.2, edge - 0.2, FLOOR + 0.15), 0.16, 0.26, grey(0))
    # Rafters, laths and the tin
    for k in range(14):
        x = -LX + k * 2 * LX / 13
        for a, b in ((PORCH + 0.2, FRONT - 0.01), (0, FRONT), (0, BACK), (BACK + 0.01, LEAN + 0.8)):
            beam((x, a, height(a) - 0.16), (x, b, height(b) - 0.16), 0.17, 0.34, grey(1))
        if 0 < k < 13 and k % 2 == 0:
            box((0.17, BACK - FRONT, 0.4), (x, 0, EAVE - 0.35), grey(1), bevel=0)
    y = PORCH - 0.2
    while y < LEAN + 0.7:
        if abs(y) > 0.3:
            box((2 * LX + 1.6, 0.34, 0.07), (0, y, height(y) + 0.04), grey(0), turn=(math.atan2(height(y + 0.01) - height(y - 0.01), 0.02), 0, 0) if abs(abs(y) - 8) > 0.02 else (0, 0, 0), bevel=0)
        y += 1.55
    out = LX + 0.9
    # One sheet has gone from the back, where light falls in.
    slope = (RIDGE - EAVE) / BACK
    zinc, rusty, porch = [tin(0)], [tin(1), tin(1), tin(0)], [tin(2), tin(2), tin(1)]
    for a, b, lift, gone, m, ends in ((PORCH - 0.7, FRONT - 0.01, 0, (), porch, None), (FRONT - 0.6, -3.9, 0.02, (), rusty, (EAVE - 0.6 * slope, EAVE + (FRONT + 3.9) * -slope)), (-4.3, 0, 0.05, (), zinc, None), (0, 4.3, 0.05, (8,), zinc, None), (3.9, BACK + 0.4, 0.02, (), rusty, (height(3.9), EAVE - 0.4 * slope)), (BACK - 0.2, LEAN + 0.9, 0.0, (3,), rusty, None)):
        sheets(-out, out, a, b, lift, m, gone, ends)
    for s in (-1, 1):
        beam((-out, s * 0.42, RIDGE + 0.12), (out, s * 0.42, RIDGE + 0.12), 0.95, 0.05, tin(1), (0, s * 0.62, 1))
    for x in (-out + 0.08, out - 0.08):
        for a, b in ((0, FRONT - 0.5), (0, BACK), (BACK, LEAN + 0.8), (FRONT, PORCH - 0.6)):
            beam((x, a, height(a if a != FRONT else a - 0.01) - 0.12), (x, b, height(b) - 0.12), 0.14, 0.5, grey(1))
    # The chimney: field stones under crumbling mortar that gets narrower, with bricks at the top
    c = -LX - 1.15
    tan = (((116, 92, 66), (164, 136, 104)), ((104, 74, 50), (150, 114, 80)), ((124, 104, 78), (172, 148, 116)))
    wall = ((128, 104, 76), (178, 154, 122))
    for low, high, d, w in ((-0.2, 4.6, 1.15, 2.6), (4.2, 7.6, 1.05, 2.3), (7.2, 10.6, 0.98, 1.85), (10.2, 13.6, 0.92, 1.55)):
        pile(c - d, c + 0.95, -w, w, lambda x, y: high + 0.2 * math.sin(5 * y + x), low, tan, wall, "chink", 0.1, 0.25, flush=True)
    brickwork(c - 0.88, c + 0.9, -1.4, 1.4, 13.5, RIDGE + 0.9, rough=0.1)
    brickwork(c - 0.8, c + 0.5, -1.3, 0.7, RIDGE + 0.9, RIDGE + 1.6, rough=0.3)
    # Bare brush climbs it and the porch
    for k in range(16):
        y = random.uniform(-3.4, 3.4)
        vine((c - 1.5 - random.uniform(0, 1.5), y, 0), (c - 1.1, y * 0.7 + random.uniform(-0.8, 0.8), random.uniform(2.5, 6.5)), 0.4, 0.035)
    for k in range(9):
        x = random.uniform(5.0, 12.5)
        vine((x, PORCH - 0.7, 0), (x + random.uniform(-1.5, 1.5), PORCH + 0.3, random.uniform(2.5, 5.0)), 0.4, 0.03)


def farmhouse_inside():
    grey, old = (lambda a: wood(a, **GREY)), (lambda a: wood(a, **OLD))
    iron = material("iron", (38, 32, 28), (74, 56, 44), (3, 3, 3), 1.2)
    f = FLOOR
    n = 34
    for k in range(n):
        w = 2 * LX / n
        x = -LX + (k + 0.5) * w
        for a, b in ((FRONT, 0), (0, BACK), (BACK, LEAN)):
            box((w - 0.03, b - a, 0.13), (x, (a + b) / 2, f - 0.06 + random.uniform(-0.008, 0.01)), old(1), bevel=0)
    # The walls between the rooms, and what is left of the boards inside the outer ones
    boarded(0, BACK, -LX + 0.3, LX - 0.3, lambda u: EAVE - 0.2, MIDDLE_HOLES, 1, inner=True, batten=False)
    boarded(1, 2.9, FRONT + 0.2, BACK - 0.1, lambda u: 10.2, WALL_HOLES, 1, inner=True, batten=False)
    pale = [material(f"gable{k}", d, l, (3, 0.5, 3), 1.2, speck=0.5) for k, (d, l) in enumerate((((88, 80, 66), (124, 114, 96)), ((74, 80, 72), (106, 110, 99))))]
    def lining(along, at, a, b, holes, m, high=8.6):
        z = f + 0.45
        while z < f + high:
            cuts = sorted(h for h in holes if f + h[2] - 0.3 < z < f + h[3] + 0.35)
            u, spans = a, []
            for h in cuts:
                spans.append((u, h[0] - 0.12))
                u = h[1] + 0.12
            for p, q in spans + [(u, b)]:
                if q - p < 0.3 or random.random() < 0.10:
                    continue
                if random.random() < 0.14 and q - p > 3:
                    q -= random.uniform(0.8, (q - p) * 0.6)
                c, size = ((p + q) / 2, at, z), (q - p, 0.09, 0.82)
                if along:
                    c, size = (at, (p + q) / 2, z), (0.09, q - p, 0.82)
                box(size, c, m, turn=(0, random.uniform(-0.004, 0.004), 0) if along == 0 else (random.uniform(-0.004, 0.004), 0, 0), bevel=0, along=along)
            z += 0.86
    lining(0, FRONT + 0.26, -LX + 0.35, 2.75, FRONT_HOLES, pale[0])
    lining(1, -LX + 0.26, FRONT + 0.35, BACK - 0.2, LEFT_HOLES + [(-2.3, 2.3, 0, 4.2)], pale[0])
    lining(0, FRONT + 0.26, 3.05, LX - 0.35, FRONT_HOLES, pale[1])
    lining(1, LX - 0.26, FRONT + 0.35, BACK - 0.2, RIGHT_HOLES, pale[1])
    # Old newspapers on the boards, against the draught
    paper = [material(f"paper{k}", d, l, (5, 5, 5), 0.9, speck=0.35) for k, (d, l) in enumerate((((158, 142, 108), (196, 182, 146)), ((140, 122, 90), (180, 160, 124))))]
    ink = material("ink", (76, 68, 58), (112, 102, 86), (6, 6, 6))
    for k in range(15):
        y, z = random.choice((-7.0, -3.2, 2.9, 7.0)) + random.uniform(-0.5, 0.5), f + random.uniform(2.5, 7.6)
        if any(h[0] - 0.6 < y < h[1] + 0.6 and h[2] - 1.1 < z - f < h[3] + 1.1 for h in LEFT_HOLES):
            continue
        a = random.uniform(-0.08, 0.08)
        box((0.012, 1.15, 1.6), (-LX + 0.33, y, z), paper[k % 2], turn=(a, 0, 0), bevel=0)
        for j in range(9):
            box((0.004, 0.42, 0.05), (-LX + 0.342, y - 0.27 + 0.54 * (j % 2), z + 0.55 - 0.13 * j), ink, turn=(a, 0, 0), bevel=0)
    # The hearth, with a mantelpiece
    brickwork(-LX - 0.1, -LX + 0.75, -2.2, -1.5, f, f + 4.6, rough=0.05)
    brickwork(-LX - 0.1, -LX + 0.75, 1.5, 2.2, f, f + 4.6, rough=0.05)
    brickwork(-LX - 0.1, -LX + 0.75, -2.2, 2.2, f + 3.5, f + 4.6, rough=0.05)
    soot = material("inside", (14, 12, 11), (34, 28, 24), (2, 2, 2))
    box((0.1, 3.3, 3.6), (-LX + 0.2, 0, f + 1.75), soot, bevel=0)
    box((2.4, 5.0, 0.12), (-LX + 1.5, 0, f + 0.03), material("slab", (96, 86, 76), (134, 122, 108), (1, 1, 1), speck=0.3), bevel=0.03)
    box((1.35, 6.4, 0.26), (-LX + 0.85, 0, f + 4.75), grey(1), turn=(0.015, 0, 0), bevel=0.04)
    for k in range(5):
        a = random.uniform(-0.6, 0.6)
        pole((-LX + 0.6 + 0.12 * k, -0.9, f + 0.2 + 0.1 * (k % 3)), (-LX + 0.7 + 0.1 * k, 0.9 + a, f + 0.22 + 0.08 * (k % 2)), 0.12, wood(1, **ob.BARK), sides=7)
    glass_ = [material(f"jar{k}", d, l, (2, 2, 2), 0.8) for k, (d, l) in enumerate((((70, 96, 84), (118, 146, 130)), ((98, 66, 36), (142, 100, 58)), ((126, 138, 138), (168, 180, 176))))]
    def bottle(x, y, z, k, h=0.7):
        pole((x, y, z), (x, y, z + h * 0.6), 0.13, glass_[k], sides=10)
        pole((x, y, z + h * 0.6), (x, y, z + h * 0.78), 0.13, glass_[k], r2=0.05, sides=10)
        pole((x, y, z + h * 0.78), (x, y, z + h), 0.05, glass_[k], sides=8)
    for k, y in enumerate((-2.6, -2.2, 1.4, 2.5)):
        bottle(-LX + 0.9, y, f + 4.88, k % 3, random.uniform(0.55, 0.85))
    bottle(LX - 0.35, 3.2, f + WINDOW[0] + 0.05, 0)
    # A table that lost a leg, and a chair on its side
    q = ob.Matrix.Rotation(0.12, 3, "Z") @ ob.Matrix.Rotation(0.16, 3, "Y")
    at = lambda a, b, c: Vector((0.2, 5.6, f)) + q @ Vector((a, b, c)) + Vector((0, 0, 0.05))
    for k in range(4):
        beam(at(-2.0, -1.05 + 0.7 * k, 2.45), at(2.0, -1.05 + 0.7 * k, 2.45), 0.66, 0.12, grey(0))
    for a, b in ((-1.8, -1.1), (-1.8, 1.1), (1.8, -1.1)):
        beam(at(a, b, 2.4), at(a, b, 0.25 if a < 0 else 0.0), 0.22, 0.22, grey(2), (0, 1, 0))
    for b in (-1.1, 1.1):
        beam(at(-1.8, b, 2.2), at(1.8, b, 2.2), 0.1, 0.34, grey(0))
    q2 = ob.Matrix.Rotation(-0.7, 3, "Z") @ ob.Matrix.Rotation(1.52, 3, "X")
    c_ = lambda a, b, c: Vector((1.5, 1.2, f + 0.75)) + q2 @ Vector((a, b, c))
    for a in (-0.65, 0.65):
        for b in (-0.65, 0.65):
            pole(c_(a, b, 0), c_(a, b, 1.55 if b < 0 else 3.4), 0.08, old(2), sides=7)
    for k in range(3):
        beam(c_(-0.75, -0.5 + 0.5 * k, 1.6), c_(0.75, -0.5 + 0.5 * k, 1.6), 0.46, 0.1, old(0))
        beam(c_(-0.65, 0.65, 2.3 + 0.45 * k), c_(0.65, 0.65, 2.3 + 0.45 * k), 0.07, 0.24, old(0))
    # An iron bed without its mattress in the other room
    x0, x1, y0, y1 = 9.0, 12.4, -0.6, 5.9
    for y, h in ((y0, 2.7), (y1, 3.7)):
        for x in (x0, x1):
            pole((x, y, f), (x, y, f + h), 0.09, iron, sides=8)
            pole((x, y, f + h), (x, y, f + h + 0.16), 0.13, iron, r2=0.05, sides=8)
        for z in (f + 1.75, f + h - 0.12):
            pole((x0, y, z), (x1, y, z), 0.06, iron, sides=6)
        for k in range(1, 7):
            x = x0 + (x1 - x0) * k / 7
            pole((x, y, f + 1.75), (x, y, f + h - 0.12), 0.035, iron, sides=5)
    for x in (x0, x1):
        beam((x, y0, f + 1.75), (x, y1, f + 1.75), 0.06, 0.2, iron)
    for k in range(13):
        y = y0 + 0.4 + k * 0.47
        pole((x0, y, f + 1.77), (x1, y, f + 1.77), 0.022, iron, sides=4)
    for k in range(7):
        x = x0 + 0.4 + k * 0.42
        pole((x, y0, f + 1.75), (x, y1, f + 1.75), 0.022, iron, sides=4)
    box((2.4, 1.3, 1.0), (4.6, -6.6, f + 0.52), grey(0), turn=(0, 0, 0.12), bevel=0.04)
    # At the back: a kitchen stove, its pipe fallen, and shelves
    sx, sy = 10.4, 13.6
    for a in (-1.0, 1.0):
        for b in (-0.7, 0.7):
            pole((sx + a, sy + b, f), (sx + a, sy + b, f + 0.7), 0.08, iron, r2=0.12, sides=7)
    box((2.7, 1.9, 1.8), (sx, sy, f + 1.6), iron, bevel=0.06, segments=2)
    box((3.0, 2.2, 0.12), (sx, sy, f + 2.56), iron, bevel=0.03)
    box((1.3, 0.1, 1.0), (sx + 0.45, sy - 0.98, f + 1.6), iron, bevel=0.03)
    for a in (-0.7, 0.3):
        pole((sx + a, sy - 0.3, f + 2.62), (sx + a, sy - 0.3, f + 2.65), 0.38, material("steel", (60, 52, 46), (96, 84, 72)), sides=14)
    pole((sx + 0.9, sy + 0.5, f + 2.6), (sx + 0.9, sy + 0.5, f + 4.2), 0.26, iron, sides=12)
    pole((sx - 3.6, sy + 0.6, f + 0.27), (sx - 1.9, sy - 1.9, f + 0.27), 0.26, iron, sides=12)
    enamel = material("enamel", (120, 122, 118), (178, 180, 172), (2, 2, 2), 1.0, speck=0.5)
    pole((sx - 0.7, sy - 0.3, f + 2.65), (sx - 0.7, sy - 0.3, f + 3.05), 0.36, enamel, r2=0.44, sides=14)
    for k, z in enumerate((f + 3.1, f + 4.5)):
        box((4.6, 0.8, 0.12), (-10.2, BACK + 0.55, z), grey(0), turn=(0, 0.05 * k, 0), bevel=0.02)
        for x in (-12.1, -8.3):
            beam((x, BACK + 0.15, z - 0.55), (x, BACK + 0.85, z - 0.08), 0.08, 0.1, grey(1))
        for j in range(5):
            if random.random() < 0.75:
                bottle(-12.0 + j * 0.8, BACK + 0.55, z + 0.08 - 0.05 * k * (j * 0.8 - 1.8), random.randrange(3), random.uniform(0.5, 0.8))
    pole((-5.6, 14.3, f), (-5.6, 14.3, f + 0.85), 0.36, material("zinc", (92, 88, 82), (140, 134, 126), (2, 2, 2), 1.0, speck=0.4), r2=0.46, sides=14)
    # What came in through the roof: laths, a sheet of tin and leaves
    for k in range(9):
        a, y = random.uniform(0, 3.1), 2.4 + random.uniform(-1.3, 1.3)
        x = 6.0 + random.uniform(-1.0, 1.0)
        d = Vector((math.cos(a), math.sin(a), random.uniform(-0.05, 0.05))) * random.uniform(0.8, 1.8)
        c = Vector((x, y, f + 0.1 + 0.05 * k))
        beam(c - d, c + d, 0.3, 0.07, grey(0))
    leaf = [material(f"leaf{k}", d, l, (4, 4, 4), 1.0) for k, (d, l) in enumerate((((116, 62, 34), (160, 92, 50)), ((92, 62, 38), (134, 96, 60)), ((138, 98, 48), (176, 134, 74))))]
    piles = [(6.0, 2.2, 2.4, 150), (-11.4, -6.6, 1.2, 50), (0.0, -6.4, 1.8, 90), (11.6, 9.6, 1.2, 50), (-1.0, 12.8, 2.2, 90), (2.2, 6.6, 1.0, 40)]
    v, g = [[], [], []], [[], [], []]
    for x, y, spread, count in piles:
        for _ in range(count):
            k = random.randrange(3)
            a, t = random.uniform(0, math.tau), random.random() ** 0.8 * spread
            c = Vector((min(max(x + t * math.cos(a), -LX + 0.5), LX - 0.5), y + t * math.sin(a), f + 0.025 + random.uniform(0, 0.05)))
            w = random.uniform(0, math.tau)
            p, o = Vector((math.cos(w), math.sin(w), random.uniform(-0.2, 0.2))) * 0.16, Vector((-math.sin(w), math.cos(w), random.uniform(-0.2, 0.3))) * 0.09
            j = len(v[k])
            v[k] += [c - p, c + o, c + p, c - o]
            g[k].append((j, j + 1, j + 2, j + 3))
    for k in range(3):
        o = mesh(v[k], g[k], leaf[k], along=0)
        for p in o.data.polygons:
            if p.normal.z < 0:
                p.flip()


# ---- What is left of a log cabin. Its front looks to -y, and its chimney is at -x.

RX, RY, RUIN_HIGH, LOG = 11.5, 8.0, 7.4, 0.46
mossy = lambda axis: material(f"logs{axis}", (38, 36, 36), (122, 117, 114), [0.5 if k == axis else 7.0 for k in range(3)], 2.2, speck=0.5, moss=0.9)


def log_wall(along, at, a, b, tops, holes, offset):
    """Logs one on another. `tops`: how high the wall still is at a place, where a log ends broken."""
    row = LOG * 1.8
    place = lambda u, z: (u, at, z) if along == 0 else (at, u, z)
    for k in range(int(RUIN_HIGH / row)):
        z = 0.05 + LOG + (k + offset) * row
        spans, start = [], None
        n = 120
        for i in range(n + 1):
            u = a + (b - a) * i / n
            here = tops(u) > z and not any(h[0] < u < h[1] and h[2] < z < h[3] for h in holes)
            if here and start is None:
                start = u
            if start is not None and (not here or i == n):
                if u - start > 0.8:
                    spans.append((start, u))
                start = None
        for p, q in spans:
            whole = p == a, q == b
            p, q = p - (0.6 + random.uniform(-0.15, 0.25)) * whole[0], q + (0.6 + random.uniform(-0.15, 0.25)) * whole[1]
            sag = random.uniform(-0.08, 0.08)
            r = LOG * random.uniform(0.86, 1.08)
            o = pole(place(p, z + sag), place(q, z - sag), r, mossy(along), r2=r * random.uniform(0.93, 1.03), sides=12, rough=0.13, rings=max(3, round((q - p) / 1.0)))
            # Hewn flat on both sides
            flat = r * random.uniform(0.62, 0.78)
            for v in o.data.vertices:
                c = 1 - along
                v.co[c] = at + max(-flat, min(flat, v.co[c] - at)) + random.uniform(-0.03, 0.03)
                # Rotten to a wedge at the ends
                if (whole[0] and v.co[along] < p + 0.05) or (whole[1] and v.co[along] > q - 0.05):
                    v.co[2] = z + (v.co[2] - z) * 0.66
                    v.co[c] = at + (v.co[c] - at) * 0.85
            for t, end in ((0, p), (1, q)):
                if not whole[t] and random.random() < 0.7 and not any(abs(end - e) < 0.35 for h in holes for e in h[:2]):
                    # Torn, not sawn
                    for _ in range(5):
                        w, d = random.uniform(0, math.tau), random.uniform(0.1, 0.32)
                        o = Vector((0, math.cos(w) * d, math.sin(w) * d)) if along == 0 else Vector((math.cos(w) * d, 0, math.sin(w) * d))
                        out = (2 * t - 1) * random.uniform(0.25, 0.8)
                        e = Vector(place(end, z)) + o
                        pole(e, e + (Vector((out, 0, 0)) if along == 0 else Vector((0, out, 0))), 0.1, mossy(along), r2=0.02, sides=5)


def rubble(c, r, size, m, out=None, fine=2):
    """A rounded stone. `out`: from where it is seen, the rest of it is left away."""
    import bmesh
    import bpy
    d = bpy.data.meshes.new("part")
    b = bmesh.new()
    bmesh.ops.create_icosphere(b, subdivisions=fine, radius=1.0)
    turn = random.uniform(0, 3)
    for v in b.verts:
        q = v.co.copy()
        # Broken more than worn: flat here and there.
        k = 1 + 0.10 * math.sin(3 * q.x + r) * math.cos(2.4 * q.y + 2 * r)
        for a in range(6):
            w, u = r * 7.1 + a * 2.4, math.sin(r * 3.3 + a * 1.7)
            n = Vector((math.cos(w) * math.sqrt(1 - u * u), math.sin(w) * math.sqrt(1 - u * u), u))
            k = min(k, 0.80 / max(0.05, q.dot(n)))
        x, y, z = (q.x * size[0] * k, q.y * size[1] * k, q.z * size[2] * k)
        v.co = (c[0] + x * math.cos(turn * size[3]) - y * math.sin(turn * size[3]), c[1] + x * math.sin(turn * size[3]) + y * math.cos(turn * size[3]), c[2] + z)
    if out:
        b.normal_update()
        bmesh.ops.delete(b, geom=[g for g in b.faces if g.normal.dot(Vector(out)) < -0.25], context="FACES")
    b.to_mesh(d)
    b.free()
    d.polygons.foreach_set("use_smooth", [True] * len(d.polygons))
    o = bpy.data.objects.new("part", d)
    bpy.context.collection.objects.link(o)
    return ob.own(o, m)


FIELD = (((74, 70, 62), (126, 119, 107)), ((84, 73, 60), (124, 109, 91)), ((58, 58, 55), (98, 96, 90)))


def pile(x0, x1, y0, y1, top, base=0.1, stones=FIELD, mortar=((66, 60, 52), (100, 92, 80)), name="stone", bare=0.7, moss=1.0, flush=False):
    """A chimney of field stones of all sizes. `top`: how high it is at a place. `bare`: how far the
    stones stand out from the mortar."""
    core = material(f"{name}0" if name == "chink" else "chink", *mortar, (2, 2, 2), 1.3, speck=0.3)
    stones = [material(f"stone{k if name == 'stone' else ''}{'' if name == 'stone' else 'y' * (k + 1)}", d, l, (1.6, 1.6, 1.6), 1.2, speck=0.35, moss=moss) for k, (d, l) in enumerate(stones)]
    low = min(top(x, y) for x in (x0, x1) for y in (y0, y1))
    box((x1 - x0 - bare, y1 - y0 - bare, low - base + 0.4), ((x0 + x1) / 2, (y0 + y1) / 2, (low + base) / 2 - 0.2), core, bevel=0.12, segments=2)
    z, end = base, max(top(x, y) for x in (x0, x1) for y in (y0, y1))
    while z < end:
        for along, a, b, faces in ((0, x0, x1, (y0, y1)), (1, y0, y1, (x0, x1))):
            for f in faces:
                u = a + random.uniform(-0.1, 0.3)
                while u < b:
                    # Large and small ones, fitted into each other
                    big = random.random() < 0.3
                    w, high = (random.uniform(1.1, 1.9), random.uniform(0.85, 1.3)) if big else (random.uniform(0.4, 1.1), random.uniform(0.35, 0.75))
                    side = 1 if f == faces[0] else -1
                    c = [min(u + w / 2, b), f + side * random.uniform(0.26, 0.42)]
                    if flush:
                        # Flat in the mortar, and only here and there
                        c = [max(a + w * 0.62, min(b - w * 0.62, c[0])), f + side * random.uniform(0.1, 0.16)]
                    c = c[::-1] if along else c
                    zz = z + random.uniform(0.0, 0.5)
                    if zz < top(*c) and not (flush and random.random() < 0.35):
                        flat = random.uniform(0.16, 0.22) if flush else random.uniform(0.38, 0.5)
                        rubble((*c, zz), random.uniform(0, 9), ((w * 0.6, flat) if not along else (flat, w * 0.6)) + (high * 0.6, 0.0), random.choice(stones), out=((0, -side, 0.3) if not along else (-side, 0, 0.3)))
                    u += w * 0.88
        z += 0.52


def ruined_cabin():
    m0, m1, m2 = mossy(0), mossy(1), mossy(2)
    # The front has a wide gap: two logs are left below it on the left, and none where one goes in.
    front = lambda u: 8.1 if u < -5.2 else 1.9 if u < 0.2 else 0.05 if u < 4.4 else 1.1 if u < 5.4 else 8.1
    back = lambda u: 8.1 if u < -6 else 7.4 if u < -1 else 7.4 - abs(math.sin(u * 1.3)) * 1.6
    side = lambda u: 8.1
    log_wall(0, -RY, -RX, RX, front, [], 0)
    log_wall(0, RY, -RX, RX, back, [(-6.4, -3.6, 2.8, 5.6)], 0)
    log_wall(1, -RX, -RY, RY, side, [(-2.0, 2.0, 0, 4.4)], 0.5)
    log_wall(1, RX, -RY, RY, side, [(-1.8, 1.8, 2.7, 5.6)], 0.5)
    # Frames of the windows, and of the gap in front
    for along, at, (a, b, c, d) in ((0, RY, (-6.4, -3.6, 2.8, 5.6)), (1, RX, (-1.8, 1.8, 2.7, 5.6))):
        size = lambda x, y, z: (x, y, z) if along == 0 else (y, x, z)
        place = lambda u, z: (u, at, z) if along == 0 else (at, u, z)
        for u in (a, b):
            box(size(0.24, 0.9, d - c + 0.2), place(u, (c + d) / 2), m2, bevel=0.03)
        for z in (c, d):
            box(size(b - a + 0.5, 0.95, 0.2), place((a + b) / 2, z), m0 if along == 0 else m1, bevel=0.03)
    box((0.26, 0.85, 5.6), (-5.15, -RY, 4.5), m2, turn=(0, -0.02, 0), bevel=0.03)
    box((0.34, 0.95, 6.4), (5.35, -RY, 3.9), m2, turn=(0, 0.03, 0), bevel=0.03)
    # The top log still reaches over the gap from the left, broken off, and another from the right
    pole((-RX - 0.9, -RY, RUIN_HIGH + 0.15), (-0.4, -RY + 0.3, 6.85), 0.44, m0, r2=0.3, sides=11, rough=0.13, rings=11)
    pole((RX + 1.0, -RY, RUIN_HIGH + 0.35), (3.4, -RY - 0.2, 7.0), 0.44, m0, r2=0.34, sides=11, rough=0.13, rings=9)
    # The gable at +x still stands, low, with rotten ends and a few boards of the roof
    ridge = RUIN_HIGH + 3.9
    lid = [(RX + d, y, z) for d in (-0.12, 0.12) for y, z in ((-RY - 0.5, RUIN_HIGH - 0.2), (RY + 0.5, RUIN_HIGH - 0.2), (0, ridge - 0.1))]
    mesh([Vector(q) for q in lid], [(2, 1, 0), (3, 4, 5), (0, 1, 4, 3), (1, 2, 5, 4), (2, 0, 3, 5)], m1)
    for k in range(4):
        z = RUIN_HIGH + 0.35 + k * 0.83
        w = RY * (1 - (k + 0.7) / 4.6)
        pole((RX + random.uniform(-0.1, 0.1), -w - random.uniform(0, 0.6), z), (RX + random.uniform(-0.1, 0.1), w + random.uniform(0, 0.6), z), LOG * 0.94, m1, sides=11, rough=0.13, rings=8)
    boards = material("planks", (54, 48, 42), (114, 104, 94), (2.4, 2.4, 0.4), 1.6, speck=0.5, moss=1.1)
    for s in (-1, 1):
        pole((RX + 0.5, s * (RY + 1.1), RUIN_HIGH - 0.05), (RX + 0.5, -0.2 * s, ridge + 0.1), 0.27, m1, r2=0.2, sides=8, rough=0.14, rings=9)
        for k in range(8):
            if random.random() < 0.3:
                continue
            t = (k + 0.5) / 8
            long = random.uniform(1.0, 2.9)
            y, z = s * (RY + 0.8) * (1 - t), RUIN_HIGH + 0.15 + (ridge - RUIN_HIGH) * t
            beam((RX + random.uniform(0.6, 1.2), y, z), (RX + 0.9 - long, y + random.uniform(-0.15, 0.15), z - random.uniform(0.02, 0.14) * long), 0.9, 0.12, boards, (0, s * 0.45, 0.9), along=2)
        cushions((RX + 0.4, s * (RY + 0.7), RUIN_HIGH + 0.35), (RX + 0.4, 0, ridge + 0.35), 0.42, 0.45, 0.8, 0.22)
    # At -x a heap of rotten logs from the roof lies on the corner
    for a, b, q in (((-12.3, -9.2, 7.75), (-11.2, 7.6, 7.75), 0.42), ((-11.0, -9.0, 8.1), (-11.6, 6.0, 8.2), 0.36), ((-12.4, -3.0, 8.8), (-9.8, 3.4, 8.6), 0.3)):
        pole(a, b, q, m1, r2=q * 0.75, sides=9, rough=0.17, rings=9)
        top = Vector((0, 0, q * 0.8))
        cushions(Vector(a) + top, Vector(b) + top, 0.4, 0.5, 0.7, 0.2)
    # The rest came down, inside and out over the front wall, beside the way in
    fallen = [((-5.4, -6.2, 6.6), (0.0, -11.6, 0.3), 0.36), ((-6.4, -5.0, 5.0), (-1.4, -12.6, 0.25), 0.27), ((-4.8, -7.0, 4.6), (-3.2, -11.2, 0.25), 0.2), ((9.6, 1.4, 7.4), (5.6, -6.4, 0.4), 0.36), ((7.4, 5.4, 7.2), (8.6, -4.6, 0.3), 0.28), ((10.6, -5.4, 5.8), (6.2, 0.8, 0.3), 0.24), ((-10.7, 6.6, 4.4), (-9.0, 4.4, 0.2), 0.24)]
    for a, b, q in fallen:
        pole(a, b, q, m1, r2=q * 0.7, sides=9, rough=0.16, rings=10)
        top = Vector((0, 0, q * 0.85))
        cushions(Vector(a) + top, Vector(b) + top, 0.26, 0.45, 0.45, 0.12)
    for k in range(16):
        x, y = random.uniform(5.8, 9.8), random.uniform(0.5, 6.6)
        w, h = random.uniform(-0.9, 0.9), random.uniform(0.1, 0.5) + 0.3 * (k % 3)
        d = Vector((math.sin(w), math.cos(w), random.uniform(-0.12, 0.12))) * random.uniform(1.0, 2.6)
        beam(Vector((x, y, h)) - d, Vector((x, y, h)) + d, 0.62, 0.1, boards, (random.uniform(-0.3, 0.3), random.uniform(-0.3, 0.3), 1), along=2)
    # A log from the wall that rolled away in front
    pole((-3.0, -14.2, 0.25), (12.6, -12.6, 0.3), 0.55, m0, r2=0.42, sides=12, rough=0.13, rings=15)
    cushions((-2.0, -14.1, 0.72), (11.0, -12.8, 0.68), 0.36, 0.6, 0.5, 0.14)
    pole((1.0, -11.6, 0.1), (6.4, -14.6, 0.75), 0.36, m0, r2=0.3, sides=10, rough=0.14, rings=8)
    # Moss lies thick on what looks up
    for a, b, much in (((-RX - 0.4, -RY, 7.95), (-3.0, -RY + 0.2, 7.45), 0.8), ((5.0, -RY, 7.6), (RX, -RY, 8.05), 0.8), ((-RX, RY, 7.5), (-1.5, RY, 7.5), 0.8), ((-RX, -RY, 7.8), (-RX, RY, 7.8), 0.7), ((-5.0, -RY, 1.95), (0.0, -RY, 1.95), 0.8), ((RX, -RY, 7.7), (RX, RY, 7.7), 0.5)):
        cushions(a, b, 0.45, 0.45, much, 0.2)
    # Bare vines climb over it
    for a, b in (((-4.0, -8.8, 0.0), (-2.0, -7.6, 7.2)), ((5.4, -9.0, 0.0), (6.6, -8.2, 7.9)), ((6.8, -9.4, 0.0), (4.6, -8.0, 7.4)), ((8.6, -2.6, 0.0), (10.4, 0.6, 9.4)), ((7.6, -3.6, 0.0), (9.8, -2.4, 8.6)), ((4.8, -7.8, 7.2), (9.8, -7.6, 8.9))):
        vine(a, b, 0.55)
        vine(Vector(a) + Vector((0.4, 0.2, 0)), Vector(b) + Vector((1.2, 0.4, -1.4)), 0.7, 0.03)
    # The chimney: a broad foot and a narrower stack, broken off, with the hearth inside
    pile(-RX - 2.7, -RX - 0.6, -2.7, 2.7, lambda x, y: 4.5 - 0.5 * abs(y) + (0.4 if x > -13.5 else 0))
    pile(-RX - 2.2, -RX - 0.6, -1.9, 1.7, lambda x, y: 8.3 - 0.5 * abs(y - 0.4) + 0.4 * math.sin(3 * y), base=3.0)
    for k in range(18):
        w = random.uniform(2.0, 4.3)
        c = (-RX - 2.9 + 2.4 * math.cos(w), 3.6 * math.sin(w) * random.uniform(0.5, 1.1), 0.12)
        size = random.uniform(0.28, 0.6)
        rubble(c, k, (size, size * 0.8, size * 0.6, 1.0), material(f"stone{k % 3}", (0, 0, 0), (0, 0, 0)), out=(0, 0, 1))
    # Leaves have drifted over the earth floor
    earth = material("earth", (50, 40, 31), (96, 74, 52), (3, 3, 3), 1.3, speck=0.4)
    box((2 * RX - 1.2, 2 * RY - 1.4, 0.4), (0, 0, -0.08), earth, bevel=0)


# ---- A picnic shelter of the thirties: stone on three sides, open to -y, its ridge along x. Low
# walls run on from its sides to the posts, and a hearth stands at the back.

SX, SY, THICK = 10.6, 7.0, 1.3
STEP_AT, LOW_END, LOW = -2.3, -6.3, 3.2
EAVES, OVER, TOP, SPREAD = 8.4, 12.3, 12.6, 0.605
HEARTH = (-1.4, 3.8)
under = lambda y: TOP - 0.62 - SPREAD * abs(y)
sandstone = lambda k: material(("stone", "stone1", "stone2", "stone0", "stoney", "stone1y", "stone2y")[k], *(((108, 95, 75), (172, 154, 124)), ((102, 95, 81), (158, 148, 129)), ((115, 98, 78), (169, 147, 119)), ((84, 77, 66), (136, 125, 108)), ((95, 93, 68), (160, 151, 115)), ((88, 88, 66), (147, 140, 111)), ((66, 57, 47), (104, 91, 76)))[k], (2.4, 2.4, 2.4), 1.6, speck=0.5, moss=(0.4, 0.4, 0.4, 0.4, 0.9, 0.9, 0)[k])
joints = lambda: material("chink", (62, 55, 46), (100, 90, 76), (3, 3, 3), 1.2, speck=0.3)


def masonry(at, u, out, a, b, z0, top, holes=(), row=0.56, long=1.0, sooty=None, paint=None):
    """The stones of one side of a wall, fitted into each other. `at`: where it begins, `u`: which way
    it runs, `out`: where one sees it from, `top`: how high it is at a place."""
    at, u, out = Vector(at), Vector(u), Vector(out)
    z, end = z0, max(top(a + (b - a) * i / 20) for i in range(21))
    lines = [z]
    while lines[-1] < end - 0.2:
        lines.append(lines[-1] + row * random.uniform(0.7, 1.35))
    # No course is quite level.
    waves = [[random.uniform(-0.05, 0.05) for _ in range(3)] for _ in lines]
    line = lambda j, x: lines[j] + (sum(w * math.sin(x * (0.9 + 0.8 * q) + j * 1.7 * (q + 1)) for q, w in enumerate(waves[j])) if j else 0)
    for j in range(len(lines) - 1):
        x = a
        while x < b - 0.02:
            w = long * random.uniform(0.5, 1.7) * (0.75 + 0.45 * (lines[j + 1] - lines[j]) / row)
            w = b - x if b - x - w < 0.4 else w
            parts = [(x, x + w, 0.0, 1.0)]
            if w > 1.0 and lines[j + 1] - lines[j] > 0.5 and random.random() < 0.45:
                # Two small ones, one on the other
                k = random.uniform(0.4, 0.6)
                parts = [(x, x + w, 0.0, k), (x, x + w, k, 1.0)] if random.random() < 0.6 else [(x, x + w * k, 0.0, 1.0), (x + w * k, x + w, 0.0, 1.0)]
            x += w
            for p, q, lo, hi in parts:
                for h in holes:
                    c = (lines[j] + lines[j + 1]) / 2
                    if h[2] < c < h[3]:
                        p, q = (p, min(q, h[0])) if p < h[0] else (max(p, h[1]), q)
                if q - p < 0.16:
                    continue
                g = 0.035
                corner = lambda s, t: Vector((s, max(z0, min(top(s) - 0.02, line(j, s) + (line(j + 1, s) - line(j, s)) * t)), 0))
                c = [corner(p + g, lo), corner(q - g, lo), corner(q - g, hi), corner(p + g, hi)]
                if max(c[2].y - c[1].y, c[3].y - c[0].y) < 0.14:
                    continue
                mid = sum(c, Vector()) / 4
                # Broken corners: eight points around, the face a little smaller and never flat
                rim = []
                for k in range(4):
                    f, n, l = c[k], c[(k + 1) % 4], c[k - 1]
                    cutoff = random.uniform(0.08, 0.26)
                    rim += [f.lerp(l, cutoff * min(1, 0.5 / max(0.2, (f - l).length))), f.lerp(n, cutoff * min(1, 0.5 / max(0.2, (f - n).length)))]
                deep = random.uniform(0.07, 0.17)
                lean = random.uniform(-0.07, 0.07), random.uniform(-0.07, 0.07)
                spot = lambda s, d: at + u * s.x + Vector((0, 0, s.y)) + out * d
                shrink = 0.045 / max(0.3, min(q - p, c[2].y - c[1].y))
                v = [spot(s, -0.06) for s in rim]
                v += [spot(s.lerp(mid, shrink + random.uniform(0, 0.05)), deep * 0.92 + lean[0] * (s.x - mid.x) + lean[1] * (s.y - mid.y)) for s in rim]
                v.append(spot(mid + Vector((random.uniform(-0.12, 0.12), random.uniform(-0.06, 0.06), 0)), deep + random.uniform(-0.03, 0.04)))
                faces = [(k, (k + 1) % 8, (k + 1) % 8 + 8, k + 8) for k in range(8)] + [(k + 8, (k + 1) % 8 + 8, 16) for k in range(8)]
                # Green where it stays damp
                kind = 6 if sooty and sooty(mid) else random.choice((4, 5)) if random.random() < 0.75 - 0.3 * mid.y else random.choice((0, 0, 0, 1, 1, 2, 3))
                o = mesh(v, faces, (paint or sandstone)(kind), along=0)
                if o.data.polygons[8].normal.dot(out) < 0:
                    o.data.flip_normals()
                ob.flat(o, out)


def slab(x0, x1, y0, y1, z, thick, m, rough=0.09):
    """A flat stone with broken edges."""
    n = max(2, round((x1 - x0) / 0.9)), max(2, round((y1 - y0) / 0.9))
    rim = [(x0 + (x1 - x0) * i / n[0], y0) for i in range(n[0])] + [(x1, y0 + (y1 - y0) * i / n[1]) for i in range(n[1])] + [(x1 - (x1 - x0) * i / n[0], y1) for i in range(n[0])] + [(x0, y1 - (y1 - y0) * i / n[1]) for i in range(n[1])]
    c = Vector(((x0 + x1) / 2, (y0 + y1) / 2, 0))
    rim = [Vector((x, y, 0)).lerp(c, random.uniform(0, rough) + (rough if (x in (x0, x1) and y in (y0, y1)) else 0)) for x, y in rim]
    k = len(rim)
    lean = random.uniform(-0.012, 0.012), random.uniform(-0.012, 0.012)
    v = [p + Vector((0, 0, z - thick)) for p in rim] + [p + Vector((0, 0, z - 0.05)) for p in rim] + [p.lerp(c, 0.05) + Vector((0, 0, z + lean[0] * (p.x - c.x) + lean[1] * (p.y - c.y))) for p in rim]
    f = [(i + r * k, (i + 1) % k + r * k, (i + 1) % k + (r + 1) * k, i + (r + 1) * k) for r in (0, 1) for i in range(k)] + [tuple(range(2 * k, 3 * k))]
    return ob.flat(mesh(v, f, m, along=0), (0, 0, 1))


def shelter_side(s):
    """The wall at the lowest or highest x: up to the roof at the back, and low in front."""
    x0, x1 = sorted((s * SX, s * (SX - THICK)))
    outline = [(SY, -0.6), (SY, under(SY)), (0, under(0)), (STEP_AT, under(STEP_AT)), (STEP_AT, LOW), (LOW_END, LOW), (LOW_END, -0.6)]
    n = len(outline)
    v = [(x, y, z) for x in (x0 + 0.04, x1 - 0.04) for y, z in outline]
    f = [(0, 1, 2, 3), (0, 3, 4, 5, 6)]
    f += [tuple(i + n for i in q) for q in f] + [(i, (i + 1) % n, (i + 1) % n + n, i + n) for i in range(n)]
    mesh(v, f, joints())
    high = lambda y: under(y) if y > STEP_AT else LOW
    for x, o in ((s * SX, s), (s * (SX - THICK), -s)):
        masonry((x - o * 0.04, 0, 0), (0, 1, 0), (o, 0, 0), STEP_AT, SY + 0.1 * (o == s), -0.3, lambda y: under(min(y, SY)))
        masonry((x - o * 0.04, 0, 0), (0, 1, 0), (o, 0, 0), LOW_END, STEP_AT, -0.3, lambda y: LOW)
    masonry((0, LOW_END, 0), (1, 0, 0), (0, -1, 0), x0 - 0.06, x1 + 0.06, -0.3, lambda x: LOW, long=0.8)
    masonry((0, STEP_AT, 0), (1, 0, 0), (0, -1, 0), x0 - 0.06, x1 + 0.06, LOW + 0.1, lambda x: under(STEP_AT), long=0.8)
    # Flat stones lie on the low part
    y = LOW_END - 0.12
    while y < STEP_AT - 0.1:
        e = min(STEP_AT, y + random.uniform(1.0, 1.7))
        e = STEP_AT if STEP_AT - e < 0.5 else e
        slab(x0 - 0.16, x1 + 0.16, y + 0.02, e - 0.02, LOW + 0.2 + random.uniform(-0.03, 0.03), 0.24, sandstone(random.choice((0, 1, 4))), 0.05)
        y = e
    # A bench of stone along the inside
    a, b = sorted((s * (SX - THICK), s * (SX - THICK - 1.5)))
    front = b if s < 0 else a
    box((1.4, 5.8, 1.9), ((a + b) / 2, 1.0, 0.35), joints(), bevel=0)
    masonry((front, 0, 0), (0, 1, 0), (-s, 0, 0), -1.9, 3.9, 0, lambda y: 1.36, row=0.44)
    for y, o in ((-1.9, -1), (3.9, 1)):
        masonry((0, y, 0), (1, 0, 0), (0, o, 0), a, b, 0, lambda x: 1.36, row=0.44)
    for k in range(3):
        slab(a - 0.1, b + 0.1, -2.0 + k * 2.0 + 0.02, k * 2.0 - 0.02, 1.6 + random.uniform(-0.02, 0.02), 0.26, sandstone(random.choice((0, 1, 3))), 0.04)


def shakes(s):
    """One half of the roof: rows of split shingles, with moss along their edges."""
    m = [material("shingles", (62, 56, 48), (122, 112, 98), (3, 3, 3), 1.3, speck=0.4, moss=0.45), material("shingles1", (78, 66, 52), (134, 118, 98), (3, 3, 3), 1.3, speck=0.4, moss=0.1), material("shingles2", (46, 50, 28), (100, 104, 58), (4, 4, 4), 1.5, speck=0.5, moss=1.4)]
    down = Vector((0, s, -SPREAD)).normalized()
    up = Vector((0, s * SPREAD, 1)).normalized()
    rows = 14
    long = EAVES * math.hypot(1, SPREAD)
    step = long / rows
    for r in range(rows):
        x = -OVER - random.uniform(0, 0.4)
        while x < OVER:
            w = random.uniform(0.45, 1.0)
            a, b = max(-OVER, x) + 0.02, min(OVER, x + w) - 0.02
            x += w
            if b - a < 0.15:
                continue
            # From under the row above to a little over the one below
            low = (r + 1) * step + random.uniform(-0.06, 0.08)
            high = max(0, r * step - 0.25)
            lift = random.uniform(0.0, 0.05)
            p = lambda x, t, h: Vector((x, 0, TOP)) + down * t + up * h
            t0, t1 = high, low
            v = [p(x_, t, h) for t, h0, h1 in ((t0, 0.0, 0.04), (t1, 0.05, 0.17 + lift)) for x_ in (a, b) for h in (h0, h1)]
            o = mesh(v, [(1, 3, 7, 5), (4, 5, 7, 6), (0, 1, 5, 4), (2, 6, 7, 3)], random.choices(m, (4, 4, 0.5 + 0.35 * max(0, r - 6) + 5 * (r in (0, rows - 1))))[0], along=-2 if s > 0 else 1)
            if o.data.polygons[0].normal.dot(up) < 0:
                o.data.flip_normals()
            ob.flat(o, up)
    # Boards that one sees from below
    deck = material("planks", (70, 56, 44), (118, 98, 78), (0.4, 3, 3), 1.4, speck=0.4)
    n = 12
    for k in range(n):
        c = Vector((0, 0, TOP - 0.05)) + down * ((k + 0.5) * long / n) - up * 0.02
        beam(c - Vector((OVER - 0.05, 0, 0)), c + Vector((OVER - 0.05, 0, 0)), long / n - 0.03, 0.08, deck, up, along=2)


def stone_shelter():
    post, along_x, along_y = (material(f"logs{k}", (92, 76, 62), (152, 132, 112), [0.6 if a == k else 6.0 for a in range(3)], 1.5, speck=0.4) for k in (2, 0, 1))
    for s in (-1, 1):
        shelter_side(s)
        shakes(s)
    # The wall at the back, with the hearth in front of it and the chimney behind
    hx0, hx1 = HEARTH
    in_x = SX - THICK
    box((2 * SX - 0.1, THICK - 0.08, under(SY) + 0.6), (0, SY - THICK / 2, under(SY) / 2 - 0.3), joints(), bevel=0)
    masonry((0, SY - 0.04, 0), (1, 0, 0), (0, 1, 0), -SX - 0.06, SX + 0.06, -0.3, lambda x: under(SY), holes=[(hx0 + 0.3, hx1 - 0.3, -1, 20)])
    masonry((0, SY - THICK + 0.04, 0), (1, 0, 0), (0, -1, 0), -in_x, in_x, -0.1, lambda x: under(SY - THICK), holes=[(hx0, hx1, -1, 4.5), ((hx0 + hx1) / 2 - 1.7, (hx0 + hx1) / 2 + 1.7, 4.4, 20)])
    box((2 * in_x, 0.3, 1.0), (0, SY - THICK + 0.25, under(SY) + 0.2), joints(), bevel=0)
    # Hearth: its front with the fireplace, and the breast that goes up to the roof
    f, back, m = SY - THICK - 1.5, SY - THICK, (hx0 + hx1) / 2
    fire = (m - 1.25, m + 1.25, 0.65, 3.1)
    soot = lambda q: abs(q.x - m) < 1.7 and fire[3] - 0.1 < q.y < fire[3] + 1.0 and random.random() < 0.7
    for a, b, lo, hi in ((hx0, fire[0], -0.2, 4.4), (fire[1], hx1, -0.2, 4.4), (fire[0], fire[1], fire[3], 4.4), (fire[0], fire[1], -0.2, fire[2])):
        box((b - a, 1.42, hi - lo), ((a + b) / 2, (f + 0.05 + back) / 2, (lo + hi) / 2), joints(), bevel=0)
    masonry((0, f + 0.05, 0), (1, 0, 0), (0, -1, 0), hx0, hx1, 0, lambda x: 4.4, holes=[fire], row=0.5, long=0.85, sooty=soot)
    for x, o in ((hx0, -1), (hx1, 1)):
        masonry((x, 0, 0), (0, 1, 0), (o, 0, 0), f, back, 0, lambda y: 4.4, row=0.5, long=0.8)
    black = material("tar", (16, 14, 13), (44, 38, 34), (3, 3, 3), 1.2)
    a, b, c, d = fire
    y = back + 0.35
    mesh([(x, q, z) for x in (a - 0.02, b + 0.02) for q in (f + 0.1, y) for z in (c, d + 0.02)], [(2, 3, 7, 6), (0, 1, 3, 2), (4, 6, 7, 5), (1, 5, 7, 3), (0, 2, 6, 4)], black)
    slab(a - 0.7, b + 0.7, f - 1.1, f + 0.5, 0.62, 0.6, sandstone(1), 0.05)
    slab(hx0 - 0.25, hx1 + 0.25, f - 0.3, back + 0.1, 4.66, 0.3, sandstone(0), 0.03)
    # One long stone over the fireplace
    box((b - a + 1.0, 0.3, 0.56), (m, f - 0.02, d + 0.26), sandstone(3), bevel=0.06, segments=2)
    roof_y = lambda y: under(y) + 0.35
    box((3.5, 1.05, under(SY) - 4), (m, back - 0.45, 4 + (under(SY) - 4) / 2 + 0.6), joints(), bevel=0)
    masonry((0, back - 0.95, 0), (1, 0, 0), (0, -1, 0), m - 1.75, m + 1.75, 4.66, lambda x: roof_y(back - 0.95) + 0.05)
    for x, o in ((m - 1.75, -1), (m + 1.75, 1)):
        masonry((x, 0, 0), (0, 1, 0), (o, 0, 0), back - 0.95, back, 4.66, lambda y: roof_y(back), long=0.8)
    # Chimney
    y0, y1, high = SY - 0.7, SY + 1.35, TOP + 1.5
    for wide, lo, hi in ((hx1 - hx0 - 0.4, -0.5, 5.6), (3.3, 5.6, high)):
        box((wide - 0.06, y1 - y0 - 0.06, hi - lo), (m, (y0 + y1) / 2, (lo + hi) / 2), joints(), bevel=0)
        z0 = max(lo, -0.3)
        masonry((0, y1, 0), (1, 0, 0), (0, 1, 0), m - wide / 2, m + wide / 2, z0, lambda x: hi)
        for x, o in ((m - wide / 2, -1), (m + wide / 2, 1)):
            masonry((x, 0, 0), (0, 1, 0), (o, 0, 0), y0, y1, z0, lambda y: hi, long=0.8)
        if lo > 0:
            masonry((0, y0, 0), (1, 0, 0), (0, -1, 0), m - wide / 2, m + wide / 2, under(y0) + 0.5, lambda x: hi)
    for x in (m - 1.75, m + 1.75):
        slab(x - 0.55, x + 0.55, y0 - 0.1, y1 + 0.15, 5.85, 0.4, sandstone(4), 0.08)
    slab(m - 1.95, m + 1.95, y0 - 0.3, y1 + 0.3, high + 0.28, 0.32, sandstone(1), 0.05)
    for x in (-1.2, 1.2):
        for y in (y0 + 0.4, y1 - 0.4):
            box((0.6, 0.55, 0.5), (m + x, y, high + 0.5), sandstone(0), bevel=0.08)
    slab(m - 1.8, m + 1.8, y0 - 0.15, y1 + 0.15, high + 1.0, 0.28, sandstone(4), 0.06)
    # Posts on blocks of stone, the beam on them, and braces
    p, plate = -7.0, under(-7.0) - 0.62
    for s in (-1, 1):
        x = s * (SX - THICK / 2)
        box((1.55, 1.55, 1.5), (x, p, 0.0), sandstone(4), turn=(0, 0, random.uniform(-0.06, 0.06)), bevel=0.14, segments=2)
        pole((x, p, 0.7), (x, p, plate - 0.2), 0.4, post, r2=0.35, sides=12, rough=0.05, rings=7)
        for k in range(4):
            w, z = random.uniform(0, 6.3), random.uniform(1.4, 6.0)
            pole((x + 0.3 * math.cos(w), p + 0.3 * math.sin(w), z), (x + 0.47 * math.cos(w), p + 0.47 * math.sin(w), z + 0.05), 0.1, post, r2=0.07, sides=6)
        pole((x, p, plate - 2.3), (x - s * 2.5, p, plate - 0.1), 0.2, post, sides=8, rough=0.04, rings=3)
        # From the wall to the post, and a low one from the step
        pole((x, p - 0.9, plate + 0.05), (x, STEP_AT + 0.9, plate + 0.05), 0.4, along_y, r2=0.44, sides=12, rough=0.04, rings=5)
        # Along the edge of the roof outside the gable, on the ends of the purlins
        for t in (-1, 1):
            q = lambda y, d: (s * (OVER - 0.35), t * y, under(y) + 0.28 - d)
            pole(q(0.1, 0.1), q(EAVES - 0.25, 0.1), 0.2, along_y, sides=9, rough=0.04, rings=5)
            box((0.12, EAVES * math.hypot(1, SPREAD) + 0.05, 0.5), (s * (OVER - 0.02), t * EAVES / 2, TOP - 0.18 - SPREAD * EAVES / 2), along_y, turn=(-t * math.atan(SPREAD), 0, 0), bevel=0.02)
    pole((-OVER + 0.55, p, plate), (OVER - 0.55, p, plate), 0.42, along_x, r2=0.38, sides=12, rough=0.04, rings=12)
    for y in (0.0, -3.6, 3.6, SY + 0.35):
        pole((-OVER + 0.2, y, under(y) - 0.12), (OVER - 0.2, y, under(y) - 0.12), 0.28, along_x, r2=0.25, sides=10, rough=0.04, rings=10)
    # Rafters, whose ends show under the eaves
    for k in range(11):
        x = -OVER + 1.3 + k * (2 * OVER - 2.6) / 10
        for t in (-1, 1):
            if t > 0 and abs(x - m) < 1.9:
                continue
            pole((x, t * 0.1, under(0.1) + 0.32), (x, t * (EAVES - 0.2), under(EAVES - 0.2) + 0.32), 0.19, along_y, r2=0.17, sides=8, rough=0.04, rings=5)
    # Floor of flat stones, a row of long ones along the front
    earth = material("earth", (44, 36, 28), (88, 68, 48), (3, 3, 3), 1.3, speck=0.4)
    box((2 * in_x, SY - THICK - p + 0.8, 0.6), (0, (SY - THICK + p - 0.8) / 2, -0.06), earth, bevel=0)
    y = p - 0.9
    while y < SY - THICK - 0.1:
        e = y + (1.3 if y < p else random.uniform(1.2, 2.0))
        e = SY - THICK if SY - THICK - e < 0.7 else e
        x = -in_x + 0.1
        while x < in_x - 0.1:
            w = x + random.uniform(1.3, 2.7)
            w = in_x if in_x - w < 0.8 else w
            slab(x + 0.03, w - 0.03, y + 0.03, e - 0.03, 0.34 + random.uniform(-0.02, 0.03), 0.5, sandstone(random.choice((0, 1, 1, 3))), 0.05)
            x = w
        y = e
    # A ring of stones around old ashes, with burnt ends
    c = Vector((m - 0.4, 0.6, 0.36))
    pole(c - Vector((0, 0, 0.1)), c + Vector((0, 0, 0.06)), 1.15, material("slab", (52, 48, 44), (124, 118, 110), (4, 4, 4), 1.6, speck=0.5), sides=16)
    for k in range(10):
        w = k / 10 * math.tau + random.uniform(-0.1, 0.1)
        r = random.uniform(0.36, 0.5)
        rubble((c.x + 1.45 * math.cos(w), c.y + 1.45 * math.sin(w), 0.52), k * 1.3, (r, r * 0.85, r * 0.8, 1.0), sandstone(random.choice((1, 3, 6))), out=(0, 0, 1))
    for k in range(4):
        w = k * 1.4
        d = Vector((math.cos(w), math.sin(w), 0))
        pole(c - d * 0.2 + Vector((0, 0, 0.18 + 0.08 * k)), c + d * random.uniform(0.8, 1.1) + Vector((0, 0, 0.16)), 0.13, black, r2=0.1, sides=7, rough=0.15, rings=3)
    # Leaves have blown in, most into the corners
    leaf = [material(f"leaf{k}", *q, (5, 5, 5), 1.3, speck=0.4) for k, q in enumerate((((92, 54, 32), (150, 96, 58)), ((112, 78, 48), (168, 126, 82)), ((70, 44, 30), (116, 78, 52))))]
    for k in range(230):
        x = random.uniform(-in_x + 0.2, in_x - 0.2)
        x = math.copysign(in_x - 0.2 - abs(random.gauss(0, 1.2)), x) if random.random() < 0.45 and k % 2 else x
        y = min(SY - THICK - 0.2, random.uniform(p - 0.8, SY - THICK) if random.random() < 0.6 else SY - THICK - 0.2 - abs(random.gauss(0, 1.0)))
        on = 1.62 if abs(x) > in_x - 1.5 and -1.9 < y < 3.9 else 0.38
        if hx0 - 0.2 < x < hx1 + 0.2 and y > f - 1.1:
            continue
        w, r = random.uniform(0, 6.3), random.uniform(0.1, 0.18)
        q = [Vector((x + r * l * math.cos(w + g), y + r * l * math.sin(w + g), on + random.uniform(0.0, 0.09))) for g, l in ((0, 1.2), (1.3, 0.8), (3.14, 1.0), (-1.3, 0.8))]
        o = mesh(q, [(0, 1, 2), (0, 2, 3)], leaf[k % 3], along=0)
        for g in o.data.polygons:
            if g.normal.z < 0:
                g.flip()
        ob.flat(o, (0, 0, 1))
    # Moss on the low walls, the blocks under the posts and along the eaves
    for s in (-1, 1):
        x = s * (SX - THICK / 2)
        cushions((x, LOW_END, LOW + 0.24), (x, STEP_AT - 0.2, LOW + 0.24), 0.55, 0.6, 0.55, 0.12)
        cushions((-OVER + 0.2, s * (EAVES - 0.1), TOP + 0.13 - SPREAD * (EAVES - 0.1)), (OVER - 0.2, s * (EAVES - 0.1), TOP + 0.13 - SPREAD * (EAVES - 0.1)), 0.3, 0.55, 0.6, 0.1)
        cushions((s * (SX + 0.15), LOW_END, 0.1), (s * (SX + 0.15), SY, 0.1), 0.3, 0.7, 0.45, 0.16)


# ---- A trapper's cabin in the snow. Its porch looks to -y, its ridge runs along x and its chimney is at +x.

TX, TF, TB, TR, TFLOOR = 10.6, -7.0, 7.0, 0.46, 1.12
PLATE = 0.56 + 10 * 0.86
STEEP, PORCH_EDGE, SHALLOW = 0.8, -14.4, 0.14
CREST = PLATE + 0.35 + STEEP * 7.0
T_DOOR, T_WINDOW = (0.0, 7.0), (2.75, 6.1)
T_FRONT = [(-8.3, -5.5, *T_WINDOW), (-2.8, 0.8, *T_DOOR), (3.7, 7.0, *T_WINDOW)]
T_BACK = [(-3.4, -0.4, *T_WINDOW), (4.0, 6.8, *T_WINDOW)]
T_LEFT = [(-2.4, 0.4, *T_WINDOW)]
T_RIGHT = [(-5.6, -3.3, *T_WINDOW), (3.6, 5.9, *T_WINDOW)]
POSTS = (-10.0, -4.6, 2.2, 9.4)
RAIL = TFLOOR + 2.95
snow = lambda: material("snow", (222, 229, 240), (246, 249, 253), (1.4, 1.4, 1.4), 0.8, speck=0.06)
weathered = lambda: [material(f"logs{k}", (84, 71, 59), (148, 128, 107), [0.5 if a == k else 6.0 for a in range(3)], 1.6, speck=0.45) for k in range(3)]
driftwood = dict(dark=(82, 72, 61), light=(140, 124, 105), name="old")
crown = lambda y: CREST - STEEP * abs(y)


def snowed(a, b, wide, high, up=(0, 0, 1), every=0.5, drift=False):
    """Snow that lies on a log or a board from one point to another."""
    a, b, up = Vector(a), Vector(b), Vector(up).normalized()
    d = b - a
    side = up.cross(d).normalized()
    n, m = max(2, round(d.length / every)), 7
    p1, p2 = random.uniform(0, 9), random.uniform(0, 9)
    v = []
    for i in range(n + 1):
        c = a + d * i / n
        end = 0.35 if i in (0, n) else 1.0
        slim = 1.0
        if drift:
            # Blown against something: it runs out at both ends.
            end = slim = max(0.12, math.sin(math.pi * i / n) ** 0.5)
        fat = end * (1 + 0.22 * math.sin(i * 1.1 + p1) + 0.12 * math.sin(i * 2.7 + p2))
        for k in range(m):
            w = math.pi * k / (m - 1)
            v.append(c + side * math.cos(w) * wide * slim * (0.9 + 0.12 * fat) + up * (math.sin(w) ** 0.7 * high * fat - 0.04 - (0.1 * high * fat if k in (0, m - 1) else 0)))
    f = [(i * m + k, i * m + k + 1, (i + 1) * m + k + 1, (i + 1) * m + k) for i in range(n) for k in range(m - 1)] + [tuple(range(m)), tuple(range(n * m, n * m + m))]
    o = ob.flat(mesh(v, f, snow(), along=0), up)
    o.data.polygons.foreach_set("use_smooth", [True] * len(o.data.polygons))
    return o


def blanket(corner, u, w, deep, step=0.45):
    """Snow on a slope: from `corner` along `u` and down `w`. `deep`: how much lies at a place, given
    in feet along both; where that is nothing, the roof shows."""
    corner, u, w = Vector(corner), Vector(u), Vector(w)
    nu, nw = round(u.length / step), round(w.length / step)
    up = u.cross(w).normalized()
    up = up if up.z > 0 else -up
    p = random.uniform(0, 50)
    v, at = [], {}
    from mathutils import noise
    def much(i, j):
        a, b = u.length * i / nu, w.length * j / nw
        lumps = 0.75 + 0.35 * noise.noise(Vector((a * 0.35 + p, b * 0.35, 0))) + 0.3 * noise.noise(Vector((a * 1.1, b * 1.1 + p, 3)))
        return deep(a, b) * lumps
    h = [[much(i, j) for j in range(nw + 1)] for i in range(nu + 1)]
    here = lambda i, j: 0 <= i <= nu and 0 <= j <= nw and h[i][j] > 0.05
    # The rim is round: what has nothing beside it is low.
    for i in range(nu + 1):
        for j in range(nw + 1):
            if here(i, j):
                rim = not all(here(i + a, j + b) for a in (-1, 0, 1) for b in (-1, 0, 1))
                at[i, j] = len(v)
                shake = Vector((0, 0, 0)) if not rim else (u.normalized() * random.uniform(-0.1, 0.1) + w.normalized() * random.uniform(-0.1, 0.1))
                v.append(corner + u * i / nu + w * j / nw + shake + up * (h[i][j] * (0.55 if rim else 1.0)))
    top = len(v)
    v += [q - up * max(0.02, (q - corner).dot(up) + 0.03) for q in v]
    f, edges = [], {}
    for i in range(nu):
        for j in range(nw):
            q = [at.get(k) for k in ((i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1))]
            q = [k for k in q if k is not None]
            if len(q) >= 3:
                f.append(tuple(q))
                for a, b in zip(q, q[1:] + q[:1]):
                    edges[a, b] = edges.get((a, b), 0) + 1
    for a, b in list(edges):
        if (b, a) not in edges:
            f.append((b, a, a + top, b + top))
    o = mesh(v, f, snow(), along=0)
    if sum(q.normal.dot(up) for q in o.data.polygons) < 0:
        o.data.flip_normals()
    o.data.polygons.foreach_set("use_smooth", [True] * len(o.data.polygons))
    return o


def icicles(a, b, count, long):
    ice = material("ice", (150, 168, 186), (206, 218, 230), (3, 3, 3), 1.0)
    a, b = Vector(a), Vector(b)
    clumps = [random.random() for _ in range(max(1, count // 5))]
    for k in range(count):
        t = min(1, max(0, random.choice(clumps) + random.gauss(0, 0.03)))
        c = a.lerp(b, t)
        l = long * random.uniform(0.25, 1.0) ** 1.4
        r = 0.022 + 0.035 * l / max(long, 0.1)
        pole(c + Vector((0, random.uniform(-0.05, 0.05), 0.05)), c - Vector((random.uniform(-0.02, 0.02), 0, l)), r, ice, r2=0.006, sides=5, rough=0.12, rings=2)


def shingled(x0, x1, high, low, rows, green=0.0):
    """Split shingles on a slope from its upper edge to its lower one, both (y, z). `green`: how much
    of it moss has taken."""
    m = [material("shingles", (58, 50, 42), (116, 102, 86), (3, 3, 3), 1.3, speck=0.4, moss=0.3), material("shingles1", (74, 62, 48), (128, 110, 90), (3, 3, 3), 1.3, speck=0.4), material("shingles2", (54, 58, 26), (120, 122, 58), (4, 4, 4), 1.5, speck=0.5, moss=0.9)]
    a, b = Vector((0, *high)), Vector((0, *low))
    d = b - a
    long, down = d.length, d.normalized()
    up = Vector((1, 0, 0)).cross(down)
    up = up if up.z > 0 else -up
    step = long / rows
    for r in range(rows):
        x = x0 - random.uniform(0, 0.4)
        while x < x1:
            w = random.uniform(0.45, 1.0)
            p, q = max(x0, x) + 0.02, min(x1, x + w) - 0.02
            x += w
            if q - p < 0.15:
                continue
            t1, t0 = (r + 1) * step + random.uniform(-0.06, 0.08), max(0, r * step - 0.25)
            lift = random.uniform(0.0, 0.05)
            at = lambda x, t, h: Vector((x, 0, 0)) + a + down * t + up * h
            v = [at(x_, t, h) for t, h0, h1 in ((t0, 0.0, 0.04), (t1, 0.05, 0.17 + lift)) for x_ in (p, q) for h in (h0, h1)]
            o = mesh(v, [(1, 3, 7, 5), (4, 5, 7, 6), (0, 1, 5, 4), (2, 6, 7, 3)], m[2] if random.random() < green else random.choice(m[:2]), along=-2 if d.y > 0 else 1)
            if o.data.polygons[0].normal.dot(up) < 0:
                o.data.flip_normals()
            ob.flat(o, up)


def under_roof(x0, x1, high, low, wide=0.7):
    """Boards that carry a roof, as one sees them from below."""
    deck = material("planks", (74, 58, 44), (124, 102, 80), (0.4, 3, 3), 1.4, speck=0.4)
    a, b = Vector((0, *high)), Vector((0, *low))
    n = max(2, round((b - a).length / wide))
    up = Vector((1, 0, 0)).cross((b - a).normalized())
    up = up if up.z > 0 else -up
    for k in range(n):
        c = a.lerp(b, (k + 0.5) / n) - up * 0.06
        beam(c + Vector((x0, 0, 0)), c + Vector((x1, 0, 0)), (b - a).length / n + 0.02, 0.08, deck, up, along=2)


def t_logs(inside):
    """The four walls. From inside one sees the same logs a little nearer."""
    m = weathered()
    chink = material("chink", *(((92, 80, 66), (128, 114, 96)) if inside else ((106, 96, 82), (146, 134, 116))), (2, 2, 2), 1.0, speck=0.2)
    lift = lambda holes: [(a, b, TFLOOR + c - (0.4 if c == 0 else 0), TFLOOR + d) for a, b, c, d in holes]
    walls = [(0, TF, -1, lift(T_FRONT)), (0, TB, 1, lift(T_BACK)), (1, -TX, -1, lift(T_LEFT)), (1, TX, 1, lift(T_RIGHT))]
    for along, at, out, holes in walls:
        a, b = (-TX, TX) if along == 0 else (TF, TB)
        shift = -out * 0.12 if inside else 0
        n = 10
        # Clay between the logs, in pieces around the openings
        cuts = sorted({a, b, *(v for h in holes for v in h[:2])})
        for p, q in zip(cuts, cuts[1:]):
            c = (p + q) / 2
            own = [h for h in holes if h[0] < c < h[1]]
            z = 0.4
            for lo, hi in [(h[2], h[3]) for h in own] + [(PLATE - 0.1, 0)]:
                if lo - z > 0.1:
                    thick = 0.36 if not inside else 0.1
                    d = at + shift * (1 if not inside else 1.9)
                    size, where = ((q - p, thick, lo - z), (c, d, (lo + z) / 2)) if along == 0 else ((thick, q - p, lo - z), (d, c, (lo + z) / 2))
                    box(size, where, chink, bevel=0)
                z = hi
        for i in range(n):
            z = 0.56 + TR + i * 0.86 + (0.43 if along == 1 else 0)
            if along == 1 and i == n - 1:
                continue
            over = 0 if inside else 0.95
            at_ = (a + 0.12, b - 0.12) if inside else (a - over + random.uniform(-0.2, 0.2), b + over + random.uniform(-0.2, 0.2))
            r = TR * random.uniform(0.95, 1.04)
            pieces, u = [], at_[0]
            for p, q, lo, hi in sorted(holes):
                if lo < z + r * 0.75 and hi > z - r * 0.75:
                    pieces.append((u, p))
                    u = q
            for p, q in pieces + [(u, at_[1])]:
                e = lambda s: (s, at + shift, z) if along == 0 else (at + shift, s, z)
                pole(e(p), e(q), r, m[along], r2=r * random.uniform(0.94, 1.0), sides=12, rough=0.035, rings=max(1, round((q - p) / 3)))


def cobbled(x0, x1, y0, y1, z0, z1, size=0.62):
    """A block of round river stones that lie close to each other in mortar."""
    m = [material(f"stone{k}", d, l, (2.2, 2.2, 2.2), 1.4, speck=0.45, moss=moss) for k, (d, l, moss) in enumerate((((108, 103, 92), (178, 171, 155), 0.25), ((114, 103, 87), (170, 156, 134), 0.15), ((92, 92, 88), (148, 146, 138), 0.15), ((84, 84, 66), (134, 131, 105), 0.45)))]
    box((x1 - x0 - 0.1, y1 - y0 - 0.1, z1 - z0), ((x0 + x1) / 2, (y0 + y1) / 2, (z0 + z1) / 2), material("chink", (86, 79, 69), (132, 123, 109), (3, 3, 3), 1.2, speck=0.3), bevel=0.05)
    for along, a, b, faces in ((0, x0, x1, (y0, y1)), (1, y0, y1, (x0, x1))):
        for f in faces:
            out = -1 if f == faces[0] else 1
            z, row = z0, 0
            while z < z1:
                h = size * random.uniform(0.6, 1.25)
                u = a - random.uniform(0, size * 0.5)
                while u < b:
                    w = size * random.uniform(0.6, 1.8)
                    c = min(max(u + w / 2, a + 0.1), b - 0.1)
                    q = (c, f) if along == 0 else (f, c)
                    r = (w * 0.6, 0.17) if along == 0 else (0.17, w * 0.6)
                    k = 3 if random.random() < 0.35 - 0.09 * z else random.choice((0, 0, 1, 2))
                    zz = min(z1 - h * 0.45, z + h / 2 + random.uniform(-0.1, 0.1) * size)
                    o = rubble((*q, zz), random.uniform(0, 9), (*r, h * 0.62, 0.0), m[k], out=(0, out, 0.2) if along == 0 else (out, 0, 0.2), fine=1)
                    ob.flat(o, (0, out, 0) if along == 0 else (out, 0, 0))
                    u += w * 0.94
                z += h * 0.9
                row += 1


def t_window(along, at, out, a, b, z0, z1, m):
    """A frame, and two wings with panes that are folded back into the room."""
    size = lambda u, d, z: (u, d, z) if along == 0 else (d, u, z)
    put = lambda u, d, z: (u, at + out * d, z) if along == 0 else (at + out * d, u, z)
    c, z, w, h = (a + b) / 2, (z0 + z1) / 2, b - a, z1 - z0
    for u in (a - 0.12, b + 0.12):
        box(size(0.34, 0.95, h + 0.3), put(u, 0.02, z), m(2), bevel=0.03)
    box(size(w + 0.9, 0.95, 0.34), put(c, 0.02, z1 + 0.14), m(0 if along == 0 else 1), bevel=0.03)
    box(size(w + 0.9, 1.15, 0.24), put(c, 0.1, z0 - 0.14), m(0 if along == 0 else 1), bevel=0.03)
    for s in (-1, 1):
        # They stand a little off the wall.
        hinge = c + s * w / 2
        far = lambda t, lift: put(hinge + s * t * 0.42, -0.55 - t * 0.9, lift)
        half = w / 2 - 0.05
        for t in (0.03, half - 0.03):
            beam(far(t, z0 + 0.05), far(t, z1 - 0.05), 0.12, 0.09, m(2), (1, 0, 0) if along else (0, 1, 0))
        for e in (0.08, h / 3, 2 * h / 3, h - 0.08):
            beam(far(0, z0 + e), far(half, z0 + e), 0.09, 0.1 if e in (0.08, h - 0.08) else 0.05, m(0))


def trapper_cabin():
    m0, m1, m2 = weathered()
    for y in (TF, TB):
        box((2 * TX, 0.5, 0.9), (0, y, PLATE + 0.1), m0, bevel=0.04)
    old, trim = (lambda a: wood(a, **driftwood)), dict(dark=(84, 66, 48), light=(132, 108, 82), name="wood")
    t_logs(False)
    # What it stands on
    for x in (-TX, TX):
        for y in (TF, TB):
            pile(x - 0.75, x + 0.75, y - 0.75, y + 0.75, lambda x, y: 0.62, -0.5, bare=0.5)
    pile(TX - 0.35, TX + 0.45, TF + 0.8, TB - 0.8, lambda x, y: 0.62, -0.5, bare=0.4)
    pile(-TX - 0.45, -TX + 0.35, TF + 0.8, TB - 0.8, lambda x, y: 0.62, -0.5, bare=0.4)
    pile(-TX + 0.8, TX - 0.8, TB - 0.35, TB + 0.45, lambda x, y: 0.62, -0.5, bare=0.4)
    # Gables of upright boards
    gable = [material(f"planks{k}", (70, 54, 42), (134, 108, 84), (2.4, 2.4, 0.4), 1.4, speck=0.45) for k in (1, 2)]
    for s in (-1, 1):
        x = s * (TX + 0.05)
        n = 17
        for k in range(n):
            y = TF + (k + 0.5) * (TB - TF) / n
            z = crown(y) - 0.25
            box((0.14, (TB - TF) / n - 0.05, z - PLATE + 0.5), (x + random.uniform(-0.03, 0.03), y, (z + PLATE - 0.5) / 2), random.choice(gable), bevel=0, along=2)
            if k:
                box((0.22, 0.17, z - PLATE + 0.3), (x + s * 0.06, y - (TB - TF) / n / 2, (z + PLATE - 0.4) / 2), gable[0], bevel=0, along=2)
        pole((x + s * 0.1, TF - 0.6, PLATE + 0.02), (x + s * 0.1, TB + 0.6, PLATE + 0.02), 0.42, m1, sides=12, rough=0.04, rings=4)
    out = TX + 1.9
    # Purlins, the boards on them and the shingles
    for y in (TF - 0.2, -3.6, 0.0, 3.6, TB + 0.2):
        pole((-out + 0.1, y, crown(y) - 0.5), (out - 0.1, y, crown(y) - 0.5), 0.33, m0, r2=0.3, sides=11, rough=0.04, rings=6)
    front, back = (TF - 1.3, crown(TF - 1.3)), (TB + 1.5, crown(TB + 1.5))
    # The porch's roof lies on the lower end of the other
    knee = (TF - 0.9, crown(TF - 0.9) + 0.28)
    edge = (PORCH_EDGE - 0.7, knee[1] - SHALLOW * (knee[0] - PORCH_EDGE + 0.7))
    for a, b, rows, green, x0, x1 in (((0.0, CREST), front, 12, 0.42, -out, out), ((0.0, CREST), back, 12, 0.3, -out, out), (knee, edge, 11, 0.25, -out + 0.4, TX + 0.2)):
        under_roof(x0 + 0.05, x1 - 0.05, a, b)
        shingled(x0, x1, a, b, rows, green)
    lean = math.atan(STEEP)
    for x in (-out + 0.05, out - 0.05):
        for y, z in (front, back):
            c = Vector((x, y / 2, (CREST + z) / 2 - 0.22))
            box((0.14, math.hypot(y, CREST - z), 0.55), c, old(1), turn=((lean if y < 0 else -lean), 0, 0), bevel=0.02)
    for x in (-out + 0.45, TX + 0.15):
        beam((x, knee[0], knee[1] - 0.2), (x, edge[0], edge[1] - 0.2), 0.14, 0.42, old(1))
    # Snow: thick low on the roof, broken up higher, and gone where the sun reached the ridge
    d = Vector((0, front[0], front[1] - CREST))
    bare = lambda a, b: math.exp(-(((a - 12.5) / 5.6) ** 4)) * max(0, 1.75 - b * 0.42)
    blanket((-out - 0.12, 0.0, CREST + 0.12), (2 * out + 0.24, 0, 0), d * 0.94, lambda a, b: 0.62 - 1.15 * bare(a, b) - 0.5 * (abs(b - 3.1) < 0.3 and math.sin(a * 0.9) > 0.2))
    blanket((-out - 0.12, 0.0, CREST + 0.12), (2 * out + 0.24, 0, 0), Vector((0, back[0] + 0.15, back[1] - 0.1 - CREST)), lambda a, b: 0.75 - 0.5 * (b < 1.4 and math.sin(a * 0.7 + 2) > 0.4))
    blanket((-out + 0.3, knee[0] + 0.5, knee[1] + 0.3), (TX + out - 0.05, 0, 0), Vector((0, edge[0] - knee[0] - 0.75, edge[1] - knee[1] - 0.28)), lambda a, b: 0.85 + 0.12 * (b > 6))
    for a, b in ((-out, -7.4), (-3.0, 1.6), (3.4, 9.0)):
        snowed((a, 0.0, CREST + 0.1), (b, 0.0, CREST + 0.1), 0.55, 0.36)
    # The porch: deck, posts, the beam on them, rails and steps
    for k in range(9):
        y = TF - 0.55 - k * 0.8
        box((2 * TX - 0.2, 0.76, 0.2), (random.uniform(-0.1, 0.1), y, TFLOOR - 0.1 + random.uniform(-0.012, 0.012)), old(0), bevel=0.02)
    for x in (-TX + 0.4, 0, TX - 0.4):
        pole((x, TF, 0.62), (x, PORCH_EDGE + 0.1, 0.62), 0.32, m1, sides=10, rough=0.04, rings=3)
        pile(x - 0.55, x + 0.55, PORCH_EDGE - 0.1, PORCH_EDGE + 0.9, lambda x, y: 0.42, -0.5, bare=0.4)
    box((2 * TX - 0.1, 0.24, 0.5), (0, PORCH_EDGE + 0.28, TFLOOR - 0.42), old(0), bevel=0.03)
    box((6.0, 1.15, 0.2), (-1.2, PORCH_EDGE - 0.35, 0.5), old(0), bevel=0.03)
    for x in (-3.8, 1.4):
        box((0.3, 1.0, 0.8), (x, PORCH_EDGE - 0.35, 0.02), old(2), bevel=0.03)
    line = PORCH_EDGE + 0.55
    head = edge[1] + SHALLOW * (line - edge[0]) - 0.75
    for x in POSTS:
        pole((x, line, TFLOOR - 0.5), (x, line, head), 0.37, m2, r2=0.35, sides=12, rough=0.035, rings=5)
    pole((-out + 0.7, line, head + 0.25), (TX + 0.05, line, head + 0.25), 0.34, m0, r2=0.32, sides=12, rough=0.04, rings=8)
    for x in (-TX + 0.2, TX - 0.35):
        pole((x, TF, PLATE - 0.55), (x, line - 0.9, head - 0.15), 0.34, m1, sides=11, rough=0.04, rings=3)
    for k in range(13):
        x = -out + 1.2 + k * (TX + out - 1.8) / 12
        beam((x, knee[0], knee[1] - 0.24), (x, edge[0] + 0.15, edge[1] - 0.24), 0.24, 0.26, old(1))
    for a, b in ((0, 1), (2, 3)):
        pole((POSTS[a] - 0.1, line, RAIL - 0.22), (POSTS[b] + 0.1, line, RAIL - 0.22), 0.22, m0, r2=0.2, sides=10, rough=0.05, rings=5)
    for x in (POSTS[0], POSTS[3]):
        pole((x, line, RAIL - 0.3), (x, TF - 0.2, RAIL - 0.3), 0.2, m1, sides=10, rough=0.05, rings=4)
    icicles((-out + 0.5, edge[0] - 0.02, edge[1] + 0.02), (TX, edge[0] - 0.02, edge[1] + 0.02), 95, 0.92)
    # Door frame and windows, their wings open inside
    y = TF - 0.36
    a, b = T_FRONT[1][:2]
    for x in (a - 0.1, b + 0.1):
        box((0.34, 0.95, 7.3), (x, y + 0.3, TFLOOR + 3.6), wood(2, **trim), bevel=0.03)
    box((b - a + 0.8, 0.95, 0.4), ((a + b) / 2, y + 0.3, TFLOOR + 7.15), wood(0, **trim), bevel=0.03)
    for holes, along, at in ((T_FRONT, 0, TF - 0.4), (T_BACK, 0, TB + 0.4), (T_LEFT, 1, -TX - 0.4), (T_RIGHT, 1, TX + 0.4)):
        for q in holes:
            if q[2] > 0:
                t_window(along, at - math.copysign(0.4, at), 1 if at > 0 else -1, q[0], q[1], TFLOOR + q[2], TFLOOR + q[3], lambda k: wood(k, **trim))
                if along == 1 or at > 0:
                    e = at + math.copysign(0.14, at)
                    snowed((q[0] - 0.2, e, TFLOOR + T_WINDOW[0] - 0.16) if along == 0 else (e, q[0] - 0.2, TFLOOR + T_WINDOW[0] - 0.16), (q[1] + 0.2, e, TFLOOR + T_WINDOW[0] - 0.16) if along == 0 else (e, q[1] + 0.2, TFLOOR + T_WINDOW[0] - 0.16), 0.26, 0.14)
    # The chimney of river stones: a broad foot with steps that hold snow, and the stack
    c, x0 = 0.0, TX + 0.35
    cobbled(x0, x0 + 2.3, c - 2.8, c + 2.8, -0.4, 5.2)
    cobbled(x0, x0 + 2.1, c - 2.2, c + 2.2, 5.0, 7.4)
    cobbled(x0, x0 + 1.9, c - 1.55, c + 1.55, 7.2, CREST + 2.9)
    for s in (-1, 1):
        for y, z, q in ((2.55, 5.45, 2.2), (1.9, 7.65, 1.9)):
            snowed((x0 + 0.1, c + s * y, z), (x0 + q, c + s * y, z), 0.5, 0.3)
    for t in (-0.65, 0, 0.65):
        snowed((x0 - 0.25, c + t * 2.2, CREST + 3.05), (x0 + 2.15, c + t * 2.2, CREST + 3.05 + 0.1 * (t == 0)), 0.85, 0.5)
    cobbled(x0 + 0.5, x0 + 1.4, c - 0.55, c + 0.55, CREST + 2.9, CREST + 3.8, 0.5)
    snowed((x0 + 0.3, c, CREST + 4.0), (x0 + 1.6, c, CREST + 4.0), 0.7, 0.36)
    # Firewood under the window, a bench, and what else a trapper leaves on his porch
    for row in range(6):
        for k in range(8 - row % 2):
            x = 6.1 + k * 0.52 + row % 2 * 0.26
            if row > 3 and k < row - 2:
                continue
            z = TFLOOR + 0.25 + row * 0.44
            pole((x, TF - 0.62 + random.uniform(-0.08, 0.08), z), (x + random.uniform(-0.03, 0.03), TF - 2.3 + random.uniform(-0.2, 0.12), z), random.uniform(0.21, 0.26), wood(1, **ob.BARK), sides=random.choice((6, 7, 8)), rough=0.08)
    box((0.16, 0.2, 3.2), (10.35, TF - 2.0, TFLOOR + 1.6), old(2), bevel=0.02)
    box((3.4, 1.0, 0.16), (-7.2, TF - 1.3, TFLOOR + 1.5), old(0), bevel=0.03)
    for x in (-8.5, -5.9):
        for t in (-0.3, 0.3):
            pole((x, TF - 1.3 + t, TFLOOR + 1.45), (x + 0.05, TF - 1.3 + t * 1.5, TFLOOR), 0.09, old(2), sides=7)
    iron = material("iron", (34, 31, 28), (66, 58, 50), (3, 3, 3), 1.1)
    # Traps and a pair of snowshoes on the wall
    for k in range(3):
        x = 1.75 + 0.1 * k
        for t in range(6):
            pole((x, TF - 0.52 - 0.03 * k, TFLOOR + 6.0 - 0.2 * t), (x, TF - 0.52 - 0.03 * k, TFLOOR + 5.84 - 0.2 * t), 0.03, iron, sides=4)
        ring = [Vector((x + 0.32 * math.cos(w / 8 * math.tau), TF - 0.55 - 0.04 * k, TFLOOR + 4.4 - 0.15 * k + 0.32 * math.sin(w / 8 * math.tau))) for w in range(9)]
        for a, b in zip(ring, ring[1:]):
            pole(a, b, 0.035, iron, sides=5)
    for x in (-4.65, -3.75):
        shoe = [Vector((x + 0.36 * math.sin(t / 14 * math.tau) * (0.65 + 0.35 * math.cos(t / 14 * math.tau)), TF - 0.55, TFLOOR + 4.6 + 1.5 * math.cos(t / 14 * math.tau))) for t in range(15)]
        for a, b in zip(shoe, shoe[1:]):
            pole(a, b, 0.045, old(2), sides=5)
        for k in range(9):
            z = TFLOOR + 3.45 + k * 0.29
            r = 0.36 * max(0.1, 1 - ((z - TFLOOR - 4.85) / 1.5) ** 2)
            for t in (-1, 1):
                pole((x - r, TF - 0.55, z), (x + r, TF - 0.55, z + 0.25 * t), 0.016, old(0), sides=4)
    # Drifts against the walls and the porch, and moss on the stones
    for a, b, wide, high in (((-TX - 1.0, TF, 0), (-TX - 1.0, TB + 0.5, 0), 0.9, 0.85), ((-TX, TB + 1.1, 0), (TX, TB + 1.1, 0), 0.9, 0.8), ((TX + 0.9, TF + 0.2, 0), (TX + 0.9, -3.4, 0), 0.7, 0.5), ((TX + 0.9, 3.4, 0), (TX + 0.9, TB, 0), 0.8, 0.6), ((-TX, PORCH_EDGE - 0.1, 0), (-4.6, PORCH_EDGE - 0.1, 0), 0.9, 0.9), ((2.2, PORCH_EDGE - 0.1, 0), (TX, PORCH_EDGE - 0.1, 0), 0.8, 0.6)):
        snowed(a, b, wide * 1.7, high * 0.6, every=0.8, drift=True)
    cushions((TX + 0.5, TF, 0.62), (TX + 0.5, -3.0, 0.62), 0.3, 0.4, 0.6, 0.14)


def trapper_inside():
    m0, m1, m2 = weathered()
    f = TFLOOR
    old, newer = (lambda a: wood(a, **driftwood)), (lambda a: wood(a, **NEWER))
    iron = material("iron", (34, 31, 28), (66, 58, 50), (3, 3, 3), 1.1)
    t_logs(True)
    n = 22
    for k in range(n):
        w = (TB - TF - 0.6) / n
        box((2 * TX - 0.7, w - 0.03, 0.14), (0, TF + 0.3 + (k + 0.5) * w, f - 0.07 + random.uniform(-0.01, 0.01)), newer(0), bevel=0)
    # Nothing shows between the boards.
    box((2 * TX - 0.4, TB - TF - 0.4, 0.1), (0, 0, f - 0.3), material("dark", (22, 19, 16), (36, 31, 27)), bevel=0)
    # Under the roof: tie logs, and the gables from inside
    for x in (-5.4, 0.6, 6.4):
        pole((x, TF, PLATE - 0.25), (x, TB, PLATE - 0.25), 0.34, m1, sides=11, rough=0.04, rings=5)
    boards = material("gable", (92, 72, 54), (146, 120, 92), (3, 3, 0.7), 1.2, speck=0.3)
    for s in (-1, 1):
        x = s * (TX - 0.12)
        mesh([(x, TF, PLATE - 1.2), (x, TB, PLATE - 1.2), (x, TB, crown(TB) - 0.1), (x, 0.0, CREST - 0.1), (x, TF, crown(TF) - 0.1)], [(0, 1, 2, 3, 4)], boards, along=2)
    # Trim around the openings
    trim = dict(dark=(84, 66, 48), light=(132, 108, 82), name="wood")
    for holes, along, at in ((T_FRONT, 0, TF), (T_BACK, 0, TB), (T_LEFT, 1, -TX), (T_RIGHT, 1, TX)):
        i = at - math.copysign(0.55, at)
        put = lambda u, z: (u, i, f + z) if along == 0 else (i, u, f + z)
        size = lambda a, b, d=0.26: (a, d, b) if along == 0 else (d, a, b)
        for a, b, c, d in holes:
            for u in (a - 0.14, b + 0.14):
                box(size(0.36, d - c + 0.3), put(u, (c + d) / 2), wood(2, **trim), bevel=0.03)
            box(size(b - a + 0.8, 0.36), put((a + b) / 2, d + 0.14), wood(along, **trim), bevel=0.03)
            if c > 0:
                box(size(b - a + 0.8, 0.14, 0.7), put((a + b) / 2, c - 0.08), wood(along, **trim), bevel=0.03)
    # The door stands open, into the room
    a = T_FRONT[1][0]
    swung = ob.Matrix.Rotation(1.75, 3, "Z")
    leaf = lambda x, y, z: Vector((a + 0.1, TF + 0.5, f)) + swung @ Vector((x, y, 0)) + Vector((0, 0, z))
    for k in range(5):
        box((0.66, 0.2, 6.8), leaf(0.36 + 0.68 * k, 0, 3.5), old(2), turn=(0, 0, 1.75), bevel=0.02)
    for z in (1.3, 5.6):
        box((3.2, 0.14, 0.5), leaf(1.7, 0.16, z), old(0), turn=(0, 0, 1.75), bevel=0.02, along=0)
        box((2.4, 0.05, 0.2), leaf(1.2, -0.13, z), iron, turn=(0, 0, 1.75), bevel=0.01)
    # The fireplace: river stones, a log over it, and embers long cold
    c, x = 0.0, TX - 0.5
    for y0, y1, lo, hi in ((c - 2.7, c - 1.4, f - 0.2, 5.6), (c + 1.4, c + 2.7, f - 0.2, 5.6), (c - 2.7, c + 2.7, f + 3.2, 5.6), (c - 1.9, c + 1.9, 5.4, CREST - 1.6)):
        cobbled(x - (1.9 if hi < 6 else 1.3), x + 0.3, y0, y1, lo, hi)
    soot = material("inside", (16, 14, 13), (40, 34, 29), (2, 2, 2))
    box((0.12, 2.9, 3.6), (x - 0.62, c, f + 1.7), soot, bevel=0)
    box((3.4, 5.6, 0.24), (x - 2.0, c, f + 0.04), material("slab", (88, 82, 74), (132, 124, 112), (1, 1, 1), speck=0.4), bevel=0.05)
    pole((x - 1.85, c - 3.2, 5.55), (x - 1.85, c + 3.2, 5.55), 0.3, m1, sides=10, rough=0.05, rings=5)
    for k in range(4):
        pole((x - 1.5 + 0.2 * k, c - 0.9, f + 0.3 + 0.12 * (k % 2)), (x - 1.45 + 0.16 * k, c + 0.9, f + 0.34 + 0.12 * (k % 3)), 0.15, wood(1, **ob.BARK), sides=8, rough=0.06)
    pole((x - 1.2, c, f + 3.5), (x - 1.2, c, f + 2.3), 0.025, iron, sides=5)
    pole((x - 1.2, c, f + 1.35), (x - 1.2, c, f + 2.05), 0.36, iron, r2=0.45, sides=14)
    # A bunk of poles with a fur on it
    bx, by = -TX + 2.4, TB - 3.9
    for u in (-1.75, 1.6):
        for w in (-3.2, 3.2):
            pole((bx + u, by + w, f), (bx + u, by + w, f + 2.3 + (0.9 if w > 0 else 0)), 0.16, m2, sides=9, rough=0.05, rings=2)
    for u in (-1.75, 1.6):
        pole((bx + u, by - 3.4, f + 1.35), (bx + u, by + 3.4, f + 1.35), 0.15, m1, sides=9, rough=0.05, rings=4)
    for w in (-3.2, 3.2):
        for z in (1.35, 2.2):
            pole((bx - 1.9, by + w, f + z), (bx + 1.75, by + w, f + z), 0.12, m0, sides=8, rough=0.05, rings=2)
    box((3.2, 6.1, 0.5), (bx - 0.05, by, f + 1.65), material("canvas", (110, 100, 80), (156, 146, 122), (2, 2, 2), 1.0, speck=0.3), bevel=0.14, segments=2)
    blanket_ = material("wool", (88, 44, 38), (122, 66, 56), (6, 6, 6), 1.0, speck=0.2)
    box((3.5, 3.9, 0.3), (bx - 0.02, by - 1.1, f + 1.84), blanket_, bevel=0.1, segments=2)
    for y in (by - 2.3, by - 1.9):
        box((3.52, 0.2, 0.31), (bx - 0.02, y, f + 1.842), material("ink", (30, 26, 26), (52, 44, 42), (6, 6, 6)), bevel=0.1, segments=2)
    box((2.3, 1.1, 0.4), (bx - 0.1, by + 2.4, f + 2.02), material("canvas", (0, 0, 0), (0, 0, 0)), turn=(0.1, 0, 0), bevel=0.15, segments=3)
    # Pelts on stretchers along the back wall
    fur = [material(f"fur{k}", d, l, (9, 9, 2.4), 1.7, speck=0.4) for k, (d, l) in enumerate((((78, 62, 48), (136, 114, 90)), ((58, 50, 44), (110, 99, 88)), ((92, 72, 54), (150, 122, 94))))]
    for k, (x_, h) in enumerate(((0.75, 2.4), (1.9, 2.0), (3.0, 2.3), (7.9, 2.6), (9.1, 1.9))):
        z = f + 4.4
        shape = [(0, -0.5), (0.36, -0.44), (0.42, -0.1), (0.3, 0.25), (0.2, 0.42), (0, 0.52)]
        rim = [(p * 1.05, q * h) for p, q in shape] + [(-p * 1.05, q * h) for p, q in shape[-2:0:-1]]
        y = TB - 0.62
        mesh([(x_ + p, y, z + q) for p, q in rim] + [(x_, y - 0.07, z)], [(i, (i + 1) % len(rim), len(rim)) for i in range(len(rim))], fur[k % 3], along=2)
        pole((x_, y + 0.06, z - h * 0.6), (x_, y + 0.06, z + h * 0.62), 0.04, old(2), sides=5)
    # A table by the window, two stumps to sit on, and what is on it
    tx, ty = 4.2, -3.9
    for k in range(4):
        box((4.0, 0.66, 0.16), (tx, ty - 1.05 + 0.7 * k, f + 2.5), old(0), turn=(0, 0, 0), bevel=0.02)
    for a in (-1.7, 1.7):
        for b in (-1.0, 1.0):
            pole((tx + a, ty + b, f + 2.42), (tx + a * 1.06, ty + b * 1.1, f), 0.13, m2, sides=8, rough=0.05, rings=2)
    for a, b in ((-0.9, 2.3), (1.5, 2.2)):
        pole((tx + a, ty + b, f), (tx + a, ty + b, f + 1.45), 0.55, wood(2, **ob.BARK), sides=13, rough=0.05, rings=2)
        pole((tx + a, ty + b, f + 1.45), (tx + a, ty + b, f + 1.48), 0.5, newer(0), sides=13)
    enamel = material("enamel", (66, 78, 90), (104, 118, 130), (2, 2, 2), 1.0, speck=0.4)
    pole((tx - 1.2, ty - 0.3, f + 2.58), (tx - 1.2, ty - 0.3, f + 3.2), 0.3, enamel, r2=0.24, sides=14)
    pole((tx - 0.9, ty - 0.3, f + 2.75), (tx - 0.6, ty - 0.3, f + 3.1), 0.05, enamel, r2=0.035, sides=6)
    for a, b in ((-0.5, 0.5), (0.7, 0.2)):
        pole((tx + a, ty + b, f + 2.58), (tx + a, ty + b, f + 2.86), 0.15, enamel, r2=0.17, sides=12)
    ob.lantern(tx + 1.5, ty - 0.5, f + 3.35)
    paper = material("paper0", (158, 142, 108), (200, 186, 150), (5, 5, 5), 0.9, speck=0.35)
    box((1.5, 1.1, 0.012), (tx + 0.1, ty - 0.5, f + 2.59), paper, turn=(0, 0, 0.2), bevel=0)
    # Shelves with tins on the left wall, a rifle rack over them
    for k, z in enumerate((3.4, 4.8)):
        box((0.95, 3.6, 0.13), (-TX + 0.95, -4.7, f + z), old(1), bevel=0.02)
        for y in (-6.1, -3.3):
            beam((-TX + 0.45, y, f + z - 0.6), (-TX + 1.25, y, f + z - 0.08), 0.1, 0.12, old(0))
        for j in range(6):
            if random.random() < 0.85:
                r, h = random.uniform(0.15, 0.22), random.uniform(0.36, 0.62)
                pole((-TX + 0.95, -6.2 + j * 0.58, f + z + 0.07), (-TX + 0.95, -6.2 + j * 0.58, f + z + 0.07 + h), r, material(f"jar{j % 3}", *(((104, 46, 36), (146, 76, 60)), ((84, 88, 60), (126, 128, 92)), ((112, 108, 100), (160, 156, 146)))[j % 3], (2, 2, 2), 0.9, speck=0.4), sides=12)
    # Traps on chains beside the door, and a crate
    for k in range(4):
        x_ = 1.7 + 0.36 * k
        for t in range(7):
            pole((x_, TF + 0.68, f + 6.4 - 0.18 * t), (x_, TF + 0.68, f + 6.26 - 0.18 * t), 0.03, iron, sides=4)
        ring = [Vector((x_ + 0.16 * math.cos(w / 8 * math.tau), TF + 0.7, f + 4.75 + 0.36 * math.sin(w / 8 * math.tau))) for w in range(9)]
        for a, b in zip(ring, ring[1:]):
            pole(a, b, 0.035, iron, sides=5)
    box((1.9, 1.4, 1.2), (-TX + 1.7, -5.4, f + 0.62), old(1), turn=(0, 0, 0.08), bevel=0.04)
    # A bear's hide on the floor
    hide = [(0, 2.5), (0.5, 2.2), (0.75, 1.5), (1.9, 1.9), (2.1, 1.4), (1.15, 0.7), (1.1, -0.8), (2.0, -1.7), (1.6, -2.2), (0.6, -1.5), (0, -1.7)]
    rim = hide + [(-p, q) for p, q in hide[-2:0:-1]]
    q = ob.Matrix.Rotation(0.35, 3, "Z")
    at = lambda p, z: Vector((-1.6, 0.6, f)) + q @ Vector((p[0], p[1], z))
    mesh([at(p, 0.04) for p in rim] + [at((p[0] * 0.8, p[1] * 0.85), 0.1) for p in rim], [(i, (i + 1) % 20, (i + 1) % 20 + 20, i + 20) for i in range(20)] + [tuple(range(20, 40))], material("fur3", (34, 27, 22), (78, 62, 50), (8, 8, 8), 1.6, speck=0.4), along=1)


# ---- The log bridge on the way to it: it runs along y, over a creek.

SPAN, WAY, ARCH = 13.0, 2.3, 1.0
bridge_z = lambda y: 0.5 + ARCH * (1 - (y / SPAN) ** 2)


def log_bridge():
    m0, m1, m2 = weathered()
    dark = material("bark1", (58, 48, 38), (106, 90, 72), (6, 0.7, 6), 1.3, speck=0.4, moss=1.0)
    n = 12
    ys = [-SPAN + 2 * SPAN * k / n for k in range(n + 1)]
    # Two trunks carry it
    for x in (-1.7, 1.7):
        for a, b in zip(ys, ys[1:]):
            pole((x, a - 0.05, bridge_z(a) - 1.15), (x, b + 0.05, bridge_z(b) - 1.15), 0.72, dark, r2=0.72, sides=12, rough=0.05, rings=2)
        cushions((x * 1.32, -SPAN + 1, bridge_z(SPAN - 1) - 0.75), (x * 1.32, SPAN - 1, bridge_z(SPAN - 1) - 0.75), 0.3, 0.5, 0.45, 0.2)
    # Split logs across
    k = int(2 * SPAN / 0.62)
    for i in range(k):
        y = -SPAN + (i + 0.5) * 2 * SPAN / k
        z = bridge_z(y)
        box((2 * WAY + 0.8 + random.uniform(-0.15, 0.15), 2 * SPAN / k - 0.05, 0.3), (random.uniform(-0.06, 0.06), y, z - 0.18 + random.uniform(-0.015, 0.015)), wood(0, **driftwood), turn=(-math.atan(2 * ARCH * y / SPAN ** 2), 0, 0), bevel=0.05)
    posts = (-11.6, -4.0, 4.0, 11.6)
    for s in (-1, 1):
        x = s * (WAY + 0.35)
        for y in posts:
            z = bridge_z(y)
            pole((x, y, z - 1.0), (x, y, z + 3.35), 0.25, m2, r2=0.23, sides=10, rough=0.04, rings=4)
            # Each post has a sill that reaches out, and a brace on it
            pole((s * 0.9, y, z - 0.42), (s * (WAY + 2.3), y, z - 0.42), 0.2, m0, sides=9, rough=0.05, rings=3)
            pole((s * (WAY + 2.0), y, z - 0.25), (x + s * 0.1, y, z + 2.1), 0.17, m2, sides=8, rough=0.05, rings=2)
            snowed((s * (WAY + 1.95), y, z - 0.05), (x + s * 0.3, y, z + 2.0), 0.15, 0.13)
            snowed((s * (WAY + 0.75), y, z - 0.24), (s * (WAY + 2.3), y, z - 0.24), 0.2, 0.18)
        for a, b in zip(posts, posts[1:]):
            ends = [(a - (0.9 if a == posts[0] else 0), bridge_z(a)), (b + (0.9 if b == posts[-1] else 0), bridge_z(b))]
            for h, r in ((3.45, 0.26), (1.75, 0.19)):
                p, q = [(x, y, z + h) for y, z in ends]
                pole(p, q, r, m1, sides=11, rough=0.04, rings=5)
                snowed((x, p[1] + 0.05, p[2] + r * 0.8), (x, q[1] - 0.05, q[2] + r * 0.8), r * 0.85, 0.2)
    # Snow trodden in the middle, and thick at the sides
    for s in (-1, 1):
        for a, b in zip(ys, ys[1:]):
            snowed((s * (WAY + 0.05), a - 0.2, bridge_z(a) - 0.02), (s * (WAY + 0.05), b + 0.2, bridge_z(b) - 0.02), 0.42, 0.34)
    icicles((-2.4, -SPAN + 3, bridge_z(8) - 1.75), (-2.4, SPAN - 3, bridge_z(8) - 1.75), 30, 0.9)
    icicles((2.4, -SPAN + 3, bridge_z(8) - 1.75), (2.4, SPAN - 3, bridge_z(8) - 1.75), 30, 0.9)
    # Stones under both ends
    for y in (-SPAN + 0.6, SPAN - 0.6):
        pile(-2.9, 2.9, y - 0.9, y + 0.9, lambda x, y: bridge_z(SPAN) - 0.95, -2.2, bare=0.5)


def log_bridge_walk():
    """From bank to bank, with room for the shoulders."""
    r, n = WAY - 0.85, 8
    ys = [-SPAN + 2 * SPAN * k / n for k in range(n + 1)]
    ends = [[(-r, -SPAN - 2.2, 0), (r, -SPAN - 2.2, 0), (r, -SPAN, bridge_z(SPAN)), (-r, -SPAN, bridge_z(SPAN))], [(-r, SPAN, bridge_z(SPAN)), (r, SPAN, bridge_z(SPAN)), (r, SPAN + 2.2, 0), (-r, SPAN + 2.2, 0)]]
    return [ends[0]] + [[(-r, a, bridge_z(a)), (r, a, bridge_z(a)), (r, b, bridge_z(b)), (-r, b, bridge_z(b))] for a, b in zip(ys, ys[1:])] + [ends[1]]


# ---- An old mine in a hillside. The ground can't have a hole, so the rock around the tunnel comes with it.
# One looks into it towards +y; the hill behind has to begin at about y 17.

M_IN, M_END, M_EDGE, M_STEP = -8.0, 14.0, -6.3, 0.7
M_SETS = (-4.6, -1.0, 2.8, 6.6)
ease = lambda t: (lambda t: t * t * (3 - 2 * t))(max(0.0, min(1.0, t)))
wall_at = lambda z: 3.95 - 0.1 * z


def hill(x, y):
    """How high the rock is at a place."""
    from mathutils import noise
    at = lambda k, s: noise.noise(Vector((x * k + s, y * k, s * 1.7)))
    far = abs(x)
    d = y + 11.6 + 1.6 * at(0.12, 3) - (0.22 * max(0, far - 8))
    h = 4.6 * ease(d / 6.5) + 5.6 * ease((d - 4) / 9) + 5.2 * ease((d - 12) / 16)
    over = 8.9 + 0.22 * max(0, y - M_EDGE)
    if y > M_EDGE - 0.1:
        h = max(h, over * (1 - ease((far - 4.6) / 3.4)))
    else:
        h *= ease((far - 4.1) / 3.0)
    h *= 1 - ease((far - (13.0 if x > 0 else 9.5)) / (10.5 if x > 0 else 14.5))
    h += (1.5 * at(0.2, 7) + 0.8 * at(0.5, 1) + 0.3 * at(1.3, 5)) * min(1, h / 3)
    # Ledges
    h += 0.35 * math.sin(h * 2.6 + 2 * at(0.15, 9)) * min(1, h / 3)
    if far < 4.3 and y > M_EDGE - 0.1:
        h = max(h, over - 0.3)
    return h if h > 0.12 else -0.6


def hillside():
    n0, n1, r0, r1 = -36, 36, round(-13.3 / M_STEP), round(39 / M_STEP)
    edge = math.ceil(M_EDGE / M_STEP)
    m = material("rock", (74, 72, 66), (132, 128, 118), (0.9, 0.9, 1.6), 1.2, speck=0.45, moss=0.9)
    h = {(i, j): hill(i * M_STEP, j * M_STEP) for i in range(n0, n1 + 1) for j in range(r0, r1 + 1)}
    long = [0.0]
    for j in range(r0, r1):
        some = [math.hypot(M_STEP, h[i, j + 1] - h[i, j]) for i in range(n0, n1 + 1, 4)]
        long.append(long[-1] + sum(some) / len(some))
    broad = [0.0]
    for i in range(n0, n1):
        some = [math.hypot(M_STEP, h[i + 1, j] - h[i, j]) for j in range(r0, r1 + 1, 4)]
        broad.append(broad[-1] + sum(some) / len(some))
    f, use = [], {}
    for i in range(n0, n1):
        for j in range(r0, r1):
            q = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)]
            if max(h[k] for k in q) < 0 or (j < edge and max(abs(k[0]) for k in q) <= 6):
                continue
            f.append([use.setdefault(k, len(use)) for k in q])
    v = [(i * M_STEP, j * M_STEP, h[i, j]) for i, j in use]
    o = ob.flat(mesh(v, f, m), (0, 0, 1))
    if sum(p.normal.z for p in o.data.polygons) < 0:
        o.data.flip_normals()
    where = [(broad[i - n0], long[j - r0]) for i, j in use]
    o.data.uv_layers["flat"].data.foreach_set("uv", [k for l in o.data.loops for k in where[l.vertex_index]])
    o.data.polygons.foreach_set("use_smooth", [True] * len(o.data.polygons))


def outcrop(x, y, r, squash, seed, lift=0.0, detail=3):
    """A rock that sticks out of the hill. What is in the hill is left away."""
    import bmesh
    o = ob.crag(r, squash, seed, (x, y, max(0, hill(x, y)) + lift), detail)
    b = bmesh.new()
    b.from_mesh(o.data)
    low = [v for v in b.verts if v.co.z < max(-0.4, hill(v.co.x, v.co.y) - 0.5)]
    hidden = set(low)
    bmesh.ops.delete(b, geom=[f for f in b.faces if all(v in hidden for v in f.verts)], context="FACES")
    bad = [v for v in b.verts if v.co.y > M_IN - 6 and abs(v.co.x) < 4.0 and v.co.z < 7.4]
    assert not bad, f"rock {seed} is in the tunnel"
    b.to_mesh(o.data)
    b.free()
    o.data.polygons.foreach_set("use_smooth", [True] * len(o.data.polygons))
    o.data.set_sharp_from_angle(angle=0.42)
    ob.flat(o, (0.25 if x > 0 else -0.25, -0.7, 0.65))


def hanging(a, b, count, long):
    m = material("moss", (34, 40, 20), (78, 84, 42), (5, 5, 5), 1.6, speck=0.5)
    a, b = Vector(a), Vector(b)
    for _ in range(count):
        c = a.lerp(b, random.random())
        l = long * random.uniform(0.3, 1.0)
        pole(c + Vector((0, 0, 0.12)), c + Vector((random.uniform(-0.08, 0.08), random.uniform(-0.06, 0.03), -l)), random.uniform(0.03, 0.06), m, r2=0.008, sides=4, rough=0.3, rings=2)


def fern(x, y, z, size, count=8):
    m = material("fern", (26, 46, 18), (66, 98, 40), (4, 4, 4), 1.3, speck=0.3)
    turn = random.uniform(0, 6)
    for k in range(count):
        w = turn + math.tau * k / count + random.uniform(-0.25, 0.25)
        out, side = Vector((math.cos(w), math.sin(w), 0)), Vector((-math.sin(w), math.cos(w), 0))
        l = size * random.uniform(0.75, 1.1)
        at = lambda t: Vector((x, y, z)) + out * l * t + Vector((0, 0, l * (1.15 * t - 1.25 * t * t)))
        v, f = [], []
        for i in range(13):
            t = 0.1 + 0.9 * i / 13
            p, q = at(t), at(t + 0.05)
            wide = l * 0.2 * math.sin(math.pi * min(1, t * 0.85 + 0.12)) + 0.02
            for s in (-1, 1):
                c = len(v)
                tip = p + side * s * wide + out * wide * 0.35 - Vector((0, 0, wide * 0.25))
                v += [p, q, tip, (p + q) / 2 + Vector((0, 0, 0.03))]
                f += [(c, c + 1, c + 2), (c, c + 2, c + 3), (c + 1, c + 3, c + 2)]
        ob.flat(mesh(v, f, m), (0, 0, 1))


def tunnel(m0, m1, m2):
    dark = material("dark", (22, 19, 16), (40, 35, 30), (2, 2, 2))
    earth = material("earth", (52, 44, 36), (92, 80, 66), (2, 2, 2), 1.2, speck=0.5)
    ends = (M_IN + 0.1, *M_SETS, 10.4, M_END + 1)
    for s in (-1, 1):
        # Behind the boards it is dark
        v = [(s * (wall_at(z) + 0.42), y, z) for y in (M_IN + 0.6, M_END + 1.5) for z in (-0.4, 8.0)]
        mesh(v, [(0, 1, 3, 2)], dark)
        for a, b in zip(ends, ends[1:]):
            z = 0.3
            while z < 7.1:
                w = random.uniform(0.62, 0.86)
                c = z + w / 2
                x = s * (wall_at(c) + 0.28)
                beam((x, a - random.uniform(0.0, 0.35), c), (x + random.uniform(-0.05, 0.05), b + 0.1, c + random.uniform(-0.05, 0.05)), 0.2, w - 0.05, m1, up=(-s * 0.1, 0, 1), bevel=0.03)
                z += w
    mesh([(x, y, 7.95) for x in (-4, 4) for y in (M_IN + 0.5, M_END + 1.5)], [(0, 1, 3, 2)], dark)
    for a, b in zip(ends, ends[1:]):
        x = -3.35
        while x < 3.3:
            w = random.uniform(0.6, 0.95)
            beam((x + w / 2, a, 7.5 + random.uniform(-0.03, 0.03)), (x + w / 2, b + 0.1, 7.5 + random.uniform(-0.05, 0.05)), w - 0.04, 0.17, m1, bevel=0.03)
            x += w
    for k, y in enumerate(M_SETS):
        for s in (-1, 1):
            t = random.uniform(-0.08, 0.08)
            beam((s * (wall_at(0) - 0.2), y + t, -0.2), (s * (wall_at(6.8) - 0.25), y, 6.75), 0.72, 0.72, m2, up=(0, 1, 0), bevel=0.05)
        beam((-3.9, y, 7.05 + random.uniform(-0.04, 0.04)), (3.9, y, 7.05 + random.uniform(-0.04, 0.04)), 0.75, 0.68, m0, bevel=0.05)
    # The floor, with the track of the carts
    n, r = 12, 34
    from mathutils import noise
    y = lambda j: M_IN + 0.6 + (M_END + 1 - M_IN - 0.6) * j / r
    v = [(-4.1 + 8.2 * i / n, y(j), 0.34 + 0.07 * noise.noise(Vector((i * 0.9, j * 0.7, 2))) + (0.1 if i in (0, n) else 0) - (0.45 if j == 0 else 0)) for j in range(r + 1) for i in range(n + 1)]
    ob.flat(mesh(v, [(j * (n + 1) + i, j * (n + 1) + i + 1, (j + 1) * (n + 1) + i + 1, (j + 1) * (n + 1) + i) for j in range(r) for i in range(n)], earth), (0, 0, 1))
    rust = material("rust", (62, 38, 24), (112, 66, 38), (5, 5, 5), 1.4, speck=0.5)
    for k in range(9):
        at = -6.6 + k * 1.85
        beam((-1.75, at, 0.42), (1.75, at + random.uniform(-0.12, 0.12), 0.42), 0.5, 0.2, m0, bevel=0.04)
    for x in (-1.05, 1.05):
        beam((x, -7.0, 0.6), (x + 0.03, M_END - 3.6, 0.6), 0.13, 0.2, rust, bevel=0.02)
    # Where the roof came down
    heap = lambda x, y: 0.3 + 7.6 * ease((y - 8.6 - 0.35 * math.sin(x * 1.7) + 0.1 * x) / 5.2)
    n, r = 11, 12
    v = [(-4.1 + 8.2 * i / n, 8.0 + 6.6 * j / r, heap(-4.1 + 8.2 * i / n, 8.0 + 6.6 * j / r) - 0.25) for j in range(r + 1) for i in range(n + 1)]
    ob.flat(mesh(v, [(j * (n + 1) + i, j * (n + 1) + i + 1, (j + 1) * (n + 1) + i + 1, (j + 1) * (n + 1) + i) for j in range(r) for i in range(n)], earth), (0, -0.7, 0.7))
    stone = [material(f"fallen{k}", d, l, (1.6, 1.6, 1.6), 1.2, speck=0.35) for k, (d, l) in enumerate((((70, 66, 60), (128, 122, 112)), ((64, 56, 48), (112, 100, 86)), ((58, 58, 56), (104, 104, 100))))]
    for k in range(95):
        x, y = random.uniform(-3.6, 3.6), random.uniform(8.6, 13.6)
        s = random.uniform(0.25, 0.62) * (1.7 if random.random() < 0.18 else 1)
        rubble((x, y, heap(x, y) - 0.1 * s), random.uniform(0, 9), (s, s * random.uniform(0.7, 1), s * random.uniform(0.55, 0.85), 0.25), random.choice(stone), out=(0, -0.7, 0.7), fine=2 if s > 0.6 else 1)
    for a, b, w in (((-3.4, 9.0, 0.6), (0.8, 10.8, 5.0), 0.62), ((3.3, 9.6, 6.4), (0.6, 9.2, 1.0), 0.6), ((-1.0, 8.4, 0.75), (2.9, 9.9, 1.9), 0.55), ((-2.9, 10.2, 5.9), (-0.7, 9.4, 2.2), 0.34)):
        beam(a, b, w, w * 0.9, m0, bevel=0.05)
    for k in range(5):
        x = -2.6 + k * 1.2 + random.uniform(-0.3, 0.3)
        beam((x, 8.0, 7.4), (x + random.uniform(-0.6, 0.6), 10.6, heap(x, 10.6) + random.uniform(0.6, 1.6)), 0.6, 0.14, m1, bevel=0.02)


def mine_entrance():
    m0, m1, m2 = weathered()
    rust = material("rust", (62, 38, 24), (112, 66, 38), (5, 5, 5), 1.4, speck=0.5)
    hillside()
    # The cliff at its right, and rocks in the slope at its left and above it
    for k, (x, y, r, squash, lift, detail) in enumerate((
        (11.5, -1.5, 5.6, (1.0, 0.75, 1.35), 1.4, 4), (17.0, 2.5, 5.0, (1.0, 0.9, 1.2), 0.8, 4), (8.6, 4.5, 4.2, (1.1, 0.8, 1.0), 0.8, 4), (14.0, 9.0, 5.0, (1.3, 0.9, 0.8), 0.5, 4),
        (13.5, -7.2, 2.4, (1.2, 0.8, 0.9), 0.3, 4), (20.5, -2.5, 2.8, (1.0, 0.9, 1.0), 0.6, 4), (9.4, -8.0, 1.3, (1.2, 0.9, 0.8), 0.1, 3),
        (-8.6, -3.6, 2.7, (1.2, 0.8, 0.9), 0.4, 4), (-13.0, -2.0, 3.6, (1.1, 0.8, 0.9), 0.4, 4), (-10.6, 3.5, 3.6, (1.3, 0.8, 0.75), 0.4, 4), (-17.5, 3.0, 3.4, (1.0, 1.0, 0.9), 0.5, 4), (-6.8, -10.2, 0.9, (1.2, 0.9, 0.8), 0.1, 3),
        (-2.6, 3.0, 2.4, (1.4, 0.8, 0.6), 0.4, 4), (3.4, 10.0, 3.6, (1.3, 0.8, 0.8), 0.3, 4), (-5.0, 13.0, 4.2, (1.4, 0.9, 0.7), 0.3, 4), (-15.0, 12.0, 4.0, (1.2, 0.9, 0.8), 0.3, 4))):
        outcrop(x, y, r, squash, 41 + k * 3, lift, detail)
    tunnel(m0, m1, m2)
    # The portal: two heavy posts that lean towards each other under a beam
    y = M_IN
    feet, heads = (-4.15, 4.35), (-3.35, 3.05)
    for a, b in zip(feet, heads):
        beam((a, y - 0.15, -0.6), (b, y, 7.25), 1.15, 1.1, m2, up=(0, 1, 0), bevel=0.07, segments=2)
        for t in (0.35, 0.72, 0.8, 0.93):
            c = Vector((a, y - 0.15, -0.6)).lerp(Vector((b, y, 7.25)), t) + Vector((random.uniform(-0.12, 0.12), -0.54, 0))
            pole(c, c - Vector((0, 0.1, 0)), 0.17, rust, sides=12)
            pole(c, c - Vector((0, 0.24, 0)), 0.075, rust, sides=6)
    beam((-4.75, y - 0.1, 7.55), (4.75, y - 0.05, 8.05), 1.3, 1.15, m0, bevel=0.08, segments=2)
    for x, h in ((-1.9, 8.55), (-1.25, 8.6)):
        beam((x, y - 1.15, h), (x + 0.1, y + 2.4, h + 0.15), 0.58, 0.62, m1, bevel=0.05)
    beam((-3.9, y + 0.95, 8.1), (3.9, y + 0.95, 8.3), 0.9, 0.9, m0, bevel=0.06)
    beam((-3.8, y + 1.7, 8.75), (4.2, y + 1.5, 8.9), 0.9, 0.5, m0, bevel=0.05)
    beam((0.2, y + 0.9, 8.7), (2.6, y + 1.7, 10.1), 0.7, 0.3, m1, bevel=0.04)
    snowed((0.3, y + 0.85, 8.95), (2.6, y + 1.65, 10.3), 0.4, 0.3)
    snowed((-4.7, y - 0.1, 8.1), (-2.3, y - 0.08, 8.25), 0.72, 0.6)
    snowed((-0.9, y - 0.1, 8.3), (4.72, y - 0.05, 8.6), 0.74, 0.85)
    snowed((-1.6, y - 1.12, 8.85), (-1.5, y + 1.6, 9.0), 0.62, 0.6)
    snowed((-3.9, y + 1.2, 8.7), (4.1, y + 1.2, 8.95), 0.9, 0.75)
    for a, b, n, l in ((-4.5, -3.6, 26, 0.5), (-3.2, -2.5, 34, 0.9), (-1.8, -1.0, 40, 1.15), (1.5, 2.4, 34, 0.7), (3.7, 4.5, 14, 0.5)):
        hanging((a, y - 0.76, 7.85 + 0.05 * a), (b, y - 0.76, 7.85 + 0.05 * b), n, l)
    cushions((-4.3, y - 0.45, 7.95), (4.4, y - 0.45, 8.45), 0.35, 0.6, 0.6, 0.25)
    for s in feet:
        cushions((s - 0.6, y - 0.7, 0.35), (s + 0.6, y - 0.7, 0.35), 0.4, 0.35, 0.9, 0.35)
    icicles((-3.2, y + 0.5, 7.2), (-2.0, y + 0.5, 7.2), 22, 2.0)
    icicles((-1.9, y + 0.55, 7.2), (2.9, y + 0.6, 7.3), 34, 1.0)
    # A broken board at the right with ice on it, and props that slid down outside
    beam((3.7, y + 0.6, 7.7), (6.3, y - 0.3, 6.5), 0.75, 0.25, m0, bevel=0.03)
    snowed((3.9, y + 0.55, 7.78), (6.2, y - 0.25, 6.7), 0.42, 0.4)
    icicles((4.7, y + 0.25, 7.1), (5.8, y - 0.1, 6.7), 20, 2.6)
    for a, b in (((-4.3, y + 0.5, 5.2), (-7.6, y - 1.4, 0.7)), ((4.9, y + 0.3, 4.2), (7.2, y - 1.4, 0.8))):
        beam(a, b, 0.62, 0.6, m0, bevel=0.05)
        snowed(Vector(a) + Vector((0, 0, 0.28)), Vector(b) + Vector((0, 0, 0.28)), 0.36, 0.3)
    # In the entrance: props that fell, a rock, and what the wind brought
    beam((-3.2, -2.6, 4.7), (-1.5, -3.2, 0.35), 0.48, 0.46, m2, up=(0, 1, 0), bevel=0.05)
    beam((3.3, -5.0, 4.4), (1.5, -6.2, 0.4), 0.52, 0.5, m2, up=(0, 1, 0), bevel=0.05)
    r = ob.crag(1.0, (1.1, 0.9, 0.85), 77, (-2.75, -6.4, 0.65), 3)
    ob.flat(r, (0, -0.7, 0.7))
    ob.flat(ob.crag(0.5, (1.2, 0.9, 0.7), 78, (-3.1, -7.7, 0.35), 3), (0, -0.7, 0.7))
    twig = material("twig", (52, 38, 28), (104, 78, 58), (5, 5, 5), 1.3)
    for _ in range(46):
        c = Vector((random.gauss(2.0, 0.9), random.gauss(-7.6, 0.8), random.uniform(0.1, 0.6)))
        w, l = random.uniform(0, 6.3), random.uniform(0.6, 1.9)
        d = Vector((math.cos(w), math.sin(w), random.uniform(-0.1, 0.35))) * l / 2
        pole(c - d, c + d, random.uniform(0.02, 0.055), twig, r2=0.012, sides=5, rough=0.2, rings=2)
    for a, b, r in (((-0.6, -9.6, 0.15), (3.3, -8.9, 0.4), 0.13), ((0.6, -8.2, 0.2), (3.0, -10.2, 0.35), 0.1), ((-1.6, -10.2, 0.12), (1.2, -8.6, 0.3), 0.08)):
        pole(a, b, r, twig, r2=r * 0.6, sides=8, rough=0.15, rings=5)
        snowed(Vector(a) + Vector((0, 0, r * 0.7)), Vector(b) + Vector((0, 0, r * 0.4)), r * 0.9, 0.12)
    # What is left of the track outside, half under the snow
    out = Vector((-0.42, -0.907, 0))
    side = Vector((0.907, -0.42, 0))
    begin = Vector((-1.4, -10.6, 0.42))
    for s in (-1.3, 1.3):
        a, b = begin + side * s, begin + side * s + out * 9.5
        beam(a + Vector((0, 0, 0.1)), b + Vector((0, 0, -0.05)), 0.5, 0.45, m0, bevel=0.04)
        snowed(a + Vector((0, 0, 0.28)), b + Vector((0, 0, 0.13)), 0.36, 0.34, every=0.7)
    for k in range(5):
        c = begin + out * (0.9 + 1.95 * k) + Vector((0, 0, -0.12))
        beam(c - side * 2.2, c + side * 2.1, 0.6, 0.42, m0, bevel=0.04)
        snowed(c - side * 2.1 + Vector((0, 0, 0.17)), c + side * 2.0 + Vector((0, 0, 0.17)), 0.4, 0.3, every=0.7)
    # Ice on the cliff, and ferns
    icicles((7.2, -4.4, 9.6), (9.6, -5.2, 10.2), 26, 3.0)
    for x, q, s in ((6.8, -10.6, 2.0), (7.8, -9.6, 1.7), (-6.6, -9.0, 1.7), (-8.2, -9.8, 1.5), (10.8, -10.2, 1.4)):
        fern(x, q, max(0, hill(x, q)) + 0.2, s)


# ---- A fishing shack on stilts in a cypress swamp. Its height 0 is the water. The ridge runs along x,
# the porch looks to -y over the water, and a gangway comes down to the bank at -x.

WX, WF, WB, SF = 9.0, -7.0, 7.0, 3.2
S_RIDGE, S_SLOPE, S_DECK = 17.2, 0.786, -13.2
S_DOOR, S_WINDOW = (0.0, 6.9), (2.7, 6.4)
S_FRONT = [(-6.3, -3.5, *S_WINDOW), (-1.65, 1.65, *S_DOOR), (3.5, 6.3, *S_WINDOW)]
S_BACK = [(-3.2, -0.2, *S_WINDOW)]
S_LEFT = [(1.4, 4.0, *S_WINDOW)]
S_SHUT = (-4.2, -1.5, *S_WINDOW)
S_RIGHT = [(-1.6, 1.6, *S_WINDOW)]
S_POSTS = (-8.7, -3.0, 3.0, 8.7)
GANG = (Vector((-27.0, -12.4, 0.85)), Vector((-8.9, -10.9, SF)))
SILVER = dict(dark=(92, 83, 72), light=(158, 146, 130), name="old")
silver = lambda a: wood(a, **SILVER)
s_roof = lambda y: S_RIDGE - S_SLOPE * abs(y)
s_porch = lambda y: 11.0 + (y - WF) * 0.17


def patched(name, dark, light, scale, over, at, spots_, soft=0.035, much=0.85, speck=0.35):
    """A material with patches of another one on it. `at`: the higher, the fewer; they are more
    in some places than in others."""
    m = bpy_materials().get(name)
    if m:
        return m
    m = material(name, dark, light, scale, 1.4, speck=speck)
    t = m.node_tree
    n, link = t.nodes, t.links.new
    into = n["Principled BSDF"].inputs["Base Color"]
    last = into.links[0].from_socket
    where = n.new("ShaderNodeNewGeometry")
    fac = []
    for s, detail in ((spots_, 9.0), ((0.22, 0.22, 0.3), 2.0)):
        stretch, spots = n.new("ShaderNodeMapping"), n.new("ShaderNodeTexNoise")
        stretch.inputs["Scale"].default_value = s
        spots.inputs["Scale"].default_value, spots.inputs["Detail"].default_value, spots.inputs["Roughness"].default_value = 1.0, detail, 0.7
        link(where.outputs["Position"], stretch.inputs["Vector"])
        link(stretch.outputs[0], spots.inputs["Vector"])
        fac.append(spots.outputs["Fac"])
    both = n.new("ShaderNodeMath")
    both.operation = "MULTIPLY_ADD"
    both.inputs[1].default_value = 0.55
    link(fac[1], both.inputs[0])
    link(fac[0], both.inputs[2])
    edge = n.new("ShaderNodeMapRange")
    at += 0.275
    edge.inputs["From Min"].default_value, edge.inputs["From Max"].default_value = at, at + soft
    edge.inputs["To Max"].default_value = much
    link(both.outputs[0], edge.inputs["Value"])
    mix = n.new("ShaderNodeMix")
    mix.data_type = "RGBA"
    link(edge.outputs[0], mix.inputs[0])
    link(last, mix.inputs[6])
    mix.inputs[7].default_value = (*[(c / 255) ** 2.2 for c in over], 1)
    link(mix.outputs[2], into)
    return m


def flaking(k, axis):
    """Bare boards on which some of the pale paint is left."""
    s, p = [7.0, 7.0, 7.0], [5.5, 5.5, 5.5]
    s[axis], p[axis] = 0.6, 1.5
    dark, light = (((84, 71, 59), (138, 122, 105)), ((92, 81, 70), (146, 132, 116)), ((76, 64, 54), (128, 112, 96)))[k]
    return patched(f"pale{'y' * k}{axis}", dark, light, s, (184, 180, 167), (0.55, 0.52, 0.60)[k], p, 0.03, 0.78)


def rusting(k):
    """Tin with rust that runs down it, from nearly all of it to only some."""
    at, much = ((0.28, 0.95), (0.38, 0.92), (0.46, 0.88), (0.56, 0.8))[k]
    return patched(f"tin{'y' * k}", (122, 118, 116), (164, 168, 174), (0.9, 0.25, 0.5), ((94, 60, 47), (104, 65, 50), (110, 72, 56), (116, 80, 64))[k], at, (2.4, 0.5, 0.7), 0.07, much, 0.3)


def bpy_materials():
    import bpy
    return bpy.data.materials


def lapped(along, at, out, a, b, bottom, top, holes, row=0.56, floor=SF, paint=flaking):
    """A wall of boards that lie over each other. `top`: from where to where it is as high as that."""
    z = bottom
    while True:
        z1 = z + row
        lo, hi = top(z), top(z1)
        if lo is None:
            break
        hi = hi or ((lo[0] + lo[1]) / 2 - 0.05, (lo[0] + lo[1]) / 2 + 0.05)
        cuts = sorted(h for h in holes if floor + h[2] - 0.12 < (z + z1) / 2 < floor + h[3] + 0.12)
        u, spans = None, []
        for h in cuts:
            spans.append((u, h[0] - 0.05))
            u = h[1] + 0.05
        spans.append((u, None))
        for p, q in spans:
            # Long ones have a joint somewhere.
            p0, p1 = (max(a, lo[0]), max(a, hi[0])) if p is None else (p, p)
            q0, q1 = (min(b, lo[1]), min(b, hi[1])) if q is None else (q, q)
            if q0 - p0 < 0.15:
                continue
            joints_ = [random.uniform(p0 + 2, q0 - 2)] if q0 - p0 > 7 else []
            for (c0, c1), (d0, d1) in zip([(p0, p1)] + [(j, j) for j in joints_], [(j - 0.03, j - 0.03) for j in joints_] + [(q0, q1)]):
                if random.random() < 0.02:
                    continue
                if random.random() < 0.05 and d0 - c0 > 2.5:
                    # A piece has broken off its end.
                    c0 = c1 = c0 + random.uniform(0.4, 1.2)
                k = random.choices((0, 1, 2), (5, 3, 2))[0]
                sag = random.uniform(-0.035, 0.035) if random.random() < 0.3 else random.uniform(-0.008, 0.008)
                v = []
                for d_low, d_high in ((0.19, 0.05), (0.0, -0.03)):
                    for e, (l, r), d in ((z - 0.05, (c0, d0), d_low), (z1, (c1, max(c1 + 0.02, d1)), d_high)):
                        for w, s in ((l, -1), (r, 1)):
                            v.append((w, at + out * d, e + s * sag) if along == 0 else (at + out * d, w, e + s * sag))
                o = mesh(v, [(0, 1, 3, 2), (4, 6, 7, 5), (0, 4, 5, 1), (0, 2, 6, 4), (1, 5, 7, 3)], paint(k, along), along=along)
                n = o.data.polygons[0].normal
                if n[1 - along] * out < 0:
                    o.data.flip_normals()
        z = z1


def s_shutter(along, at, out, u, wide, z0, z1, turn=0.0, slip=0.0):
    """Upright boards that two battens and a brace hold, before a wall."""
    put = lambda w, d, z: Vector((u + w, at + out * (d + abs(w) * turn), z + slip * w) if along == 0 else (at + out * (d + abs(w) * turn), u + w, z + slip * w))
    side = 1 if wide > 0 else -1
    n, w = 3, abs(wide) / 3
    up = (0, out, 0) if along == 0 else (out, 0, 0)
    for k in range(n):
        c = side * (k + 0.5) * w
        beam(put(c, 0.2, z0 + random.uniform(0, 0.05)), put(c, 0.2, z1 - random.uniform(0, 0.08)), w - 0.03, 0.09, silver(2), up)
    for z in (z0 + 0.45, z1 - 0.5):
        beam(put(side * 0.05, 0.28, z), put(wide - side * 0.05, 0.28, z), 0.32, 0.08, silver(along), up)
    beam(put(side * 0.12, 0.28, z0 + 0.62), put(wide - side * 0.12, 0.28, z1 - 0.68), 0.26, 0.07, silver(2), up)
    iron = material("iron", (52, 34, 26), (92, 62, 46), (3, 3, 3), 1.1)
    for z in (z0 + 0.45, z1 - 0.5):
        beam(put(-side * 0.18, 0.33, z), put(side * 0.62, 0.34, z), 0.11, 0.035, iron, up)


def s_frame(along, at, out, h, sash=True, floor=SF, paint=silver):
    size = lambda u, d, z: (u, d, z) if along == 0 else (d, u, z)
    put = lambda u, d, z: (u, at + out * d, z) if along == 0 else (at + out * d, u, z)
    lo, hi, c, w = floor + h[2], floor + h[3], (h[0] + h[1]) / 2, h[1] - h[0]
    for u in (h[0] - 0.14, h[1] + 0.14):
        box(size(0.36, 0.46, hi - lo + 0.1), put(u, 0.06, (lo + hi) / 2), paint(2), bevel=0.02)
    box(size(w + 0.85, 0.5, 0.36), put(c, 0.07, hi + 0.17), paint(along), bevel=0.02)
    if h[2] == 0:
        return
    box(size(w + 0.9, 0.72, 0.15), put(c, 0.14, lo - 0.06), paint(along), bevel=0.02)
    if sash:
        # The upper one is still there with two of its panes; the lower one has gone.
        z = hi - 0.72
        for du, dz, x, y in ((0, 0.66, w - 0.05, 0.12), (0, -0.66, w - 0.05, 0.14), (-w / 2 + 0.08, 0, 0.14, 1.4), (w / 2 - 0.08, 0, 0.14, 1.4), (0, 0, 0.07, 1.3)):
            box(size(x, 0.1, y), put(c + du, -0.06, z + dz), paint(2 if y > 1 else along), bevel=0)


def s_leaves(places, z, tilt=lambda x, y: 0.0):
    """Dead leaves and needles that have gathered: x, y, how far they spread along both, how many."""
    leaf = [material(f"leaf{k}", d, l, (4, 4, 4), 1.0) for k, (d, l) in enumerate((((88, 58, 40), (124, 84, 58)), ((70, 54, 40), (106, 82, 60)), ((106, 82, 52), (140, 112, 74))))]
    v, g = [[], [], []], [[], [], []]
    for x, y, wide, deep, count in places:
        for _ in range(count * 2):
            k = random.randrange(3)
            a, t = random.uniform(0, math.tau), random.random() ** 0.7
            p = Vector((x + t * wide * math.cos(a), y + t * deep * math.sin(a), 0))
            p.z = z(p.x, p.y) + random.uniform(0.01, 0.07)
            w = random.uniform(0, math.tau)
            long, thin = random.choice(((0.13, 0.065), (0.10, 0.05), (0.2, 0.02)))
            d, o = Vector((math.cos(w), math.sin(w), 0)) * long, Vector((-math.sin(w), math.cos(w), 0)) * thin
            for q in (d, o):
                q.z = q.y * tilt(p.x, p.y) + random.uniform(-0.03, 0.03)
            j = len(v[k])
            v[k] += [p - d, p + o, p + d, p - o]
            g[k].append((j, j + 1, j + 2, j + 3))
    for k in range(3):
        if v[k]:
            o = mesh(v[k], g[k], leaf[k], along=0)
            for f in o.data.polygons:
                if f.normal.z < 0:
                    f.flip()


def shack_walls():
    whole = lambda a, b, high: lambda z: (a, b) if z < high else None
    front, back = s_porch(WF) - 0.35, s_roof(WB) - 0.2
    lapped(0, WF, -1, -WX, WX, SF - 0.5, whole(-WX, WX, front), S_FRONT)
    lapped(0, WB, 1, -WX, WX, SF - 0.5, whole(-WX, WX, back), S_BACK)
    def gable(z):
        half = (S_RIDGE - 0.25 - z) / S_SLOPE
        return None if half < 0.3 else (max(WF, -half), min(WB, half))
    lapped(1, -WX, -1, WF, WB, SF - 0.5, gable, S_LEFT + [S_SHUT])
    lapped(1, WX, 1, WF, WB, SF - 0.5, gable, S_RIGHT)
    for x in (-WX, WX):
        for y in (WF, WB):
            high = front if y < 0 else back
            box((0.5, 0.5, high - SF + 0.7), (x, y, (high + SF - 0.6) / 2), silver(2), bevel=0.03)
    # Windows, their shutters, and the door that stands open inside
    for holes, along, at, out in ((S_FRONT, 0, WF, -1), (S_BACK, 0, WB, 1), (S_LEFT, 1, -WX, -1), (S_RIGHT, 1, WX, 1)):
        for h in holes:
            s_frame(along, at, out, h)
    lo, hi = SF + S_WINDOW[0] - 0.1, SF + S_WINDOW[1] + 0.1
    for a, b, *_ in (S_FRONT[0], S_FRONT[2]):
        s_shutter(0, WF, -1, a - 0.3, -1.35, lo, hi, 0.10)
        s_shutter(0, WF, -1, b + 0.3, 1.35, lo, hi, 0.22, 0.02)
    s_shutter(1, WX, 1, S_RIGHT[0][0] - 0.3, -1.4, lo, hi, 0.05)
    s_shutter(0, WB, 1, S_BACK[0][1] + 0.3, 1.4, lo, hi, 0.05, -0.05)
    s_frame(1, -WX, -1, S_SHUT, False)
    a, b = S_SHUT[:2]
    s_shutter(1, -WX, -1, a - 0.02, (b - a) / 2 - 0.02, lo + 0.1, hi - 0.1, 0.0, 0.015)
    s_shutter(1, -WX, -1, b + 0.02, -(b - a) / 2 + 0.14, lo + 0.1, hi - 0.1, 0.06, 0.03)
    # Patches where boards have gone, and a boat hook against the wall
    for y, z, w in ((4.9, SF + 3.4, 1.5), (-0.6, SF + 1.4, 2.0), (-3.0, SF + 1.7, 1.7)):
        beam((-WX - 0.18, y - w / 2, z), (-WX - 0.17, y + w / 2, z + random.uniform(-0.12, 0.12)), 0.42, 0.07, silver(1), (-1, 0, 0))
    pole((-WX - 1.6, 0.4, -1.5), (-WX - 0.25, 0.1, SF + 2.6), 0.045, material("iron", (60, 54, 50), (104, 96, 88), (3, 3, 3)), sides=6)


def fishing_shack():
    """Its roofs, and what carries that of the porch."""
    # Rafters, laths, and tin from which most of the zinc has gone
    out = WX + 1.0
    dy, dz = 7.9, s_roof(7.9)
    for k in range(10):
        x = -WX + k * 2 * WX / 9
        for s in (-1, 1):
            beam((x, 0, S_RIDGE - 0.22), (x, s * dy, dz - 0.22), 0.16, 0.4, silver(1))
        beam((x, WF, s_porch(WF) - 0.2), (x, S_DECK - 0.5, s_porch(S_DECK - 0.5) - 0.2), 0.16, 0.34, silver(1))
    for s in (-1, 1):
        for k in range(6):
            y = s * (0.5 + k * 1.45)
            box((2 * out - 0.1, 0.3, 0.07), (0, y, s_roof(y) + 0.02), silver(0), turn=(-s * math.atan(S_SLOPE), 0, 0), bevel=0)
    for y in (WF - 1.2, WF - 3.6, S_DECK - 0.4):
        box((2 * out - 0.1, 0.3, 0.07), (0, y, s_porch(y) + 0.02), silver(0), turn=(math.atan(0.17), 0, 0), bevel=0)
    red, zinc = [rusting(k) for k in (0, 1, 2)], rusting(3)
    mixed = [red[0], red[0], red[1], red[1], red[2], zinc]
    for s in (-1, 1):
        low, mid = (s * 8.2, s_roof(8.2)), (s * 4.0, s_roof(4.0))
        for (y0, z0), (y1, z1), lift in ((low, (s * 3.7, s_roof(3.7)), 0.02), (mid, (0.0, S_RIDGE), 0.07)):
            if s < 0:
                sheets(-out, out, y0, y1, lift, mixed, (), (z0, z1))
            else:
                sheets(-out, out, y1, y0, lift, mixed, (), (z1, z0))
        beam((-out, s * 0.36, S_RIDGE - 0.02), (out, s * 0.36, S_RIDGE - 0.02), 0.85, 0.05, red[1], (0, s * S_SLOPE, 1))
    e = S_DECK - 1.1
    sheets(-out + 0.1, out - 0.1, e, WF + 0.1, 0.0, [red[1], red[2], red[2], zinc], (), (s_porch(e), s_porch(WF + 0.1)))
    for x in (-out + 0.06, out - 0.06):
        for s in (-1, 1):
            beam((x, 0, S_RIDGE - 0.12), (x, s * 8.15, s_roof(8.15) - 0.12), 0.14, 0.55, silver(1))
    for x in (-out + 0.2, out - 0.2):
        beam((x, WF, s_porch(WF) - 0.14), (x, e + 0.1, s_porch(e) - 0.14), 0.12, 0.36, silver(1))
    # The porch's posts, the beam on them and its rail
    line = S_DECK + 0.35
    head = s_porch(line) - 0.62
    for k, x in enumerate(S_POSTS):
        box((0.44, 0.44, head - SF + 0.1), (x, line, (head + SF) / 2), silver(2), turn=(0, (0.0, 0.006, -0.008, 0.004)[k], 0), bevel=0.03)
    box((2 * WX + 0.5, 0.34, 0.5), (0, line, head + 0.2), silver(0), bevel=0.03)
    for x in (S_POSTS[0], S_POSTS[3]):
        beam((x, line, head + 0.1), (x, WF, head + 0.35), 0.3, 0.34, silver(1))
    beam((S_POSTS[2], line, SF + 2.3), (S_POSTS[3], line, SF + 2.3), 0.24, 0.3, silver(0))
    beam((S_POSTS[3], line, SF + 3.2), (S_POSTS[3], WF - 0.1, SF + 3.25), 0.24, 0.3, silver(1))
    # Leaves where the two roofs meet, and here and there on them
    s_leaves([(0.0, -7.9, 9.0, 0.45, 520), (-5.0, -7.3, 2.6, 0.9, 260), (3.5, -6.6, 1.6, 0.6, 90)], lambda x, y: max(s_porch(y), s_roof(y)) + 0.22, lambda x, y: 0.4)
    s_leaves([(-1.5, -10.8, 6.5, 2.0, 190), (5.5, -5.0, 2.5, 2.0, 40), (-6, -3, 2, 2, 30)], lambda x, y: (s_porch(y) if y < -7.6 else s_roof(y)) + 0.2, lambda x, y: 0.17 if y < -7.6 else S_SLOPE)


def shack_deck():
    """What the shack stands on, its porch and the gangway."""
    wet = material("rind", (58, 48, 39), (112, 98, 82), (5, 5, 0.6), 1.4, speck=0.4)
    line = S_DECK + 0.35
    stilts = [(x, y) for y in (line, WF, 0.0, WB) for x in (-8.6, -4.3, 0.0, 4.3, 8.6)]
    for x, y in stilts:
        lean = random.uniform(-0.18, 0.18)
        pole((x + lean, y + random.uniform(-0.15, 0.15), -7.0), (x, y, SF - 0.75), 0.44, wet, r2=0.38, sides=11, rough=0.04, rings=6)
        # Where the water has been, they are darker.
        pole((x + lean * 0.4, y, -1.0), (x + lean * 0.35, y, 0.55 + random.uniform(-0.1, 0.1)), 0.46, material("bark", (34, 32, 24), (62, 60, 44), (4, 4, 4), 1.3), sides=11, rough=0.03, rings=2)
    for a, b, y in ((8.6, 7.0, line), (-8.6, -6.4, line), (4.3, 1.4, WB), (-4.3, -1.6, WF)):
        beam((a, y - 0.35, SF - 0.9), (b, y - 0.3, -1.4), 0.2, 0.4, silver(2), (0, 1, 0))
    for y0, y1, x in ((line, WF, 8.6), (0.0, WB, -8.6), (WF, 0.0, 8.6)):
        beam((x + 0.36, y0, SF - 1.0), (x + 0.36, y1 - 1.0, -1.2), 0.2, 0.38, silver(2), (1, 0, 0))
    for y in (line - 0.25, WF, 0.0, WB):
        box((2 * WX + 0.6, 0.36, 0.6), (0, y, SF - 0.45), silver(0), bevel=0.03)
    for x in (-WX, -4.5, 0, 4.5, WX):
        box((0.32, WB - line, 0.5), (x, (WB + line) / 2, SF - 0.42), silver(1), bevel=0.02)
    # The porch's boards, some of them short or lifted
    n = 27
    w = (2 * WX + 0.7) / n
    for k in range(n):
        x = -WX - 0.35 + (k + 0.5) * w
        y0 = S_DECK - random.uniform(-0.12, 0.2)
        if k in (19,):
            y0 += 1.3
        box((w - random.uniform(0.04, 0.09), WF - y0 - 0.05, 0.16), (x, (WF + y0) / 2, SF - 0.08 + random.uniform(-0.02, 0.02)), silver(1), turn=(random.uniform(-0.004, 0.004), random.uniform(-0.03, 0.03), random.uniform(-0.004, 0.004)), bevel=0.02)
    # The gangway: two beams on posts, and boards of which some are gone
    a, b = GANG
    d = b - a
    flat_ = Vector((d.x, d.y, 0)).normalized()
    side = Vector((-flat_.y, flat_.x, 0))
    for s in (-1, 1):
        beam(a + side * 1.75 * s - Vector((0, 0, 0.38)), b + side * 1.75 * s - Vector((0, 0, 0.38)), 0.28, 0.62, silver(0))
        for t, over in ((0.31, 0.5 if s < 0 else -0.35), (0.55, -0.35 if s < 0 else 1.0), (0.82, -0.35)):
            p = a + d * t + side * (2.1 * s)
            box((0.48, 0.48, p.z + over + 7.0), (p.x, p.y, (p.z + over - 7.0) / 2), silver(2), turn=(0.02 * s, 0, 0.1), bevel=0.04)
    for t in (0.31, 0.55, 0.82):
        p = a + d * t - Vector((0, 0, 0.9))
        beam(p - side * 2.5, p + side * 2.5, 0.26, 0.5, silver(1))
    beam(a + d * 0.31 + side * 2.1 - Vector((0, 0, 1.0)), a + d * 0.45 - side * 2.0 - Vector((0, 0, 3.6)), 0.18, 0.34, silver(2))
    n = 27
    pitch = math.atan2(d.z, d.to_2d().length)
    turn = math.atan2(flat_.y, flat_.x)
    for k in range(n):
        if k in (10, 17):
            continue
        t = (k + 0.5) / n
        p = a + d * t + Vector((0, 0, -0.02 + random.uniform(-0.01, 0.03)))
        crooked = random.random() < 0.25
        q = turn + (random.uniform(-0.07, 0.07) if crooked else random.uniform(-0.015, 0.015))
        long = 4.3 + random.uniform(-0.35, 0.3)
        if k in (11, 16):
            # One end has dropped into the gap.
            q += 0.10
        r = ob.Matrix.Rotation(q, 3, "Z") @ ob.Matrix.Rotation(-pitch + random.uniform(-0.04, 0.04), 3, "Y") @ ob.Matrix.Rotation(random.uniform(-0.012, 0.012), 3, "X")
        s = Vector((d.length / n / 2 - random.uniform(0.02, 0.05), long / 2, 0.08))
        own = [Vector((i * s.x, j * s.y, h * s.z)) for i in (-1, 1) for j in (-1, 1) for h in (-1, 1)]
        mesh([p + r @ c for c in own], [(0, 1, 3, 2), (4, 6, 7, 5), (0, 4, 5, 1), (2, 3, 7, 6), (0, 2, 6, 4), (1, 5, 7, 3)], silver(1), local=own, along=1, bevel=0.025)
    s_leaves([(-4.0, -7.9, 5.0, 0.7, 240), (3.0, -10.0, 6.0, 2.6, 130), (-6.5, -12.0, 2.0, 1.0, 60)], lambda x, y: SF)
    s_leaves([(-14.0, -11.3, 4.5, 1.8, 150), (-22.0, -12.0, 4.5, 1.8, 170)], lambda x, y: (a + d * max(0, min(1, (x - a.x) / d.x))).z + 0.07)


# The boat: its bow, its stern, and half of how wide it is on the way
BOW, STERN = Vector((-4.0, -18.0, 0.0)), Vector((9.5, -22.6, 0.0))


def shack_boat():
    from mathutils import Quaternion
    d = (STERN - BOW).normalized()
    side = Vector((-d.y, d.x, 0))
    long = (STERN - BOW).length
    # It lies deeper at the stern and leans a little.
    lie = lambda u, w, z: BOW + d * u + side * w + Vector((0, 0, z - 0.62 - 0.055 * (u - 3) + 0.035 * w))
    half_ = lambda t: 2.15 * (1 - (1 - min(1, t / 0.55)) ** 2.0) ** 0.75 if t < 0.55 else 2.15 - 0.55 * ((t - 0.55) / 0.45) ** 1.6
    keel = lambda t: 0.75 * max(0, 1 - t / 0.35) ** 2 + 0.25 * max(0, (t - 0.6) / 0.4) ** 2
    rim = lambda t: 1.72 + 0.62 * max(0, 1 - t / 0.6) ** 2 + 0.12 * t
    n = 18
    ts = [k / n for k in range(n + 1)]
    grey = [material(f"old{k}", *c, (0.8, 6, 6), 1.5, speck=0.45) for k, c in enumerate((((82, 74, 62), (150, 139, 120)), ((64, 57, 44), (116, 106, 86))))]
    inner = material("oldy", (70, 68, 60), (134, 130, 118), (1.5, 4, 4), 1.4, speck=0.5)
    for s in (-1, 1):
        # Three boards on each side
        for j in range(3):
            v = []
            for thick in (0.0, 0.09):
                for t in ts:
                    for e in (j / 3, (j + 1) / 3 + 0.03):
                        w = max(0.03, half_(t) * (0.72 + 0.28 * e)) + 0.03 * (2 - j) * (e < (j + 0.5) / 3) - thick
                        v.append(lie(t * long, s * max(0.0, w), keel(t) + (rim(t) - keel(t)) * min(1, e)))
            c = 2 * (n + 1)
            f = [(2 * k, 2 * k + 1, 2 * k + 3, 2 * k + 2) for k in range(n)]
            f += [(c + 2 * k, c + 2 * k + 2, c + 2 * k + 3, c + 2 * k + 1) for k in range(n)] + [(2 * k + 1, c + 2 * k + 1, c + 2 * k + 3, 2 * k + 3) for k in range(n)] + [(2 * k, 2 * k + 2, c + 2 * k + 2, c + 2 * k) for k in range(n)]
            local = [Vector((t * long, q * 0.62 + j * 0.62, h)) for h in (0, 0.09) for t in ts for q in (0, 1)]
            mesh(v, f, grey[1] if j == 0 else grey[0], local=local, along=0)
        # The rail on top, and ribs inside
        for a, b in zip(ts, ts[1:]):
            beam(lie(a * long, s * half_(a), rim(a) + 0.03), lie(b * long, s * half_(b), rim(b) + 0.03), 0.26, 0.09, silver(0))
        for t in (0.17, 0.3, 0.43, 0.56, 0.69, 0.82):
            beam(lie(t * long, s * (half_(t) * 0.72 - 0.12), keel(t) + 0.05), lie(t * long, s * (half_(t) - 0.13), rim(t) - 0.05), 0.2, 0.12, silver(2), side)
    v = [lie(t * long, s * half_(t) * 0.72, keel(t) + h) for h in (0.0, 0.1) for t in ts for s in (-1, 1)]
    c = 2 * (n + 1)
    mesh(v, [(2 * k, 2 * k + 1, 2 * k + 3, 2 * k + 2) for k in range(n)] + [(c + 2 * k, c + 2 * k + 2, c + 2 * k + 3, c + 2 * k + 1) for k in range(n)], inner, along=0, local=[Vector((t * long, s * 1.4, h)) for h in (0, 0.1) for t in ts for s in (-1, 1)])
    # Transom, stem and seats
    w0, w1 = half_(1) * 0.72, half_(1)
    v = [lie(long + q, s * w, z) for q in (-0.12, 0.04) for w, z in ((w0, keel(1) - 0.02), (w1 + 0.03, rim(1) + 0.12)) for s in (-1, 1)]
    mesh(v, [(0, 1, 3, 2), (4, 6, 7, 5), (0, 4, 5, 1), (2, 3, 7, 6), (0, 2, 6, 4), (1, 5, 7, 3)], grey[0], along=1)
    beam(lie(-0.05, 0, keel(0) - 0.05), lie(-0.12, 0, rim(0) + 0.28), 0.24, 0.3, silver(2), d)
    for t, wide in ((0.13, 1.7), (0.5, 1.0), (0.88, 1.9)):
        z = rim(t) - 0.42
        for k in range(2):
            u = t * long + (k - 0.5) * wide / 2
            w = half_(u / long) - 0.12
            v = [lie(u + q * (wide / 4 - 0.02), s * (half_((u + q * wide / 4) / long) - 0.12), z + h) for h in (0, 0.12) for q in (-1, 1) for s in (-1, 1)]
            mesh(v, [(0, 1, 3, 2), (4, 6, 7, 5), (0, 4, 5, 1), (2, 3, 7, 6), (0, 2, 6, 4), (1, 5, 7, 3)], silver(1), along=1)
    spot = lambda t, w: lie(t * long, w, 0)
    for t, count in ((0.88, 120), (0.13, 40), (0.5, 24)):
        c = spot(t, 0)
        s_leaves([(c.x, c.y, 0.75, 0.75, count)], lambda x, y, t=t: lie((Vector((x, y, 0)) - BOW).dot(d), (Vector((x, y, 0)) - BOW).dot(side), rim(t) - 0.29).z)
    # The line that holds it, tied to a stilt of the porch
    p, q = lie(-0.1, 0, rim(0) + 0.1), Vector((-4.3, S_DECK + 0.3, SF - 0.9))
    hemp = material("rope", (104, 90, 66), (146, 130, 100), (8, 8, 8))
    c = [p.lerp(q, k / 10) - Vector((0, 0, 1.3 * math.sin(math.pi * k / 10))) for k in range(11)]
    for x, y in zip(c, c[1:]):
        pole(x, y, 0.045, hemp, sides=5)
    for z in (0, 0.09, 0.18):
        ring = [q + Vector((0.45 * math.cos(w), 0.45 * math.sin(w), z)) for w in [k / 10 * math.tau for k in range(11)]]
        for x, y in zip(ring, ring[1:]):
            pole(x, y, 0.045, hemp, sides=5)


def shack_inside():
    old, newer = silver, (lambda a: wood(a, **NEWER))
    iron = material("iron", (38, 32, 28), (74, 56, 44), (3, 3, 3), 1.2)
    f, x1, y0, y1 = SF, WX - 0.25, WF + 0.25, WB - 0.25
    n = 24
    for k in range(n):
        w = (y1 - y0) / n
        box((2 * x1, w - 0.03, 0.13), (0, y0 + (k + 0.5) * w, f - 0.065 + random.uniform(-0.01, 0.01)), newer(0), bevel=0)
    box((2 * x1, y1 - y0, 0.1), (0, 0, f - 0.3), material("dark", (22, 19, 16), (36, 31, 27)), bevel=0)
    # Boards inside the walls, of which some have gone, and the frame that shows there
    pale = [material(f"gable{k}", d, l, (3, 0.5, 3), 1.2, speck=0.5) for k, (d, l) in enumerate((((92, 88, 76), (134, 128, 112)), ((78, 84, 78), (116, 122, 112)), ((84, 70, 56), (126, 108, 88))))]
    front, back = s_porch(WF) - 0.5, s_roof(WB) - 0.45
    for along, at, a, b, holes, m, high in ((0, y0, -x1, x1, S_FRONT, 0, front), (0, y1, -x1, x1, S_BACK, 0, back), (1, -x1, y0, y1, S_LEFT + [S_SHUT], 1, None), (1, x1, y0, y1, S_RIGHT, 1, None)):
        z = f + 0.4
        while z < (high or S_RIDGE - 1.0):
            half = (S_RIDGE - 0.7 - z - 0.35) / S_SLOPE
            lo, hi = (a, b) if high else (max(a, -half), min(b, half))
            u, spans = lo, []
            for h in sorted(h for h in holes if f + h[2] - 0.3 < z < f + h[3] + 0.3):
                spans.append((u, h[0] - 0.05))
                u = h[1] + 0.05
            for p, q in spans + [(u, hi)]:
                if q - p < 0.25 or random.random() < 0.05:
                    continue
                size, c = (q - p, 0.08, 0.72), ((p + q) / 2, at, z)
                if along:
                    size, c = (0.08, q - p, 0.72), (at, (p + q) / 2, z)
                turn = random.uniform(-0.003, 0.003)
                box(size, c, pale[2 if z > f + 8.6 else m], turn=(0, turn, 0) if along == 0 else (turn, 0, 0), bevel=0, along=along)
            z += 0.75
        inward = -1 if at > 0 else 1
        for h in holes:
            for u in (h[0] - 0.12, h[1] + 0.12):
                size = (0.3, 0.14, h[3] - h[2] + 0.2)
                c = (u, at + inward * 0.09, f + (h[2] + h[3]) / 2)
                box(size if along == 0 else (size[1], size[0], size[2]), c if along == 0 else (c[1], c[0], c[2]), old(2), bevel=0.02)
            for z, deep in ((f + h[3] + 0.1, 0.14),) + (((f + h[2] - 0.08, 0.5),) if h[2] > 0 else ()):
                size, c = (h[1] - h[0] + 0.6, deep, 0.24 if deep < 0.3 else 0.14), ((h[0] + h[1]) / 2, at + inward * deep / 2, z)
                box(size if along == 0 else (size[1], size[0], size[2]), c if along == 0 else (c[1], c[0], c[2]), old(along), bevel=0.02)
    for x in (-5.0, 0.0, 5.0):
        box((0.3, y1 - y0, 0.45), (x, 0, f + 7.55), old(1), bevel=0.02)
    # The door, open against the wall behind it
    q = ob.Matrix.Rotation(1.2, 3, "Z")
    at = lambda u, d, z: Vector((1.6, y0 + 0.2, f)) + q @ Vector((-u, d, 0)) * 1.0 + Vector((0, 0, z))
    q = ob.Matrix.Rotation(-1.75, 3, "Z")
    flat_ = q @ Vector((0, 1, 0))
    for k in range(5):
        beam(at(0.32 + 0.62 * k, 0, 0.08), at(0.32 + 0.62 * k, 0, 6.8), 0.59, 0.12, old(2), flat_)
    for z in (0.9, 5.9):
        beam(at(0.1, 0.1, z), at(3.05, 0.1, z), 0.5, 0.1, old(0), flat_)
    beam(at(0.3, 0.1, 1.2), at(2.9, 0.1, 5.6), 0.4, 0.09, old(2), flat_)
    # A cot with a striped mattress along the back wall
    for x in (2.6, 8.4):
        for y in (4.1, 6.5):
            box((0.22, 0.22, 2.3 if x > 8 else 1.7), (x, y, f + (1.15 if x > 8 else 0.85)), old(2), bevel=0.02)
    for y in (4.1, 6.5):
        box((5.9, 0.14, 0.4), (5.5, y, f + 1.3), old(0), bevel=0.02)
    tick = material("canvas", (140, 132, 112), (184, 176, 152), (2, 2, 2), 0.9, speck=0.4)
    stripe = material("canvas1", (76, 84, 96), (112, 118, 126), (2, 2, 2), 0.9, speck=0.4)
    for k in range(12):
        box((5.7, 0.2, 0.42), (5.5, 4.2 + k * 0.2, f + 1.72 + 0.03 * math.sin(k)), stripe if k % 3 == 1 else tick, bevel=0.03)
    box((1.3, 1.8, 0.35), (7.6, 5.3, f + 2.08), tick, turn=(0.03, 0.05, 0.12), bevel=0.14, segments=3)
    box((2.2, 2.3, 0.10), (3.9, 5.25, f + 1.98), material("wool", (80, 50, 44), (114, 76, 64), (5, 5, 5), 1.0, speck=0.3), turn=(0.02, 0.02, 0.06), bevel=0.04)
    # A stove made of a drum in the corner, with its pipe through the roof
    sx, sy = -7.2, 5.6
    for a in (-0.7, 0.7):
        for b in (-0.6, 0.6):
            pole((sx + a, sy + b, f), (sx + a, sy + b * 0.7, f + 0.9), 0.06, iron, sides=6)
    pole((sx - 1.2, sy, f + 1.7), (sx + 1.2, sy, f + 1.7), 0.95, iron, sides=20)
    pole((sx + 1.2, sy, f + 1.7), (sx + 1.28, sy, f + 1.7), 0.5, iron, sides=14)
    box((1.4, 1.1, 0.08), (sx + 0.2, sy, f + 2.66), iron, bevel=0.02)
    pole((sx - 0.6, sy, f + 2.6), (sx - 0.6, sy, s_roof(sy) - 0.2), 0.24, material("rust", (74, 48, 36), (118, 84, 66), (3, 3, 1), 1.2), sides=12)
    glass_ = [material(f"jar{k}", d, l, (2, 2, 2), 0.8) for k, (d, l) in enumerate((((70, 84, 74), (112, 128, 114)), ((92, 58, 30), (136, 92, 50)), ((126, 138, 138), (168, 180, 176))))]
    tins = [material(f"can{k}", d, l, (4, 4, 4), 1.0, speck=0.5) for k, (d, l) in enumerate((((94, 56, 46), (130, 86, 70)), ((70, 82, 86), (98, 120, 126)), ((132, 124, 108), (176, 168, 150)), ((146, 112, 54), (182, 150, 88))))]
    def bottle(x, y, z, k, h=0.7):
        pole((x, y, z), (x, y, z + h * 0.6), 0.13, glass_[k], sides=10)
        pole((x, y, z + h * 0.6), (x, y, z + h * 0.78), 0.13, glass_[k], r2=0.05, sides=10)
        pole((x, y, z + h * 0.78), (x, y, z + h), 0.05, glass_[k], sides=8)
    can = lambda x, y, z, k: pole((x, y, z), (x, y, z + 0.42), 0.16, tins[k], sides=12)
    # Shelves over the head of the cot
    for k, z in enumerate((f + 4.3, f + 5.6)):
        box((4.4, 0.75, 0.12), (5.4, y1 - 0.42, z), old(0), turn=(0, 0.012 * (k * 2 - 1), 0), bevel=0.02)
        for x in (3.7, 7.1):
            beam((x, y1 - 0.08, z - 0.6), (x, y1 - 0.7, z - 0.08), 0.09, 0.1, old(1))
        for j in range(9):
            x = 3.5 + j * 0.47
            if random.random() < 0.8:
                bottle(x, y1 - 0.4, z + 0.09, random.randrange(3), random.uniform(0.55, 0.8)) if random.random() < 0.4 else can(x, y1 - 0.42, z + 0.09, random.randrange(4))
    # A table under the closed shutters, with what the last angler left, and a stool
    for k in range(4):
        box((0.62, 3.6, 0.12), (-8.3 + 0.65 * k, -2.9, f + 2.5), old(1), bevel=0.02)
    for x in (-8.4, -6.5):
        for y in (-4.5, -1.3):
            box((0.24, 0.24, 2.45), (x, y, f + 1.22), old(2), bevel=0.02)
    for y in (-4.5, -1.3):
        box((1.9, 0.12, 0.36), (-7.45, y, f + 2.2), old(0), bevel=0)
    ob.lantern(-7.9, -1.7, f + 3.98)
    box((0.9, 1.5, 0.55), (-7.4, -3.0, f + 2.85), material("enamel", (58, 78, 66), (92, 112, 96), (3, 3, 3), 1.2, speck=0.5), turn=(0, 0, 0.2), bevel=0.04)
    box((0.12, 0.6, 0.08), (-7.35, -3.0, f + 3.18), iron, turn=(0, 0, 0.2), bevel=0.02)
    can(-6.9, -1.9, f + 2.57, 2)
    pole((-6.8, -4.1, f + 2.57), (-6.8, -4.1, f + 2.9), 0.17, material("enamely", (150, 154, 152), (196, 200, 194), (2, 2, 2)), sides=12)
    bottle(-8.1, -4.3, f + 2.57, 1, 0.85)
    for a in (0.3, 1.9, 3.4, 5.0):
        pole((-5.9 + 0.42 * math.cos(a), -5.2 + 0.42 * math.sin(a), f), (-5.9 + 0.3 * math.cos(a), -5.2 + 0.3 * math.sin(a), f + 1.55), 0.07, old(2), sides=7)
    pole((-5.9, -5.2, f + 1.55), (-5.9, -5.2, f + 1.67), 0.6, newer(0), sides=16)
    # Cane poles, oars and a landing net in the corner at the front
    cane = material("straw", (132, 108, 66), (182, 156, 104), (4, 4, 1), 1.0)
    for k in range(6):
        pole((7.4 + 0.18 * k, -5.9 - 0.08 * k, f), (8.45, -6.2 + 0.18 * k, f + 7.4 - 0.25 * k), 0.055, cane, r2=0.03, sides=6)
    for k in range(2):
        a, b = Vector((6.9 + 0.5 * k, -6.15, f + 1.5)), Vector((7.4 + 0.4 * k, -6.55, f + 6.8))
        pole(a, b, 0.09, newer(2), sides=8)
        beam(a + (a - b).normalized() * 1.4, a, 0.5, 0.07, newer(2), (0, 1, 0))
    # A gill net that hangs on the wall over the table's end, with corks along its upper edge
    twine = material("rope", (112, 100, 78), (160, 146, 118), (8, 8, 8))
    knot = lambda i, j: Vector((-x1 + 0.14 + 0.05 * math.sin(i * 2 + j), -5.9 + 0.3 * i - 0.02 * j * (i - 7) * 0.4, f + 7.2 - 0.1 * abs(math.sin(i * 0.45)) - 0.26 * j - 0.3 * math.sin(i * 0.22 * math.pi / 2) ** 2))
    for i in range(16):
        for j in range(9):
            if j < 8 and i < 15:
                pole(knot(i, j), knot(i + 1, j + 1), 0.014, twine, sides=3)
                pole(knot(i + 1, j), knot(i, j + 1), 0.014, twine, sides=3)
        if i % 3 == 0:
            pole(knot(i, 0) - Vector((0, 0.16, 0)), knot(i, 0) + Vector((0, 0.16, 0)), 0.12, tins[0], sides=9)
        if i < 15:
            pole(knot(i, 0), knot(i + 1, 0), 0.03, twine, sides=5)
    # A crawfish trap, a bucket, a coil of rope and a crate
    wire = material("wire", (72, 62, 54), (118, 104, 92), (4, 4, 4))
    cx, cy = 7.6, -4.2
    for k in range(9):
        z = f + 0.08 + 0.25 * k
        ring = [Vector((cx + 0.62 * math.cos(w), cy + 0.62 * math.sin(w), z)) for w in [j / 12 * math.tau for j in range(13)]]
        for a, b in zip(ring, ring[1:]):
            pole(a, b, 0.022, wire, sides=3)
    for j in range(12):
        w = j / 12 * math.tau
        pole((cx + 0.62 * math.cos(w), cy + 0.62 * math.sin(w), f + 0.05), (cx + 0.62 * math.cos(w), cy + 0.62 * math.sin(w), f + 2.1), 0.022, wire, sides=3)
    ob.pail(-3.9, 6.0, f)
    ob.rope(x1 - 0.06, 3.2, f + 5.4, 0.75, twine, -1)
    box((1.9, 1.3, 1.1), (0.9, 6.0, f + 0.56), newer(0), turn=(0, 0, 0.08), bevel=0.03)
    for j in range(3):
        bottle(0.4 + 0.45 * j, 6.0, f + 1.12, (0, 1, 0)[j], 0.75)
    # A mounted bass, whose paint has gone pale
    fish = material("canvas2", (72, 82, 62), (138, 138, 112), (3, 3, 3), 1.2, speck=0.4)
    box((2.6, 0.12, 1.2), (-6.4, y1 - 0.12, f + 6.6), newer(0), bevel=0.04)
    shape = [(0.0, 0.05), (0.12, 0.2), (0.3, 0.33), (0.5, 0.32), (0.72, 0.18), (0.86, 0.09), (0.9, 0.12), (1.0, 0.34)]
    for (a, r), (b, s) in zip(shape, shape[1:]):
        v = [(-7.45 + 2.1 * q, y1 - 0.2 - d, f + 6.6 + h * w) for q, w in ((a, r), (b, s)) for d, h in ((0, -1), (0.16 * (q < 0.85) + 0.03, -0.5), (0.2 * (q < 0.85) + 0.04, 0.1), (0.14 * (q < 0.85) + 0.03, 0.6), (0, 1))]
        mesh(v, [(k, k + 1, k + 6, k + 5) for k in range(4)], fish, along=0)
    s_leaves([(0.0, -5.2, 1.8, 1.4, 110), (-7.6, 2.8, 1.0, 1.3, 50), (7.6, 0.2, 0.9, 1.4, 50), (-1.7, 5.6, 1.4, 0.9, 40), (0.0, 0.0, 6.0, 3.0, 60)], lambda x, y: f)


def shack_walk():
    """From the bank up the gangway, along the porch and in, around what stands there."""
    a, b = GANG
    d = b - a
    flat_ = Vector((d.x, d.y, 0)).normalized()
    side = Vector((-flat_.y, flat_.x, 0)) * 1.15
    low = a - flat_ * 3.4
    low.z = 0.3
    end = b + flat_ * 1.0
    quad = lambda p, q: [tuple(round(v, 3) for v in c) for c in (p - side, q - side, q + side, p + side)]
    flat = lambda x0, x1, y0, y1: [(x0, y0, SF), (x1, y0, SF), (x1, y1, SF), (x0, y1, SF)]
    return [quad(low, a), quad(a, b), quad(b, end), flat(-8.4, 8.1, -12.3, -7.9), flat(-0.95, 0.75, -8.2, -5.6), flat(-0.95, 0.75, -6.2, -2.0), flat(-4.9, 0.75, -6.1, 3.3), flat(2.7, 6.0, -6.1, 3.3), flat(-5.9, 6.0, -2.3, 3.3), flat(5.5, 8.1, -2.9, 3.3), flat(-8.1, -4.9, 0.0, 3.7), flat(-3.2, -0.3, 3.0, 6.1)]


# ---- An abandoned ranch in the brush country: a windmill with a ladder to its platform, the round
# tank it once filled, a line shack and a fence of cedar posts. Each stands for itself on the map.

MILL, MILL_TOP, MILL_HUB, MILL_EDGE = 18.5, 29.0, 30.6, 4.6
LADDER = (Vector((0.0, -7.3, -1.2)), Vector((0.0, -4.88, MILL)))
DRY = dict(dark=(86, 73, 60), light=(156, 138, 116), name="old")
dry = lambda a: wood(a, **DRY)
mill_half = lambda z: 4.2 - 3.7 * z / MILL_TOP


def cedar(a, b, r, r2=None):
    """A post that was a trunk: bent, with ridges and a stub or two."""
    m = material("bark", (74, 62, 52), (150, 134, 114), (7, 7, 0.7), 1.6, speck=0.5)
    a, b = Vector(a), Vector(b)
    n, off = 5, Vector((random.uniform(-1, 1), random.uniform(-1, 1), 0)) * r * 0.7
    p = [a.lerp(b, k / n) + off * math.sin(k / n * 5 + r * 40) for k in range(n + 1)]
    w = [r + ((r2 or r * 0.8) - r) * k / n for k in range(n + 1)]
    for k in range(n):
        pole(p[k], p[k + 1] + (p[k + 1] - p[k]) * 0.04, w[k] * random.uniform(0.95, 1.08), m, r2=w[k + 1], sides=9, rough=0.13, rings=2)
    # Its broken end
    for k in range(3):
        t = random.uniform(0, math.tau)
        d = Vector((math.cos(t), math.sin(t), 0)) * r * 0.4
        pole(p[n] + d - (b - a).normalized() * 0.1, p[n] + d * 0.6 + (b - a).normalized() * random.uniform(0.06, 0.28), r * 0.42, m, r2=r * 0.1, sides=5)
    if random.random() < 0.6:
        k = random.randrange(2, n)
        t = random.uniform(0, math.tau)
        pole(p[k], p[k] + Vector((math.cos(t) * r * 2.2, math.sin(t) * r * 2.2, r * 1.6)), r * 0.36, m, r2=r * 0.2, sides=6, rough=0.1)


def windmill():
    """The tower with its platform and the ladder at -y. Its head turns, see below."""
    corner = lambda sx, sy, z: Vector((sx * mill_half(z), sy * mill_half(z), z))
    iron = material("iron", (70, 48, 38), (112, 82, 64), (3, 3, 3), 1.2, speck=0.3)
    for sx in (-1, 1):
        for sy in (-1, 1):
            joint = 14.6 + sx * 1.2
            for z0, z1 in ((-1.2, joint), (joint, MILL_TOP)):
                beam(corner(sx, sy, z0), corner(sx, sy, z1), 0.46, 0.46, dry(2), (sx, 0, 0), bevel=0.03)
            for z in (joint - 0.6, joint + 0.6):
                box((0.56, 0.56, 0.14), corner(sx, sy, z), iron, bevel=0.01)
            pole(corner(sx, sy, -0.6), corner(sx, sy, 0.12) + Vector((0, 0, 0)), 0.75, concrete(), sides=11, rough=0.1)
    # Its four sides: level pieces, and braces that cross between them
    levels = (1.1, 9.6, 17.6, 24.2)
    for turn in range(4):
        c, s = [(1, 0), (0, 1), (-1, 0), (0, -1)][turn]
        at = lambda u, z, d: Vector((c * u * mill_half(z) - s * -(mill_half(z) + d), s * u * mill_half(z) + c * -(mill_half(z) + d), z))
        up = (s, -c, 0)
        for k, z in enumerate(levels):
            over = 0.5 if k == 0 else 0.25
            q = 1 + over / mill_half(z)
            beam(at(-q, z, 0.28), at(q, z + random.uniform(-0.05, 0.05), 0.28), 0.42, 0.14, dry(0), up)
        for k, (z0, z1) in enumerate(zip(levels, levels[1:])):
            for q in (-1, 1):
                if (turn, k, q) == (1, 0, 1):
                    # One has come off below and hangs.
                    beam(at(q * 0.8, z0 + 2.7, 0.75), at(-q * 0.98, z1 - 0.3, 0.42), 0.36, 0.11, dry(2), up)
                    continue
                beam(at(q * 0.98, z0 + 0.2, 0.28 if q < 0 else 0.4), at(-q * 0.98, z1 - 0.2, 0.28 if q < 0 else 0.4), 0.36, 0.11, dry(2), up)
    # What carries the platform, and its boards
    e, z = MILL_EDGE, MILL
    for x in (-mill_half(z) - 0.3, mill_half(z) + 0.3):
        beam((x, -e + 0.1, z - 0.42), (x, e - 0.1, z - 0.42), 0.24, 0.5, dry(1))
    for y in (-e + 0.35, 0.0, e - 0.35):
        beam((-e + 0.1, y, z - 0.24), (e - 0.1, y, z - 0.24), 0.2, 0.3, dry(0)) if y else None
    n = 15
    w = 2 * e / n
    for k in range(n):
        x = -e + (k + 0.5) * w
        a, b = -e - random.uniform(-0.05, 0.22), e + random.uniform(-0.05, 0.25)
        for p, q in ((a, b),) if abs(x) > 0.5 else ((a, -0.35), (0.35, b)):
            box((w - random.uniform(0.03, 0.07), q - p, 0.14), (x, (p + q) / 2, z - 0.07 + random.uniform(-0.012, 0.012)), dry(1), turn=(0, random.uniform(-0.03, 0.03), random.uniform(-0.006, 0.006)), bevel=0.015)
    # A rail around it, open where the ladder comes up
    r = e - 0.1
    for x, y in ((-r, -r), (r, -r), (r, r), (-r, r), (-1.25, -r), (1.25, -r), (0, r), (-r, 0), (r, 0)):
        box((0.26, 0.26, 3.7), (x, y, z + 1.2), dry(2), turn=(random.uniform(-0.012, 0.012), random.uniform(-0.012, 0.012), 0), bevel=0.02)
    for a, b in (((-r, r), (r, r)), ((-r, -r), (-r, r)), ((r, -r), (r, r)), ((-r, -r), (-1.25, -r)), ((1.25, -r), (r, -r))):
        beam((*a, z + 3.0), (*b, z + 3.0), 0.4, 0.14, dry(0 if a[1] == b[1] else 1))
        beam((*a, z + 1.5 + random.uniform(-0.1, 0.1)), (*b, z + 1.5), 0.12, 0.3, dry(0 if a[1] == b[1] else 1))
    # The ladder
    a, b = LADDER
    d = (b - a).normalized()
    for x in (-0.8, 0.8):
        beam(a + Vector((x, 0, 0)), b + d * 3.2 + Vector((x, 0, 0)), 0.16, 0.36, dry(2), (0, -1, 0))
    k = 0
    while 0.9 + k * 1.05 < (b - a).length - 0.3:
        p = a + d * (1.9 + k * 1.05) + Vector((0, -0.2, 0))
        if k != 6 and p.z < MILL - 0.4:
            box((1.95 + random.uniform(-0.1, 0.15), 0.12, 0.3), p, dry(0), turn=(0.0, random.uniform(-0.03, 0.03), 0), bevel=0.02)
        elif k == 6:
            # Broken, but the halves still hold.
            for s in (-1, 1):
                beam(p + Vector((s * 0.95, 0, 0)), p + Vector((s * 0.06, 0, -0.16)), 0.12, 0.28, dry(0))
        k += 1
    for z in (1.1, 9.6, 17.6):
        y = a.y + (b.y - a.y) * (z - a.z) / (b.z - a.z)
        for x in (-0.8, 0.8):
            beam((x, y, z), (x, -mill_half(z) - 0.2, z), 0.14, 0.26, dry(1))
    # The rod that worked the pump, the pump, and the pipe to the tank at +x
    beam((0, 0, 3.4), (0.02, 0, MILL_HUB - 0.8), 0.16, 0.16, dry(2), (1, 0, 0))
    pole((0, 0, -0.8), (0, 0, 3.0), 0.2, iron, sides=10)
    pole((0, 0, 2.2), (0, 0, 2.9), 0.34, iron, sides=10)
    pole((0, 0, 3.0), (0, 0, 3.6), 0.05, iron, sides=6)
    pole((0, 0, -0.5), (0, 0, 0.16), 0.95, concrete(), sides=14, rough=0.06)
    path = [(0, 0, 2.55), (3.6, 0, 2.6), (4.3, 0, 3.0), (4.5, 0, 4.7), (4.9, 0, 5.0), (6.9, 0, 4.95), (7.1, 0, 4.6)]
    for p, q in zip(path, path[1:]):
        pole(p, q, 0.11, iron, sides=8)
    # The top of the tower: a cap and the pipe on which the head turns
    box((1.5, 1.5, 0.3), (0, 0, MILL_TOP), dry(0), bevel=0.03)
    pole((0, 0, MILL_TOP), (0, 0, MILL_HUB - 0.35), 0.24, iron, sides=10)


def mill_head():
    """What turns into the wind. Its height 0 is the shaft, the wheel is at -y and the vane at +y."""
    iron, zinc = material("rust", (76, 40, 30), (124, 72, 54), (2.5, 2.5, 2.5), 1.3, speck=0.3), rusting(3)
    pole((0, 0, -0.55), (0, 0, 0.3), 0.36, iron, sides=12)
    box((0.62, 1.25, 0.66), (0, -0.15, 0.05), iron, bevel=0.12, segments=2)
    pole((0, -0.7, 0), (0, -1.45, 0), 0.13, iron, sides=10)
    pole((0, -0.75, 0), (0, -0.98, 0), 0.26, iron, sides=12)
    for x, z in ((0.0, 0.25), (0.2, -0.3), (-0.2, -0.3)):
        pole((x, 0.4, z), (x * 0.3, 7.2, z * 0.45), 0.05, iron, sides=6)
    for y in (2.4, 4.6):
        t = (y - 0.4) / 6.8
        c = [Vector((x * (1 - 0.7 * t), y, z * (1 - 0.55 * t))) for x, z in ((0.0, 0.25), (0.2, -0.3), (-0.2, -0.3))]
        for p, q in zip(c, c[1:] + c[:1]):
            pole(p, q, 0.035, iron, sides=5)
    # The vane: wide at its end, which is cut in, with a fold along the middle
    shape = [(5.2, 0.75), (6.0, 1.12), (8.6, 1.5), (8.3, 0.0), (8.6, -1.5), (6.0, -1.12), (5.2, -0.75)]
    v = [(x, y, z) for x in (-0.025, 0.025) for y, z in shape]
    n = len(shape)
    mesh(v, [tuple(range(n)), tuple(range(2 * n - 1, n - 1, -1))] + [(k, k + n, (k + 1) % n + n, (k + 1) % n) for k in range(n)], zinc, along=1)
    for y, h in ((5.5, 0.85), (7.3, 1.25)):
        box((0.12, 0.13, 2 * h), (0, y, 0), iron, bevel=0)


def mill_wheel():
    """Eighteen blades, some of them bent and two gone. It turns around y."""
    iron, tins = material("rust", (76, 40, 30), (124, 72, 54), (2.5, 2.5, 2.5), 1.3, speck=0.3), [rusting(3), rusting(3), rusting(2)]
    y0 = -1.75
    pole((0, y0 + 0.35, 0), (0, y0 - 0.4, 0), 0.3, iron, sides=14)
    for y in (y0 - 0.32, y0 + 0.28):
        pole((0, y - 0.04, 0), (0, y + 0.04, 0), 0.46, iron, sides=16)
    spot = lambda r, t, y: Vector((r * math.sin(t), y, r * math.cos(t)))
    for r, y in ((2.15, y0 + 0.1), (3.75, y0 + 0.12)):
        ring = [spot(r, k / 36 * math.tau, y) for k in range(37)]
        for k, (p, q) in enumerate(zip(ring, ring[1:])):
            beam(p, q, 0.16, 0.05, iron, spot(1, (k + 0.5) / 36 * math.tau, 0))
    for k in range(6):
        t = (k + 0.25) / 6 * math.tau
        for y, s in ((y0 - 0.32, 0.06), (y0 + 0.28, -0.06)):
            pole(spot(0.36, t, y), spot(3.75, t + s, y0 + 0.12), 0.035, iron, sides=5)
    for k in range(18):
        if k in (4, 11):
            continue
        t = k / 18 * math.tau
        bent = {7: 0.5, 13: -0.35}.get(k, random.uniform(-0.05, 0.05))
        pitch = 0.62 + random.uniform(-0.05, 0.05)
        rows, across = 6, 5
        v = []
        for back in (0.0, 0.022):
            for i in range(rows):
                e = i / (rows - 1)
                r = 1.75 + 2.95 * e
                wide = 0.62 + 0.72 * e
                for j in range(across):
                    q = (j / (across - 1) - 0.5) * wide
                    sag = 0.16 * wide * (1 - (2 * j / (across - 1) - 1) ** 2)
                    side = q * math.cos(pitch) - sag * math.sin(pitch)
                    deep = q * math.sin(pitch) + sag * math.cos(pitch) + back + bent * e * e
                    p = spot(r, t, y0 + deep - 0.05)
                    v.append(p + Vector((math.cos(t), 0, -math.sin(t))) * side)
        c = rows * across
        f = [(i * across + j, i * across + j + 1, (i + 1) * across + j + 1, (i + 1) * across + j) for i in range(rows - 1) for j in range(across - 1)]
        mesh(v, f + [tuple(c + q for q in reversed(g)) for g in f], tins[k % 3], along=2, local=[Vector((j * 0.3, b * 0.02, i * 0.6 + k)) for b in (0, 1) for i in range(rows) for j in range(across)])
        # The two arms that hold it
        for r in (2.15, 3.75):
            pole(spot(r, t, y0 + 0.1), spot(r + 0.02, t, y0 + 0.1 + bent * ((r - 1.75) / 2.95) ** 2), 0.05, iron, sides=5)


def mill_walk():
    """Up the ladder and around on the platform."""
    a, b = LADDER
    y = lambda z: a.y + (b.y - a.y) * (z - a.z) / (b.z - a.z) - 0.85
    lo, hi, o = 1.95 + 0.35, MILL_EDGE - 0.45, MILL
    flat = lambda x0, x1, y0, y1: [(x0, y0, o), (x1, y0, o), (x1, y1, o), (x0, y1, o)]
    up = [(-0.55, y(-1.2), -1.2), (0.55, y(-1.2), -1.2), (0.55, y(o), o), (-0.55, y(o), o)]
    # One steps on it from a little before it, since the rungs keep one away.
    foot = [(-2.2, -11.4, 0.0), (2.2, -11.4, 0.0), (0.6, round(y(0), 3) + 0.02, 0.0), (-0.6, round(y(0), 3) + 0.02, 0.0)]
    # Wider towards the platform, too, so that one who looks for the ladder slides to it.
    top = round(y(o), 3) - 0.02
    off = [(-0.45, top, o), (0.45, top, o), (1.9, -hi + 0.05, o), (-1.9, -hi + 0.05, o)]
    return [foot, [tuple(round(v, 3) for v in p) for p in up], off, flat(-hi, hi, -hi, -lo), flat(-hi, hi, lo, hi), flat(-hi, -lo, -hi, hi), flat(lo, hi, -hi, hi)]


# ---- The tank

TANK, TANK_HIGH = 5.3, 4.3


def limestone(k):
    c = ((134, 118, 94), (186, 170, 142)), ((148, 134, 110), (202, 188, 162)), ((120, 100, 76), (172, 150, 120)), ((140, 126, 106), (192, 178, 152)), ((112, 102, 88), (164, 152, 132)), ((150, 126, 92), (200, 178, 142)), ((104, 92, 74), (150, 136, 114))
    return material(f"stone{k}", *c[k % 7], (1.6, 1.6, 1.6), 1.1, speck=0.35)


def stone_tank():
    """Field stones in mortar, dry inside, where grass grows."""
    wall = 0.95
    chink = material("chink", (132, 120, 100), (176, 164, 142), (2, 2, 2), 1.0, speck=0.3)
    around = math.tau * TANK
    bend = lambda p: Vector(((TANK - p.y) * math.sin(p.x / TANK), -(TANK - p.y) * math.cos(p.x / TANK), p.z))
    top = lambda x: TANK_HIGH - 0.36
    first = len(ob.parts)
    masonry((0, 0, 0), (1, 0, 0), (0, -1, 0), 0.0, around, -0.5, top, row=0.62, long=1.25, paint=limestone)
    masonry((0, wall, 0), (1, 0, 0), (0, 1, 0), 0.0, around, 1.6, top, row=0.62, long=1.25, paint=limestone)
    for o in ob.parts[first:]:
        for v in o.data.vertices:
            v.co = bend(v.co)
        o.data.update()
    n = 48
    def lathe(profile, m, smooth=0.0):
        k = len(profile)
        v = [bend(Vector((j / n * around, y + smooth * random.uniform(-1, 1), z + smooth * random.uniform(-1, 1)))) for j in range(n) for y, z in profile]
        # What closes the profile is left away if it is never seen.
        f = [(j * k + i, (j + 1) % n * k + i, (j + 1) % n * k + i + 1, j * k + i + 1) for j in range(n) for i in range(k - 1)]
        return mesh(v, f, m, along=0)
    o = lathe([(0.05, -0.5), (0.05, TANK_HIGH - 0.3)], chink)
    o = lathe([(wall - 0.05, TANK_HIGH - 0.3), (wall - 0.05, 1.6)], chink)
    # The rim: smoothed mortar, chipped here and there
    lathe([(-0.10, TANK_HIGH - 0.42), (-0.16, TANK_HIGH - 0.10), (-0.05, TANK_HIGH), (wall * 0.5, TANK_HIGH + 0.03), (wall + 0.06, TANK_HIGH), (wall + 0.13, TANK_HIGH - 0.12), (wall + 0.08, TANK_HIGH - 0.42)], material("slab", (128, 118, 100), (180, 170, 150), (1.2, 1.2, 1.2), 1.1, speck=0.4), 0.025)
    # Dried mud, higher in the middle where the wind has left it
    mud = material("earth", (112, 90, 66), (164, 138, 106), (1.5, 1.5, 1.5), 1.4, speck=0.5)
    r = TANK - wall + 0.1
    v, f, rings = [Vector((0, 0, 2.7))], [], 7
    for i in range(1, rings + 1):
        for j in range(28):
            t = j / 28 * math.tau
            v.append(Vector((r * i / rings * math.cos(t), r * i / rings * math.sin(t), 2.7 - 0.5 * (i / rings) ** 2 + random.uniform(-0.05, 0.05))))
    for j in range(28):
        f.append((0, 1 + j, 1 + (j + 1) % 28))
        for i in range(rings - 1):
            a, b = 1 + i * 28 + j, 1 + i * 28 + (j + 1) % 28
            f.append((a, a + 28, b + 28, b))
    mesh(v, f, mud, along=0)
    for k in range(26):
        t, q = random.uniform(0, math.tau), random.uniform(0.3, 1.0) ** 0.6 * (r - 0.3)
        rubble((q * math.cos(t), q * math.sin(t), 2.7 - 0.5 * (q / r) ** 2), random.uniform(0, 9), (random.uniform(0.08, 0.3), random.uniform(0.08, 0.26), random.uniform(0.06, 0.16), 1.0), limestone(random.randrange(7)), (0, 0, 1), 1)
    # Grass in it, and brush that grows against it
    straw = [material(f"straw{q}", d, l, (6, 6, 1), 1.1) for q, (d, l) in (("", ((150, 122, 74), (204, 176, 122))), ("2", ((118, 98, 62), (166, 144, 98))))]
    def tuft(x, y, z, high, count, lean=0.35):
        v, f = [], []
        for _ in range(count):
            t, h = random.uniform(0, math.tau), high * random.uniform(0.55, 1.1)
            d, w = Vector((math.cos(t), math.sin(t), 0)), Vector((-math.sin(t), math.cos(t), 0)) * 0.022
            s = Vector((x, y, z)) + d * random.uniform(0, 0.25)
            q = random.uniform(0.3, 1.0) * lean * h
            p = [s, s + d * q * 0.35 + Vector((0, 0, h * 0.6)), s + d * q + Vector((0, 0, h))]
            j = len(v)
            v += [p[0] - w, p[0] + w, p[1] - w * 0.8, p[1] + w * 0.8, p[2]]
            f += [(j, j + 1, j + 3, j + 2), (j + 2, j + 3, j + 4)]
        mesh(v + v, f + [tuple(len(v) + i for i in reversed(g)) for g in f], random.choice(straw), along=2)
    for k in range(24):
        t, q = random.uniform(0, math.tau), random.random() ** 0.6 * (r - 0.4)
        tuft(q * math.cos(t), q * math.sin(t), 2.6 - 0.5 * (q / r) ** 2, random.uniform(1.2, 2.7), 26)
    for k in range(30):
        t = random.uniform(0, math.tau)
        tuft((TANK + 0.35) * math.cos(t), (TANK + 0.35) * math.sin(t), -0.1, random.uniform(0.9, 2.2), 22)
    for k in range(4):
        t = random.uniform(-2.6, -0.4)
        c = Vector(((TANK + 0.9) * math.cos(t), (TANK + 0.9) * math.sin(t), 0))
        for _ in range(9):
            w = random.uniform(0, math.tau)
            vine(c, c + Vector((math.cos(w) * 1.1, math.sin(w) * 0.7, random.uniform(1.0, 2.4))), 0.2, 0.022)


# ---- The line shack. The door looks to -y.

NX, NY, NF = 9.0, 6.0, 0.95
N_RIDGE, N_SLOPE = 13.6, 0.72
N_DOOR, N_WINDOW = (0.0, 6.8), (2.6, 6.7)
N_FRONT = [(-6.7, -4.1, *N_WINDOW), (-2.45, 1.05, *N_DOOR), (3.2, 6.0, *N_WINDOW)]
N_BACK = [(1.6, 4.4, *N_WINDOW)]
N_LEFT = [(-1.5, 1.1, *N_WINDOW)]
N_RIGHT = [(-1.3, 1.3, *N_WINDOW)]
n_roof = lambda y: N_RIDGE - N_SLOPE * abs(y)


def bleached(k, axis):
    """Boards that never saw paint, brown where rain doesn't reach."""
    s, p = [7.0, 7.0, 7.0], [3.0, 3.0, 1.2]
    s[axis], p[axis] = 0.5, 0.8
    dark, light = (((90, 74, 58), (150, 130, 106)), ((100, 86, 72), (160, 144, 124)), ((82, 64, 48), (140, 114, 86)))[k]
    return patched(f"bare{'y' * k}{axis}", dark, light, s, ((128, 92, 62), (120, 98, 76), (112, 80, 54))[k], 0.55, p, 0.12, 0.6)


def line_shack():
    # Posts on flat stones, sills and the floor's edge
    for x in (-NX + 0.3, -3.0, 3.0, NX - 0.3):
        for y in (-NY + 0.3, 0.0, NY - 0.3):
            rubble((x, y, 0.05), x * 3 + y, (0.75, 0.65, 0.42, 1.0), limestone(random.randrange(7)))
    for y in (-NY, 0.0, NY):
        box((2 * NX + 0.1, 0.34, 0.46), (0, y, NF - 0.32), dry(0), bevel=0.02)
    for x in (-NX, NX):
        box((0.34, 2 * NY + 0.1, 0.46), (x, 0, NF - 0.32), dry(1), bevel=0.02)
    whole = lambda z: (-NX, NX) if z < n_roof(NY) - 0.35 else None
    def gable(z):
        half = (N_RIDGE - 0.25 - z) / N_SLOPE
        return None if half < 0.3 else (max(-NY, -half), min(NY, half))
    for along, at, out, a, b, high, holes in ((0, -NY, -1, -NX, NX, whole, N_FRONT), (0, NY, 1, -NX, NX, whole, N_BACK), (1, -NX, -1, -NY, NY, gable, N_LEFT), (1, NX, 1, -NY, NY, gable, N_RIGHT)):
        lapped(along, at, out, a, b, NF - 0.5, high, holes, floor=NF, paint=bleached)
        for h in holes:
            s_frame(along, at, out, h, floor=NF, paint=dry)
    for x in (-NX, NX):
        for y in (-NY, NY):
            z = n_roof(NY) - 0.3
            for size, dx, dy in (((0.42, 0.14, z - NF + 0.6), -0.1, 0.13), ((0.14, 0.42, z - NF + 0.6), 0.13, -0.1)):
                box(size, (x + math.copysign(dx, x) * (1 if x * dx else 1), y + math.copysign(1, y) * dy, (z + NF - 0.6) / 2), dry(2), bevel=0.02)
    # A patch where boards came off under the right window, and a stone before the door
    beam((3.0, -NY - 0.2, NF + 1.5), (5.0, -NY - 0.2, NF + 1.62), 0.5, 0.07, dry(0), (0, -1, 0))
    slab(-2.2, 1.0, -NY - 2.0, -NY - 0.35, 0.44, 0.5, limestone(1))
    # Rafters whose ends show, laths and the tin
    out = NX + 0.75
    low = NY + 1.0
    for k in range(11):
        x = -NX + k * 2 * NX / 10
        for s in (-1, 1):
            beam((x, 0, N_RIDGE - 0.22), (x, s * (low - 0.15), n_roof(low - 0.15) - 0.22), 0.16, 0.38, dry(1))
    for s in (-1, 1):
        for k in range(5):
            y = s * (0.45 + k * 1.55)
            box((2 * out - 0.1, 0.3, 0.07), (0, y, n_roof(y) + 0.02), dry(0), turn=(-s * math.atan(N_SLOPE), 0, 0), bevel=0)
    red = [rusting(0), rusting(0), rusting(1), rusting(1), rusting(2), rusting(3)]
    for s in (-1, 1):
        for y0, y1, lift in ((low, 3.3, 0.02), (3.7, 0.0, 0.07)):
            a, b = (s * y0, n_roof(y0)), (s * y1, n_roof(y1))
            a, b = (a, b) if s < 0 else (b, a)
            sheets(-out, out, a[0], b[0], lift, red, (), (a[1], b[1]))
        beam((-out, s * 0.36, N_RIDGE - 0.02), (out, s * 0.36, N_RIDGE - 0.02), 0.85, 0.05, rusting(1), (0, s * N_SLOPE, 1))
        for x in (-out + 0.06, out - 0.06):
            beam((x, 0, N_RIDGE - 0.12), (x, s * low, n_roof(low) - 0.12), 0.12, 0.5, dry(1))
    # The stove's pipe
    pole((-6.6, 4.0, n_roof(4.0) - 0.3), (-6.6, 4.0, N_RIDGE + 1.1), 0.27, rusting(1), sides=12)
    pole((-6.6, 4.0, N_RIDGE + 1.25), (-6.6, 4.0, N_RIDGE + 1.55), 0.5, rusting(1), r2=0.06, sides=12)
    # A wagon wheel and boards that lean on the wall
    c, q = Vector((NX + 0.75, 3.6, 1.95)), 0.2
    spot = lambda r, t: c + Vector((-r * math.sin(t) * math.sin(q), r * math.cos(t), r * math.sin(t) * math.cos(q)))
    iron = material("iron", (70, 48, 38), (112, 82, 64), (3, 3, 3), 1.2, speck=0.3)
    ring = [k / 24 * math.tau for k in range(25)]
    for a, b in zip(ring, ring[1:]):
        beam(spot(1.95, a), spot(1.95, b), 0.22, 0.24, dry(2), spot(1, (a + b) / 2) - c)
        beam(spot(2.09, a), spot(2.09, b), 0.24, 0.05, iron, spot(1, (a + b) / 2) - c)
    for k in range(12):
        if k != 7:
            pole(spot(0.3, k / 12 * math.tau), spot(1.9, k / 12 * math.tau), 0.075, dry(2), sides=6)
    pole(c - Vector((0.3, 0, 0.06)), c + Vector((0.3, 0, 0.06)), 0.34, dry(0), sides=12)
    for k in range(3):
        beam((-6.8 + 0.7 * k, NY + 1.5 - 0.2 * k, 0.0), (-6.4 + 0.75 * k, NY + 0.3, NF + 5.4 + 0.5 * k), 0.62, 0.09, dry(2), (0, 1, 0))


def line_inside():
    f, x1, y1 = NF, NX - 0.25, NY - 0.25
    old, iron = dry, material("iron", (42, 34, 30), (80, 60, 48), (3, 3, 3), 1.2)
    n = 20
    for k in range(n):
        w = 2 * y1 / n
        y = -y1 + (k + 0.5) * w
        # A board has broken in.
        spans = ((-x1, 4.6), (6.9, x1)) if k == 15 else ((-x1, x1),)
        for a, b in spans:
            box((b - a, w - 0.04, 0.13), ((a + b) / 2, y, f - 0.065 + random.uniform(-0.012, 0.012)), old(0), bevel=0)
    box((2 * x1, 2 * y1, 0.1), (0, 0, f - 0.45), material("dark", (30, 25, 20), (52, 43, 34)), bevel=0)
    # The studs and what is nailed on them: bare boards, seen from behind
    for along, at, a, b, holes, inward in ((0, -y1, -x1, x1, N_FRONT, 1), (0, y1, -x1, x1, N_BACK, -1), (1, -x1, -y1, y1, N_LEFT, 1), (1, x1, -y1, y1, N_RIGHT, -1)):
        size = lambda u, d, z: (u, d, z) if along == 0 else (d, u, z)
        put = lambda u, d, z: (u, at + inward * d, z) if along == 0 else (at + inward * d, u, z)
        z = f + 0.3
        while z < (n_roof(NY) - 0.45 if along == 0 else N_RIDGE - 0.6):
            half = min(b, (N_RIDGE - 0.55 - z - 0.3) / N_SLOPE) if along else b
            u, spans = -half, []
            for h in sorted(h for h in holes if f + h[2] - 0.28 < z < f + h[3] + 0.28):
                spans.append((u, h[0] - 0.03))
                u = h[1] + 0.03
            for p, q in spans + [(u, half)]:
                if q - p > 0.2:
                    box(size(q - p, 0.07, 0.585), put((p + q) / 2, -0.12, z), bleached(random.choice((0, 0, 2)), along), bevel=0, along=along)
            z += 0.6
        u = a + 0.12
        while u <= b:
            if not any(h[0] - 0.1 < u < h[1] + 0.1 for h in holes):
                high = (n_roof(NY) if along == 0 else n_roof(u)) - 0.45
                box(size(0.17, 0.32, high - f), put(u, 0.05, (high + f) / 2), old(2), bevel=0)
            u += (b - a - 0.24) / (9 if along == 0 else 6)
        for h in holes:
            for u in (h[0] - 0.1, h[1] + 0.1):
                box(size(0.2, 0.34, h[3] - h[2] + 0.2), put(u, 0.05, f + (h[2] + h[3]) / 2), old(2), bevel=0.015)
            box(size(h[1] - h[0] + 0.4, 0.34, 0.3), put((h[0] + h[1]) / 2, 0.05, f + h[3] + 0.15), old(along), bevel=0.015)
            if h[2]:
                box(size(h[1] - h[0] + 0.5, 0.55, 0.13), put((h[0] + h[1]) / 2, 0.14, f + h[2] - 0.07), old(along), bevel=0.02)
    for x in (-6, 0, 6):
        box((0.22, 2 * y1, 0.42), (x, 0, n_roof(NY) - 0.35), old(1), bevel=0.02)
    # The door, off its upper hinge, open against the wall
    r = ob.Matrix.Rotation(-1.72, 3, "Z") @ ob.Matrix.Rotation(0.03, 3, "Y")
    at = lambda u, d, z: Vector((1.12, -y1 + 0.15, f)) + r @ Vector((-u, d, 0)) + Vector((0, 0, z - 0.03 * u))
    flat_ = r @ Vector((0, 1, 0))
    for k in range(5):
        beam(at(0.32 + 0.6 * k, 0, 0.12), at(0.32 + 0.6 * k, 0, 6.6), 0.57, 0.11, old(2), flat_)
    for z in (0.9, 5.8):
        beam(at(0.1, 0.1, z), at(2.95, 0.1, z), 0.45, 0.1, old(0), flat_)
    beam(at(0.3, 0.1, 1.15), at(2.8, 0.1, 5.5), 0.38, 0.09, old(2), flat_)
    # Iron bedstead with a sagging spring and a rolled mattress, at the back on the right
    bx0, bx1, by0, by1 = 5.6, 8.5, -0.6 + 0.3, 5.4
    for x in (bx0, bx1):
        for y, h in ((by0, 2.6), (by1, 3.6)):
            pole((x, y, f), (x, y, f + h), 0.07, iron, sides=8)
            pole((x, y, f + h), (x, y, f + h + 0.16), 0.1, iron, sides=8)
        pole((x, by0, f + 1.35), (x, by1, f + 1.35), 0.06, iron, sides=6)
    for y, h in ((by0, 2.45), (by1, 3.45)):
        for z in (1.35, h):
            pole((bx0, y, f + z), (bx1, y, f + z), 0.05, iron, sides=6)
        for k in range(1, 6):
            x = bx0 + (bx1 - bx0) * k / 6
            pole((x, y, f + 1.35), (x, y, f + h), 0.03, iron, sides=5)
    sag = lambda x, y: f + 1.3 - 0.35 * math.sin(math.pi * (x - bx0) / (bx1 - bx0)) * math.sin(math.pi * (y - by0) / (by1 - by0))
    for k in range(1, 10):
        x, y = bx0 + (bx1 - bx0) * k / 10, by0 + (by1 - by0) * k / 10
        for (a, b) in [((x, by0 + (by1 - by0) * j / 6), (x, by0 + (by1 - by0) * (j + 1) / 6)) for j in range(6)] + [((bx0 + (bx1 - bx0) * j / 6, y), (bx0 + (bx1 - bx0) * (j + 1) / 6, y)) for j in range(6)]:
            pole((*a, sag(*a)), (*b, sag(*b)), 0.02, iron, sides=3)
    tick, stripe = material("canvas", (128, 116, 94), (172, 160, 134), (2, 2, 2), 0.9, speck=0.5), material("canvas1", (88, 90, 94), (126, 126, 126), (2, 2, 2), 0.9, speck=0.4)
    for k in range(9):
        t = k / 9 * math.tau
        pole((bx0 + 0.25, 4.45 + 0.42 * math.cos(t), sag(7, 4.4) + 0.62 + 0.42 * math.sin(t)), (bx1 - 0.2, 4.45 + 0.42 * math.cos(t), sag(7, 4.4) + 0.62 + 0.42 * math.sin(t)), 0.19, stripe if k % 3 == 0 else tick, sides=9)
    # A cook stove on legs, its pipe through the roof
    sx, sy = -6.6, 4.0
    for a in (-1.0, 1.0):
        for b in (-0.75, 0.75):
            pole((sx + a, sy + b, f), (sx + a * 0.95, sy + b * 0.95, f + 0.8), 0.07, iron, r2=0.12, sides=6)
    box((2.5, 1.9, 1.7), (sx, sy, f + 1.6), iron, bevel=0.06)
    box((2.75, 2.1, 0.12), (sx, sy, f + 2.5), iron, bevel=0.03)
    box((1.3, 0.06, 0.95), (sx + 0.35, sy - 0.97, f + 1.55), iron, bevel=0.03)
    box((0.6, 0.06, 0.6), (sx - 0.75, sy - 0.97, f + 1.75), iron, bevel=0.03)
    box((0.7, 0.05, 0.08), (sx + 0.35, sy - 1.06, f + 1.9), material("steel", (120, 118, 114), (160, 158, 152), (3, 3, 3)), bevel=0)
    for a, b in ((-0.6, -0.4), (0.6, -0.4), (0.6, 0.45)):
        pole((sx + a, sy + b, f + 2.55), (sx + a, sy + b, f + 2.6), 0.42, iron, sides=16)
    pole((sx, sy + 0.45, f + 2.55), (sx, sy, n_roof(sy) - 0.15), 0.26, rusting(1), sides=12)
    enamel = material("enamely", (92, 116, 132), (140, 164, 176), (2, 2, 2), 1.1, speck=0.5)
    pole((sx + 0.6, sy - 0.4, f + 2.6), (sx + 0.6, sy - 0.4, f + 3.25), 0.36, enamel, r2=0.24, sides=14)
    beam((sx + 0.32, sy - 0.5, f + 2.95), (sx - 0.02, sy - 0.62, f + 3.2), 0.1, 0.1, enamel)
    pole((sx - 0.6, sy - 0.4, f + 2.6), (sx - 0.6, sy - 0.4, f + 2.72), 0.5, iron, r2=0.58, sides=16)
    # A table under the left window, a chair that fell over
    for k in range(4):
        box((0.62, 3.4, 0.12), (-8.3 + 0.64 * k, -0.3 - 2.7, f + 2.45), old(1), bevel=0.02)
    for x in (-8.4, -6.5):
        for y in (-4.4, -1.6):
            box((0.22, 0.22, 2.4), (x, y, f + 1.2), old(2), bevel=0.02)
    for y in (-4.4, -1.6):
        box((1.9, 0.1, 0.34), (-7.45, y, f + 2.18), old(0), bevel=0)
    ob.lantern(-7.8, -2.2, f + 3.93)
    tins = [material(f"can{k}", d, l, (4, 4, 4), 1.0, speck=0.5) for k, (d, l) in enumerate((((104, 58, 44), (138, 86, 66)), ((92, 80, 62), (134, 118, 94)), ((132, 124, 108), (176, 168, 150))))]
    can = lambda x, y, z, k: pole((x, y, z), (x, y, z + 0.42), 0.16, tins[k], sides=12)
    pole((-7.0, -3.5, f + 2.51), (-7.0, -3.5, f + 2.57), 0.42, enamel, r2=0.5, sides=16)
    pole((-7.7, -4.0, f + 2.51), (-7.7, -4.0, f + 2.82), 0.16, enamel, sides=12)
    can(-6.8, -2.3, f + 2.51, 0)
    cx, cy = -4.2, 2.2
    r = ob.Matrix.Rotation(0.7, 3, "Z") @ ob.Matrix.Rotation(1.5, 3, "X")
    put = lambda p: Vector((cx, cy, f + 0.72)) + r @ Vector(p)
    for x in (-0.6, 0.6):
        pole(put((x, 0.6, -1.5)), put((x, 0.7, 1.9)), 0.07, old(2), sides=7)
        pole(put((x, -0.6, -1.5)), put((x, -0.6, 0.05)), 0.07, old(2), sides=7)
    for z in (0.9, 1.35, 1.8):
        beam(put((-0.6, 0.66, z)), put((0.6, 0.66, z)), 0.08, 0.26, old(0), r @ Vector((0, 0, 1)))
    for k in range(3):
        beam(put((-0.62, -0.42 + 0.42 * k, 0.05)), put((0.62, -0.42 + 0.42 * k, 0.05)), 0.4, 0.08, old(0), r @ Vector((0, 0, 1)))
    # A saddle over a trestle between the front windows, a rope and a bridle on the wall
    tx, ty = 7.2, -3.6
    beam((tx - 1.1, ty, f + 2.6), (tx + 1.1, ty, f + 2.6), 0.3, 0.3, old(0))
    for x in (-0.95, 0.95):
        for s in (-1, 1):
            beam((tx + x, ty + s * 0.8, f), (tx + x * 0.95, ty + s * 0.08, f + 2.6), 0.13, 0.26, old(2))
    hide = [material(f"leather{k}", d, l, (4, 4, 4), 1.1, speck=0.4) for k, (d, l) in enumerate((((74, 44, 28), (116, 74, 48)), ((56, 34, 24), (92, 60, 42))))]
    def draped(x0, x1, low, thick, m, lift=0.0, ends=0.0):
        rows, cols, v = 8, 13, []
        for h in (0.0, -thick):
            for i in range(rows):
                e = i / (rows - 1) * 2 - 1
                for j in range(cols):
                    t = j / (cols - 1) * 2 - 1
                    a = max(-1, min(1, t * 1.6)) * math.pi / 2 * 0.86
                    q = (0.34 + lift + h) * (1 + 0.15 * e * e)
                    fall = max(0, abs(t) * 1.6 - 1) / 0.6 * low * (1 - 0.35 * abs(e) ** 3)
                    y, z = math.sin(a) * q * 1.6 + math.copysign(fall * 0.22, t), math.cos(a) * q + 0.5 * ends * abs(e) ** 3 * (abs(t) < 0.5) - fall
                    v.append((tx + x0 + (x1 - x0) * (e + 1) / 2, ty + y, f + 2.68 + z))
        c = rows * cols
        g = [(i * cols + j, i * cols + j + 1, (i + 1) * cols + j + 1, (i + 1) * cols + j) for i in range(rows - 1) for j in range(cols - 1)]
        rim = [(i * cols + j, (i + 1) * cols + j) for i in range(rows - 1) for j in (0, cols - 1)] + [(i * cols + j, i * cols + j + 1) for j in range(cols - 1) for i in (0, rows - 1)]
        mesh(v, g + [tuple(c + q for q in reversed(k)) for k in g] + [(a, b, b + c, a + c) for a, b in rim], m, along=0)
    draped(-1.0, 1.0, 0.9, 0.06, material("wool", (92, 54, 42), (136, 88, 68), (5, 5, 5), 1.0, speck=0.3))
    draped(-0.9, 0.9, 1.35, 0.07, hide[0], 0.09, 0.0)
    draped(-0.62, 0.62, 0.35, 0.12, hide[1], 0.2, 0.75)
    pole((tx - 0.7, ty, f + 3.35), (tx - 0.82, ty, f + 3.85), 0.09, hide[1], r2=0.07, sides=9)
    pole((tx - 0.82, ty, f + 3.85), (tx - 0.84, ty, f + 3.93), 0.17, hide[1], sides=12)
    for s in (-1, 1):
        beam((tx - 0.05, ty + s * 0.98, f + 2.0), (tx - 0.05, ty + s * 1.04, f + 0.95), 0.22, 0.04, hide[1], (0, 1, 0))
        ring = [Vector((tx - 0.05 + 0.27 * math.cos(w), ty + s * 1.05, f + 0.68 + 0.3 * math.sin(w))) for w in [k / 10 * math.tau for k in range(11)]]
        for a, b in zip(ring, ring[1:]):
            beam(a, b, 0.32, 0.07, old(0), (a + b) / 2 - Vector((tx - 0.05, ty + s * 1.05, f + 0.68)))
    hemp = material("rope", (122, 102, 68), (168, 146, 104), (8, 8, 8))
    ob.rope(x1 - 0.12, -2.6, f + 5.4, 0.7, hemp, -1)
    # Shelf with what was left, boxes, and what the wind and the rats have brought
    box((4.0, 0.8, 0.12), (-1.6, y1 - 0.42, f + 4.7), old(0), turn=(0, 0.02, 0), bevel=0.02)
    for x in (-3.2, 0.0):
        beam((x, y1 - 0.08, f + 4.0), (x, y1 - 0.7, f + 4.62), 0.09, 0.1, old(1))
    for j in range(7):
        if j != 3:
            can(-3.2 + 0.5 * j, y1 - 0.4, f + 4.78 - 0.02 * (0.5 * j - 1.6), random.randrange(3))
    for (x, y, turn, w, h) in ((-2.6, 5.0, 0.1, 1.7, 1.2), (-1.0, 5.1, -0.15, 1.5, 1.0)):
        c, s = math.cos(turn), math.sin(turn)
        for k in range(3):
            for q in (-1, 1):
                box((w, 0.08, h / 3 - 0.05), (x - s * q * 0.55, y + c * q * 0.55, f + (k + 0.5) * h / 3), old(0), turn=(0, 0, turn), bevel=0)
                box((0.08, 1.1, h / 3 - 0.05), (x + c * q * w / 2, y + s * q * w / 2, f + (k + 0.5) * h / 3), old(1), turn=(0, 0, turn), bevel=0)
        box((w, 1.1, 0.07), (x, y, f + 0.05 if turn > 0 else f + h), old(0), turn=(0, 0, turn), bevel=0)
    ob.pail(-4.4, 5.0, f)
    s_leaves([(-0.7, -3.8, 1.6, 1.6, 90), (3.6, 4.7, 1.8, 0.9, 80), (-8.0, 1.6, 0.8, 1.6, 40), (4.0, -4.8, 1.4, 0.8, 60), (0.0, 0.5, 6.0, 3.0, 60)], lambda x, y: f)


# ---- The fence

def cedar_fence():
    """Along x, with a gap in the middle where it lies on the ground."""
    wire = material("iron", (84, 56, 42), (128, 94, 72), (5, 5, 5), 1.2)
    # Where the posts stand, how far they lean along x and y, how high they are and how thick
    posts = [(-19.0, 0.10, 0.03, 4.5, 0.2), (-12.6, -0.05, 0.0, 4.9, 0.24), (-5.4, 0.02, -0.04, 5.5, 0.36), (5.6, -0.16, 0.05, 5.0, 0.30), (10.6, 0.2, 0.06, 4.3, 0.17), (15.0, 0.12, -0.05, 4.4, 0.18), (19.4, -0.02, 0.02, 4.8, 0.26)]
    at = lambda p, z: Vector((p[0] + p[1] * z, p[2] * z, z))
    for p in posts:
        cedar(at(p, -1.8), at(p, p[3]), p[4], p[4] * 0.85)
    cedar((-11.6, -0.35, -0.6), (-5.7, -0.1, 3.9), 0.26, 0.2)
    cedar((7.9, 0.4, -0.5), (5.2, 0.12, 3.3), 0.2, 0.16)
    # One that fell
    cedar((-1.2, -0.9, 0.16), (4.6, 0.15, 0.75), 0.17, 0.14)
    def run(c, r=0.019):
        for a, b in zip(c, c[1:]):
            pole(a, b, r, wire, sides=3)
        # Barbs
        for a, b in zip(c, c[1:]):
            d = (b - a).normalized()
            m = (a + b) / 2
            s = d.cross(Vector((0.3, 0.2, 1))).normalized()
            t = d.cross(s)
            for q in (s + t * 0.4, t - s * 0.4):
                pole(m - q * 0.075, m + q * 0.075, 0.009, wire, sides=3)
    for k, z in enumerate((1.0, 2.05, 3.05, 4.0)):
        for a, b in zip(posts, posts[1:]):
            p, q = at(a, z) + Vector((0, -a[4], 0)), at(b, z * (0.95 if b[3] < 4.5 else 1)) + Vector((0, -b[4], 0))
            n = max(3, round((q - p).length / 0.55))
            if a[0] < 0 < b[0]:
                # Torn: what is left of it hangs from both posts and lies there.
                for s, away, far in ((p, 1, random.uniform(2.6, 5.0)), (q, -1, random.uniform(2.0, 4.0))):
                    side = random.uniform(-1.2, 0.6)
                    m = 11
                    run([Vector((s.x + away * far * (i / m), s.y + side * (i / m) ** 1.5 + 0.12 * math.sin(i * 1.3 + k), max(0.1 + 0.08 * (1 + math.sin(i * 0.9 + k)), s.z * (1 - i / m * 1.15) ** 2 if i / m < 0.87 else 0.0))) for i in range(m + 1)])
                continue
            slack = random.choice((0.06, 0.12, 0.35)) if k else 0.1
            run([p.lerp(q, i / n) - Vector((0, 0, slack * math.sin(math.pi * i / n))) for i in range(n + 1)])
    for p in posts:
        for z in (1.0, 2.05, 3.05, 4.0):
            c = at(p, z)
            ring = [c + Vector((math.cos(w), math.sin(w), 0)) * p[4] * 1.12 for w in [j / 9 * math.tau for j in range(10)]]
            for a, b in zip(ring, ring[1:]):
                pole(a, b, 0.018, wire, sides=3)


# ---- A logging camp in the rainforest of Oregon: a bunkhouse, a steam engine on its sled and a
# railway trestle over the stream. Each stands for itself on the map.

# The ridge of the bunkhouse runs along x, and one goes in at -x.
BX, BY, BF = 9.5, 6.6, 2.7
B_RIDGE, B_SLOPE = 16.0, 0.84
B_DOOR, B_WINDOW = (0.0, 6.7), (2.6, 6.2)
B_FRONT = [(-7.0, -4.0, *B_WINDOW), (3.2, 6.0, *B_WINDOW)]
B_BACK = [(-3.4, -0.6, *B_WINDOW), (4.2, 7.0, *B_WINDOW)]
B_LEFT = [(-0.2, 2.9, *B_DOOR), (-4.7, -2.3, *B_WINDOW)]
B_RIGHT = [(-1.4, 1.4, *B_WINDOW)]
DAMP = dict(dark=(66, 58, 46), light=(124, 112, 92), name="old")
damp = lambda a: wood(a, **DAMP)
b_roof = lambda y: B_RIDGE - B_SLOPE * abs(y)
mossy = lambda: material("moss2", (46, 50, 27), (98, 96, 54), (5, 5, 5), 1.6, speck=0.5)


def pad(c, out, r, high, tall=1.0):
    """A soft cushion of moss on something that looks to `out`. `tall`: how much longer it is
    upwards, or along y where it lies flat."""
    c, n = Vector(c), Vector(out).normalized()
    side = Vector((1, 0, 0)) if abs(n.x) < 0.7 else Vector((0, 1, 0))
    up = n.cross(side).normalized()
    side = up.cross(n)
    a, b, sides = random.uniform(0, 6), random.uniform(0, 6), 9
    v = [c + n * high]
    for t, q in ((0.55, 0.82), (1.0, -0.15)):
        for k in range(sides):
            w = k / sides * math.tau
            f = r * t * (1 + 0.2 * math.sin(2 * w + a) + 0.13 * math.sin(3 * w + b))
            v.append(c + side * (f * math.cos(w)) + up * (f * tall * math.sin(w)) + n * (high * q))
    g = [(0, 1 + k, 1 + (k + 1) % sides) for k in range(sides)]
    g += [(1 + k, 1 + sides + k, 1 + sides + (k + 1) % sides, 1 + (k + 1) % sides) for k in range(sides)]
    import bpy
    d = bpy.data.meshes.new("part")
    d.from_pydata(v, [], g)
    if d.polygons[0].normal.dot(n) < 0:
        d.flip_normals()
    d.polygons.foreach_set("use_smooth", [True] * len(d.polygons))
    o = bpy.data.objects.new("part", d)
    bpy.context.collection.objects.link(o)
    return ob.own(o, mossy())


def moss_along(a, b, wide, every=0.5, much=0.8, high=0.2, out=(0, 0, 1)):
    """The same from one point to another."""
    a, b = Vector(a), Vector(b)
    n = max(1, round((b - a).length / (every * 0.75)))
    for k in range(n):
        if random.random() < much:
            c = a.lerp(b, (k + random.uniform(0.1, 0.9)) / n)
            w = wide * random.uniform(0.5, 1.15)
            pad((c.x + random.uniform(-0.2, 0.2) * wide, c.y + random.uniform(-0.2, 0.2) * wide, c.z - 0.03), out, w, min(high, w * 0.6) * random.uniform(0.7, 1.2))


def lichened(k, axis=2):
    """Boards that have gone green where they stay wet."""
    s, p = [7.0, 7.0, 7.0], [5.0, 5.0, 5.0]
    s[axis], p[axis] = 0.5, 1.3
    dark, light = (((78, 66, 52), (134, 118, 96)), ((88, 78, 64), (144, 130, 110)), ((66, 56, 44), (118, 102, 82)))[k]
    return patched(f"wet{'y' * k}{axis}", dark, light, s, ((132, 136, 108), (146, 148, 122), (98, 98, 62))[k], (0.53, 0.50, 0.55)[k], p, 0.05, 0.7)


def upright(along, at, out, a, b, bottom, top, holes, floor, paint, wide=0.92):
    """A wall of upright boards with laths over their gaps."""
    put = lambda u, d, z: (u, at + out * d, z) if along == 0 else (at + out * d, u, z)
    size = lambda x, d, z: (x, d, z) if along == 0 else (d, x, z)
    n = round((b - a) / wide)
    w = (b - a) / n
    for k in range(n + 1):
        for u, thin, d, lath in ((a + (k + 0.5) * w, w - 0.03, 0.0, False), (a + k * w, 0.2, 0.09, True)):
            if (not lath and k == n) or (lath and random.random() < 0.06):
                continue
            spans = [(bottom, top(u))]
            for h in holes:
                if h[0] - thin / 2 + 0.02 < u < h[1] + thin / 2 - 0.02:
                    lo, hi = floor + h[2], floor + h[3]
                    spans = [q for s_, e in spans for q in ((s_, min(e, lo)), (max(s_, hi), e))]
            for z0, z1 in spans:
                if z1 - z0 < 0.2:
                    continue
                # Rot has eaten at the lower ends.
                z0 += random.uniform(0, 0.16) if z0 == bottom else 0
                if z0 < floor and random.random() < 0.08:
                    z0 += random.uniform(0.4, 1.6)
                lean = random.uniform(-0.003, 0.003)
                box(size(thin, 0.09, z1 - z0), put(u, d + random.uniform(-0.012, 0.012), (z0 + z1) / 2), paint(random.choices((0, 1, 2), (4, 3, 3))[0]), turn=(0, lean, 0) if along == 0 else (lean, 0, 0), bevel=0, along=2)


def bunkhouse():
    """Its shell. It stands on posts, since the ground is never dry."""
    for x in (-BX + 0.3, -3.2, 3.2, BX - 0.3):
        for y in (-BY + 0.3, 0, BY - 0.3):
            box((0.72, 0.72, BF + 1.2), (x, y, (BF - 2.0) / 2), damp(2), turn=(0, 0, random.uniform(-0.05, 0.05)), bevel=0.04)
            if y:
                moss_along((x - 0.4, y * 1.05, 0.15), (x + 0.4, y * 1.05, 0.15), 0.34, 0.4, 0.9, 0.3)
    for y in (-BY, 0, BY):
        box((2 * BX + 0.3, 0.42, 0.62), (0, y, BF - 0.42), damp(0), bevel=0.03)
    for x in (-BX, BX):
        box((0.42, 2 * BY + 0.3, 0.62), (x, 0, BF - 0.44), damp(1), bevel=0.03)
    eave = b_roof(BY) - 0.3
    upright(0, -BY, -1, -BX, BX, BF - 0.4, lambda u: eave, B_FRONT, BF, lichened)
    upright(0, BY, 1, -BX, BX, BF - 0.4, lambda u: eave, B_BACK, BF, lichened)
    upright(1, -BX, -1, -BY, BY, BF - 0.4, lambda u: b_roof(u) - 0.25, B_LEFT, BF, lichened)
    upright(1, BX, 1, -BY, BY, BF - 0.4, lambda u: b_roof(u) - 0.25, B_RIGHT, BF, lichened)
    for holes, along, at, out in ((B_FRONT, 0, -BY, -1), (B_BACK, 0, BY, 1), (B_LEFT, 1, -BX, -1), (B_RIGHT, 1, BX, 1)):
        for k, h in enumerate(holes):
            s_frame(along, at, out, h, sash=(k + along) % 2 == 0, floor=BF, paint=damp)
            if h[2]:
                e = at + out * 0.36
                z = BF + h[2] + 0.02
                a, b = (h[0] - 0.3, e, z), (h[1] + 0.3, e, z)
                moss_along(*(((*a,), (*b,)) if along == 0 else ((e, h[0] - 0.3, z), (e, h[1] + 0.3, z))), 0.17, 0.3, 0.75, 0.08)
    for x in (-BX, BX):
        for y in (-BY, BY):
            box((0.4, 0.4, eave - BF + 0.6), (x, y, (eave + BF - 0.5) / 2), damp(2), bevel=0.03)
    # The door, open against the wall outside
    r = ob.Matrix.Rotation(-0.12, 3, "Z")
    at = lambda u, d, z: Vector((-BX - 0.28, B_LEFT[0][0] - 0.1, BF)) + r @ Vector((-d, -u, 0)) + Vector((0, 0, z - 0.02 * u))
    flat_ = r @ Vector((-1, 0, 0))
    for k in range(4):
        beam(at(0.36 + 0.7 * k, 0, 0.1), at(0.36 + 0.7 * k, 0, 6.5), 0.67, 0.11, lichened(k % 3), flat_)
    for z in (1.0, 5.6):
        beam(at(0.05, 0.1, z), at(2.8, 0.1, z), 0.45, 0.1, damp(1), flat_)
    beam(at(0.3, 0.1, 1.25), at(2.6, 0.1, 5.3), 0.4, 0.09, damp(2), flat_)
    # Steps, green with moss
    c = (B_LEFT[0][0] + B_LEFT[0][1]) / 2
    for k in range(4):
        x, z = -BX - 0.75 - 0.95 * k, BF - 0.1 - (k + 0.5) * BF / 4.5
        box((1.0, 3.9, 0.2), (x, c, z), damp(1), turn=(random.uniform(-0.02, 0.02), random.uniform(-0.02, 0.02), 0), bevel=0.03)
        moss_along((x, c - 1.9, z + 0.08), (x, c - 0.9, z + 0.08), 0.4, 0.35, 0.9, 0.09)
        moss_along((x, c + 1.0, z + 0.08), (x, c + 1.9, z + 0.08), 0.4, 0.35, 0.9, 0.09)
    for y in (c - 1.7, c + 1.7):
        beam((-BX - 0.2, y, BF - 0.75), (-BX - 4.4, y, -0.35), 0.2, 0.6, damp(0))
    # Moss that has climbed the wall between the front windows, and ferns on it
    for k in range(170):
        z = BF - 0.4 + random.random() ** 1.2 * 7.4
        u = random.gauss(-1.0 + 0.3 * math.sin(z * 1.1), 0.32 + 0.12 * math.sin(z * 2.3))
        if not -3.3 < u < 2.2:
            continue
        w = random.uniform(0.09, 0.26)
        pad((u, -BY - 0.07, z), (0, -1, 0.1), w, 0.09, tall=random.uniform(1.2, 2.2))


def bunk_roof():
    """Split shingles with moss and small ferns; one place near the eaves has broken in."""
    out, low = BX + 1.0, BY + 1.35
    for x in (-out + 0.05, out - 0.05):
        for s in (-1, 1):
            beam((x, 0, B_RIDGE - 0.14), (x, s * low, b_roof(low) - 0.14), 0.13, 0.5, damp(1))
    for s in (-1, 1):
        under_roof(-out + 0.05, out - 0.05, (0.0, B_RIDGE), (s * low, b_roof(low)))
        shingled(-out, out, (0.0, B_RIDGE), (s * low, b_roof(low)), 13, 0.12)
        for k in range(12):
            x = -BX + 2 * BX * k / 11
            beam((x, 0, B_RIDGE - 0.38), (x, s * (low - 0.2), b_roof(low - 0.2) - 0.38), 0.17, 0.36, damp(1))
        beam((-out, s * 0.34, B_RIDGE + 0.16), (out, s * 0.34, B_RIDGE + 0.16), 0.75, 0.09, damp(0), (0, s * B_SLOPE, 1))
    moss_along((-out + 0.3, 0, B_RIDGE + 0.32), (out - 0.3, 0, B_RIDGE + 0.32), 0.4, 0.5, 0.7, 0.16)
    lift = 0.32
    for k in range(120):
        s = -1 if random.random() < 0.6 else 1
        # More of it low down and in patches
        x, y = random.uniform(-out + 0.4, out - 0.4), s * low * random.random() ** 0.7 * 0.97
        if math.sin(x * 0.9 + s) + math.sin(y * 1.3 + x * 0.4) < 0.1:
            continue
        w = random.uniform(0.2, 0.62)
        pad((x, y, b_roof(y) + lift - 0.08), (0, B_SLOPE * (1 if y > 0 else -1), 1), w, random.uniform(0.1, 0.2))
    for x, y, q in ((3.2, -5.8, 1.5), (4.3, -6.6, 1.3), (-1.2, -3.8, 1.0), (0.4, -4.4, 0.9), (-6.5, -6.4, 0.9), (2.0, 5.2, 1.3), (-5.0, 6.0, 1.1)):
        fern(x, y, b_roof(y) + lift, q, 7)
        pad((x, y, b_roof(y) + lift - 0.08), (0, B_SLOPE * (1 if y > 0 else -1), 1), 0.7, 0.24)
    s_leaves([(-3.0, -3.0, 5.5, 2.4, 260), (4.0, -4.6, 4.5, 2.0, 200), (0.0, 3.6, 8.0, 3.0, 220)], lambda x, y: b_roof(y) + 0.28, lambda x, y: B_SLOPE * (1 if y < 0 else -1))
    # Its stovepipe
    pole((5.6, 3.4, b_roof(3.4) - 0.4), (5.7, 3.4, B_RIDGE + 1.4), 0.27, rusting(0), sides=12)
    pole((5.7, 3.4, B_RIDGE + 1.5), (5.7, 3.4, B_RIDGE + 1.85), 0.52, rusting(0), r2=0.06, sides=12)


def bunk_inside():
    f, x1, y1 = BF, BX - 0.22, BY - 0.22
    old, iron = damp, material("iron", (42, 32, 27), (82, 58, 45), (3, 3, 3), 1.2)
    n = 22
    for k in range(n):
        w = 2 * y1 / n
        y = -y1 + (k + 0.5) * w
        spans = ((-x1, 2.2), (4.0, x1)) if k == 18 else ((-x1, x1),)
        for a, b in spans:
            box((b - a, w - 0.035, 0.14), ((a + b) / 2, y, f - 0.07 + random.uniform(-0.012, 0.012)), old(0), bevel=0)
    box((2 * x1, 2 * y1, 0.1), (0, 0, f - 0.4), material("dark", (24, 21, 17), (42, 35, 28)), bevel=0)
    inner = lambda k: wood(2, dark=(92, 74, 54), light=(142, 120, 92), name="wood")
    for along, at, b, holes, out in ((0, -y1, x1, B_FRONT, 1), (0, y1, x1, B_BACK, -1), (1, -x1, y1, B_LEFT, 1), (1, x1, y1, B_RIGHT, -1)):
        top = (lambda u: b_roof(BY) - 0.45) if along == 0 else (lambda u: b_roof(u) - 0.6)
        upright(along, at - out * 0.06, out, -b, b, f - 0.05, top, holes, f, inner, 0.8)
        size = lambda u, d, z: (u, d, z) if along == 0 else (d, u, z)
        put = lambda u, d, z: (u, at + out * d, z) if along == 0 else (at + out * d, u, z)
        for h in holes:
            for u in (h[0] - 0.12, h[1] + 0.12):
                box(size(0.26, 0.26, h[3] - h[2] + 0.2), put(u, 0.06, f + (h[2] + h[3]) / 2), old(2), bevel=0.015)
            box(size(h[1] - h[0] + 0.5, 0.26, 0.26), put((h[0] + h[1]) / 2, 0.06, f + h[3] + 0.13), old(along), bevel=0.015)
            if h[2]:
                box(size(h[1] - h[0] + 0.5, 0.5, 0.13), put((h[0] + h[1]) / 2, 0.14, f + h[2] - 0.07), old(along), bevel=0.02)
    for x in (-5.5, 0, 5.5):
        box((0.3, 2 * y1, 0.46), (x, 0, b_roof(BY) - 0.3), old(1), bevel=0.02)
        beam((x, 0, b_roof(BY) - 0.1), (x, 0, B_RIDGE - 0.5), 0.26, 0.26, old(2), (1, 0, 0))
    # Bunks, two over each other: along the back wall between the windows, and at the far end
    tick = material("canvas", (118, 108, 84), (164, 152, 124), (2, 2, 2), 0.9, speck=0.5)
    wool = [material(f"wool{'' if k == 0 else k}", d, l, (5, 5, 5), 1.0, speck=0.3) for k, (d, l) in enumerate((((78, 48, 40), (116, 76, 62)), ((58, 66, 58), (90, 100, 86))))]
    def bunk(xa, xb, ya, yb, heights):
        for x in (xa, xb):
            for y in (ya, yb):
                box((0.24, 0.24, 5.6), (x, y, f + 2.8), old(2), bevel=0.02)
        long = xb - xa > yb - ya
        for j, z in enumerate(heights):
            for y in (ya, yb):
                box((xb - xa, 0.12, 0.42), ((xa + xb) / 2, y, f + z), old(0), bevel=0.02)
            for x in (xa, xb):
                box((0.12, yb - ya, 0.42), (x, (ya + yb) / 2, f + z), old(1), bevel=0.02)
            m = 8
            for k in range(m):
                if j == 1 and k == 3:
                    continue
                if long:
                    box(((xb - xa) / m - 0.06, yb - ya - 0.1, 0.08), (xa + (k + 0.5) * (xb - xa) / m, (ya + yb) / 2, f + z + 0.05), old(1), bevel=0)
                else:
                    box((xb - xa - 0.1, (yb - ya) / m - 0.06, 0.08), ((xa + xb) / 2, ya + (k + 0.5) * (yb - ya) / m, f + z + 0.05), old(0), bevel=0)
            if j == 0:
                box((xb - xa - 0.35, yb - ya - 0.35, 0.36), ((xa + xb) / 2, (ya + yb) / 2, f + z + 0.28), tick, bevel=0.12, segments=3)
                box((xb - xa - 0.2, (yb - ya) * 0.45, 0.09) if not long else ((xb - xa) * 0.42, yb - ya - 0.2, 0.09), ((xa + xb) / 2 + (0.8 if long else 0), (ya + yb) / 2 - (0 if long else 0.8), f + z + 0.49), wool[xa > 0], turn=(0.02, 0.02, 0.05), bevel=0.04)
    bunk(-9.0, -3.9, 3.6, 6.1, (1.3, 4.2))
    bunk(6.7, 9.1, 1.9, 6.1, (1.3,))
    # A barrel stove in the middle of the back, wood beside it
    sx, sy = 1.6, 4.6
    for a in (-0.7, 0.7):
        for b in (-0.55, 0.55):
            pole((sx + a, sy + b, f), (sx + a, sy + b * 0.7, f + 0.9), 0.06, iron, sides=6)
    pole((sx - 1.35, sy, f + 1.75), (sx + 1.35, sy, f + 1.75), 0.95, iron, sides=20)
    for x in (-1.0, 0, 1.0):
        pole((sx + x - 0.04, sy, f + 1.75), (sx + x + 0.04, sy, f + 1.75), 0.99, iron, sides=20)
    pole((sx - 1.35, sy, f + 1.75), (sx - 1.44, sy, f + 1.75), 0.5, iron, sides=14)
    box((1.5, 1.2, 0.08), (sx, sy, f + 2.72), iron, bevel=0.02)
    pipe = [(sx + 0.8, sy, f + 2.6), (sx + 0.8, sy, f + 5.6), (5.6, 3.4, f + 7.0), (5.6, 3.4, b_roof(3.4) - 0.2)]
    for a, b in zip(pipe, pipe[1:]):
        pole(a, b, 0.25, rusting(0), sides=12)
    ob.pail(sx - 1.9, sy + 0.9, f)
    for k in range(9):
        pole((sx + 1.9 + 0.3 * (k % 3) - 0.15 * (k // 3 % 2), 4.2, f + 0.17 + 0.29 * (k // 3)), (sx + 1.9 + 0.3 * (k % 3) - 0.15 * (k // 3 % 2), 5.8, f + 0.17 + 0.29 * (k // 3)), 0.15, material("bark", (62, 50, 40), (104, 88, 70), (6, 6, 1), 1.3), sides=8, rough=0.08)
    # A long table with a bench under the front wall, between the windows
    for k in range(3):
        box((5.4, 0.72, 0.13), (0.0, -5.7 + 0.75 * k, f + 2.5), old(0), bevel=0.02)
    for x in (-2.2, 2.2):
        for s in (-1, 1):
            beam((x, -4.95 + s * 1.0, f), (x, -4.95 - s * 0.7, f + 2.42), 0.14, 0.3, old(2), (1, 0, 0))
    box((5.0, 0.8, 0.13), (0.1, -3.2, f + 1.5), old(0), bevel=0.02)
    for x in (-1.9, 2.1):
        box((0.16, 0.7, 1.45), (x, -3.2, f + 0.72), old(2), bevel=0.02)
    enamel = material("enamely", (140, 146, 146), (190, 196, 192), (2, 2, 2), 1.0, speck=0.5)
    for x, y in ((-1.6, -4.5), (0.4, -5.2), (1.7, -4.4)):
        pole((x, y, f + 2.57), (x, y, f + 2.62), 0.34, enamel, r2=0.46, sides=16)
    pole((-0.6, -4.6, f + 2.57), (-0.6, -4.6, f + 2.9), 0.16, enamel, sides=12)
    pole((1.0, -5.5, f + 2.57), (1.0, -5.5, f + 3.3), 0.34, material("enamel", (52, 68, 82), (84, 104, 118), (3, 3, 3), 1.2, speck=0.5), r2=0.24, sides=14)
    ob.lantern(-0.3, -5.6, f + 4.05)
    # A crosscut saw over the door's wall, axes, boots under the bunk, coats on pegs
    steel = material("steel", (92, 72, 60), (142, 126, 112), (3, 3, 3), 1.3, speck=0.4)
    def saw(y0, y1_, z, x):
        m, v, fc = 30, [], []
        for thick in (0.0, 0.03):
            for k in range(m + 1):
                t = k / m
                y = y0 + (y1_ - y0) * t
                belly = 0.42 * math.sin(math.pi * t) + 0.2
                v += [(x + thick, y, z + 0.18), (x + thick, y, z - belly - (0.1 if k % 2 else 0.0))]
        c = 2 * (m + 1)
        for k in range(m):
            fc += [(2 * k, 2 * k + 1, 2 * k + 3, 2 * k + 2), (c + 2 * k, c + 2 * k + 2, c + 2 * k + 3, c + 2 * k + 1), (2 * k + 1, c + 2 * k + 1, c + 2 * k + 3, 2 * k + 3), (2 * k, 2 * k + 2, c + 2 * k + 2, c + 2 * k)]
        mesh(v, fc, steel, along=1)
        for y in (y0, y1_):
            pole((x + 0.02, y, z - 0.3), (x + 0.02, y, z + 0.85), 0.075, wood(2, dark=(96, 70, 44), light=(142, 108, 72), name="wood"), sides=8)
    saw(-5.6, 0.2 - 0.3, f + 8.2, -x1 + 0.14)
    for k, (x, lean) in enumerate(((8.7, 0.25), (8.2, -0.2))):
        a, b = Vector((x, -6.0 + 0.15 * k, f + 0.1)), Vector((x + lean, -6.28, f + 3.1))
        pole(a, b, 0.06, wood(2, dark=(96, 70, 44), light=(142, 108, 72), name="wood"), sides=7)
        box((0.8, 0.1, 0.4), b - Vector((0, 0, 0.15)), steel, bevel=0.03)
    cloth = [material(f"coat{k}", d, l, (4, 4, 4), 1.1, speck=0.3) for k, (d, l) in enumerate((((66, 60, 48), (98, 90, 72)), ((84, 48, 42), (120, 74, 62))))]
    box((0.1, 4.2, 0.4), (x1 - 0.12, -4.0, f + 5.7), old(1), bevel=0.02)
    for k, y in enumerate((-5.4, -3.9, -2.7)):
        pole((x1 - 0.1, y, f + 5.7), (x1 - 0.55, y, f + 5.82), 0.05, old(0), sides=6)
        if k < 2:
            prof = [(0.05, 0.14), (0.5, 0.52), (1.3, 0.58), (2.6, 0.68), (3.0, 0.7)]
            v = []
            for d, w in prof:
                for j in range(10):
                    t = j / 10 * math.tau
                    v.append((x1 - 0.36 + 0.17 * math.cos(t) * (0.5 + d * 0.3), y + w * math.sin(t) * (1 + 0.06 * math.sin(5 * t + d)), f + 5.75 - d))
            g = [(i * 10 + j, (i + 1) * 10 + j, (i + 1) * 10 + (j + 1) % 10, i * 10 + (j + 1) % 10) for i in range(4) for j in range(10)]
            mesh(v, g + [tuple(range(10)), tuple(range(49, 39, -1))], cloth[k], along=2)
    for x, y, t in ((-6.2, 3.2, 0.2), (-5.7, 3.15, -0.1)):
        c, s = math.cos(t), math.sin(t)
        hide = material("leather1", (50, 34, 25), (86, 60, 44), (4, 4, 4), 1.1, speck=0.4)
        box((0.36, 0.95, 0.3), (x, y - 0.2, f + 0.16), hide, turn=(0, 0, t), bevel=0.1, segments=2)
        pole((x + s * -0.1, y + 0.1, f + 0.2), (x + s * -0.1, y + 0.1, f + 1.0), 0.19, hide, r2=0.23, sides=10)
    s_leaves([(-7.0, 1.0, 1.8, 1.6, 90), (-1.0, 0.0, 6.0, 3.0, 70), (-5.4, -5.3, 1.2, 0.9, 50), (5.0, -5.2, 1.3, 0.9, 50)], lambda x, y: f)


def bunk_walk():
    """Up the steps and around inside."""
    c = (B_LEFT[0][0] + B_LEFT[0][1]) / 2
    flat = lambda x0, x1, y0, y1: [(x0, y0, BF), (x1, y0, BF), (x1, y1, BF), (x0, y1, BF)]
    foot, head = -BX - 5.4, -BX - 0.5
    return [[(foot, c - 1.0, -0.2), (head, c - 1.0, BF), (head, c + 1.0, BF), (foot, c + 1.0, -0.2)], flat(head - 0.02, -BX + 1.4, c - 0.75, c + 0.75), flat(-8.4, 8.4, -1.9, 0.9), flat(-8.4, 5.9, -1.9, 2.6), flat(-8.4, -3.3, -5.7, 2.6), flat(3.3, 6.6, -5.7, 0.9), flat(3.3, 7.6, -4.8, 0.9), flat(-3.0, -0.8, 0.5, 5.7), flat(4.0, 5.8, 0.5, 5.7)]


# ---- The donkey: a boiler with a winch on two trunks that it dragged itself along on. -x is its front.

def donkey_engine():
    iron = lambda k=0: patched(f"rust{'y' * k}", ((50, 39, 34), (58, 44, 37))[k], ((90, 69, 58), (104, 78, 64))[k], (2.2, 2.2, 1.0), (62, 62, 44), 0.47, (1.6, 1.6, 0.9), 0.12, 0.6, 0.35)
    log = patched("bark1", (60, 49, 39), (112, 95, 76), (0.7, 6, 6), (88, 88, 50), 0.52, (0.8, 2.6, 2.6), 0.08, 0.75, 0.4)
    # The runners, cut like a ski in front
    for y in (-3.0, 3.0):
        ring, xs = 14, [-13.0, -12.2, -11.2, -9.8, -5, 0, 5, 9.5, 12.0]
        v = []
        for i, x in enumerate(xs):
            for j in range(ring):
                t = j / ring * math.tau
                r = 1.02 * (1 + 0.05 * math.sin(3 * t + i) + 0.03 * math.sin(7 * t + 2 * i))
                z = 0.85 + r * math.sin(t)
                low = max(0.0, (-9.8 - x) / 3.2)
                v.append((x + 0.12 * math.sin(4 * t), y + r * math.cos(t), max(z, -0.25 + 1.5 * low ** 1.5)))
        g = [(i * ring + j, i * ring + (j + 1) % ring, (i + 1) * ring + (j + 1) % ring, (i + 1) * ring + j) for i in range(len(xs) - 1) for j in range(ring)]
        g += [tuple(range(ring - 1, -1, -1)), tuple(range((len(xs) - 1) * ring, len(xs) * ring))]
        o = mesh(v, g, log, along=0)
        import bmesh
        b = bmesh.new()
        b.from_mesh(o.data)
        bmesh.ops.recalc_face_normals(b, faces=b.faces)
        b.to_mesh(o.data)
        b.free()
        for a, b_, much in ((-9.5, -6.8, 0.8), (-2.0, 4.0, 0.6), (7.0, 11.8, 0.9)):
            moss_along((a, y * 1.12, 1.68), (b_, y * 1.12, 1.68), 0.48, 0.5, much, 0.22)
    for x in (-8.6, 9.6):
        pole((x, -3.6, 1.35), (x, 3.6, 1.35), 0.55, log, sides=12, rough=0.06, rings=4)
    # The iron frame between them
    for y in (-2.0, 2.0):
        for z, w, h in ((2.0, 0.7, 0.1), (2.75, 0.7, 0.1), (2.37, 0.12, 0.7)):
            box((17.0, w, h), (0.2, y, z), iron(1), bevel=0)
    for x in (-8.2, -4.6, -0.6, 4.0, 8.6):
        box((0.3, 4.3, 0.7), (x, 0, 2.37), iron(1), bevel=0.02)
    # The boiler with its bands, rivets, door, dome and stack
    z, r = 5.55, 2.05
    pole((-0.9, 0, z), (7.4, 0, z), r, iron(), sides=32)
    for x in (-0.95, 1.7, 4.4, 7.1):
        pole((x, 0, z), (x + 0.36, 0, z), r + 0.06, iron(1), sides=32)
        for k in range(26):
            t = k / 26 * math.tau
            for d in (0.09, 0.27):
                p = Vector((x + d, (r + 0.06) * math.cos(t), z + (r + 0.06) * math.sin(t)))
                n = Vector((0, math.cos(t), math.sin(t)))
                pole(p, p + n * 0.05, 0.05, iron(1), r2=0.03, sides=5)
    pole((-1.0, 0, z), (-1.12, 0, z), r - 0.12, iron(1), sides=28)
    pole((-1.1, 0, z - 0.75), (-1.24, 0, z - 0.75), 0.85, iron(), sides=22)
    for y in (-0.5, 0.5):
        box((0.06, 0.1, 1.3), (-1.27, y * 0.8, z - 0.75), iron(1), bevel=0)
    for k in range(18):
        t = k / 18 * math.tau
        p = Vector((-1.12, (r - 0.3) * math.cos(t), z + (r - 0.3) * math.sin(t)))
        pole(p, p - Vector((0.06, 0, 0)), 0.06, iron(1), sides=6)
    for y, dz in ((-0.55, 0.75), (0.0, 0.95), (0.55, 0.75)):
        pole((-1.1, y, z + dz), (-1.2, y, z + dz), 0.17, iron(), sides=12)
    for x in (0.4, 6.4):
        for y in (-1, 1):
            beam((x, y * 1.95, 2.75), (x, y * 1.55, z - 1.2), 0.9, 0.3, iron(1), (0, 1, 0))
    pole((1.4, 0, z + r - 0.35), (1.4, 0, z + r + 1.35), 0.82, iron(), sides=22)
    pole((1.4, 0, z + r + 1.35), (1.4, 0, z + r + 1.75), 0.86, iron(1), r2=0.4, sides=22)
    pole((1.4, 0, z + r + 1.7), (1.4, 0, z + r + 2.5), 0.13, iron(), sides=9)
    pole((1.0, 0, z + r + 2.2), (2.2, 0, z + r + 2.25), 0.05, iron(), sides=6)
    for k in range(18):
        t = k / 18 * math.tau
        p = Vector((1.4 + 0.86 * math.cos(t), 0.86 * math.sin(t), z + r + 1.28))
        pole(p, p + Vector((0, 0, 0.13)), 0.05, iron(1), sides=5)
    x = 5.5
    for a, b, q0, q1 in ((-0.3, 1.9, 1.12, 1.12), (1.9, 2.0, 1.2, 1.2), (2.0, 2.75, 1.12, 0.72), (2.75, 6.4, 0.68, 0.68), (6.4, 6.6, 0.76, 0.76)):
        pole((x, 0, z + r + a), (x, 0, z + r + b), q0, iron(a > 6 or a == 1.9), r2=q1, sides=24)
    # Pipes and a cylinder at each side
    for y in (-1, 1):
        run = [(1.4, y * 0.75, z + r + 0.7), (0.4, y * 1.7, z + 1.8), (-1.6, y * 2.3, z + 0.2), (-2.2, y * 2.35, 4.1)]
        for a, b in zip(run, run[1:]):
            pole(a, b, 0.1, iron(1), sides=8)
        pole((-2.9, y * 2.4, 3.6), (-0.9, y * 2.4, 3.6), 0.5, iron(), sides=16)
        for q in (-2.95, -0.95):
            pole((q, y * 2.4, 3.6), (q + 0.12, y * 2.4, 3.6), 0.58, iron(1), sides=16)
        pole((-4.3, y * 2.4, 3.6), (-2.9, y * 2.4, 3.6), 0.09, iron(1), sides=8)
    # The winch: drums with flanges and the rope on them, wheels with teeth, and a spool outside
    def gear(x, y, z, r, wide, teeth):
        pole((x, y - wide / 2, z), (x, y + wide / 2, z), 0.32, iron(1), sides=14)
        ring = [Vector((x + math.cos(k / 32 * math.tau) * (r - 0.14), y, z + math.sin(k / 32 * math.tau) * (r - 0.14))) for k in range(33)]
        c = Vector((x, y, z))
        for k, (a, b) in enumerate(zip(ring, ring[1:])):
            beam(a, b, wide, 0.3, iron(), (a + b) / 2 - c)
        for k in range(teeth):
            t = k / teeth * math.tau
            d = Vector((math.cos(t), 0, math.sin(t)))
            beam(c + d * (r - 0.05), c + d * (r + 0.14), wide * 0.95, 0.11, iron(1), (-math.sin(t), 0, math.cos(t)))
        for k in range(6):
            t = k / 6 * math.tau + 0.3
            d = Vector((math.cos(t), 0, math.sin(t)))
            beam(c + d * 0.25, c + d * (r - 0.2), wide * 0.5, 0.2, iron(1), (-math.sin(t), 0, math.cos(t)))
    cable = material("steel", (60, 50, 44), (110, 92, 80), (9, 9, 9), 1.3)
    for x, h, r1 in ((-6.6, 4.5, 0.78), (-3.9 - 0.2, 5.0, 0.6)):
        pole((x, -3.2, h), (x, 3.0, h), 0.2, iron(1), sides=12)
        pole((x, -1.35, h), (x, 1.35, h), r1, iron(), sides=20)
        for y in (-1.42, 1.42):
            pole((x, y - 0.07, h), (x, y + 0.07, h), r1 + 0.62, iron(1), sides=26)
        for y in (-1.85, 1.85):
            for q in (-0.75, 0.75):
                beam((x + q, y, 2.75), (x + q * 0.25, y, h), 0.2, 0.3, iron(1), (0, 1, 0))
            box((0.7, 0.4, 0.6), (x, y, h), iron(1), bevel=0.05)
    gear(-6.6, 2.35, 4.5, 1.45, 0.3, 38)
    gear(-4.1, 2.35, 5.0, 1.0, 0.3, 26)
    gear(-4.1, -2.35, 5.0, 1.55, 0.3, 40)
    for a, b, q0, q1 in ((-2.5, -2.65, 0.85, 0.85), (-2.65, -3.1, 0.62, 0.42), (-3.1, -3.55, 0.42, 0.62), (-3.55, -3.7, 0.85, 0.85)):
        pole((-6.6, a, 4.5), (-6.6, b, 4.5), q0, iron(1), r2=q1, sides=20)
    turns, steps = 11, 16
    coil = [Vector((-6.6 + math.cos(k / steps * math.tau) * (0.86 + 0.03 * math.sin(k)), -1.25 + 2.3 * k / (turns * steps), 4.5 + math.sin(k / steps * math.tau) * 0.86)) for k in range(turns * steps + 1)]
    for a, b in zip(coil, coil[1:]):
        pole(a, b, 0.095, cable, sides=5)
    hang = [Vector((-7.45, -0.9, 4.5)), Vector((-7.6, -0.95, 3.6)), Vector((-7.75, -1.1, 2.7)), Vector((-8.6, -1.2, 2.2)), Vector((-9.4, -1.0, 1.2)), Vector((-10.2, -0.6, 0.15)), Vector((-12.0, 0.4, 0.1)), Vector((-13.8, 0.2, 0.08)), Vector((-15.2, -1.0, 0.06))]
    for a, b in zip(hang, hang[1:]):
        pole(a, b, 0.095, cable, sides=6)
    for k, (x, y) in enumerate(((-4.1, 3.0), (-4.1, 3.25))):
        pole((x, y, 2.6), (x - 0.35 + 0.5 * k, y + 0.1, 7.0 - 0.4 * k), 0.06, iron(1), sides=6)
    # What the forest has laid on it
    for a, b, w in (((-0.5, -0.8, z + r - 0.2), (1.0, -0.8, z + r - 0.2), 0.34), ((2.6, 0.5, z + r - 0.08), (4.2, 0.6, z + r - 0.1), 0.42), ((-8.0, 2.0, 2.8), (2.0, 2.0, 2.8), 0.28), ((-8.0, -2.0, 2.8), (6.0, -2.0, 2.8), 0.26)):
        moss_along(a, b, w, 0.45, 0.6, 0.12)
    fern(9.4, -2.6, 1.9, 1.5, 8)
    fern(-8.9, 2.4, 1.9, 1.1, 7)
    fern(3.2, 2.2, 2.8, 0.9, 6)
    s_leaves([(3.0, 0.0, 4.0, 0.7, 90), (0.0, 0.0, 8.0, 2.0, 60), (0.0, -3.0, 10.0, 0.6, 90), (0.0, 3.0, 10.0, 0.6, 90)], lambda x, y: z + math.sqrt(max(0, r * r - y * y)) + 0.02 if abs(y) < 0.9 and x > -0.9 else 2.8 if abs(abs(y) - 2) < 0.35 else 1.88)


# ---- The trestle. It runs along x over a stream, whose bed is height 0. The banks have to come up
# to the rails at both ends.

T_LONG, T_HIGH, T_HALF = 33.0, 9.0, 4.0
T_BENTS = (-30.0, -18.0, -6.0, 6.0, 18.0, 30.0)


def trestle():
    """What carries it."""
    m = lambda a: patched(f"wet{'yyy'}{a}", (66, 57, 46), (124, 109, 88), tuple(0.6 if k == a else 6.0 for k in range(3)), (92, 90, 52), 0.53, tuple(1.2 if k == a else 3.4 for k in range(3)), 0.07, 0.75, 0.4)
    cap = T_HIGH - 2.35
    for i, x in enumerate(T_BENTS):
        for y0, y1 in ((-4.6, -2.9), (-1.2, -1.1), (1.2, 1.1), (4.6, 2.9)):
            jx = random.uniform(-0.12, 0.12)
            pole((x + jx, y0, -4.0), (x, y1, cap - 0.35), 0.62, m(2), r2=0.55, sides=12, rough=0.045, rings=6)
            if abs(y0) > 2:
                moss_along((x + jx, y0 * 1.09, 0.3), (x, y1 + math.copysign(0.42, y1), cap - 1.0), 0.3, 0.45, 0.75, 0.16, (0, y0, 0.3))
                for k in range(3):
                    pad((x + random.uniform(-0.8, 0.8), y0 + random.uniform(-0.6, 0.6), -0.05), (0, 0, 1), 0.85, 0.42)
        box((0.95, 8.6, 1.0), (x, 0, cap), m(1), bevel=0.05)
        moss_along((x, -4.3, cap + 0.5), (x, -3.4, cap + 0.5), 0.5, 0.35, 1.0, 0.25)
        moss_along((x, 3.4, cap + 0.5), (x, 4.3, cap + 0.5), 0.5, 0.35, 1.0, 0.25)
        box((0.3, 9.4, 0.75), (x - 0.66, 0, 1.9), m(1), bevel=0.03)
        for s in ((-1, 1) if i % 2 else (1,)):
            beam((x + 0.7 * s, -4.4 * s, 1.6), (x + 0.7 * s, 3.2 * s, cap - 0.5), 0.7, 0.26, m(2), (1, 0, 0))
    # Four long beams, and the braces between two of the bents
    for y in (-2.3, -1.3, 1.3, 2.3):
        for a, b in zip((-T_LONG,) + T_BENTS[1:-1:2], T_BENTS[1:-1:2] + (T_LONG,)):
            box((b - a - 0.05, 0.75, 1.35), ((a + b) / 2, y, T_HIGH - 1.18), m(0), bevel=0.04)
    for y in (-2.75, 2.75):
        for a, b in ((-T_LONG + 2, -20), (-14, -8), (-3, 4), (9, 15), (20, 31)):
            moss_along((a, y, T_HIGH - 0.75), (b, y, T_HIGH - 0.75), 0.26, 0.6, 0.6, 0.14, (0, y, 0.6))
    for a, b in zip(T_BENTS, T_BENTS[1:]):
        if a != -6.0:
            for y in (-3.6, 3.6):
                beam((a, y, 2.0), (b, y * 0.86, cap - 0.6), 0.65, 0.24, m(0), (0, 1, 0))
    # Roots and drift that the stream has left against the piles
    bark = material("bark", (48, 40, 32), (92, 78, 62), (6, 6, 1), 1.3)
    for k in range(38):
        p = Vector((-18 + random.gauss(0, 1.8), random.uniform(-6.5, -3.8), random.uniform(0.0, 1.7)))
        t = random.uniform(-0.6, 0.6)
        d = Vector((math.cos(t), math.sin(t), random.uniform(-0.2, 0.2))) * random.uniform(1.5, 4.0)
        pole(p - d, p + d, random.uniform(0.05, 0.2), bark, r2=0.04, sides=6, rough=0.08, rings=2)


def trestle_deck():
    """Ties, the rails, and a place to step aside where the water barrel stood."""
    m = lambda a: patched(f"wet{'yyy'}{a}", (66, 57, 46), (124, 109, 88), tuple(0.6 if k == a else 6.0 for k in range(3)), (92, 90, 52), 0.53, tuple(1.2 if k == a else 3.4 for k in range(3)), 0.07, 0.75, 0.4)
    top = T_HIGH
    n = int(2 * T_LONG / 1.35)
    for k in range(n):
        x = -T_LONG + (k + 0.5) * 2 * T_LONG / n
        if k in (13, 34):
            continue
        a, b = -T_HALF - random.uniform(-0.25, 0.35), T_HALF + random.uniform(-0.25, 0.35)
        box((0.86 + random.uniform(-0.06, 0.05), b - a, 0.56), (x, (a + b) / 2, top - 0.28 + random.uniform(-0.03, 0.02)), m(1), turn=(random.uniform(-0.006, 0.006), random.uniform(-0.03, 0.03), random.uniform(-0.02, 0.02)), bevel=0.05)
        for s in (-1, 1):
            if random.random() < 0.8:
                e = s * random.uniform(2.9, 3.6)
                pad((x, e, top - 0.03), (0, 0, 1), 0.38, 0.13, tall=random.uniform(1.0, 2.0))
    # Three boards in the middle that men walked on
    for y in (-0.72, 0.0, 0.72):
        x = -T_LONG + 0.3
        while x < T_LONG - 1:
            long = min(random.uniform(8, 12), T_LONG - 0.2 - x)
            if random.random() > 0.05:
                box((long - 0.06, 0.66, 0.14), (x + long / 2, y, top + 0.07 + random.uniform(-0.01, 0.012)), damp(0), turn=(random.uniform(-0.01, 0.01), 0, random.uniform(-0.003, 0.003)), bevel=0.02)
            x += long
    rust = patched("rust", (70, 44, 33), (118, 78, 58), (1.2, 4, 4), (58, 58, 40), 0.52, (0.8, 2, 2), 0.12, 0.5, 0.35)
    for y in (-2.0, 2.0):
        for a, b in ((-T_LONG, -8.0), (-7.95, 15.0), (15.05, T_LONG)):
            if (y, a) == (2.0, 15.05):
                b = 25.0
            for w, h, z in ((0.5, 0.08, 0.05), (0.09, 0.36, 0.24), (0.26, 0.14, 0.46)):
                box((b - a, w, h), ((a + b) / 2, y, top + z), rust, bevel=0)
    # The end of a rail that lies loose
    for w, h, z in ((0.5, 0.08, 0.05), (0.09, 0.36, 0.24), (0.26, 0.14, 0.46)):
        box((7.5, w, h), (29.0, 2.9, top + z), rust, turn=(0, 0, 0.07), bevel=0)
    for k in range(n):
        x = -T_LONG + (k + 0.5) * 2 * T_LONG / n
        for y in (-2.0, 2.0):
            for s in (-0.2, 0.2):
                if k % 2 and not (y > 0 and x > 24.5):
                    box((0.09, 0.16, 0.1), (x + s, y + s * 1.05, top + 0.1), rust, bevel=0)
    # The place at +y with its rail
    for x in (-3.6, 0.0, 3.6):
        beam((x, 1.5, top - 0.75), (x, 8.3, top - 0.75), 0.4, 0.55, m(1))
        beam((x, 3.4, top - 4.2), (x, 7.6, top - 0.95), 0.34, 0.4, m(2), (1, 0, 0))
    for k in range(6):
        box((7.9 + random.uniform(-0.15, 0.2), 0.64, 0.2), (0, 4.75 + 0.67 * k, top - 0.1 + random.uniform(-0.01, 0.01)), m(0), bevel=0.02)
    line = 8.1
    for x in (-3.7, 0.0, 3.7):
        box((0.34, 0.34, 4.0), (x, line, top + 1.2), m(2), bevel=0.03)
    for x in (-3.7, 3.7):
        box((0.34, 0.34, 3.9), (x, 4.6, top + 1.2), m(2), bevel=0.03)
        beam((x, 4.5, top + 3.05), (x, line + 0.1, top + 3.05), 0.42, 0.18, m(1))
        beam((x, 4.6, top + 1.6), (x, line, top + 1.6), 0.13, 0.36, m(1))
    beam((-3.9, line, top + 3.05), (3.9, line, top + 3.05), 0.42, 0.18, m(0))
    beam((-3.7, line, top + 1.6), (3.7, line, top + 1.55), 0.13, 0.36, m(0))
    moss_along((-3.2, line + 0.1, top + 3.08), (-1.6, line + 0.1, top + 3.08), 0.16, 0.3, 0.8, 0.08)
    ob.barrel(2.75, 7.1, top, 0.92, 2.8)
    # Ferns along both edges, and leaves
    for x, y, q in ((-27, -3.7, 1.6), (-20.5, -3.9, 1.9), (-15, 3.8, 1.5), (-9, -3.8, 1.8), (-7.4, -3.7, 1.4), (7.5, -3.9, 1.7), (12, 3.8, 1.8), (13.5, -3.8, 1.5), (21, -3.8, 1.9), (22.6, 3.8, 1.4), (28, -3.8, 1.6)):
        fern(x, y, top + 0.05, q, 9)
        pad((x, y, top - 0.02), (0, 0, 1), 0.6, 0.26)
    s_leaves([(-22, 0, 9, 3.4, 170), (0, 0, 9, 3.4, 170), (22, 0, 9, 3.4, 170), (0, 6.4, 3, 1.4, 60)], lambda x, y: top + (0.15 if abs(y) < 1.05 else 0.02))


def trestle_walk():
    h = T_HIGH
    r = T_HALF - 0.7
    flat = lambda x0, x1, y0, y1: [(x0, y0, h), (x1, y0, h), (x1, y1, h), (x0, y1, h)]
    # It goes on a little downward at both ends, wherever the bank is there.
    down = [[(s * T_LONG, -r, h), (s * (T_LONG + 5), -r, h - 2.0), (s * (T_LONG + 5), r, h - 2.0), (s * T_LONG, r, h)] for s in (-1, 1)]
    return down + [flat(-T_LONG, T_LONG, -r, r), flat(-3.0, 3.0, r - 0.1, 7.5)]


ALL = {"FireTower": fire_tower, "Farmhouse": farmhouse, "FarmhouseInside": farmhouse_inside, "RuinedCabin": ruined_cabin, "StoneShelter": stone_shelter, "TrapperCabin": trapper_cabin, "TrapperCabinInside": trapper_inside, "MineEntrance": mine_entrance, "LogBridge": log_bridge, "FishingShack": fishing_shack, "FishingShackWalls": shack_walls, "FishingShackInside": shack_inside, "FishingShackDeck": shack_deck, "FishingShackBoat": shack_boat, "Windmill": windmill, "WindmillHead": mill_head, "WindmillWheel": mill_wheel, "StoneTank": stone_tank, "LineShack": line_shack, "LineShackInside": line_inside, "CedarFence": cedar_fence, "Bunkhouse": bunkhouse, "BunkhouseRoof": bunk_roof, "BunkhouseInside": bunk_inside, "DonkeyEngine": donkey_engine, "Trestle": trestle, "TrestleDeck": trestle_deck}
AROUND = {"FarmhouseInside": farmhouse, "TrapperCabinInside": trapper_cabin, "FishingShackInside": lambda: (fishing_shack(), shack_walls()), "LineShackInside": line_shack, "BunkhouseInside": lambda: (bunkhouse(), bunk_roof())}
# What throws its shade on something else.
BESIDE = {"FishingShack": lambda: (shack_walls(), shack_deck()), "FishingShackWalls": lambda: (fishing_shack(), shack_deck()), "FishingShackDeck": lambda: (fishing_shack(), shack_walls()), "Bunkhouse": bunk_roof, "BunkhouseRoof": bunkhouse, "Trestle": trestle_deck, "TrestleDeck": trestle}
WALKS = {"FireTower": fire_tower_walk, "LogBridge": log_bridge_walk, "FishingShack": shack_walk, "Windmill": mill_walk, "Bunkhouse": bunk_walk, "Trestle": trestle_walk}


def sills(holes, along, at, out, top):
    """For each window: the middle of its sill, which way one looks out (0 is along x), and half of
    how far one can move along it."""
    turn = (1 if out > 0 else -1) * math.pi / 2 if along == 0 else 0 if out > 0 else math.pi
    return [(*((m, at) if along == 0 else (at, m)), top + c, turn, (b - a) / 2 - 0.5) for a, b, c, _ in holes if c > 0 for m in [(a + b) / 2]]


RESTS = {
    "FireTower": [(math.cos(w) * CAB_HALF, math.sin(w) * CAB_HALF, CAB + 3.42, w, CAB_HALF - 1) for w in (0, math.pi / 2, math.pi, -math.pi / 2)],
    "Farmhouse": sills(FRONT_HOLES, 0, FRONT, -1, FLOOR + 0.03) + sills(BACK_HOLES, 0, LEAN, 1, FLOOR + 0.03) + sills(LEFT_HOLES, 1, -LX, -1, FLOOR + 0.03) + sills(RIGHT_HOLES, 1, LX, 1, FLOOR + 0.03),
    "RuinedCabin": sills([(-6.4, -3.6, 2.8, 5.6)], 0, RY, 1, 0.1) + sills([(-1.8, 1.8, 2.7, 5.6)], 1, RX, 1, 0.1),
    # Over the low walls, to both sides
    "StoneShelter": [(s * (SX - THICK / 2), (LOW_END + STEP_AT) / 2 - 0.3, LOW + 0.3, 0.0 if s > 0 else math.pi, 1.2) for s in (-1, 1)],
    # All windows, and the rails of the porch
    "TrapperCabin": sills(T_FRONT, 0, TF, -1, TFLOOR) + sills(T_BACK, 0, TB, 1, TFLOOR) + sills(T_LEFT, 1, -TX, -1, TFLOOR) + sills(T_RIGHT, 1, TX, 1, TFLOOR) + [((POSTS[a] + POSTS[a + 1]) / 2, PORCH_EDGE + 0.55, RAIL, -math.pi / 2, (POSTS[a + 1] - POSTS[a]) / 2 - 0.9) for a in (0, 2)],
    # Its open windows, and the rail of the porch to the front and to the side
    "FishingShack": sills(S_FRONT, 0, WF, -1, SF) + sills(S_BACK, 0, WB, 1, SF) + sills(S_LEFT, 1, -WX, -1, SF) + sills(S_RIGHT, 1, WX, 1, SF) + [(5.85, S_DECK + 0.35, SF + 2.45, -math.pi / 2, 2.0), (8.7, -10.0, SF + 3.38, 0.0, 2.0)],
    # All windows
    "LineShack": sills(N_FRONT, 0, -NY, -1, NF) + sills(N_BACK, 0, NY, 1, NF) + sills(N_LEFT, 1, -NX, -1, NF) + sills(N_RIGHT, 1, NX, 1, NF),
    "Bunkhouse": sills(B_FRONT, 0, -BY, -1, BF) + sills(B_BACK, 0, BY, 1, BF) + sills(B_LEFT, 1, -BX, -1, BF) + sills(B_RIGHT, 1, BX, 1, BF),
    # The rails of the place at its side
    "Trestle": [(0.0, 8.1, T_HIGH + 3.16, math.pi / 2, 3.0)] + [(s * 3.7, 6.3, T_HIGH + 3.16, 0.0 if s > 0 else math.pi, 1.0) for s in (-1, 1)],
    # The rail of the platform
    "Windmill": [(math.cos(w) * (MILL_EDGE - 0.1), math.sin(w) * (MILL_EDGE - 0.1), MILL + 3.07, w, MILL_EDGE - 1.0) for w in (0, math.pi / 2, math.pi)] + [(s * 2.85, 0.1 - MILL_EDGE, MILL + 3.07, -math.pi / 2, 0.9) for s in (-1, 1)],
}

if __name__ == "__main__":
    ob.ALL |= ALL
    ob.AROUND |= AROUND
    ob.BESIDE |= BESIDE
    ob.SMALL |= set(ALL)
    ob.LARGE |= {"StoneShelter", "TrapperCabin", "TrapperCabinInside", "MineEntrance", "FishingShack", "FishingShackWalls", "FishingShackDeck", "FishingShackInside", "Windmill", "StoneTank", "LineShack", "LineShackInside", "Bunkhouse", "BunkhouseRoof", "BunkhouseInside", "DonkeyEngine", "Trestle", "TrestleDeck"}
    for name in ob.WANTED or ALL:
        ob.bake(name)
        if name in RESTS:
            print("REST", name, repr(RESTS[name]).replace(" ", ""))
        if name in WALKS:
            print("WALK", name, repr(WALKS[name]()).replace(" ", ""))
