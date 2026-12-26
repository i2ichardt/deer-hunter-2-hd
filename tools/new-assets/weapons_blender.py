"""Builds the nine weapons and the hunter's hands as models, in Blender. `weapons.py` runs it.

    blender -b --factory-startup --python weapons_blender.py -- OUT [hands] [WEAPON ...]

Writes OUT/hands.bin and OUT/WEAPON.bin, which crates/dh2-preview/src/held.rs reads.
Metres; here the muzzle points to -Y, up is +Z, and the hunter's right is -X. The files are turned
half around: the muzzle to +Y and the right to +X."""

import math
import pathlib
import random
import struct
import sys

import bmesh
import bpy
import numpy as np
from mathutils import Euler, Matrix, Vector
from mathutils.bvhtree import BVHTree

OUT, *WANTED = sys.argv[sys.argv.index("--") + 1 :]
# `side=1500` makes pictures of the weapons from their side, so many pixels wide, instead.
SIDE = next((int(a[5:]) for a in WANTED if a.startswith("side=")), 0)
WANTED = [a for a in WANTED if not a.startswith("side=")]
OUT = pathlib.Path(OUT)
bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene

# In the order of `stuff` in shader.wgsl.
STUFF = ["blued", "black", "steel", "stainless", "brass", "iron", "walnut", "maple", "olive", "red", "white", "string", "lead", "horn", "hole", "fire", "glass", "glove", "sleeve", "rubber", "glow red", "glow green", "checkered", "knurled", "synthetic", "carbon", "yellow", "camo", "curly maple", "bone", "fruitwood"]
for n in STUFF:
    bpy.data.materials.new("W " + n)


def stuff(name):
    return bpy.data.materials["W " + name]


blued = lambda: stuff("blued")
black = lambda: stuff("black")
steel = lambda: stuff("steel")
brass = lambda: stuff("brass")
iron = lambda: stuff("iron")
walnut = lambda: stuff("walnut")
maple = lambda: stuff("maple")
olive = lambda: stuff("olive")
red = lambda: stuff("red")
white = lambda: stuff("white")
string = lambda: stuff("string")
lead = lambda: stuff("lead")
horn = lambda: stuff("horn")
hole = lambda: stuff("hole")
fire = lambda: stuff("fire")
bright = lambda: stuff("stainless")
glass = lambda: stuff("glass")
rubber = lambda: stuff("rubber")
checkered = lambda: stuff("checkered")
knurled = lambda: stuff("knurled")
synthetic = lambda: stuff("synthetic")
carbon = lambda: stuff("carbon")
yellow = lambda: stuff("yellow")


# ---- Shapes

def mesh(name, verts, faces, m, bevel=0.0, smooth=True):
    d = bpy.data.meshes.new(name)
    d.from_pydata([tuple(v) for v in verts], [], faces)
    b = bmesh.new()
    b.from_mesh(d)
    bmesh.ops.recalc_face_normals(b, faces=b.faces)
    if bevel:
        sharp = [e for e in b.edges if len(e.link_faces) == 2 and e.calc_face_angle(0) > 0.5]
        bmesh.ops.bevel(b, geom=sharp, offset=bevel, segments=3, profile=0.6, affect="EDGES")
    for f in b.faces:
        f.smooth = smooth
    for e in b.edges:
        e.smooth = len(e.link_faces) == 2 and e.calc_face_angle(0) < 0.6
    b.to_mesh(d)
    b.free()
    d.materials.append(m)
    return bpy.data.objects.new(name, d)


def rings(name, loops, m, closed=True, bevel=0.0):
    """A skin over loops that all have as many corners."""
    n = len(loops[0])
    verts = [v for l in loops for v in l]
    faces = [(i * n + j, i * n + (j + 1) % n, (i + 1) * n + (j + 1) % n, (i + 1) * n + j) for i in range(len(loops) - 1) for j in range(n)]
    if closed:
        faces += [tuple(range(n)), tuple(range(len(verts) - n, len(verts)))]
    return mesh(name, verts, faces, m, bevel)


def lathe(name, line, m, at=(0, 0), n=48, turn=0.0):
    """Turned around an axis along Y: (y, radius) from one end to the other, or back to the start for a ring."""
    a = [2 * math.pi * k / n + turn for k in range(n)]
    return rings(name, [[(at[0] + r * math.cos(t), y, at[1] + r * math.sin(t)) for t in a] for y, r in line], m, closed=line[0] != line[-1])


