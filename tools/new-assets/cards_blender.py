"""Renders boughs, twigs, sprays of leaves and tufts of grass from real geometry, in Blender.

    blender -b --factory-startup --python cards_blender.py -- OUT [SHEET ...]

Every sheet is 2 x 2 cards. A bough comes in at the middle of the lower edge of its card. The light
comes evenly from all around, so that the pictures hold only colour and the shade within."""

import math
import sys

import bpy
import numpy as np

OUT, *WANTED = sys.argv[sys.argv.index("--") + 1 :]
SIDE = 1024
rng = np.random.default_rng(1)


class Soup:
    """Corners and faces of thousands of small things, by material."""

    def __init__(self):
        self.v, self.f, self.c, self.n = [], [], [], 0

    def add(self, v, f, c):
        """`v`: things x corners x 3; `f`: faces of one thing; `c`: a colour for each thing."""
        v = np.asarray(v, float)
        k, m = v.shape[:2]
        f = np.asarray(f)
        self.v.append(v.reshape(-1, 3))
        self.f.append((f[None] + (self.n + np.arange(k) * m)[:, None, None]).reshape(-1, f.shape[1]))
        self.c.append(np.repeat(np.broadcast_to(c, (k, 3)), len(f), 0))
        self.n += k * m

    def make(self, name, smooth=False, rough=0.9):
        if not self.v:
            return
        v = np.concatenate(self.v)
        quads = [f if f.shape[1] == 4 else np.column_stack([f, f[:, 2]]) for f in self.f]
        f, c = np.concatenate(quads), np.concatenate(self.c)
        tri = f[:, 2] == f[:, 3]
        size = np.where(tri, 3, 4)
        d = bpy.data.meshes.new(name)
        d.vertices.add(len(v))
        d.vertices.foreach_set("co", v.astype("f4").ravel())
        loops = np.concatenate([row[:n] for row, n in zip(f, size)]) if tri.any() else f.ravel()
        d.loops.add(len(loops))
        d.loops.foreach_set("vertex_index", loops.astype("i4"))
        d.polygons.add(len(f))
        d.polygons.foreach_set("loop_start", (np.cumsum(size) - size).astype("i4"))
        d.polygons.foreach_set("use_smooth", np.full(len(f), smooth))
        a = d.color_attributes.new("c", "FLOAT_COLOR", "CORNER")
        a.data.foreach_set("color", np.column_stack([np.repeat(c, size, 0), np.ones(len(loops))]).astype("f4").ravel())
        d.update(calc_edges=True)
        o = bpy.data.objects.new(name, d)
        bpy.context.scene.collection.objects.link(o)
        m = bpy.data.materials.new(name)
        m.use_nodes = True
        n = m.node_tree.nodes
        col = n.new("ShaderNodeVertexColor")
        col.layer_name = "c"
        m.node_tree.links.new(col.outputs[0], n["Principled BSDF"].inputs["Base Color"])
        n["Principled BSDF"].inputs["Roughness"].default_value = rough
        n["Principled BSDF"].inputs["Specular IOR Level"].default_value = 0.0
        d.materials.append(m)
        return o


def lin(c):
    return (np.asarray(c, float) / 255) ** 2.2


def unit(v):
    return v / np.maximum(np.linalg.norm(v, axis=-1, keepdims=True), 1e-9)


def frames(d):
    """Two directions across each direction."""
    a = np.where(np.abs(d[..., 2:]) < 0.9, [0.0, 0.0, 1.0], [1.0, 0.0, 0.0])
    x = unit(np.cross(d, a))
    return x, np.cross(d, x)


def tubes(soup, a, b, ra, rb, c, sides=6):
    a, b = np.asarray(a, float), np.asarray(b, float)
    x, y = frames(unit(b - a))
    w = np.arange(sides) / sides * math.tau
    ring = x[:, None] * np.cos(w)[:, None] + y[:, None] * np.sin(w)[:, None]
    v = np.concatenate([a[:, None] + ring * np.reshape(ra, (-1, 1, 1)), b[:, None] + ring * np.reshape(rb, (-1, 1, 1))], 1)
    soup.add(v, [(i, (i + 1) % sides, sides + (i + 1) % sides, sides + i) for i in range(sides)], c)


