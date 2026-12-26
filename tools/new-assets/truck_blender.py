"""An American farm pickup of the late 1990s, in metres: a single cab and a long bed. +x is ahead,
+y left. Its doors, hood, tailgate and wheels are parts of their own, each with the place it
turns around, so that they can move.

    blender -b --factory-startup --python truck_blender.py -- OUT

Writes one NAME.npz for each part, as `objects_blender.py` does, and with how much it shines."""

import math
import random
import sys

import bmesh
import bpy
import numpy as np
from mathutils import Matrix, Vector

OUT = sys.argv[sys.argv.index("--") + 1]
SKIN = 1024
random.seed(4)
bpy.ops.wm.read_factory_settings(use_empty=True)

# Where each part turns, and what is in it.
PIVOT = {
    **{k: (0, 0, 0) for k in ("Body", "Fenders", "Bed", "BedIn", "Nose", "Bumpers", "Trim", "Glass", "Inside")},
    "Hood": (1.28, 0, 1.33), "DoorLeft": (1.07, 0.93, 0.8), "DoorRight": (1.07, -0.93, 0.8), "Tailgate": (-2.69, 0, 0.64),
    "Wheel": (0, 0, 0),
}
parts = {k: [] for k in PIVOT}
now = "Body"
lin = lambda c: (*[(v / 255) ** 2.2 for v in c], 1)


# ---- Materials

def simple(name, dark, light, rough, scale=6.0, dust=0.0, metal=False):
    """Two colours mixed by noise, and dust that lies lower down."""
    m = bpy.data.materials.get(name)
    if m:
        return m
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    n, link = m.node_tree.nodes, m.node_tree.links.new
    b = n["Principled BSDF"]
    where = n.new("ShaderNodeNewGeometry")
    noise = n.new("ShaderNodeTexNoise")
    noise.inputs["Scale"].default_value = scale
    noise.inputs["Detail"].default_value = 8
    link(where.outputs["Position"], noise.inputs["Vector"])
    mix = n.new("ShaderNodeMix")
    mix.data_type = "RGBA"
    link(noise.outputs["Fac"], mix.inputs[0])
    mix.inputs[6].default_value, mix.inputs[7].default_value = lin(dark), lin(light)
    last, dull = mix.outputs[2], None
    if dust:
        last, dull = dirt(n, link, where, last, dust)
    link(last, b.inputs["Base Color"])
    b.inputs["Roughness"].default_value = rough
    if dull:
        r = n.new("ShaderNodeMapRange")
        r.inputs["To Min"].default_value, r.inputs["To Max"].default_value = rough, 1.0
        link(dull, r.inputs["Value"])
        link(r.outputs[0], b.inputs["Roughness"])
    return m


def math_(n, link, op, a, b=None, clamp=False):
    m = n.new("ShaderNodeMath")
    m.operation, m.use_clamp = op, clamp
    for i, v in enumerate((a, b)):
        if v is None:
            continue
        if isinstance(v, (int, float)):
            m.inputs[i].default_value = v
        else:
            link(v, m.inputs[i])
    return m.outputs[0]


def noise_at(n, link, where, scale, detail=8, stretch=None, rough=0.6):
    t = n.new("ShaderNodeTexNoise")
    t.inputs["Scale"].default_value, t.inputs["Detail"].default_value, t.inputs["Roughness"].default_value = scale, detail, rough
    v = where.outputs["Position"]
    if stretch:
        s = n.new("ShaderNodeMapping")
        s.inputs["Scale"].default_value = stretch
        link(v, s.inputs["Vector"])
        v = s.outputs[0]
    link(v, t.inputs["Vector"])
    return t.outputs["Fac"]


def blend(n, link, amount, a, colour):
    x = n.new("ShaderNodeMix")
    x.data_type = "RGBA"
    link(amount, x.inputs[0])
    link(a, x.inputs[6])
    x.inputs[7].default_value = lin(colour)
    return x.outputs[2]


def dirt(n, link, where, last, much):
    """Mud thrown up by the wheels: thick below the doors, and in splashes above."""
    z = n.new("ShaderNodeSeparateXYZ")
    link(where.outputs["Position"], z.inputs[0])
    low = math_(n, link, "MULTIPLY", math_(n, link, "SUBTRACT", 0.92, z.outputs[2]), 1.5)
    splash = math_(n, link, "ADD", math_(n, link, "MULTIPLY", noise_at(n, link, where, 9, 10, (1, 1, 0.45), 0.75), 1.5), low)
    a = math_(n, link, "MULTIPLY", math_(n, link, "SUBTRACT", splash, 1.08), 4.0 * much, True)
    a = math_(n, link, "MULTIPLY", a, 0.85)
    return blend(n, link, a, last, (112, 88, 64)), a


def paint():
    m = bpy.data.materials.get("paint")
    if m:
        return m
    m = bpy.data.materials.new("paint")
    m.use_nodes = True
    n, link = m.node_tree.nodes, m.node_tree.links.new
    b = n["Principled BSDF"]
    where = n.new("ShaderNodeNewGeometry")
    base = n.new("ShaderNodeMix")
    base.data_type = "RGBA"
    link(noise_at(n, link, where, 2.2), base.inputs[0])
    base.inputs[6].default_value, base.inputs[7].default_value = lin((46, 60, 48)), lin((61, 78, 62))
    last = base.outputs[2]
    # Bleached from above
    up = n.new("ShaderNodeSeparateXYZ")
    link(where.outputs["Normal"], up.inputs[0])
    last = blend(n, link, math_(n, link, "MULTIPLY", up.outputs[2], 0.24, True), last, (122, 134, 120))
    # Scratches along the truck, chips, and rust around them
    scratch = math_(n, link, "MULTIPLY", math_(n, link, "SUBTRACT", noise_at(n, link, where, 11, 6, (0.5, 3, 4), 0.8), 0.67), 9, True)
    last = blend(n, link, math_(n, link, "MULTIPLY", scratch, 0.5), last, (120, 132, 118))
    spots = noise_at(n, link, where, 6.5, 12, None, 0.78)
    z = n.new("ShaderNodeSeparateXYZ")
    link(where.outputs["Position"], z.inputs[0])
    lower = math_(n, link, "MULTIPLY", math_(n, link, "SUBTRACT", 1.0, z.outputs[2]), 0.05)
    rust = math_(n, link, "MULTIPLY", math_(n, link, "SUBTRACT", math_(n, link, "ADD", spots, lower), 0.625), 14, True)
    last = blend(n, link, math_(n, link, "MULTIPLY", rust, 0.85), last, (116, 74, 50))
    last, mud = dirt(n, link, where, last, 1.0)
    link(last, b.inputs["Base Color"])
    dull = math_(n, link, "MAXIMUM", mud, rust)
    r = n.new("ShaderNodeMapRange")
    r.inputs["To Min"].default_value, r.inputs["To Max"].default_value = 0.52, 1.0
    link(dull, r.inputs["Value"])
    link(r.outputs[0], b.inputs["Roughness"])
    return m


chrome = lambda: simple("chrome", (134, 137, 140), (176, 179, 182), 0.06, 5, dust=0.35)
black = lambda: simple("black", (24, 25, 26), (40, 41, 42), 0.75, 8, dust=0.6)
under = lambda: simple("under", (24, 22, 20), (52, 44, 37), 1.0, 5)
seam = lambda: simple("seam", (10, 12, 11), (16, 18, 17), 1.0)
rubber = lambda: simple("rubber", (30, 29, 28), (58, 54, 48), 1.0, 9)
steel = lambda: simple("steel", (112, 108, 100), (156, 150, 140), 0.62, 9, dust=0.0)
glass = lambda: simple("glass", (10, 13, 14), (16, 20, 21), 0.0, 2)
lens = lambda: simple("lens", (176, 182, 184), (222, 226, 226), 0.25, 30)
amber = lambda: simple("amber", (196, 98, 22), (224, 124, 34), 0.35, 20)
red = lambda: simple("red", (118, 14, 14), (158, 26, 22), 0.35, 20)
bedpaint = lambda: simple("bedpaint", (34, 48, 41), (92, 92, 78), 0.85, 5, dust=0.25)
cloth = lambda: simple("cloth", (86, 84, 80), (118, 114, 108), 1.0, 30)
plastic = lambda: simple("plastic", (40, 42, 44), (60, 62, 62), 0.85, 20)


# ---- Shapes