def pipe(name, y0, y1, outer, inner, m, at=(0, 0), n=48):
    return lathe(name, [(y0 + 0.02, inner), (y0, inner), (y0, outer), (y1, outer), (y1, inner), (y1 - 0.02, inner)], m, at, n)


def box(name, x, y, z, m, bevel=0.001):
    v = [(a, b, c) for a in x for b in y for c in z]
    return mesh(name, v, [(0, 1, 3, 2), (4, 6, 7, 5), (0, 4, 5, 1), (2, 3, 7, 6), (0, 2, 6, 4), (1, 5, 7, 3)], m, bevel)


def spline(points, steps):
    """A smooth line through points of any size."""
    p = [points[0], *points, points[-1]]
    out = []
    for i in range(1, len(p) - 2):
        for s in range(steps):
            t = s / steps
            out.append([0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t * t + (3 * b - a - 3 * c + d) * t**3) for a, b, c, d in zip(p[i - 1], p[i], p[i + 1], p[i + 2])])
    return out + [list(points[-1])]


def loft(name, sections, m, n=40, steps=8):
    """A stock: rounded sections (y, middle z, half width, half height, squareness) along Y."""
    loops = []
    for y, z, w, h, q in spline(sections, steps):
        e = 2 / q
        curve = lambda c: math.copysign(abs(c) ** e, c)
        loops.append([(w * curve(math.cos(2 * math.pi * k / n)), y, z + h * curve(math.sin(2 * math.pi * k / n))) for k in range(n)])
    return rings(name, loops, m)


def tube(name, points, r, m, n=16, steps=8, flat=1.0, side=(1, 0, 0)):
    """Along a smooth line; `r` is one radius or one for each point. `flat` thins it across `side`."""
    radii = r if isinstance(r, (list, tuple)) else [r] * len(points)
    line = spline([(*p, q) for p, q in zip(points, radii)], steps)
    side, loops = Vector(side), []
    for i, p in enumerate(line):
        way = Vector(line[min(i + 1, len(line) - 1)][:3]) - Vector(line[max(i - 1, 0)][:3])
        way.normalize()
        u = (side - way * side.dot(way))
        u = u.normalized() if u.length > 1e-4 else way.orthogonal().normalized()
        v = way.cross(u)
        loops.append([Vector(p[:3]) + p[3] * (u * math.cos(2 * math.pi * k / n) + v * flat * math.sin(2 * math.pi * k / n)) for k in range(n)])
    return rings(name, loops, m)


def straight(name, a, b, r, m, n=12):
    return tube(name, [a, b], r, m, n, 1)


def ball(name, at, r, m):
    return lathe(name, [(at[1] - r * math.cos(math.pi * k / 16), max(r * math.sin(math.pi * k / 16), 1e-5)) for k in range(17)], m, (at[0], at[2]), 24)


def moved(parts, by=(0, 0, 0), size=1.0, about=(0, 0, 0), turn=(0, 0, 0), look=None):
    m = Matrix.Translation(Vector(about) + Vector(by)) @ Euler([math.radians(a) for a in turn]).to_matrix().to_4x4() @ Matrix.Scale(size, 4) @ Matrix.Translation(-Vector(about))
    for o in parts:
        o.data.transform(m)
        if look:
            o.data.materials.clear()
            o.data.materials.append(look)
    return parts


def cartridge(at, length, r, up=False, bullet=True):
    y, x, z = at[1], at[0], at[2]
    out = [lathe("case", [(y, r * 0.98), (y - 0.0012, r * 1.05), (y - 0.002, r * 0.9), (y - 0.003, r), (y - length * 0.74, r * 0.95), (y - length * 0.80, r * 0.66)], brass(), (x, z), 24)]
    if bullet:
        out.append(lathe("bullet", [(y - length * 0.78, r * 0.62), (y - length * 0.88, r * 0.6), (y - length * 0.96, r * 0.36), (y - length, r * 0.08)], lead(), (x, z), 24))
    return out


def shell(at):
    x, y, z = at
    return [lathe("hull", [(y - 0.012, 0.0100), (y - 0.066, 0.0100), (y - 0.069, 0.0085)], red(), (x, z), 32), lathe("head", [(y, 0.0110), (y - 0.0015, 0.0112), (y - 0.002, 0.0102), (y - 0.014, 0.0103)], brass(), (x, z), 32)]



# ---- Files

def smooth_copy(o, most):
    """Fewer triangles for a mesh that has too many."""
    if len(o.data.polygons) <= most:
        return
    scene.collection.objects.link(o)
    d = o.modifiers.new("d", "DECIMATE")
    d.ratio = most / len(o.data.polygons)
    bpy.context.view_layer.update()
    o.data = bpy.data.meshes.new_from_object(o.evaluated_get(bpy.context.evaluated_depsgraph_get()))
    o.modifiers.clear()
    scene.collection.objects.unlink(o)