def needles(soup, at, d, long, wide, c):
    x, y = frames(d)
    t = rng.uniform(0, math.tau, (len(at), 1))
    s = (x * np.cos(t) + y * np.sin(t)) * np.reshape(wide, (-1, 1))
    tip = at + d * np.reshape(long, (-1, 1))
    mid = at + d * np.reshape(long, (-1, 1)) * 0.6
    v = np.stack([at - s * 0.6, at + s * 0.6, mid + s, tip, mid - s], 1)
    soup.add(v, [(0, 1, 2, 2), (0, 2, 4, 4), (4, 2, 3, 3)], c)


def shades(base, count, spread=0.22, hue=0.08):
    c = lin(base)[None] * np.exp(rng.normal(0, spread, (count, 1)))
    return np.clip(c * np.exp(rng.normal(0, hue, (count, 3))), 0, 1)


class Twigs:
    """Pieces of twigs: from, to, thickness."""

    def __init__(self):
        self.a, self.b, self.r, self.order = [], [], [], []

    def run(self, start, direction, long, r, order, droop=0.0, bend=0.05, pieces=8):
        p, d = np.array(start, float), unit(np.array(direction, float))
        points = [p.copy()]
        for i in range(pieces):
            q = p + d * long / pieces
            self.a.append(p.copy())
            self.b.append(q.copy())
            self.r.append(r * (1 - 0.8 * i / pieces))
            self.order.append(order)
            p = q
            d = unit(d + rng.normal(0, bend, 3) * [1, 1, 0.6] + [0, 0, -droop / pieces])
            points.append(p.copy())
        return np.array(points)

    def arrays(self):
        return np.array(self.a), np.array(self.b), np.array(self.r), np.array(self.order)


def along(points, t):
    i = t * (len(points) - 1)
    k = min(int(i), len(points) - 2)
    return points[k] + (points[k + 1] - points[k]) * (i - k), unit(points[k + 1] - points[k])


def turned(d, a):
    c, s = math.cos(a), math.sin(a)
    return np.array([d[0] * c - d[1] * s, d[0] * s + d[1] * c, d[2]])


def bough(wide=0.46, long=0.95, step=0.027, angle=0.95, hang=0.12):
    """A flat conifer bough, seen from above. x is across, y along it, z up."""
    t = Twigs()
    main = t.run((0, 0.0, 0), (0, 1, 0), long, 0.0085, 0, hang, 0.03, 14)
    y, side = 0.05, 1
    while y < 0.97:
        at, d = along(main, y)
        l = wide * (1 - y) ** 0.72 * min(0.45 + y * 3.2, 1.0) * rng.uniform(0.72, 1.12) + 0.035
        q = t.run(at, turned(d, -side * angle * rng.uniform(0.85, 1.1)) + [0, 0, rng.uniform(-0.12, 0.2)], l, 0.0042, 1, hang * 1.6, 0.05)
        z, s = 0.2, 1
        while z < 0.95 and l > 0.08:
            at2, d2 = along(q, z)
            m = l * 0.42 * (1 - z) ** 0.7 * rng.uniform(0.6, 1.15) + 0.02
            t.run(at2, turned(d2, -s * rng.uniform(0.6, 0.95)) + [0, 0, rng.uniform(-0.25, 0.2)], m, 0.0026, 2, hang * 2, 0.06, 5)
            z += 0.032 / l * rng.uniform(0.7, 1.2)
            s = -s
        y += step * rng.uniform(0.6, 1.15)
        side = -side
    return t