def own(o, m, bevel=0.0, segments=2, smooth=True):
    o.data.materials.clear()
    o.data.materials.append(m)
    if bevel:
        b = o.modifiers.new("bevel", "BEVEL")
        b.width, b.segments, b.limit_method, b.angle_limit = bevel, segments, "ANGLE", 0.6
    parts[now].append(o)
    return o


def mesh(verts, faces, m, thick=0.0, **k):
    d = bpy.data.meshes.new("p")
    d.from_pydata([tuple(v) for v in verts], [], faces)
    o = bpy.data.objects.new("p", d)
    bpy.context.scene.collection.objects.link(o)
    bm = bmesh.new()
    bm.from_mesh(d)
    if not thick:
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.to_mesh(d)
    bm.free()
    if thick:
        s = o.modifiers.new("s", "SOLIDIFY")
        s.thickness, s.offset = thick, -1
    return own(o, m, **k)


def grid(f, us, vs, m, flip=False, **k):
    """A sheet through f(u, v)."""
    v = [f(a, b) for a in us for b in vs]
    c = len(vs)
    q = [(i * c + j, i * c + j + 1, (i + 1) * c + j + 1, (i + 1) * c + j) for i in range(len(us) - 1) for j in range(c - 1)]
    return mesh(v, [t[::-1] for t in q] if flip else q, m, **k)


def box(size, at, m, turn=(0, 0, 0), bevel=0.006, **k):
    bpy.ops.mesh.primitive_cube_add(size=1, location=at, rotation=turn)
    o = bpy.context.object
    o.scale = size
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    return own(o, m, bevel, **k)


def pole(a, b, r, m, r2=None, sides=10, **k):
    a, b = Vector(a), Vector(b)
    bpy.ops.mesh.primitive_cone_add(vertices=sides, radius1=r, radius2=r if r2 is None else r2, depth=(b - a).length, location=(a + b) / 2)
    o = bpy.context.object
    o.rotation_mode = "QUATERNION"
    o.rotation_quaternion = (b - a).to_track_quat("Z", "Y")
    return own(o, m, **k)


def line(points, r, m, sides=6):
    for a, b in zip(points, points[1:]):
        pole(a, b, r, m, sides=sides)