RAYS = []
for i in range(40):
    z = (i + 0.5) / 40
    r, a = math.sqrt(1 - z), i * 2.39996
    RAYS.append(Vector((r * math.cos(a), r * math.sin(a), math.sqrt(z))))


def open_sky(tree, at, n, reach=0.09):
    """How much of what is around a point isn't covered."""
    q = n.to_track_quat("Z", "Y")
    start, free = at + n * 0.0008, 0.0
    for r in RAYS:
        far = tree.ray_cast(start, q @ r, reach)[3]
        free += 1 if far is None else (far / reach) ** 0.7
    return free / len(RAYS)


def corners(o, tree, kind=None):
    """The corners of a mesh and its triangles, as the game wants them."""
    m = o.data
    m.calc_loop_triangles()
    uv = m.uv_layers.active
    index, out, faces, dark = {}, [], [], {}
    kinds = [STUFF.index(k.name[2:]) if k and k.name.startswith("W ") else 1 for k in m.materials] or [1]
    normals = m.corner_normals
    for t in m.loop_triangles:
        what = kinds[min(t.material_index, len(kinds) - 1)] if kind is None else kind
        for l in t.loops:
            v, n = m.loops[l].vertex_index, normals[l].vector
            w = uv.data[l].uv if uv else (0, 0)
            key = (v, round(n.x, 2), round(n.y, 2), round(n.z, 2), round(w[0], 4), round(w[1], 4), what)
            if key not in index:
                index[key] = len(out)
                if v not in dark:
                    dark[v] = open_sky(tree, m.vertices[v].co, m.vertices[v].normal) if tree else 1.0
                out.append((m.vertices[v].co.copy(), n.copy(), (w[0] % 1.0, w[1] % 1.0), dark[v], what))
            faces.append(index[key])
    return out, faces


def pack(corner, rest=None):
    p, n, uv, dark, what = corner
    r = p if rest is None else rest
    byte = lambda f: max(-127, min(127, round(f * 127)))
    short = lambda f: max(-32767, min(32767, round(f * 32767)))
    return struct.pack("<3f4b2H4h", -p.x, -p.y, p.z, byte(-n.x), byte(-n.y), byte(n.z), byte(dark), round(uv[0] * 65535), round((1 - uv[1]) * 65535), short(-r.x), short(-r.y), short(r.z), what)


def text(s):
    return struct.pack("<I", len(s)) + s.encode()


def save(name, w):
    every = bmesh.new()
    for g, parts in w.items():
        for o in parts:
            smooth_copy(o, 16000)
            if g not in w.loose:
                every.from_mesh(o.data)
    tree = BVHTree.FromBMesh(every)
    data, total = [b"HELD", struct.pack("<II", 1, len(w))], 0
    for g, parts in w.items():
        verts, faces = [], []
        for o in parts:
            v, f = corners(o, None if g in w.loose else tree)
            faces += [i + len(verts) for i in f]
            verts += v
        total += len(faces) // 3
        data += [text(g), struct.pack("<II", len(verts), len(faces)), *(pack(v) for v in verts), np.array(faces, "<u4").tobytes()]
    (OUT / f"{name}.bin").write_bytes(b"".join(data))
    print("##", name, len(w), "parts", total, "triangles", sum(map(len, data)) // 1024, "KB")


def flat_list(parts):
    return [o for p in parts for o in (flat_list(p) if isinstance(p, (list, tuple)) else [p])]


class Weapon(dict):
    """Groups of parts that move together. Loose ones aren't always there, like cartridges."""

    def __init__(self):
        super().__init__()
        self.loose = set()

    def add(self, group, *parts, loose=False):
        self.setdefault(group, []).extend(flat_list(parts))
        if loose:
            self.loose.add(group)


exec((pathlib.Path(__file__).parent / "weapons_models.py").read_text(encoding="utf8"))

exec((pathlib.Path(__file__).parent / "weapons_hands.py").read_text(encoding="utf8"))

exec((pathlib.Path(__file__).parent / "weapons_side.py").read_text(encoding="utf8"))

OUT.mkdir(parents=True, exist_ok=True)
if not SIDE and (not WANTED or "hands" in WANTED):
    hands()
for name, make in WEAPONS.items():
    if not WANTED or name in WANTED:
        w = make()
        if SIDE:
            side_view(name, w, SIDE)
        else:
            save(name, w)