def with_needles(soup, wood, t, green, bark, per=900, long=0.036, lean=0.8, frost=0.0, thick=0.0016):
    a, b, r, order = t.arrays()
    tubes(wood, a, b, r, r * 0.9, shades(bark, len(a), 0.15))
    size = np.linalg.norm(b - a, axis=1)
    n = np.maximum((size * per * np.where(order == 0, 0.6, 1)).astype(int), 1)
    i = np.repeat(np.arange(len(a)), n)
    u = rng.uniform(0, 1, (len(i), 1))
    at = a[i] + (b[i] - a[i]) * u
    d = unit(b[i] - a[i])
    x, y = frames(d)
    w = rng.uniform(0, math.tau, (len(i), 1))
    out = x * np.cos(w) + y * np.sin(w)
    k = rng.normal(lean, 0.12, (len(i), 1))
    dirs = unit(d * np.cos(k) + out * np.sin(k) + [0, 0, 0.12])
    # New growth at the ends is lighter.
    c = shades(green, len(i), 0.25) * np.where(order[i] == 2, 1.12, 0.9)[:, None]
    if frost:
        # Dusted with snow, more so near the pads.
        c = c + (lin([206, 214, 224]) - c) * (rng.random(len(i)) < frost)[:, None] * rng.uniform(0.3, 0.9, (len(i), 1))
    needles(soup, at, dirs, long * rng.uniform(0.7, 1.15, len(i)), np.full(len(i), thick), c)


def blur(a, times):
    for _ in range(times):
        p = np.pad(a, 1, mode="edge")
        a = (p[1:-1, 1:-1] * 2 + p[:-2, 1:-1] + p[2:, 1:-1] + p[1:-1, :-2] + p[1:-1, 2:]) / 6
    return a


def smooth_noise(n, cells):
    g = rng.random((cells + 3, cells + 3))
    t = np.linspace(0, cells, n)
    i = t.astype(int)
    f = t - i
    f = f * f * (3 - 2 * f)
    row = g[:, i] * (1 - f) + g[:, i + 1] * f
    return row[i] * (1 - f[:, None]) + row[i + 1] * f[:, None]


def snow_on(t, amount=0.5, n=640, narrow=1.0):
    """Pads of snow on a bough: it lies along the side twigs, and closes the gaps between them."""
    a, b, r, order = t.arrays()
    p = np.concatenate([a + (b - a) * k for k in (0, 0.33, 0.66)])
    high = np.full((n, n), -1.0)
    ix = np.clip(((p[:, 0] + 0.5) * n).astype(int), 0, n - 1)
    iy = np.clip((p[:, 1] * n).astype(int), 0, n - 1)
    np.maximum.at(high, (iy, ix), p[:, 2])
    known = (high > -1).astype(float)
    level = blur(np.where(high > -1, high, 0), 60) / np.maximum(blur(known, 60), 1e-6)
    y, x = np.mgrid[0:n, 0:n]
    x, y = (x + 0.5) / n - 0.5, (y + 0.5) / n
    # How much each side twig carries changes slowly along the bough.
    patch = 0.55 * smooth_noise(n, 5) + 0.45 * smooth_noise(n, 13)
    thick = np.zeros((n, n))
    pieces = 8
    side = np.flatnonzero(order == 1).reshape(-1, pieces)
    for q in side:
        load = rng.uniform(0.55, 1.15)
        for i in range(pieces - rng.integers(1, 3)):
            s, e = a[q[i]], b[q[i]]
            w = 0.029 * (1 - 0.6 * i / pieces) * load * narrow
            d = e[:2] - s[:2]
            u = np.clip(((x - s[0]) * d[0] + (y - s[1]) * d[1]) / max(d @ d, 1e-9), 0, 1)
            far = np.hypot(x - s[0] - d[0] * u, y - s[1] - d[1] * u) / w
            thick = np.maximum(thick, np.clip(1.25 - far, 0, 1))
    thick = blur(thick, 30) * 1.5
    ragged = 0.6 * smooth_noise(n, 46) + 0.4 * smooth_noise(n, 110)
    thick = blur(np.clip(thick + (patch - 0.65 + amount * 0.45) * 3.4 - 0.62 + (ragged - 0.5) * 1.5, 0, 1) * np.clip(thick * 3 - 0.5, 0, 1), 4)
    solid = thick > 0.10
    z = level + 0.002 + 0.042 * np.sqrt(np.clip(thick - 0.10, 0, 1)) + 0.012 * (smooth_noise(n, 40) - 0.5) * thick
    v = np.stack([x, y, z], -1).reshape(-1, 3)
    q = solid[:-1, :-1] & solid[1:, :-1] & solid[:-1, 1:] & solid[1:, 1:]
    i = np.flatnonzero(q.ravel())
    i = i // (n - 1) * n + i % (n - 1)
    s = Soup()
    s.v, s.f, s.c, s.n = [v], [np.column_stack([i, i + 1, i + n + 1, i + n])], [np.tile(lin([232, 237, 244]), (len(i), 1))], len(v)
    return s.make("snow", smooth=True)