def beam(points, wide, deep, across, m):
    """A flat bar through the points; `across` is its wide direction."""
    x = Vector(across).normalized()
    v, f = [], []
    pts = [Vector(p) for p in points]
    for i, p in enumerate(pts):
        d = (pts[min(i + 1, len(pts) - 1)] - pts[max(i - 1, 0)]).normalized()
        s = (x - d * x.dot(d)).normalized()
        n = d.cross(s)
        v += [p + s * wide / 2 * a + n * deep / 2 * b for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
    for i in range(len(pts) - 1):
        f += [(i * 4 + j, i * 4 + (j + 1) % 4, i * 4 + 4 + (j + 1) % 4, i * 4 + 4 + j) for j in range(4)]
    f += [(0, 1, 2, 3), tuple(range(len(v) - 1, len(v) - 5, -1))]
    return mesh(v, f, m, bevel=min(wide, deep) * 0.2)


def cut(o, cutter):
    for p in parts.values():
        if cutter in p:
            p.remove(cutter)
    b = o.modifiers.new("cut", "BOOLEAN")
    b.object, b.operation, b.solver = cutter, "DIFFERENCE", "EXACT"
    cutter.hide_render = True
    cutters.append(cutter)


cutters = []
at = lambda x, table: float(np.interp(x, *zip(*table)))
lerp = lambda a, b, n: [a + (b - a) * i / (n - 1) for i in range(n)]

# ---- The outline, measured from the sheet

def smooth(table, soft):
    """A table of a few points as a curve without corners."""
    a, b = table[0][0], table[-1][0]
    x = np.linspace(a, b, 600)
    y = np.interp(x, *zip(*table))
    k = max(1, int(soft / (b - a) * 600))
    w = np.hanning(2 * k + 3)[1:-1]
    long = np.concatenate([2 * y[0] - y[k:0:-1], y, 2 * y[-1] - y[-2:-k - 2:-1]])
    y = np.convolve(long, w / w.sum(), "valid")
    return lambda v: float(np.interp(v, x, y))


BELT = smooth([(-2.7, 1.335), (-0.29, 1.335), (-0.28, 1.24), (1.07, 1.24), (1.6, 1.222), (1.95, 1.185), (2.26, 1.125), (2.44, 1.108)], 0.004)
CURVED = smooth([(1.0, 1.24), (1.25, 1.24), (1.6, 1.222), (1.95, 1.185), (2.26, 1.128), (2.44, 1.108)], 0.12)
WIDE = smooth([(0.40, 0.86), (0.47, 0.905), (0.54, 0.945), (0.66, 0.968), (0.80, 0.974), (0.98, 0.972), (1.12, 0.957), (1.20, 0.936), (1.26, 0.918), (1.34, 0.913)], 0.045)
CREASE = smooth([(0.40, 0), (1.115, 0), (1.13, 0.005), (1.145, 0), (1.34, 0)], 0.008)
FRONT, REAR = 1.65, -1.65
AXLE = 0.395
ease = lambda t: (lambda t: t * t * (3 - 2 * t))(max(0.0, min(1.0, t)))
belt = lambda x: CURVED(x) if x > 1.07 else 1.24 if x > -0.27 else 1.335


def from_arch(x, z, c, r=0.455, high=0.57):
    """How far a place is outside of the opening over a wheel, about in metres."""
    if z < AXLE:
        return abs(x - c) - r
    k = ((abs(x - c) / r) ** 2.78 + ((z - AXLE) / high) ** 2.78) ** (1 / 2.78)
    return (k - 1) * 0.5


def side(x, z):
    w = WIDE(z) + CREASE(z) * (1 - ease((x - 1.0) / 0.1))
    if x > 1.7:
        w -= 0.055 * ((x - 1.7) / 0.73) ** 2
    if x < -2.3:
        w -= 0.012 * ((-2.3 - x) / 0.4) ** 2
    # The fenders swell around the wheels.
    for c in (FRONT, REAR):
        d = from_arch(x, z, c)
        if -0.05 < d < 0.16:
            w += 0.020 * (1 - ease((d - 0.012) / 0.11)) * (1 - ease((z - 1.0) / 0.1))
    return w


def panel(x0, x1, z0, z1, m, s, nx=14, nz=14, thick=0.03):
    top = z1 if callable(z1) else lambda x: z1
    return grid(lambda x, t: (x, s * side(x, z0 + (top(x) - z0) * t), z0 + (top(x) - z0) * t), nx if isinstance(nx, list) else lerp(x0, x1, nx), lerp(0, 1, nz), m, flip=s < 0, thick=thick)


def arch(x, r=0.455, high=0.57, n=30):
    """The opening over a wheel: rounder at the front and rear, nearly flat on top."""
    pts = [(x - r, 0.2), (x - r, AXLE)]
    for i in range(1, n):
        a = math.pi * (1 - i / n)
        c, q = math.cos(a), math.sin(a)
        pts.append((x + r * math.copysign(abs(c) ** 0.72, c), AXLE + high * q ** 0.72))
    return pts + [(x + r, AXLE), (x + r, 0.2)]


def prism(p, y0, y1, m, **k):
    n = len(p)
    v = [(x, y0, z) for x, z in p] + [(x, y1, z) for x, z in p]
    return mesh(v, [tuple(range(n)), tuple(range(2 * n - 1, n - 1, -1))] + [(i, (i + 1) % n, n + (i + 1) % n, n + i) for i in range(n)], m, **k)


def rounded(p, r, n=6):
    """A polygon with round corners."""
    out, c = [], len(p)
    for i in range(c):
        a, b, d = Vector(p[i - 1]), Vector(p[i]), Vector(p[(i + 1) % c])
        u, w = (a - b).normalized(), (d - b).normalized()
        q0, q1 = b + u * r, b + w * r
        out += [tuple((q0 * (1 - t) ** 2 + b * 2 * t * (1 - t) + q1 * t * t)) for t in (j / n for j in range(n + 1))]
    return out


def tube(points, r, m, sides=8, closed=False):
    """A round bar through the points, in one piece."""
    p = [Vector(q) for q in points]
    c = len(p)
    v, f, x = [], [], None
    for i in range(c):
        d = (p[(i + 1) % c if closed else min(i + 1, c - 1)] - p[i - 1 if closed else max(i - 1, 0)]).normalized()
        x = d.orthogonal().normalized() if x is None else (x - d * x.dot(d)).normalized()
        y = d.cross(x)
        v += [p[i] + (x * math.cos(k / sides * math.tau) + y * math.sin(k / sides * math.tau)) * r for k in range(sides)]
    for i in range(c if closed else c - 1):
        j = (i + 1) % c
        f += [(i * sides + k, i * sides + (k + 1) % sides, j * sides + (k + 1) % sides, j * sides + k) for k in range(sides)]
    if not closed:
        f += [tuple(range(sides))[::-1], tuple(range((c - 1) * sides, c * sides))]
    return mesh(v, f, m)


class Rim:
    """A line around the front or the back of the truck as seen from above, from its middle to its side."""

    def __init__(self, middle, bow, turn, corner, end):
        # Nearly straight as far as `turn`, then around `corner` to `end`.
        p = [(middle + bow * (y / turn[1]) ** 2, y) for y in np.linspace(0, turn[1], 40)]
        a, b, c = p[-1], corner, end
        p += [((1 - t) ** 2 * a[0] + 2 * t * (1 - t) * b[0] + t * t * c[0], (1 - t) ** 2 * a[1] + 2 * t * (1 - t) * b[1] + t * t * c[1]) for t in np.linspace(0, 1, 40)[1:]]
        self.p = np.array(p)
        self.far = np.concatenate([[0], np.cumsum(np.hypot(*np.diff(self.p, axis=0).T))])
        self.turn, self.long = float(self.far[39]), float(self.far[-1])
        self.sign = 1 if middle > 0 else -1

    def at(self, a, z, d=0.0):
        s, a = (1 if a >= 0 else -1), min(abs(a), self.long)
        get = lambda v: np.array([np.interp(v, self.far, self.p[:, 0]), np.interp(v, self.far, self.p[:, 1])])
        p, t = get(a), get(min(a + 0.01, self.long)) - get(max(a - 0.01, 0))
        t /= np.hypot(*t)
        n = np.array([t[1], -t[0]]) * self.sign
        return (p[0] + n[0] * d, s * (p[1] + n[1] * d), z)

    def ahead(self, y):
        return float(np.interp(abs(y), self.p[:, 1], self.p[:, 0]))

    def sweep(self, profile, a0, a1, m, n=60, **k):
        """`profile`: how far out and how high, from the top down."""
        return grid(lambda a, i: self.at(a, profile[int(i)][1], profile[int(i)][0]), lerp(a0, a1, n), range(len(profile)), m, **k)


def bar(rim, a0, a1, z, high, d, deep, m, n=60):
    """A bar with rounded edges along a rim, from `d` as far out as `deep`."""
    h, e = high / 2, min(high, deep) * 0.3
    p = [(d, z + h), (d + deep - e, z + h), (d + deep - e * 0.3, z + h - e * 0.3), (d + deep, z + h - e), (d + deep, z - h + e), (d + deep - e * 0.3, z - h + e * 0.3), (d + deep - e, z - h), (d, z - h)]
    return rim.sweep(p, a0, a1, m, n)


def strip(x0, x1, z, high, out, m, s, n=24):
    """A bar along the side of the body."""
    p = [(-0.006, 0.5), (out * 0.75, 0.46), (out, 0.36), (out, -0.36), (out * 0.75, -0.46), (-0.006, -0.5)]
    return grid(lambda x, i: (x, s * (side(x, z) + p[int(i)][0]), z + high * p[int(i)][1]), lerp(x0, x1, n), range(6), m, flip=s < 0)


trim = lambda: simple("trim", (96, 94, 88), (142, 138, 128), 0.42, 9, dust=0.6)
mirror = lambda: simple("mirror", (168, 176, 182), (182, 190, 196), 0.0, 2)
bulb = lambda: simple("bulb", (150, 156, 160), (196, 200, 202), 0.08, 40)
pale = lambda: simple("pale", (190, 176, 146), (220, 210, 186), 0.32, 30)

# ---- Fenders, cab and bed from the side

ZL = 0.47
LAMP0, LAMP1, CORNER = 0.768, 1.096, 2.262
nose = Rim(2.44, -0.065, (0, 0.785), (2.352, 0.925), (CORNER, side(CORNER, 0.93)))
flutes = lambda n: 2 * n + 1

for s in (-1, 1):
    now = "Fenders"
    f = panel(1.075, CORNER, ZL, belt, paint(), s, 50, 34)
    cut(f, prism(arch(FRONT), s * 0.5, s * 1.3, paint()))
    # Its upper edge turns in below the hood
    grid(lambda x, t: (x, s * (side(x, belt(x)) - 0.002 - 0.10 * t), belt(x) - 0.004 - 0.02 * t), lerp(1.075, 2.27, 24), [0, 1], paint(), thick=0.004)
    now = "Body"
    # The corner of the cab behind the door
    panel(-0.245, -0.175, ZL, 1.24, paint(), s, 6, 40)
    # Rocker
    grid(lambda x, t: (x, s * (0.90 - 0.10 * t * t), ZL + 0.01 - 0.07 * t), lerp(-0.245, 1.19, 4), lerp(0, 1, 5), under(), thick=0.01)
    now = "Bed"
    b = panel(-2.70, -0.29, ZL, 1.325, paint(), s, sorted({-2.70, -2.62, -2.5, -2.38, -2.3, *lerp(-2.25, -1.05, 40), -0.9, -0.6, -0.29}), 30)
    cut(b, prism(arch(REAR), s * 0.5, s * 1.3, paint()))
    # The rail on top
    rail = [(0.918, 1.300), (0.922, 1.325), (0.917, 1.342), (0.903, 1.350), (0.860, 1.350), (0.846, 1.342), (0.842, 1.325), (0.842, 1.285)]
    grid(lambda x, i: (x, s * rail[int(i)][0], rail[int(i)][1]), [-2.70, -2.2, -1.5, -0.9, -0.29], range(8), paint(), flip=s > 0, thick=0.004)
    for x in (-2.55, -1.5, -0.42):
        box((0.052, 0.034, 0.003), (x, s * 0.881, 1.3505), seam(), bevel=0)
        for a, b_ in ((0.031, 0), (-0.031, 0)):
            box((0.008, 0.046, 0.003), (x + a, s * 0.881, 1.351), paint(), bevel=0.001)
        for a in (0.021, -0.021):
            box((0.066, 0.006, 0.003), (x, s * (0.881 + a), 1.351), paint(), bevel=0.001)
    now = "Trim"
    for c in (FRONT, REAR):
        # Lips around the wheels, and the dark houses behind them, all in one piece
        p = arch(c)[1:-1]
        lip = [(x, s * (side(x, max(z, ZL)) + 0.002), z) for x, z in arch(c, 0.459, 0.574)[1:-1] if z > ZL]
        beam(lip, 0.014, 0.022, (0, 1, 0), trim())
        deep = 0.40 if c > 0 else 0.325
        rings = [(0.965, 1.0), (0.93, 1.005), (0.955 - deep, 1.005), (0.955 - deep, 0.6), (0.955 - deep, 0.0)]
        grid(lambda i, k: (c + (p[int(i)][0] - c) * rings[int(k)][1], s * (rings[int(k)][0] - 0.012 * (k == 0)), AXLE + (p[int(i)][1] - AXLE) * rings[int(k)][1]), range(len(p)), range(5), under())
    for x0, x1 in ((-2.69, REAR - 0.49), (REAR + 0.49, -0.30), (FRONT + 0.49, CORNER), (-0.24, -0.18), (1.08, FRONT - 0.49)):
        strip(x0, x1, 0.70, 0.058, 0.017, black(), s)
        strip(x0, x1, 0.724, 0.010, 0.0205, trim(), s)
    # Mud flaps
    grid(lambda y, t: (REAR - 0.475 - 0.05 * t * t, s * y, 0.55 - 0.34 * t), [0.67, 0.94], lerp(0, 1, 6), black(), thick=0.012)
    # Lamps behind, around the corner of the bed
    tail = Rim(-2.712, 0.0, (0, 0.905), (-2.712, side(-2.62, 1.08) + 0.001), (-2.655, side(-2.62, 1.08) + 0.001))
    for z0, z1, m in ((0.930, 1.012, red()), (1.016, 1.070, lens()), (1.074, 1.262, red())):
        zs = lerp(z0, z1, 7 if m == lens() else 15)
        side_ = lambda a: tail.at(a, 0)
        grid(lambda a, z: (lambda p: (p[0], s * p[1], z))(tail.at(a, z, 0.016 * min(1, (min(z - z0, z1 - z) / 0.006 + 0.15)) * (1 if tail.long - a > 0.004 and a - 0.845 > 0.004 else 0) + 0.0012 * math.sin(z * 700))), [0.845, 0.8495, *lerp(0.86, tail.long - 0.005, 16), tail.long], zs, m, flip=s < 0)
    grid(lambda a, z: (lambda p: (p[0], s * p[1], z))(tail.at(a, z, 0.004)), lerp(0.842, tail.long, 12), [0.924, 1.268], black(), flip=s < 0)
    # The end of the bed's side, so that one can't look into it
    now = "Bed"
    box((0.030, 0.118, 0.86), (-2.690, s * 0.897, 0.905), paint(), bevel=0.004)

# ---- The bed inside, each sheet by itself so that none lies upon another

now = "BedIn"
FLOOR_ = 0.80


def scuffed():
    """Dark paint that loads have worn off, down to the metal and to rust."""
    m = bpy.data.materials.get("scuffed")
    if m:
        return m
    m = bpy.data.materials.new("scuffed")
    m.use_nodes = True
    n, link = m.node_tree.nodes, m.node_tree.links.new
    b = n["Principled BSDF"]
    where = n.new("ShaderNodeNewGeometry")
    base = n.new("ShaderNodeMix")
    base.data_type = "RGBA"
    link(noise_at(n, link, where, 3.0), base.inputs[0])
    base.inputs[6].default_value, base.inputs[7].default_value = lin((40, 56, 47)), lin((66, 86, 72))
    last = base.outputs[2]
    z = n.new("ShaderNodeSeparateXYZ")
    link(where.outputs["Position"], z.inputs[0])
    up = n.new("ShaderNodeSeparateXYZ")
    link(where.outputs["Normal"], up.inputs[0])
    # Most on the ribs, where things slide in and out
    high = math_(n, link, "MULTIPLY", math_(n, link, "SUBTRACT", z.outputs[2], 0.803), 6.0)
    high = math_(n, link, "MINIMUM", math_(n, link, "MAXIMUM", high, 0.0), 0.085)
    lines = noise_at(n, link, where, 7, 9, (0.35, 3.2, 1), 0.72)
    worn = math_(n, link, "MULTIPLY", math_(n, link, "SUBTRACT", math_(n, link, "ADD", lines, math_(n, link, "MULTIPLY", high, up.outputs[2])), 0.605), 12, True)
    last = blend(n, link, math_(n, link, "MULTIPLY", worn, 0.85), last, (138, 134, 124))
    rust = math_(n, link, "MULTIPLY", math_(n, link, "SUBTRACT", noise_at(n, link, where, 5.2, 12, None, 0.75), 0.60), 11, True)
    last = blend(n, link, math_(n, link, "MULTIPLY", rust, 0.75), last, (110, 72, 48))
    dust = math_(n, link, "MULTIPLY", math_(n, link, "MULTIPLY", math_(n, link, "SUBTRACT", noise_at(n, link, where, 1.7, 9), 0.42), 3.0, True), up.outputs[2], True)
    last = blend(n, link, math_(n, link, "MULTIPLY", dust, 0.5), last, (126, 112, 90))
    link(last, b.inputs["Base Color"])
    b.inputs["Roughness"].default_value = 0.78
    return m


def floor_at(x, y):
    # Ten ribs with round ends
    k = y / 0.118
    d = abs(k - math.floor(k) - 0.5) * 2
    tub = 0.62 if abs(x - REAR) < 0.56 else 0.80
    ends = min(1, max(0, (x + 2.60) / 0.03)) * min(1, max(0, (-0.40 - x) / 0.03))
    return FLOOR_ + 0.013 * (1 - ease((d - 0.42) / 0.26)) * ends * (abs(y) < tub - 0.03)


ys = [k * 0.118 / 10 for k in range(-72, 73)]
floor_ = grid(lambda x, y: (x, y, floor_at(x, y)), sorted([-2.69, -2.60, -2.57, REAR - 0.561, REAR - 0.559, REAR + 0.559, REAR + 0.561, -0.43, -0.40, -0.30, -2.4, -1.65, -0.8]), ys, scuffed(), flip=True, thick=0.006)
for s in (-1, 1):
    # The side, with a fold, and stiffened by three pressings
    def wall_y(x, z):
        press = max(0, 1 - max(abs(x + 0.75) / 0.16, 0) ** 6) + max(0, 1 - (abs(x + 2.45) / 0.10) ** 6)
        return 0.848 - 0.014 * ease((z - 1.17) / 0.025) - 0.010 * min(1, press) * ease((z - 0.86) / 0.03) * (1 - ease((z - 1.10) / 0.03))
    xs = sorted({*lerp(-2.69, -0.30, 14), *[c + d for c, r in ((-0.75, 0.16), (-2.45, 0.10)) for d in (-r, -r * 0.93, -r * 0.8, r * 0.8, r * 0.93, r)]})
    f = grid(lambda x, z: (x, s * wall_y(x, z), z), xs, [0.795, 0.86, 0.875, 0.89, 1.10, 1.115, 1.13, 1.17, 1.178, 1.187, 1.195, 1.29], scuffed(), flip=s > 0, thick=0.004)
    # The housing over the wheel: once around, then closed towards the middle of the bed
    q = [(math.copysign(abs(math.cos(a)) ** 0.55, math.cos(a)), math.sin(a) ** 0.55) for a in lerp(0, math.pi, 49)]
    # Neither the side nor the floor goes on through the place of the wheel.
    hole = [(REAR + 0.522 * a, FLOOR_ - 0.01 + 0.268 * b) for a, b in q]
    cut(f, prism([(hole[0][0], 0.7), *hole, (hole[-1][0], 0.7)], s * 0.75, s * 0.95, scuffed()))
    cut(floor_, prism([(REAR + 0.522, 0.7), (REAR + 0.522, 0.9), (REAR - 0.522, 0.9), (REAR - 0.522, 0.7)], s * 0.610, s * 0.95, scuffed()))
    rings = [(0.86, 1.0), (0.70, 1.0), (0.655, 0.99), (0.628, 0.965), (0.612, 0.93), (0.604, 0.88), (0.602, 0.80), (0.602, 0.4), (0.602, 0.0)]
    grid(lambda i, k: (REAR + 0.53 * q[int(i)][0] * rings[int(k)][1], s * rings[int(k)][0], FLOOR_ - 0.01 + 0.275 * q[int(i)][1] * rings[int(k)][1]), range(49), range(9), scuffed(), flip=s < 0)
press = lambda y: ease((0.60 - abs(y)) / 0.03)
grid(lambda y, z: (-0.300 - 0.012 * press(y) * ease((z - 0.88) / 0.02) * (1 - ease((z - 1.18) / 0.02)), y, z), sorted({*lerp(-0.85, 0.85, 9), -0.60, -0.585, -0.57, 0.57, 0.585, 0.60}), [0.795, 0.88, 0.89, 0.90, 1.18, 1.19, 1.20, 1.33], scuffed())
now = "Bed"
bow = [(-0.285, 1.29), (-0.285, 1.342), (-0.293, 1.350), (-0.340, 1.350), (-0.350, 1.342), (-0.350, 1.315)]
grid(lambda y, i: (bow[int(i)][0], y, bow[int(i)][1]), lerp(-0.915, 0.915, 5), range(6), paint(), thick=0.004)
box((0.012, 1.80, 0.86), (-0.283, 0, 0.90), paint(), bevel=0)

now = "Tailgate"


def gate(y, z):
    e = ease((0.70 - abs(y)) / 0.02) * ease((z - 0.80) / 0.02) * (1 - ease((z - 1.225) / 0.02))
    fold = 0.010 * ease((z - 1.285) / 0.012)
    return (-2.712 - fold + 0.009 * e - 0.004 * (1 - (z - 0.98) ** 2 / 0.12), y, z)


grid(gate, sorted({*lerp(-0.838, 0.838, 25), *[k * (0.70 - d) for k in (-1, 1) for d in (0, 0.005, 0.01, 0.015, 0.02)]}), sorted({*lerp(0.64, 1.335, 18), *[0.80 + d for d in (0, 0.005, 0.01, 0.015, 0.02)], *[1.225 + d for d in (0, 0.005, 0.01, 0.015, 0.02)], 1.285, 1.291, 1.297}), paint())
box((0.034, 1.676, 0.028), (-2.702, 0, 1.336), paint(), bevel=0.010, segments=3)
for s in (-1, 1):
    box((0.040, 0.006, 0.69), (-2.690, s * 0.836, 0.985), paint(), bevel=0)
grid(lambda y, z: (-2.668 + 0.010 * ease((0.62 - abs(y)) / 0.02) * ease((z - 0.90) / 0.02) * (1 - ease((z - 1.22) / 0.02)), y, z), sorted({*lerp(-0.836, 0.836, 9), *[k * (0.62 - d) for k in (-1, 1) for d in (0, 0.01, 0.02)]}), [0.78, 0.90, 0.91, 0.92, 1.22, 1.23, 1.24, 1.33], scuffed(), flip=True)
# Its handle, in a bezel with a hollow behind
box((0.014, 0.205, 0.105), (-2.708, 0, 1.165), black(), bevel=0.010, segments=3)
box((0.006, 0.170, 0.070), (-2.7145, 0, 1.160), seam(), bevel=0.002)
box((0.014, 0.160, 0.036), (-2.721, 0, 1.180), plastic(), bevel=0.007, segments=3)
box((0.008, 1.62, 0.020), (-2.716, 0, 0.655), black(), bevel=0.003)

# ---- The cab above its belt

now = "Body"
TOP = 1.79
grid(lambda y, z: (-0.243, y, z), lerp(-0.925, 0.925, 5), [ZL, 0.9, 1.235], paint(), thick=0.02)
half = lambda z: 0.918 - 0.208 * ((z - 1.24) / (TOP - 1.24)) ** 1.06 if z > 1.24 else 0.918
back = lambda z: -0.243 + 0.055 * ease((z - 1.20) / 0.62)
# The windshield bends back towards the sides, more so below.
shield = lambda z, v=1.0: (lambda t: 1.225 - 0.545 * t - (0.175 - 0.115 * t) * v * v)((z - 1.29) / (TOP - 1.29))
door_line = lambda z: 1.045 - (z - 1.24) / (TOP - 1.24) * 0.515


def roof(u, v):
    y = v * 0.712
    x0, x1 = back(TOP) - 0.004, shield(TOP, v) + 0.012
    e = max(abs(v) ** 7, abs(2 * u - 1) ** 10)
    return (x0 + (x1 - x0) * u, y, TOP - 0.006 + 0.058 * (1 - e) ** 0.8 + 0.006 * math.sin(math.pi * u))


fine_ = lambda n, p: [math.copysign(1 - (1 - abs(t)) ** p, t) for t in lerp(-1, 1, n)]
grid(roof, [(t + 1) / 2 for t in fine_(35, 1.9)], fine_(41, 1.9), paint(), flip=True, thick=0.02)
# The back, with its window cut out
f = grid(lambda v, z: (back(z), v * (half(z) - 0.012), z), lerp(-1, 1, 9), lerp(1.225, TOP + 0.012, 8), paint(), thick=0.025)
hind = rounded([(-0.735, 1.325), (0.735, 1.325), (0.640, 1.715), (-0.640, 1.715)], 0.06)
n = len(hind)
cut(f, mesh([(x, y, z) for x in (-0.5, 0.2) for y, z in hind], [tuple(range(n)), tuple(range(2 * n - 1, n - 1, -1))] + [(i, (i + 1) % n, n + (i + 1) % n, n + i) for i in range(n)], paint()))
now = "Trim"
tube([(back(z) - 0.004, y, z) for y, z in hind], 0.012, black(), closed=True)
now = "Glass"
grid(lambda v, z: (back(z) + 0.004, v * (0.735 - (z - 1.325) * 0.2436), z), [-1, 0, 1], [1.325, 1.52, 1.715], glass())
now = "Trim"
for y in (-0.235, 0.235):
    tube([(back(1.33) - 0.003, y, 1.33), (back(1.71) - 0.003, y, 1.71)], 0.009, black(), 6)
box((0.022, 0.24, 0.028), (back(1.765) - 0.010, 0, 1.768), red(), bevel=0.006, segments=3)
for s in (-1, 1):
    now = "Body"
    # Behind the door, and the rounded corner to the back
    grid(lambda t, z: (back(z) + 0.020 + (-0.172 - back(z) - 0.020 + 0.02 * ease((z - 1.3) / 0.5)) * t, s * half(z), z), [0, 0.5, 1], lerp(1.232, TOP + 0.004, 10), paint(), flip=s < 0, thick=0.02)
    grid(lambda a, z: (back(z) + 0.020 - 0.020 * math.sin(a), s * (half(z) - 0.020 + 0.020 * math.cos(a)), z), lerp(0, math.pi / 2, 7), lerp(1.232, TOP + 0.004, 10), paint(), flip=s > 0)
    # Beside the windshield
    grid(lambda t, z: ((door_line(z) + 0.012) * (1 - t) + (shield(z) + 0.004) * t, s * (half(z) - 0.030 * t ** 1.6), z), lerp(0, 1, 6), lerp(1.20, TOP + 0.004, 10), paint(), flip=s < 0, thick=0.02)
    grid(lambda t, z: (shield(z) + 0.004 - 0.02 * t, s * (half(z) - 0.030 - 0.022 * t), z), [0, 1], lerp(1.20, TOP + 0.004, 10), paint(), thick=0.008)
    # A rail over the door that keeps the rain off
    tube([(door_line(z) + 0.004, s * (half(z) + 0.004), z) for z in lerp(1.30, TOP - 0.002, 8)] + [(x, s * (half(TOP) + 0.005), TOP + 0.004) for x in lerp(0.48, -0.15, 6)], 0.007, paint(), 7)
    now = "Trim"
    tube([(shield(z) + 0.004, s * (half(z) - 0.046), z) for z in lerp(1.285, TOP, 8)], 0.010, black(), 6)
now = "Trim"
tube([(shield(TOP, v) + 0.010, v * (half(TOP) - 0.045), TOP + 0.004) for v in lerp(-1, 1, 21)], 0.010, black(), 6)
now = "Glass"
grid(lambda v, z: (shield(z, v), v * (half(z) - 0.045), z), lerp(-1, 1, 21), lerp(1.275, TOP + 0.002, 7), glass(), flip=True)

# ---- Hood, and what is between it and the windshield

now = "Hood"
hood_back = lambda y: 1.305 - 0.20 * (y / 0.90) ** 2


def hood(u, v):
    w = side(1.12 + (CORNER - 1.12) * u, 1.20) - 0.012 + 0.004 * u
    w = min(w, nose.p[-1][1] - 0.002)
    y = v * w
    x = hood_back(y) + (nose.ahead(y) + 0.010 - hood_back(y)) * min(u, 1)
    crown = 1.330 - 0.052 * ((x - 1.3) / 0.8) ** 1.6 if x > 1.3 else 1.330
    crown -= 0.90 * max(0, x - 2.0) ** 2
    edge = CURVED(x) + 0.004
    crown = max(crown, edge + 0.004)
    along = ease((u - 0.06) / 0.08) * (1 - ease((u - 0.78) / 0.12))
    rib = 0.011 * along * ((1 - ease((abs(abs(v) - 0.55) - 0.012) / 0.022)) + 0.8 * (1 - ease((abs(v) - 0.010) / 0.03)))
    z = crown - (crown - edge) * abs(v) ** 3.4 + rib
    # It rolls over at its front edge.
    return (x + (0.004 if u > 1 else 0), y, z - 0.010 * ease((u - 0.965) / 0.035) - 0.022 * (u > 1))


grid(hood, [*lerp(0, 0.94, 40), 0.96, 0.975, 0.985, 0.993, 1.0, 1.001], sorted({*[round(math.copysign(1 - (1 - abs(t)) ** 1.5, t), 5) for t in lerp(-1, 1, 41)], *[k * (0.55 + d) for k in (-1, 1) for d in (-0.034, -0.026, -0.018, -0.010, 0.010, 0.018, 0.026, 0.034)], *[k * d for k in (-1, 1) for d in (0.010, 0.02, 0.03, 0.04)]}), paint(), flip=True, thick=0.012)
now = "Trim"
# A grille for air, with slots
cowl = lambda y, t: (hood_back(y) - 0.022 - t * (hood_back(y) - 0.022 - shield(1.29, y / 0.87) - 0.002), y, 1.300 - 0.012 * (y / 0.87) ** 2 * 3 - 0.012 * (1 - t))
grid(cowl, lerp(-0.87, 0.87, 33), lerp(0, 1, 4), black(), thick=0.01)
for i in range(-24, 25):
    if abs(i) > 1:
        a, b_ = Vector(cowl(i * 0.031, 0.25)), Vector(cowl(i * 0.031, 0.8))
        beam([a + Vector((0, 0, 0.001)), b_ + Vector((0, 0, 0.001))], 0.012, 0.003, (0, 1, 0), seam())
for y in (-0.60, 0.14):
    p = lambda k, z, d=0.0: Vector((shield(z, k / 0.88) + 0.022 + d, k, z + 0.004))
    pole(p(y, 1.296) - Vector((0, 0, 0.03)), p(y, 1.296) + Vector((0, 0, 0.012)), 0.016, black(), sides=12)
    tube([p(y, 1.298, 0.006), p(y + 0.12, 1.322, 0.012), p(y + 0.27, 1.350, 0.004)], 0.0065, black(), 6)
    beam([p(k, 1.312 + 0.055 * (k - y + 0.02) / 0.52, -0.012) for k in lerp(y - 0.0, y + 0.50, 8)], 0.007, 0.016, (0, 0.2, 1), black())
pole((1.17, -0.875, 1.24), (1.17, -0.875, 1.262), 0.018, black(), sides=12)
pole((1.17, -0.875, 1.26), (1.13, -0.882, 2.02), 0.0028, trim(), r2=0.0018, sides=6)

# ---- Doors

for s, now in ((1, "DoorLeft"), (-1, "DoorRight")):
    panel(-0.168, 1.068, ZL, 1.243, paint(), s, 34, 40, 0.035)
    y = lambda z, d=0.0: s * (half(z) + d)
    # Around the window
    edge = [(-0.165, 1.232), (door_line(1.232) + 0.004, 1.232), (door_line(TOP - 0.006), TOP - 0.006), (-0.148, TOP - 0.006)]
    zs = lerp(1.232, TOP - 0.006, 9)
    f = grid(lambda t, z: (-0.165 + 0.017 * (z - 1.232) / 0.55 + (door_line(z) + 0.165 - 0.017 * (z - 1.232) / 0.55) * t, y(z, -0.003), z), lerp(0, 1, 9), zs, paint(), flip=s < 0, thick=0.03)
    pane = rounded([(-0.090, 1.272), (0.955, 1.272), (0.505, 1.738), (-0.072, 1.738)], 0.045)
    cut(f, prism(pane, s * 0.4, s * 1.2, paint()))
    tube([(a, y(z, 0.0), z) for a, z in pane], 0.009, black(), 7, closed=True)
    beam([(-0.10, y(1.262, 0.004), 1.262), (0.98, y(1.262, 0.004), 1.262)], 0.018, 0.012, (0, 0, 1), black())
    door, now = now, "Glass"
    grid(lambda t, z: (-0.092 + 0.04 * (z - 1.272) + (door_line(z) - 0.055 + 0.092 - 0.04 * (z - 1.272)) * t, y(z, -0.018), z), [0, 0.5, 1], [1.262, 1.5, 1.742], glass(), flip=s < 0)
    now = door
    # A black corner that holds the mirror
    v = [(a, y(z, d), z) for d in (0.006, -0.02) for a, z in ((0.79, 1.275), (0.955, 1.275), (0.79, 1.437))]
    mesh(v, [(0, 1, 2), (5, 4, 3), (0, 3, 4, 1), (1, 4, 5, 2), (2, 5, 3, 0)], black())
    # Seams around it, and the lock
    tube([(-0.1715, s * (side(-0.17, z) - 0.001), z) for z in lerp(ZL, 1.236, 16)], 0.0042, seam(), 5)
    tube([(1.0715, s * (side(1.07, z) - 0.001), z) for z in lerp(ZL, 1.236, 16)], 0.0042, seam(), 5)
    pole((0.075, s * (side(0, 1.03) - 0.004), 1.03), (0.075, s * (side(0, 1.03) + 0.003), 1.03), 0.012, trim(), sides=14)
    h = side(0, 1.095)
    box((0.185, 0.016, 0.066), (0.0, s * (h - 0.002), 1.095), black(), bevel=0.010, segments=3)
    box((0.150, 0.006, 0.040), (0.0, s * (h + 0.0045), 1.090), seam(), bevel=0.002)
    box((0.150, 0.016, 0.022), (0.0, s * (h + 0.010), 1.105), plastic(), bevel=0.006, segments=3)
    # The mirror
    tube([(0.86, s * 0.905, 1.315), (0.87, s * 0.96, 1.325), (0.865, s * 1.01, 1.36), (0.855, s * 1.03, 1.40)], 0.017, black(), 10)
    box((0.105, 0.215, 0.150), (0.845, s * 1.105, 1.415), chrome(), turn=(0, 0, s * 0.22), bevel=0.042, segments=5)
    box((0.010, 0.186, 0.122), (0.794, s * 1.094, 1.415), black(), turn=(0, 0, s * 0.22), bevel=0.004)
    box((0.006, 0.170, 0.106), (0.789, s * 1.093, 1.415), mirror(), turn=(0, 0, s * 0.22), bevel=0.002)
    strip(-0.165, 1.065, 0.70, 0.058, 0.017, black(), s)
    strip(-0.165, 1.065, 0.724, 0.010, 0.0205, trim(), s)
    # Its lining, with an armrest and a crank
    grid(lambda x, z: (x, s * (side(x, z) - 0.052 - 0.03 * ease((z - 0.9) / 0.3)), z), lerp(-0.14, 1.03, 5), [0.62, 0.9, 1.05, 1.24], cloth(), flip=s > 0)
    box((0.42, 0.055, 0.05), (0.36, s * 0.865, 1.02), plastic(), bevel=0.018, segments=3)

# ---- The face: grille and lamps

now = "Nose"
nose.sweep([(-0.085, 1.115), (-0.085, 0.73)], -nose.long, nose.long, seam(), 50)
for z0, z1 in ((1.092, 1.118), (0.725, 0.772)):
    nose.sweep([(-0.085, z1), (-0.004, z1), (0.0, z1 - 0.004), (0.0, z0 + 0.004), (-0.004, z0), (-0.085, z0)], -nose.long, nose.long, paint(), 70)
for z, h in ((1.090, 0.024), (0.932, 0.036), (0.776, 0.024)):
    bar(nose, -nose.long, nose.long, z, h, -0.03, 0.040, chrome(), 80)
for k in (-1, 1):
    # The frame between grille and lamps
    a = 0.478
    for q in (a, 0.800):
        grid(lambda i, z: nose.at(k * (q + (-0.011, -0.008, 0.008, 0.011)[int(i)]), z, (-0.06, 0.006, 0.006, -0.06)[int(i)]), range(4), [0.776, 1.09], chrome() if q == a else black())
for z0, z1 in ((0.950, 1.078), (0.788, 0.914)):
    for i in range(1, 5):
        z = z0 + (z1 - z0) * i / 5
        bar(nose, -0.468, 0.468, z, 0.0085, -0.055, 0.045, black(), 30)
    for z in (z0, z1):
        bar(nose, -0.470, 0.470, z, 0.014, -0.06, 0.057, black(), 30)
    for k in (-1, 1):
        beam([Vector(nose.at(k * 0.467, z, -0.025)) for z in (z0, z1)], 0.046, 0.014, (1, 0, 0), black())
    for i in range(-10, 11):
        p, q = Vector(nose.at(i * 0.0445, z0, -0.025)), Vector(nose.at(i * 0.0445, z1, -0.025))
        beam([p, q], 0.040, 0.0075, (1, 0, 0), black())
for k in (-1, 1):
    # Two lamps side by side: a bowl, its bulb, and glass before them
    for a0, a1 in ((0.492, 0.636), (0.644, 0.788)):
        z0, z1 = 0.953, 1.076
        ac, zc, ha, hz = (a0 + a1) / 2, (z0 + z1) / 2, (a1 - a0) / 2, (z1 - z0) / 2
        sq = lambda w: 1 / max(abs(math.cos(w)) ** 5 + abs(math.sin(w)) ** 5, 1e-9) ** 0.2
        ring = lerp(0, math.tau, 41)
        rr = lerp(0, 1, 9)
        place = lambda w, r, d: nose.at(k * (ac + ha * r * sq(w) * math.cos(w)), zc + hz * r * sq(w) * math.sin(w), d)
        grid(lambda w, r: place(w, r * 0.93, -0.062 + 0.055 * r * r), ring, rr, bulb())
        grid(lambda w, i: place(w, (0.93, 0.95, 1.0, 1.0)[int(i)], (-0.007, 0.002, 0.002, -0.05)[int(i)]), ring, range(4), black())
        now = "Glass"
        grid(lambda w, r: place(w, r * 0.94, -0.006 + 0.010 * (1 - r * r)), ring, lerp(0, 1, 6), glass())
        now = "Nose"
        c = Vector(nose.at(k * ac, zc, -0.058))
        pole(c, Vector(nose.at(k * ac, zc, -0.032)), 0.014, bulb(), sides=12)
        pole(Vector(nose.at(k * ac, zc, -0.032)), Vector(nose.at(k * ac, zc, -0.026)), 0.017, trim(), sides=12)
    # Below them the lamps for parking and turning, and those around the corner: fluted glass
    for z0, z1, a0, a1, m, n, up in ((0.792, 0.912, 0.494, 0.788, pale(), 26, False), (0.792, 0.912, 0.812, nose.long - 0.004, amber(), 26, True), (0.953, 1.076, 0.812, nose.long - 0.004, amber(), 26, True)):
        wave = lambda a, z: (0.0022 if up else 0.0034) * abs(math.sin((z * 300) if up else (a * 160)))
        rim_ = lambda a, z: min(1, min(a - a0, a1 - a, z - z0, z1 - z) / 0.006)
        us = sorted({a0, a0 + 0.003, a0 + 0.006, a1 - 0.006, a1 - 0.003, a1, *lerp(a0 + 0.006, a1 - 0.006, 20 if up else 86)})
        vs = sorted({z0, z0 + 0.003, z0 + 0.006, z1 - 0.006, z1 - 0.003, z1, *lerp(z0 + 0.006, z1 - 0.006, 36 if up else 6)})
        grid(lambda a, z: nose.at(k * a, z, -0.022 + 0.024 * math.sin(max(0, rim_(a, z)) * math.pi / 2) - wave(a, z)), us, vs, m)

# ---- Bumpers

now = "Bumpers"
fore = Rim(2.545, -0.085, (0, 0.80), (2.44, 0.985), (2.165, 0.982))
fore.sweep([(-0.07, 0.742), (-0.012, 0.742), (-0.003, 0.738), (0.0, 0.730), (0.001, 0.708)], -fore.long, fore.long, chrome(), 90)
fore.sweep([(0.001, 0.708), (0.017, 0.706), (0.022, 0.700), (0.022, 0.674), (0.017, 0.668), (0.003, 0.666)], -fore.long, fore.long, black(), 90)
fore.sweep([(0.003, 0.666), (0.006, 0.640), (0.005, 0.600), (-0.002, 0.560), (-0.014, 0.530), (-0.030, 0.514), (-0.07, 0.508)], -fore.long, fore.long, chrome(), 90)
fore.sweep([(-0.045, 0.514), (-0.055, 0.44), (-0.085, 0.405), (-0.16, 0.395)], -fore.turn, fore.turn, black(), 40)
for k in (-1, 1):
    # Holes for air, and hooks to tow
    box((0.03, 0.17, 0.045), (2.473, k * 0.36, 0.462), seam(), turn=(0, -0.13, -k * 0.09), bevel=0.012)
    tube([(2.42, k * 0.52, 0.47), (2.50, k * 0.52, 0.465), (2.535, k * 0.52, 0.48), (2.53, k * 0.52, 0.505), (2.505, k * 0.52, 0.507)], 0.011, black(), 8)
box((0.014, 0.350, 0.185), (2.566, 0, 0.610), black(), bevel=0.006)
box((0.006, 0.305, 0.152), (2.574, 0, 0.612), plastic(), bevel=0.003)
for y in (-0.09, 0.09):
    pole((2.574, y, 0.667), (2.580, y, 0.667), 0.007, trim(), sides=8)
hindr = Rim(-2.842, 0.055, (0, 0.80), (-2.762, 0.985), (-2.60, 0.980))
dip = lambda a: ease((0.235 - abs(a)) / 0.03)
aa = sorted({*lerp(-hindr.long, hindr.long, 70), *[k * (0.205 + d) for k in (-1, 1) for d in (0, 0.006, 0.012, 0.018, 0.024, 0.03)]})
low = [(-0.004, 0.668), (0.002, 0.655), (0.004, 0.62), (0.0, 0.56), (-0.012, 0.515), (-0.03, 0.500), (-0.09, 0.496)]
grid(lambda a, i: hindr.at(a, low[int(i)][1], low[int(i)][0] - 0.045 * dip(a) * (i < 6)), aa, range(7), chrome())
pad = [(-0.17, 0.712), (-0.010, 0.712), (0.006, 0.707), (0.012, 0.698), (0.012, 0.676), (0.004, 0.668), (-0.06, 0.664)]
grid(lambda a, i: hindr.at(a, pad[int(i)][1], pad[int(i)][0] - 0.040 * dip(a) * (0 < i < 6)), aa, range(7), black())
for i in range(5):
    for k in (-1, 1):
        beam([hindr.at(k * a, 0.7135, -0.025 - 0.022 * i) for a in lerp(0.27, 0.86, 9)], 0.007, 0.005, (1, 0, 0), black())
box((0.010, 0.325, 0.165), (-2.803, 0, 0.590), black(), bevel=0.004)
box((0.006, 0.305, 0.150), (-2.810, 0, 0.590), simple("plate", (150, 150, 146), (186, 186, 180), 0.6, 14), bevel=0.003)
for y in (-0.19, 0.19):
    box((0.03, 0.03, 0.022), (-2.812, y, 0.655), black(), bevel=0.005)

now = "Inside"
for s in (-1, 1):
    box((5.0, 0.07, 0.13), (-0.12, s * 0.43, 0.56), under(), bevel=0.01)
    for x in (REAR, FRONT):
        pole((x, 0, AXLE), (x, s * 0.72, AXLE), 0.05, under())
    grid(lambda i, y: (REAR + 0.62 * i, s * (0.55 + y), AXLE + 0.10 + 0.10 * i * i), lerp(-1, 1, 7), [0, 0.06], under(), thick=0.03)
    pole((FRONT, s * 0.5, 0.42), (FRONT - 0.05, s * 0.52, 0.85), 0.05, under())
for x in (-2.4, -0.9, 0.5, 2.1):
    box((0.09, 0.86, 0.10), (x, 0, 0.55), under(), bevel=0.01)
pole((REAR - 0.14, 0, AXLE), (REAR + 0.14, 0, AXLE), 0.14, under(), sides=14, bevel=0.03)
pole((REAR + 0.1, 0, AXLE + 0.02), (0.6, 0, 0.55), 0.04, under())
box((0.9, 0.5, 0.35), (1.55, 0, 0.62), under(), bevel=0.05)
line([(0.9, -0.35, 0.44), (-1.0, -0.38, 0.44), (-1.5, -0.42, 0.62), (-2.0, -0.5, 0.5), (-2.42, -0.74, 0.45)], 0.032, simple("pipe", (92, 74, 58), (128, 108, 86), 0.8), 10)
pole((0.1, -0.36, 0.44), (-0.6, -0.36, 0.44), 0.09, simple("pipe", (92, 74, 58), (128, 108, 86), 0.8), sides=12, bevel=0.02)
box((0.30, 0.09, 0.09), (-2.76, 0, 0.45), under(), bevel=0.006)
pole((-2.90, 0, 0.47), (-2.90, 0, 0.55), 0.028, chrome(), sides=10)
# The cab
box((1.42, 1.74, 0.03), (0.5, 0, 0.62), plastic(), bevel=0)
box((0.46, 1.42, 0.17), (0.18, 0, 0.88), cloth(), bevel=0.05, segments=3)
for y in (-0.42, 0.42):
    box((0.14, 0.62, 0.62), (-0.06, y, 1.20), cloth(), turn=(0, -0.16, 0), bevel=0.05, segments=3)
box((0.14, 0.24, 0.46), (-0.05, 0, 1.12), cloth(), turn=(0, -0.16, 0), bevel=0.04)
box((0.32, 1.66, 0.22), (1.08, 0, 1.13), plastic(), bevel=0.05, segments=3)
box((0.10, 0.46, 0.10), (0.98, 0.42, 1.25), plastic(), bevel=0.03)
wheel, tilt = Vector((0.72, 0.42, 1.20)), 0.48
ring = [wheel + Vector((-math.sin(tilt) * math.sin(a) * 0.19 * -1, math.cos(a) * 0.19, math.cos(tilt) * math.sin(a) * 0.19)) for a in lerp(0, math.tau, 21)]
line(ring, 0.014, plastic(), 6)
for a in (0, math.pi, -math.pi / 2):
    pole(wheel, wheel + Vector((math.sin(tilt) * math.sin(a) * 0.19, math.cos(a) * 0.19, math.cos(tilt) * math.sin(a) * 0.19)), 0.014, plastic(), sides=6)
pole(wheel, (1.0, 0.42, 1.08), 0.03, plastic())
box((0.03, 0.25, 0.065), (0.62, 0, 1.70), plastic(), bevel=0.012)

# ---- A wheel, around its own middle, with its outside to +y

now = "Wheel"
R, n = AXLE, 120
prof = [(0.213, 0.090, 0), (0.222, 0.112, 0), (0.240, 0.121, 0), (0.262, 0.1255, 0), (0.266, 0.128, 0), (0.300, 0.1305, 0), (0.304, 0.1285, 0), (0.335, 0.1265, 0), (0.352, 0.1225, 1), (0.374, 0.1155, 1), (R - 0.006, 0.103, 1), (R - 0.001, 0.090, 1), (R, 0.062, 1), (R - 0.012, 0.058, 0), (R - 0.012, 0.050, 0), (R, 0.046, 2), (R, 0.018, 2), (R - 0.012, 0.014, 0)]
prof = prof + [(r, -y, k) for r, y, k in prof[::-1]]
verts, faces = [], []
for i in range(n):
    for j, (r, y, k) in enumerate(prof):
        # Blocks of rubber with gaps between, shifted from row to row and cut at an angle
        hollow = k and (i + (2 if k == 2 else 0) + (y < 0) * 2) % 5 < 2
        a = (i + (0.9 * (y / 0.06) if k == 2 else 0)) / n * math.tau
        r = r - (0.013 if hollow else 0)
        verts.append((r * math.cos(a), y, r * math.sin(a)))
c = len(prof)
faces = [(i * c + j, i * c + j + 1, (i + 1) % n * c + j + 1, (i + 1) % n * c + j) for i in range(n) for j in range(c - 1)]
mesh(verts, faces, rubber())
disc = [(0.219, 0.098), (0.222, 0.107), (0.218, 0.114), (0.211, 0.114), (0.206, 0.106), (0.202, 0.090), (0.196, 0.072), (0.188, 0.060), (0.178, 0.053), (0.166, 0.051), (0.150, 0.055), (0.134, 0.062), (0.120, 0.066), (0.100, 0.066), (0.088, 0.064), (0.0835, 0.068), (0.082, 0.086), (0.079, 0.100), (0.073, 0.106), (0.055, 0.109), (0.0, 0.110)]
q = len(disc)
mesh([(r * math.cos(i / 64 * math.tau), y, r * math.sin(i / 64 * math.tau)) for i in range(64) for r, y in disc], [(i * q + j, i * q + j + 1, (i + 1) % 64 * q + j + 1, (i + 1) % 64 * q + j) for i in range(64) for j in range(q - 1)], steel())
for i in range(8):
    # Holes for air, longer than wide, with a pressed edge
    a = i / 8 * math.tau
    e, t = Vector((math.cos(a), 0, math.sin(a))), Vector((-math.sin(a), 0, math.cos(a)))
    oval = [e * (0.160 + 0.0125 * math.sin(w)) + t * 0.022 * math.cos(w) for w in lerp(0, math.tau, 21)[:-1]]
    y = lambda p: Vector((0, float(np.interp(p.length, [d[0] for d in disc[::-1]], [d[1] for d in disc[::-1]])), 0))
    mesh([p + y(p) + Vector((0, 0.0012, 0)) for p in oval], [tuple(range(20))], seam())
    tube([p + y(p) + Vector((0, 0.0005, 0)) for p in oval], 0.0032, steel(), 6, closed=True)
for i in range(6):
    a = (i + 0.5) / 6 * math.tau
    p = Vector((0.108 * math.cos(a), 0.064, 0.108 * math.sin(a)))
    pole(p, p + Vector((0, 0.006, 0)), 0.0155, steel(), sides=16)
    pole(p + Vector((0, 0.005, 0)), p + Vector((0, 0.022, 0)), 0.0105, trim(), sides=6)
pole((0, 0.108, 0), (0, 0.1135, 0), 0.030, simple("hub", (86, 44, 32), (112, 60, 44), 0.8), sides=24)
pole((0.198, 0.085, 0.02), (0.186, 0.108, 0.02), 0.004, black(), sides=6)


# ---- Bakes every part where it is, so that the others shade it

s = bpy.context.scene
bpy.context.view_layer.update()
graph = bpy.context.evaluated_depsgraph_get()
done = {}
for name, all_ in parts.items():
    made = []
    for o in all_:
        d = bpy.data.meshes.new_from_object(o.evaluated_get(graph))
        d.transform(o.matrix_world)
        made.append(bpy.data.objects.new(name, d))
    done[name] = made
keep = {o for m in done.values() for o in m}
for o in list(bpy.data.objects):
    if o not in keep:
        bpy.data.objects.remove(o)
for name, made in done.items():
    bpy.ops.object.select_all(action="DESELECT")
    for o in made:
        s.collection.objects.link(o)
        o.select_set(True)
    o = bpy.context.view_layer.objects.active = made[0]
    if len(made) > 1:
        bpy.ops.object.join()
    bm = bmesh.new()
    bm.from_mesh(o.data)
    bmesh.ops.dissolve_degenerate(bm, dist=1e-5, edges=bm.edges)
    bmesh.ops.triangulate(bm, faces=bm.faces)
    bm.to_mesh(o.data)
    bm.free()
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.uv.smart_project(angle_limit=1.15, island_margin=0.004, area_weight=0.0)
    bpy.ops.object.mode_set(mode="OBJECT")
    done[name] = o
s.render.engine = "CYCLES"
s.cycles.samples = 32
s.cycles.use_denoising = False
s.world = bpy.data.worlds.new("w")
try:
    p = bpy.context.preferences.addons["cycles"].preferences
    p.compute_device_type = "OPTIX"
    p.get_devices()
    for d in p.devices:
        d.use = d.type == "OPTIX"
    s.cycles.device = "GPU"
except Exception as e:  # noqa: BLE001
    print("Without the graphics card:", e)
bpy.ops.mesh.primitive_plane_add(size=60)
floor = bpy.context.object
# Glass lets light in.
for name, o in done.items():
    away = name == "Wheel"
    for q in done.values():
        q.hide_render = q is not o and (away or q is done["Glass"])
    floor.hide_render = away
    bpy.ops.object.select_all(action="DESELECT")
    o.select_set(True)
    bpy.context.view_layer.objects.active = o
    got = {}
    for kind in ("DIFFUSE", "AO", "ROUGHNESS"):
        i = bpy.data.images.new(kind, SKIN, SKIN, float_buffer=True)
        i.colorspace_settings.name = "Non-Color" if kind == "ROUGHNESS" else i.colorspace_settings.name
        for m in o.data.materials:
            nn = m.node_tree.nodes
            t = nn.get("bake") or nn.new("ShaderNodeTexImage")
            t.name, t.image = "bake", i
            nn.active = t
        k = {"pass_filter": {"COLOR"}} if kind == "DIFFUSE" else {}
        bpy.ops.object.bake(type=kind, margin=6, **k)
        p = np.empty(SKIN * SKIN * 4, "f4")
        i.pixels.foreach_get(p)
        got[kind] = p.reshape(SKIN, SKIN, 4)[::-1, :, :3]
    d = o.data
    v = np.empty(len(d.vertices) * 3, "f4")
    d.vertices.foreach_get("co", v)
    t = np.empty(len(d.loops), "i4")
    d.loops.foreach_get("vertex_index", t)
    uv = np.empty(len(d.loops) * 2, "f4")
    d.uv_layers.active.data.foreach_get("uv", uv)
    np.savez(f"{OUT}/{name}.npz", v=v.reshape(-1, 3) - np.array(PIVOT[name], "f4"), t=t.reshape(-1, 3), uv=uv.reshape(-1, 3, 2), color=got["DIFFUSE"], shade=got["AO"], gloss=1 - got["ROUGHNESS"][..., 0], pivot=PIVOT[name])
    print("MADE", name, len(d.vertices), len(d.polygons))