def conifers(snow):
    """The same boughs with and without snow, so that they can be seen from above and from below."""

    def one(k):
        soup, wood = Soup(), Soup()
        kind = [dict(), dict(wide=0.40, step=0.025, angle=0.85), dict(wide=0.30, step=0.03, angle=0.75, hang=0.05), dict(wide=0.48, step=0.036, angle=1.05, hang=0.2)][k]
        t = bough(**kind)
        with_needles(soup, wood, t, [58, 80, 50], [84, 66, 52], frost=0.30 if snow else 0.0)
        soup.make("needles")
        wood.make("wood")
        if snow:
            snow_on(t, [0.58, 0.51, 0.42, 0.46][k], narrow=0.85)

    return one


def sprigs(snow):
    """Side twigs of a conifer bough, for trees close by. Each fills only the middle of its card."""

    def one(k):
        soup, wood = Soup(), Soup()
        kind = [dict(wide=0.20, angle=0.80), dict(wide=0.24, angle=0.9, hang=0.16), dict(wide=0.15, angle=0.7), dict(wide=0.21, step=0.050, angle=0.95, hang=0.2)][k]
        t = bough(**{"step": 0.040, **kind})
        t.r = [r * 1.2 for r in t.r]
        with_needles(soup, wood, t, [58, 80, 50], [84, 66, 52], per=900, long=0.040, frost=0.26 if snow else 0.0, thick=0.0021)
        soup.make("needles")
        wood.make("wood")
        if snow:
            snow_on(t, [0.24, 0.12, 0.30, 0.04][k], narrow=0.62)

    return one


def pine(k):
    """Long needles in bundles at the ends of the twigs."""
    soup, wood = Soup(), Soup()
    t = Twigs()
    main = t.run((0, 0, 0), (0, 1, 0), 0.72, 0.011, 0, 0.05, 0.06, 10)
    ends = [(main[-1], unit(main[-1] - main[-2]))]
    side = 1
    for y in np.linspace(0.16, 0.96, 17 + k):
        at, d = along(main, y)
        l = 0.32 * (1 - y) ** 0.5 * rng.uniform(0.7, 1.1) + 0.05
        q = t.run(at, turned(d, -side * rng.uniform(0.55, 0.95)) + [0, 0, rng.uniform(-0.2, 0.3)], l, 0.006, 1, -0.05, 0.08, 6)
        ends.append((q[-1], unit(q[-1] - q[-2])))
        if l > 0.12:
            for z in (0.3, 0.55, 0.78):
                at2, d2 = along(q, z)
                q2 = t.run(at2, turned(d2, rng.choice([-1, 1]) * rng.uniform(0.5, 0.9)) + [0, 0, rng.uniform(-0.2, 0.3)], l * 0.35, 0.004, 2, 0, 0.08, 4)
                ends.append((q2[-1], unit(q2[-1] - q2[-2])))
        side = -side
    a, b, r, order = t.arrays()
    tubes(wood, a, b, r, r * 0.92, shades([110, 84, 64], len(a), 0.15))
    for at, d in ends:
        n = 240
        back = rng.uniform(0, 0.13, (n, 1)) ** 1.2
        lean = rng.uniform(0.15, 1.35, (n, 1))
        x, y = frames(np.broadcast_to(d, (n, 3)))
        w = rng.uniform(0, math.tau, (n, 1))
        dirs = unit(d * np.cos(lean) + (x * np.cos(w) + y * np.sin(w)) * np.sin(lean) + [0, 0, 0.1])
        needles(soup, at - d * back, dirs, rng.uniform(0.085, 0.135, n), np.full(n, 0.0017), shades([84, 108, 56], n, 0.25))
    soup.make("needles")
    wood.make("wood")


def branching(t, at, d, long, r, depth, spread=0.55, up=0.12, flat=0.35):
    q = t.run(at, d, long, r, depth, 0, 0.10, 6)
    if depth == 0:
        return
    count = rng.integers(4, 7)
    for i in range(count):
        u = 0.25 + 0.75 * (i + rng.uniform(0.2, 1)) / count
        p, e = along(q, min(u, 1.0))
        s = (-1 if i % 2 else 1) * rng.uniform(0.6, 1.3) * spread
        e = turned(e, s) + [0, up, rng.normal(0, flat)]
        branching(t, p, unit(e), long * rng.uniform(0.45, 0.72) * (1.15 - u * 0.4), r * 0.55, depth - 1, spread, up, flat)


def twigs(frost):
    """Seen from the side: up is up. With frost, white lies along the upper side of each twig."""

    def one(k):
        wood, white = Soup(), Soup()
        t = Twigs()
        if k < 2:
            branching(t, (0, 0, 0), (rng.uniform(-0.05, 0.05), 1, 0), 0.56, 0.0070, 3, 0.55, 0.14)
        else:
            # Stems of a shrub, from one place on the ground.
            for i in range(7):
                a = (i - 3) * 0.23 + rng.uniform(-0.1, 0.1)
                branching(t, (a * 0.05, 0, rng.uniform(-0.02, 0.02)), (math.sin(a), math.cos(a), rng.normal(0, 0.2)), 0.40 * rng.uniform(0.8, 1.1), 0.0056, 3, 0.5)
        a, b, r, order = t.arrays()
        r = np.maximum(r, 0.0014)
        tubes(wood, a, b, r, r * 0.95, shades([112, 104, 100] if k < 2 else [84, 74, 68], len(a), 0.2))
        wood.make("wood")
        if frost:
            keep = rng.random(len(a)) < 0.78
            a, b, r = a[keep], b[keep], r[keep]
            level = 1 - np.abs(unit(b - a)[:, 1]) * 0.45
            w = (r * 0.6 + 0.0018) * level
            up = np.array([0, 1, 0.3]) * (r * 0.8 + 0.0006)[:, None]
            tubes(white, a + up, b + up, w, w, lin([232, 237, 244]))
            # Crystals
            i = rng.integers(0, len(a), len(a) * 3)
            at = a[i] + (b[i] - a[i]) * rng.uniform(0, 1, (len(i), 1))
            d = unit(rng.normal(0, 1, (len(i), 3)) + [0, 0.8, 0])
            needles(white, at, d, rng.uniform(0.004, 0.011, len(i)), np.full(len(i), 0.0013), lin([236, 240, 246]))
            white.make("frost", smooth=True)

    return one


def leaf_outline(kind):
    if kind == "maple":
        right = [(0.0, 0.0), (0.10, 0.03), (0.30, -0.06), (0.27, 0.08), (0.44, 0.10), (0.36, 0.20), (0.56, 0.36), (0.42, 0.38), (0.44, 0.50), (0.26, 0.44), (0.14, 0.40), (0.20, 0.62), (0.26, 0.72), (0.14, 0.74), (0.10, 0.88)]
        tip = (0.0, 1.05)
    elif kind == "oak":
        right = [(0.0, 0.0), (0.05, 0.10), (0.15, 0.16), (0.17, 0.24), (0.09, 0.30), (0.12, 0.36), (0.25, 0.42), (0.27, 0.52), (0.14, 0.56), (0.15, 0.62), (0.26, 0.70), (0.24, 0.80), (0.12, 0.82), (0.11, 0.92)]
        tip = (0.0, 1.0)
    else:
        right = [(0.0, 0.0), (0.10, 0.06), (0.21, 0.20), (0.26, 0.36), (0.24, 0.52), (0.17, 0.70), (0.08, 0.87)]
        tip = (0.0, 1.0)
    return np.array(right + [tip])


def foliage(kind, size):
    def one(k):
        wood, soup = Soup(), Soup()
        t = Twigs()
        branching(t, (0, 0, 0), (0, 1, 0), 0.40, 0.007, 3, 0.75, 0.05, 0.3)
        a, b, r, order = t.arrays()
        tubes(wood, a, b, r, r * 0.95, shades([92, 74, 58], len(a), 0.15))
        wood.make("wood")
        ends = np.flatnonzero(order <= 1)
        ends = ends[rng.random(len(ends)) < min(1.0, 330 / len(ends))]
        half = leaf_outline(kind)
        n = len(half)
        for i in ends:
            p, d = b[i], unit(b[i] - a[i])
            # They hang out from the twig, and face up.
            d = unit(d + rng.normal(0, 0.55, 3) * [1, 1, 0.5] + [0, 0, -0.15])
            up = unit(np.array([0, 0, 1.0]) + rng.normal(0, 0.38, 3))
            x = unit(np.cross(d, up))
            up = np.cross(x, d)
            s = size * rng.uniform(0.7, 1.15)
            stalk = p + d * s * 0.18
            fold, curl = rng.uniform(0.05, 0.4), rng.uniform(-0.35, 0.15)
            c = lin([206, 206, 206]) * math.exp(rng.normal(0, 0.14)) * np.exp(rng.normal(0, 0.05, 3) + rng.normal(0, 0.16) * np.array([0.35, 0.1, -0.3]))
            for side in (-1, 1):
                q = half * [side, 1]
                v = stalk + s * (q[:, :1] * x + q[:, 1:] * d + (np.abs(q[:, :1]) * fold + q[:, 1:] ** 2 * curl) * up)
                mid = stalk + s * (half[:, 1:] * d + half[:, 1:] ** 2 * curl * up)
                f = [(j, j + 1, n + j + 1, n + j) for j in range(n - 1)]
                soup.add(np.concatenate([v, mid])[None], f, np.clip(c * (1.06 if side > 0 else 0.92), 0, 1))
            tubes(soup, [p, stalk], [stalk, stalk + d * s * 0.9], [0.0012, 0.0012], [0.0012, 0.0008], np.clip(c * 0.72, 0, 1), 4)
        soup.make("leaves")

    return one


def tuft(dry):
    """Grass from the side. Cards 2 and 3 are lower and wider."""

    def one(k):
        soup = Soup()
        n = [420, 330, 520, 420][k]
        tall = [0.9, 0.95, 0.55, 0.42][k]
        wide = [0.08, 0.05, 0.15, 0.17][k]
        lean = [0.42, 0.34, 0.5, 0.7][k]
        x = rng.normal(0, wide, n)
        base = np.column_stack([np.clip(x, -0.34, 0.34), np.zeros(n), rng.normal(0, 0.06, n)])
        d = np.column_stack([rng.normal(0, lean, n) + x * 0.8, np.ones(n), rng.normal(0, 0.4, n)])
        d = unit(d)
        long = tall * rng.beta(3.2, 1.8, n)
        w = rng.uniform(0.0016, 0.0036, n)
        bend = np.column_stack([rng.normal(0, 0.5, n) + d[:, 0] * 1.1, -np.abs(rng.normal(0.45, 0.35, n)), rng.normal(0, 0.3, n)])
        c = shades([192, 176, 144] if dry else [104, 124, 58], n, 0.22, 0.07)
        steps = 7
        t = np.linspace(0, 1, steps)[None, :, None]
        p = base[:, None] + long[:, None, None] * (d[:, None] * t + bend[:, None] * t**2.2 * 0.45)
        # A blade that would leave the card is shorter: a cut one shows the edge of the card.
        room = (0.48 - np.abs(base[:, 0])) / np.maximum(np.abs(p[..., 0]).max(1) - np.abs(base[:, 0]), 1e-6)
        fits = np.clip(room, 0, 1)
        long = long * fits
        p = base[:, None] + (p - base[:, None]) * fits[:, None, None]
        side = unit(np.cross(d, np.column_stack([rng.normal(0, 0.6, n), np.zeros(n), np.ones(n)])))[:, None]
        width = w[:, None, None] * (1 - t**2.5 * 0.92)
        v = np.concatenate([p - side * width, p + side * width], 1)
        soup.add(v, [(j, j + 1, steps + j + 1, steps + j) for j in range(steps - 1)], c)
        # Heads of seeds on the longest ones.
        if k < 2:
            for i in np.argsort(-long)[:46]:
                m = 34
                u = rng.uniform(0.72, 1.0, m)[:, None]
                at = base[i] + long[i] * (d[i] * u + bend[i] * u**2.2 * 0.45)
                e = unit(d[i] + bend[i] * 0.9 + rng.normal(0, 0.35, (m, 3)))
                e[:, 0] *= np.abs(at[:, 0]) < 0.46
                needles(soup, at, e, rng.uniform(0.012, 0.03, m), np.full(m, 0.0026), shades([172, 150, 118] if dry else [138, 132, 80], m, 0.15))
        soup.make("grass")

    return one


SHEETS = {
    "spruce": (conifers(False), 11),
    "spruce_snow": (conifers(True), 11),
    "pine": (pine, 12),
    "spruce_near": (sprigs(False), 19),
    "spruce_snow_near": (sprigs(True), 19),
    "twigs": (twigs(False), 13),
    "twigs_frost": (twigs(True), 13),
    "maple": (foliage("maple", 0.135), 14),
    "oak": (foliage("oak", 0.15), 15),
    "oval": (foliage("oval", 0.105), 16),
    "grass_dry": (tuft(True), 17),
    "grass_green": (tuft(False), 18),
}


def graphics_card(scene):
    try:
        p = bpy.context.preferences.addons["cycles"].preferences
        p.compute_device_type = "OPTIX"
        p.get_devices()
        for d in p.devices:
            d.use = d.type == "OPTIX"
        scene.cycles.device = "GPU"
    except Exception as e:  # noqa: BLE001
        print("Without the graphics card:", e)


def render(name):
    global rng
    draw, seed = SHEETS[name]
    whole = np.zeros((SIDE * 2, SIDE * 2, 4), "f4")
    for k in range(4):
        bpy.ops.wm.read_factory_settings(use_empty=True)
        rng = np.random.default_rng(seed * 100 + k)
        draw(k)
        s = bpy.context.scene
        s.render.engine = "CYCLES"
        graphics_card(s)
        s.cycles.samples = 96
        s.cycles.use_denoising = False
        s.cycles.max_bounces = 3
        s.cycles.filter_width = 1.0
        s.render.film_transparent = True
        s.render.resolution_x = s.render.resolution_y = SIDE
        s.view_settings.view_transform = "Raw"
        s.world = bpy.data.worlds.new("w")
        s.world.use_nodes = True
        s.world.node_tree.nodes["Background"].inputs[0].default_value = (1, 1, 1, 1)
        c = bpy.data.cameras.new("c")
        c.type, c.ortho_scale = "ORTHO", 1.0
        o = bpy.data.objects.new("c", c)
        o.location = (0, 0.5, 5)
        s.collection.objects.link(o)
        s.camera = o
        s.render.image_settings.file_format = "OPEN_EXR"
        s.render.image_settings.color_depth = "32"
        s.render.filepath = f"{OUT}/{name}{k}.exr"
        bpy.ops.render.render(write_still=True)
        i = bpy.data.images.load(s.render.filepath)
        i.colorspace_settings.name = "Non-Color"
        p = np.empty(SIDE * SIDE * 4, "f4")
        i.pixels.foreach_get(p)
        whole[(k // 2) * SIDE : (k // 2 + 1) * SIDE, (k % 2) * SIDE : (k % 2 + 1) * SIDE] = p.reshape(SIDE, SIDE, 4)[::-1]
    np.save(f"{OUT}/{name}.npy", whole.astype("f2"))
    print("MADE", name)


for name in WANTED or SHEETS:
    render(name)
