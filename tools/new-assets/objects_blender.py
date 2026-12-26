"""Builds the objects of the hunting areas in Blender, in feet, and bakes their skins.

    blender -b --factory-startup --python objects_blender.py -- OUT [NAME ...]

Writes NAME.npz (corners, triangles, picture positions) and NAME.png for `objects.py`."""

import math
import random
import sys

import bmesh
import bpy
import numpy as np
from mathutils import Matrix, Vector, noise

OUT, *WANTED = sys.argv[sys.argv.index("--") + 1 :]
SKIN = 1024
parts = []


# ---- Materials: two colours mixed by noise that is stretched along the grain

INDOORS = False


def material(name, dark, light, scale=(3, 3, 3), contrast=1.0, bands=None, speck=0.0, moss=0.0):
    m = bpy.data.materials.get(name)
    if m:
        return m
    if INDOORS:
        # Skins are blurred up close, where `fine.py` draws the grain.
        contrast, speck = contrast * 0.42, speck * 0.6
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    t = m.node_tree
    n, link = t.nodes, t.links.new
    bsdf = n["Principled BSDF"]
    where = n.new("ShaderNodeNewGeometry")
    tint = n.new("ShaderNodeVertexColor")
    tint.layer_name = "tint"
    stretch = n.new("ShaderNodeMapping")
    stretch.inputs["Scale"].default_value = scale
    # Every part has its own piece of the pattern.
    shift = n.new("ShaderNodeVectorMath")
    shift.operation = "SCALE"
    shift.inputs["Scale"].default_value = 37.0
    link(tint.outputs["Color"], shift.inputs[0])
    add = n.new("ShaderNodeVectorMath")
    link(where.outputs["Position"], stretch.inputs["Vector"])
    link(stretch.outputs[0], add.inputs[0])
    link(shift.outputs[0], add.inputs[1])
    noise = n.new("ShaderNodeTexNoise")
    noise.inputs["Scale"].default_value = 1.0
    noise.inputs["Detail"].default_value = 8.0
    noise.inputs["Roughness"].default_value = 0.65
    link(add.outputs[0], noise.inputs["Vector"])
    ramp = n.new("ShaderNodeValToRGB")
    e = 0.22 / contrast
    ramp.color_ramp.elements[0].position, ramp.color_ramp.elements[1].position = 0.5 - e, 0.5 + e
    ramp.color_ramp.elements[0].color = (*[(c / 255) ** 2.2 for c in dark], 1)
    ramp.color_ramp.elements[1].color = (*[(c / 255) ** 2.2 for c in light], 1)
    link(noise.outputs["Fac"], ramp.inputs[0])
    last = ramp.outputs[0]

    def times(value, low, high):
        nonlocal last
        r = n.new("ShaderNodeMapRange")
        r.inputs["To Min"].default_value, r.inputs["To Max"].default_value = low, high
        link(value, r.inputs["Value"])
        x = n.new("ShaderNodeMix")
        x.data_type, x.blend_type = "RGBA", "MULTIPLY"
        x.inputs[0].default_value = 1.0
        link(last, x.inputs[6])
        link(r.outputs[0], x.inputs[7])
        last = x.outputs[2]

    if bands:
        # Boards or rows of shingles: a dark gap, and each row a little different.
        axis, width = bands
        split = n.new("ShaderNodeSeparateXYZ")
        link(where.outputs["Position"], split.inputs[0])
        d = n.new("ShaderNodeMath")
        d.operation = "DIVIDE"
        d.inputs[1].default_value = width
        link(split.outputs[axis], d.inputs[0])
        f = n.new("ShaderNodeMath")
        f.operation = "FRACT"
        link(d.outputs[0], f.inputs[0])
        gap = n.new("ShaderNodeValToRGB")
        c = gap.color_ramp.elements
        c[0].position, c[1].position = 0.03, 0.10
        link(f.outputs[0], gap.inputs[0])
        times(gap.outputs[0], 0.3, 1.0)
        fl = n.new("ShaderNodeMath")
        fl.operation = "FLOOR"
        link(d.outputs[0], fl.inputs[0])
        w = n.new("ShaderNodeTexWhiteNoise")
        w.noise_dimensions = "1D"
        link(fl.outputs[0], w.inputs["W"])
        times(w.outputs["Value"], 0.72, 1.12)
    if speck:
        dirt = n.new("ShaderNodeTexNoise")
        dirt.inputs["Scale"].default_value = 1.3
        dirt.inputs["Detail"].default_value = 10.0
        link(where.outputs["Position"], dirt.inputs["Vector"])
        times(dirt.outputs["Fac"], 1 + speck, 1 - speck)
    bw = n.new("ShaderNodeRGBToBW")
    link(tint.outputs["Color"], bw.inputs[0])
    times(bw.outputs[0], 0.74, 1.22)
    if INDOORS and name.startswith("logs"):
        # Darker toward the next log above and below, so that they look round in soft light.
        turned = n.new("ShaderNodeSeparateXYZ")
        link(where.outputs["Normal"], turned.inputs[0])
        away = n.new("ShaderNodeMath")
        away.operation = "ABSOLUTE"
        link(turned.outputs[2], away.inputs[0])
        away2 = n.new("ShaderNodeMath")
        away2.operation = "POWER"
        away2.inputs[1].default_value = 1.8
        link(away.outputs[0], away2.inputs[0])
        times(away2.outputs[0], 1.45, 0.05)
    if moss:
        # On what looks up, in patches.
        split = n.new("ShaderNodeSeparateXYZ")
        link(where.outputs["Normal"], split.inputs[0])
        patch = n.new("ShaderNodeTexNoise")
        patch.inputs["Scale"].default_value, patch.inputs["Detail"].default_value = 0.8, 9.0
        link(add.outputs[0], patch.inputs["Vector"])
        both = n.new("ShaderNodeMath")
        both.operation = "MULTIPLY_ADD"
        both.inputs[1].default_value = 0.35
        link(split.outputs[2], both.inputs[0])
        link(patch.outputs["Fac"], both.inputs[2])
        much = n.new("ShaderNodeMapRange")
        much.inputs["From Min"].default_value, much.inputs["From Max"].default_value = 0.98 - 0.3 * moss, 1.10 - 0.3 * moss
        link(both.outputs[0], much.inputs["Value"])
        green = n.new("ShaderNodeMix")
        green.data_type = "RGBA"
        link(much.outputs[0], green.inputs[0])
        link(last, green.inputs[6])
        shade = n.new("ShaderNodeValToRGB")
        shade.color_ramp.elements[0].position, shade.color_ramp.elements[1].position = 0.35, 0.65
        shade.color_ramp.elements[0].color, shade.color_ramp.elements[1].color = (0.034, 0.042, 0.016, 1), (0.112, 0.122, 0.052, 1)
        link(noise.outputs["Fac"], shade.inputs[0])
        link(shade.outputs[0], green.inputs[7])
        last = green.outputs[2]
    link(last, bsdf.inputs["Base Color"])
    bsdf.inputs["Metallic"].default_value = 0.0
    return m


def wood(axis, dark=(74, 56, 40), light=(128, 102, 76), name="wood"):
    s = [9.0, 9.0, 9.0]
    s[axis] = 0.7
    return material(f"{name}{axis}", dark, light, s, 1.2, speck=0.3)


OLD = dict(dark=(84, 78, 70), light=(146, 136, 122), name="old")
NEWER = dict(dark=(106, 89, 68), light=(152, 131, 104), name="newer")
LOGS = dict(dark=(112, 86, 62), light=(160, 130, 98), name="logs")
# Bark with its own fine picture.
RIND = dict(dark=(78, 64, 52), light=(128, 110, 92), name="rind")
BARK = dict(dark=(74, 62, 52), light=(118, 104, 88), name="bark")
stone = lambda: material("stone", (92, 90, 84), (150, 146, 138), (1.6, 1.6, 1.6), 1.1, speck=0.25)
glass = lambda: material("glass", (24, 30, 36), (44, 54, 62), (0.5, 0.5, 0.5), 0.7)
rubber = lambda: material("rubber", (24, 24, 24), (40, 39, 37), (4, 4, 4))
steel = lambda: material("steel", (96, 98, 100), (140, 142, 144), (2, 2, 2), 0.8, speck=0.2)
rust = lambda: material("rust", (88, 58, 40), (132, 96, 70), (2, 2, 2), 1.0, speck=0.3)


# ---- What things are made of, close by: `fine.py` draws it, and the game repeats it every 4 feet

FINE = {"Grain": 1, "Siding": 2, "Shingle": 3, "Stone": 4, "Metal": 5, "Rings": 6, "Bark": 7, "Burlap": 8}
MADE_OF = {
    "Grain": ("wood", "old", "newer", "logs", "bark", "trim", "pale", "straw"),
    "Siding": ("gable", "barnred", "dooRed", "door", "planks", "backwall"),
    "Shingle": ("shingles",),
    "Stone": ("stone", "slab", "tar", "chink", "rust", "rock"),
    "Burlap": ("sandbag",),
    "Metal": ("tin", "greentin"),
    "Bark": ("rind",),
}


def fine(o, m, local, along):
    """Lays the pattern over a part before it is turned. `along`: the axis that its grain follows,
    or -1 - axis if that points down."""
    kind = next((k for k, names in MADE_OF.items() if m.name.rstrip("012y") in names), None)
    d = o.data
    where = [Vector(v) for v in local] if local else [v.co.copy() for v in d.vertices]
    if along is None:
        size = [max(v[a] for v in where) - min(v[a] for v in where) for a in range(3)]
        along = int(m.name[-1]) if m.name[-1] in "012" else 2 if kind == "Siding" else size.index(max(size))
    down = 1.0 if along < 0 else -1.0
    along = -1 - along if along < 0 else along
    a, b = random.random(), random.random()
    uv = d.uv_layers.new(name="fine")
    of = d.attributes.new("kind", "INT", "FACE")
    for f in d.polygons:
        p = [where[d.loops[l].vertex_index] for l in f.loop_indices]
        n = (p[1] - p[0]).cross(p[2] - p[1])
        face = max(range(3), key=lambda k: abs(n[k]))
        rest = [k for k in range(3) if k != face]
        v = along if along in rest else rest[1]
        u = rest[0] if rest[1] == v else rest[1]
        of.data[f.index].value = FINE.get(kind, 0)
        for l, q in zip(f.loop_indices, p):
            # Threads are thin.
            size = 1.2 if kind == "Burlap" else 4
            uv.data[l].uv = (q[u] / size + a, down * q[v] / size + b)


# ---- Shapes

def own(o, m, bevel=0.0, segments=1, local=None, along=None):
    o.data.materials.clear()
    o.data.materials.append(m)
    if "kind" not in o.data.attributes:
        fine(o, m, local, along)
    if bevel:
        b = o.modifiers.new("bevel", "BEVEL")
        b.width, b.segments, b.limit_method, b.angle_limit = bevel, segments, "ANGLE", 0.6
    parts.append(o)
    return o


def mesh(verts, faces, m, **k):
    d = bpy.data.meshes.new("part")
    d.from_pydata([tuple(v) for v in verts], [], faces)
    o = bpy.data.objects.new("part", d)
    bpy.context.collection.objects.link(o)
    bm = bmesh.new()
    bm.from_mesh(d)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.to_mesh(d)
    bm.free()
    return own(o, m, **k)


def flat(o, out):
    """Its skin is one piece, seen from `out`, with what stands behind the front spread around it. A
    thing of thousands of stones gets no skin to speak of when each has five pieces."""
    d = o.data
    out = Vector(out).normalized()
    u = out.orthogonal().normalized() if abs(out.z) > 0.7 else Vector((0, 0, 1)).cross(out).normalized()
    w = out.cross(u)
    q = [Vector((v.co.dot(u), v.co.dot(w), v.co.dot(out))) for v in d.vertices]
    near = max(p.z for p in q)
    c = sum(q, Vector()) / len(q)
    where = []
    for p in q:
        away = (p - c).to_2d()
        where.append(p.to_2d() + (away.normalized() * (near - p.z) if away.length > 1e-6 else away))
    d.uv_layers.new(name="flat").data.foreach_set("uv", [k for l in d.loops for k in where[l.vertex_index]])
    d.attributes.new("one", "BOOLEAN", "FACE").data.foreach_set("value", [True] * len(d.polygons))
    return o


def lay_flat(o):
    """Puts what `flat` said into the skin, as large as the other pieces are."""
    bm = bmesh.from_edit_mesh(o.data)
    one, own, uv = bm.faces.layers.bool.get("one"), bm.loops.layers.uv.get("flat"), bm.loops.layers.uv["skin"]
    if not one:
        return
    area = lambda f: abs(sum(a[uv].uv.cross(b[uv].uv) for a, b in zip(f.loops, [*f.loops[1:], f.loops[0]]))) / 2
    rest = [f for f in bm.faces if not f[one]]
    k = math.sqrt(sum(map(area, rest)) / sum(f.calc_area() for f in rest))
    for f in bm.faces:
        if f[one]:
            for l in f.loops:
                l[uv].uv = l[own].uv * k
    bmesh.update_edit_mesh(o.data)


def box(size, at, m, turn=(0, 0, 0), bevel=0.03, **k):
    x, y, z = [s / 2 for s in size]
    r = Matrix.Rotation(turn[2], 3, "Z") @ Matrix.Rotation(turn[1], 3, "Y") @ Matrix.Rotation(turn[0], 3, "X")
    k.setdefault("local", [Vector((a * x, b * y, c * z)) for a in (-1, 1) for b in (-1, 1) for c in (-1, 1)])
    v = [r @ q + Vector(at) for q in k["local"]]
    return mesh(v, [(0, 1, 3, 2), (4, 6, 7, 5), (0, 4, 5, 1), (2, 3, 7, 6), (0, 2, 6, 4), (1, 5, 7, 3)], m, bevel=bevel, **k)


def pole(a, b, r, m, r2=None, sides=9, rough=0.0, rings=1, **k):
    """A round thing from one point to another."""
    a, b = Vector(a), Vector(b)
    d = (b - a).normalized()
    x = d.orthogonal().normalized()
    y = d.cross(x)
    r2 = r if r2 is None else r2
    v = []
    for j in range(rings + 1):
        t = j / rings
        for i in range(sides):
            w = i / sides * math.tau
            q = (r + (r2 - r) * t) * (1 + random.uniform(-rough, rough))
            v.append(a + (b - a) * t + (x * math.cos(w) + y * math.sin(w)) * q)
    f = [(j * sides + i, j * sides + (i + 1) % sides, (j + 1) * sides + (i + 1) % sides, (j + 1) * sides + i) for j in range(rings) for i in range(sides)]
    f += [tuple(range(sides))[::-1], tuple(range(rings * sides, (rings + 1) * sides))]
    o = mesh(v, f, m, **k)
    # Around it and along it; its ends show rings.
    d, uv, of = o.data, o.data.uv_layers["fine"], o.data.attributes["kind"]
    p, q, long = random.random(), random.random(), (b - a).length
    whole = max(1, round(math.tau * (r + r2) / 2 / 4 * 4)) / 4
    for g in d.polygons:
        at = [d.loops[l].vertex_index for l in g.loop_indices]
        end = len(at) == sides and sides != 4 and (max(at) < sides or min(at) >= rings * sides)
        if end and of.data[g.index].value == FINE["Grain"]:
            of.data[g.index].value = FINE["Rings"]
        turns = [i % sides for i in at]
        for l, i, w in zip(g.loop_indices, at, turns):
            if end:
                c = w / sides * math.tau + p * math.tau
                uv.data[l].uv = (0.5 + 0.48 * math.cos(c), 0.5 + 0.48 * math.sin(c))
            else:
                w = w + sides if w == 0 and max(turns) > sides / 2 else w
                uv.data[l].uv = (w / sides * whole + p, i // sides / rings * long / 4 + q)
    return o


def prism(profile, y0, y1, m, inset=None, **k):
    """An outline of (x, z) from one side to the other. `inset` draws points in toward the middle."""
    n = len(profile)
    ins = inset or [0] * n
    v = [(x, y0 + d, z) for (x, z), d in zip(profile, ins)] + [(x, y1 - d, z) for (x, z), d in zip(profile, ins)]
    f = [tuple(range(n)), tuple(range(n, 2 * n))[::-1]] + [(i, i + n, (i + 1) % n + n, (i + 1) % n) for i in range(n)]
    return mesh(v, f, m, **k)


def hole(size, at):
    """Something to cut openings with, into as many parts as one likes."""
    o = box(size, at, wood(2, **OLD), bevel=0)
    parts.remove(o)
    return o


def cut(o, cutter):
    if cutter in parts:
        parts.remove(cutter)
    b = o.modifiers.new("cut", "BOOLEAN")
    b.operation, b.object, b.solver = "DIFFERENCE", cutter, "EXACT"
    o.modifiers.move(len(o.modifiers) - 1, 0)
    cutter.hide_render = True


def text(words, size, at, m, turn, deep=0.015):
    c = bpy.data.curves.new("text", "FONT")
    c.body, c.size, c.align_x, c.align_y, c.extrude, c.resolution_u = words, size, "CENTER", "CENTER", deep, 2
    o = bpy.data.objects.new("text", c)
    bpy.context.collection.objects.link(o)
    o.location, o.rotation_euler = at, turn
    bpy.context.view_layer.update()
    d = bpy.data.meshes.new_from_object(o.evaluated_get(bpy.context.evaluated_depsgraph_get()))
    d.transform(o.matrix_world)
    p = bpy.data.objects.new("part", d)
    bpy.context.collection.objects.link(p)
    bpy.data.objects.remove(o)
    return own(p, m)


# ---- Objects. They stand on 0; x is their length.

def roof_boards(l, y, z0, z1, m, thick=0.28):
    """Both halves of a roof over the length `l`, out to `y`."""
    for s in (-1, 1):
        long = math.hypot(y, z1 - z0)
        box((l, long + 0.15, thick), (0, s * y / 2, (z0 + z1) / 2), m, turn=(-s * math.atan2(z1 - z0, y), 0, 0), bevel=0.03, along=-2 if s > 0 else 1)


def window(x, y, z, w, h, along, m, cloth=None, wide_open=False):
    """A window in a wall that runs along x or y. `cloth`: curtains behind the glass. `wide_open`:
    its wings stand in the room, and one can look and shoot through it."""
    size = lambda a, d, b: (a, d, b) if along == 0 else (d, a, b)
    out = 1 if (y if along == 0 else x) > 0 else -1
    place = lambda a, d, b: (x + a, y + out * d, z + b) if along == 0 else (x + out * d, y + a, z + b)
    if wide_open:
        for t in (-1, 1):
            # Each wing turns inward on its side of the frame.
            a = -t * out * 1.75 * (1 if along == 0 else -1)
            one = Matrix.Rotation(a, 3, "Z")
            hinge = Vector(place(t * w / 2, -0.25, 0))
            toward = Vector((-t, 0, 0)) if along == 0 else Vector((0, -t, 0))
            for d, dz, a_, b in ((0.06, 0, 0.12, h), (w / 2 - 0.06, 0, 0.12, h), (w / 4, h / 2 - 0.06, w / 2, 0.12), (w / 4, -h / 2 + 0.06, w / 2, 0.12), (w / 4, 0, w / 2, 0.07)):
                box(size(a_, 0.1, b), hinge + one @ (toward * d) + Vector((0, 0, dz)), m, turn=(0, 0, a), bevel=0.015)
    else:
        box(size(w, 0.12, h), (x, y, z), glass(), bevel=0)
    if cloth and not wide_open:
        for t in (-1, 1):
            box(size(w * 0.27, 0.05, h - 0.1), place(t * w * 0.36, 0.05, 0), cloth, bevel=0)
    for dx, dz, a, b in ((0, h / 2, w + 0.5, 0.28), (0, -h / 2, w + 0.7, 0.3), (-w / 2, 0, 0.26, h + 0.3), (w / 2, 0, 0.26, h + 0.3), (0, 0, 0.1, h), (0, 0, w, 0.1))[: 4 if wide_open else 6]:
        deep = 0.34 if a != 0.1 and b != 0.1 else 0.2
        box(size(a, deep + wide_open * 0.5, b), place(dx, -wide_open * 0.25, dz), m, bevel=0.03)
    box(size(w + 0.9, 0.62, 0.14), place(0, 0.12, -h / 2 - 0.16), m, bevel=0.03)


def field_stones(x0, x1, y0, y1, z0, z1, size=1.1):
    """Rough stones that fill a block of wall, in rows, with mortar between them."""
    chink = material("chink", (112, 106, 94), (140, 132, 118), (2, 2, 2), 0.9)
    box((x1 - x0 - 0.24, y1 - y0 - 0.24, z1 - z0 - 0.06), ((x0 + x1) / 2, (y0 + y1) / 2, (z0 + z1) / 2), chink, bevel=0)
    along = 0 if x1 - x0 > y1 - y0 else 1
    a0, a1 = ((x0, x1), (y0, y1))[along]
    b0, b1 = ((y0, y1), (x0, x1))[along]
    rows = max(1, round((z1 - z0) / size / 0.72))
    high = (z1 - z0) / rows
    colours = [material(f"stone{'' if k == 0 else k}", d, l, (1.6, 1.6, 1.6), 1.0, speck=0.2) for k, (d, l) in enumerate((((104, 102, 96), (150, 146, 138)), ((112, 98, 84), (152, 138, 120)), ((84, 86, 88), (122, 124, 126))))]
    for r in range(rows):
        at = a0
        while at < a1 - 0.05:
            w = size * random.uniform(0.75, 1.7)
            w = a1 - at if a1 - at - w < size * 0.6 else w
            q = [0, 0, 0]
            q[along], q[1 - along], q[2] = w - 0.09, b1 - b0 + random.uniform(-0.12, 0.14), high - 0.08
            c = [0, 0, z0 + (r + 0.5) * high]
            c[along], c[1 - along] = at + w / 2, (b0 + b1) / 2 + random.uniform(-0.04, 0.04)
            box(q, c, random.choice(colours), turn=(random.uniform(-0.03, 0.03), random.uniform(-0.03, 0.03), 0), bevel=0.13, segments=2)
            at += w


def lantern(x, y, z):
    """Hangs from its hook at that place."""
    iron = material("iron", (34, 32, 30), (54, 50, 46), (3, 3, 3), 0.9)
    pole((x, y, z), (x, y, z - 0.45), 0.02, iron, sides=5)
    pole((x, y, z - 0.45), (x, y, z - 0.62), 0.10, iron, r2=0.24, sides=10)
    pole((x, y, z - 0.62), (x, y, z - 1.15), 0.17, material("lamp", (196, 170, 112), (226, 204, 150), (2, 2, 2), 0.8), sides=10)
    pole((x, y, z - 1.15), (x, y, z - 1.38), 0.25, iron, r2=0.27, sides=10)
    for k in range(4):
        w = k * math.pi / 2 + 0.4
        pole((x + 0.2 * math.cos(w), y + 0.2 * math.sin(w), z - 0.6), (x + 0.2 * math.cos(w), y + 0.2 * math.sin(w), z - 1.2), 0.022, iron, sides=4)


# Openings in the cabin's walls: the side of the wall, from where to where, and how high.
CABIN_FRONT = [(-1, -2.05, 2.05, 0.4, 8.1), (-1, -8.7, -5.7, 3.6, 6.8), (-1, 5.7, 8.7, 3.6, 6.8), (1, -8.7, -5.7, 3.6, 6.8), (1, 5.7, 8.7, 3.6, 6.8)]
CABIN_SIDE = [(-1, -5.0, -2.0, 3.6, 6.8)]


def logs(ends, place, z, r, holes, along, far=False):
    """A log of a wall, in pieces where there are openings."""
    at, pieces = ends[0], []
    for a, b, c, d in sorted(holes):
        if c < z + r * 0.8 and d > z - r * 0.8:
            pieces.append((at, a))
            at = b
    for a, b in pieces + [(at, ends[1])]:
        pole(place(a), place(b), r * random.uniform(0.93, 1.04), wood(along, **LOGS), sides=12, rough=0.03, rings=max(1, round((b - a) / 6)))


def cabin():
    """The porch looks to -y."""
    lx, ly, high = 24, 17, 8.4
    r = 0.42
    rows = int(high / (r * 1.86))
    chink = material("chink", (134, 126, 110), (168, 160, 142), (2, 2, 2), 0.9)
    top = 0.9 + rows * r * 1.86 + 0.2
    holes = [hole((b - a, 2, d - c), ((a + b) / 2, s * ly / 2, (c + d) / 2)) for s, a, b, c, d in CABIN_FRONT] + [hole((2, b - a, d - c), (s * lx / 2, (a + b) / 2, (c + d) / 2)) for s, a, b, c, d in CABIN_SIDE]
    for s in (-1, 1):
        for o in (box((lx + 0.42, 0.3, top - 1.0), (0, s * (ly / 2 + 0.06), 0.5 + top / 2), chink, bevel=0), box((0.3, ly + 0.42, top - 1.0), (s * (lx / 2 + 0.06), 0, 0.5 + top / 2), chink, bevel=0)):
            for h in holes:
                cut(o, h)
    for i in range(rows):
        z = 0.9 + r + i * r * 1.86
        for s in (-1, 1):
            logs((-lx / 2 - 0.9 + random.uniform(-0.25, 0.25), lx / 2 + 0.9 + random.uniform(-0.25, 0.25)), lambda v, z=z: (v, s * ly / 2, z), z, r, [h[1:] for h in CABIN_FRONT if h[0] == s], 0)
            logs((-ly / 2 - 0.9 + random.uniform(-0.25, 0.25), ly / 2 + 0.9 + random.uniform(-0.25, 0.25)), lambda v, z=z: (s * lx / 2, v, z + r * 0.93), z + r * 0.93, r, [h[1:] for h in CABIN_SIDE if h[0] == s], 1)
    ridge = top + 5.6
    boards = material("gable", (104, 84, 62), (142, 118, 90), (3, 3, 0.7), 1.1, speck=0.25)
    cloth = material("cloth", (116, 82, 70), (152, 122, 104), (5, 5, 5), 1.0)
    trim = dict(dark=(92, 76, 58), light=(134, 114, 90), name="wood")
    for s in (-1, 1):
        mesh([(s * (lx / 2 + d), y, z) for d in (-0.15, 0.15) for y, z in ((-ly / 2, top), (ly / 2, top), (0, ridge))], [(0, 1, 2), (5, 4, 3), (0, 3, 4, 1), (1, 4, 5, 2), (2, 5, 3, 0)], boards)
        if s < 0:  # On the other side is the chimney.
            window(s * (lx / 2 + 0.22), 0, top + 1.9, 1.9, 1.9, 1, wood(2, **trim))
    shingles = material("shingles", (84, 76, 68), (122, 112, 100), (1.1, 1.5, 1.5), 1.0, speck=0.3)
    # The roof reaches over the porch in front.
    slope = (ridge - top) / (ly / 2)
    lean = math.atan(slope)
    roof_boards(lx + 3.0, ly / 2 + 1.4, top + 0.2 - slope * 1.4, ridge + 0.35, shingles)
    for s in (-1, 1):
        # Boards along the slope at both ends, and the tails of the rafters.
        for x in (-lx / 2 - 1.5, lx / 2 + 1.5):
            box((0.16, (ly / 2 + 1.4) / math.cos(lean) + 0.1, 0.62), (x, s * (ly / 2 + 1.4) / 2, (top + 0.2 - slope * 1.4 + ridge + 0.35) / 2 - 0.16), wood(1, **trim), turn=(-s * lean, 0, 0))
        if s > 0:
            for i in range(9):
                y = ly / 2 + 0.55
                box((0.26, 1.9, 0.42), (-lx / 2 + i * lx / 8, y, top - slope * 0.55 - 0.12), wood(1, **LOGS), turn=(-lean, 0, 0))
        box((lx + 3.1, 0.55, 0.08), (0, s * 0.24, ridge + 0.42), wood(0, **OLD), turn=(-s * lean, 0, 0))
    # The porch: its roof on rafters, a floor of planks, and a rail.
    edge = -ly / 2 - 7.0
    box((lx + 0.9, 7.2, 0.2), (0, -ly / 2 - 4.3, top - 0.68), shingles, turn=(0.17, 0, 0), along=1)
    for i in range(9):
        box((0.24, 7.2, 0.4), (-lx / 2 + 0.2 + i * (lx - 0.4) / 8, -ly / 2 - 4.2, top - 0.96), wood(1, **LOGS), turn=(0.17, 0, 0))
    for x in (-lx / 2 + 0.4, -lx / 6, lx / 6, lx / 2 - 0.4):
        pole((x, edge, 0.8), (x, edge, top - 1.75), 0.27, wood(2, **LOGS), sides=12, rough=0.05, rings=4)
        for s in (-1, 1):
            if abs(x + s * 1.3) < lx / 2:
                pole((x, edge, top - 3.2), (x + s * 1.35, edge, top - 1.9), 0.13, wood(2, **LOGS), sides=8)
    pole((-lx / 2 - 0.4, edge, top - 1.7), (lx / 2 + 0.4, edge, top - 1.7), 0.24, wood(0, **LOGS), sides=12, rough=0.04, rings=4)
    deck = dict(dark=(104, 94, 78), light=(142, 130, 110), name="old")
    for i in range(12):
        box((lx + 0.4 + random.uniform(-0.12, 0.12), 0.58, 0.18), (random.uniform(-0.05, 0.05), -ly / 2 - 0.45 - i * 0.635, 0.86 + random.uniform(-0.012, 0.012)), wood(0, **deck), bevel=0.02)
    for y in (edge + 0.1, -ly / 2 - 3.5, -ly / 2 - 0.5):
        box((lx, 0.3, 0.5), (0, y, 0.5), wood(0, **OLD))
    for x0, x1 in ((-lx / 2 + 0.4, -lx / 6), (lx / 6, lx / 2 - 0.4)):
        for z in (1.6, 3.5):
            pole((x0, edge, z), (x1, edge, z), 0.13, wood(0, **LOGS), sides=9)
        for i in range(1, 10):
            x = x0 + (x1 - x0) * i / 10
            pole((x, edge, 1.6), (x + random.uniform(-0.05, 0.05), edge, 3.45), 0.075, wood(2, **LOGS), sides=7)
    for i, d in enumerate((0.0, 0.95)):
        box((5, 1.05, 0.22), (0, edge - 1.0 - d, 0.55 - i * 0.32), wood(0, **OLD))
        for x in (-2.1, 2.1):
            box((0.3, 1.0, 1.6), (x, edge - 1.0 - d, -0.38 - i * 0.32), wood(2, **OLD))
    for x in (-lx / 2, 0, lx / 2):
        for y in (-ly / 2, ly / 2, edge):
            field_stones(x - 0.85, x + 0.85, y - 0.7, y + 0.7, -0.6, 0.85, 0.7)
    front = -ly / 2 - 0.42
    iron = material("iron", (34, 32, 30), (54, 50, 46), (3, 3, 3), 0.9)
    for dx, dz, a, b in ((-2.2, 0, 0.35, 7.6), (2.2, 0, 0.35, 7.6), (0, 3.7, 5.0, 0.36)):
        box((a, 1.0, b), (dx, front + 0.32, 4.5 + dz), wood(2 if b > 1 else 0, **trim))
    box((4.2, 1.0, 0.16), (0, front + 0.4, 0.9), wood(0, **OLD), bevel=0.02)
    for x in (-7.2, 7.2):
        window(x, -ly / 2 - 0.45, 5.2, 3.0, 3.2, 0, wood(2, **trim), cloth, wide_open=True)
        window(x, ly / 2 + 0.45, 5.2, 3.0, 3.2, 0, wood(2, **trim), cloth, wide_open=True)
    window(-lx / 2 - 0.45, -3.5, 5.2, 3.0, 3.2, 1, wood(2, **trim), cloth, wide_open=True)
    # A chimney of field stones, narrower above
    x = lx / 2 + 1.2
    field_stones(x - 1.25, x + 1.25, 0.2, 5.0, -0.6, 7.6, 1.0)
    field_stones(x - 1.05, x + 1.05, 0.9, 4.3, 7.6, 9.0, 0.9)
    field_stones(x - 0.95, x + 0.95, 1.25, 3.95, 9.0, 17.6, 0.85)
    box((2.5, 3.3, 0.35), (x, 2.6, 17.75), stone(), bevel=0.08)
    pole((x, 2.6, 17.9), (x, 2.6, 18.9), 0.5, material("rust", (88, 66, 50), (124, 98, 78), (2, 2, 2), 1.0, speck=0.3), sides=12)
    # On the porch: a bench, firewood, a lantern and a pail
    for d in (-0.42, 0.0, 0.42):
        box((5, 0.36, 0.14), (-7.2, -ly / 2 - 1.7 + d, 2.4), wood(0, **OLD))
    for bx in (-9.2, -5.2):
        box((0.3, 1.1, 1.45), (bx, -ly / 2 - 1.7, 1.65), wood(2, **OLD))
    for row in range(5):
        for k in range(9 - row % 2):
            w = 4.6 + k * 0.47 + row % 2 * 0.23
            pole((w, -ly / 2 - 0.75 + random.uniform(-0.1, 0.1), 1.17 + row * 0.41), (w + random.uniform(-0.03, 0.03), -ly / 2 - 2.35 + random.uniform(-0.12, 0.12), 1.17 + row * 0.41), random.uniform(0.18, 0.23), wood(1, **BARK), sides=8)
    lantern(2.7, -ly / 2 - 1.3, top - 1.5)
    pole((2.7, -ly / 2 - 0.3, top - 1.5), (2.7, -ly / 2 - 1.36, top - 1.5), 0.045, iron, sides=6)
    pole((2.7, -ly / 2 - 0.38, top - 2.1), (2.7, -ly / 2 - 1.0, top - 1.52), 0.035, iron, sides=6)
    box((0.22, 0.12, 0.95), (2.7, -ly / 2 - 0.42, top - 1.8), iron, bevel=0.02)
    pole((3.2, -ly / 2 - 1.6, 0.95), (3.2, -ly / 2 - 1.6, 1.75), 0.33, material("zinc", (120, 124, 126), (156, 160, 162), (2, 2, 2), 0.9, speck=0.2), r2=0.42, sides=14)


def hay(x, y, z, turn, stalks=110):
    straw = material("straw", (146, 122, 72), (196, 170, 112), (9, 9, 9), 1.5, speck=0.3)
    box((3.1, 1.6, 1.35), (x, y, z), straw, turn=(0, 0, turn), bevel=0.13, segments=2)
    c, q = math.cos(turn), math.sin(turn)
    for s in (-0.42, 0.42):
        box((0.04, 1.64, 1.39), (x - s * q * 0 + s * 1.6 * c, y + s * 1.6 * q, z), material("twine", (92, 72, 44), (120, 98, 62), (4, 4, 4)), turn=(0, 0, turn), bevel=0.0)
    # Stalks that stick out all around
    for i in range(stalks):
        a = [random.uniform(-1.5, 1.5), random.uniform(-0.76, 0.76), random.uniform(-0.62, 0.64)]
        k = random.choice((0, 1, 1, 2, 2))
        out = random.choice((-1, 1)) if k < 2 else 1
        a[k] = out * (1.53, 0.78, 0.66)[k]
        b = [v + random.uniform(-0.28, 0.28) for v in a]
        b[k] = a[k] + out * random.uniform(0.02, 0.10)
        place = lambda v: (x + v[0] * c - v[1] * q, y + v[0] * q + v[1] * c, z + v[2])
        pole(place(a), place(b), 0.013, straw, r2=0.008, sides=3)


# Where light comes in between the boards: x or y, the middle and the length.
GAPS_FRONT = [[(-13.0, 7.0, 6), (8.2, 9.0, 8), (12.6, 6.5, 7), (5.4, 18.0, 5)], [(-12.0, 7.5, 9), (-8.4, 13, 9), (2.4, 9.0, 11), (6.7, 11.0, 13), (11.3, 7.0, 8)]]
GAPS_SIDE = [(-19.4, 7.0, 8), (-16.9, 6.0, 6), (-8.1, 7.4, 9), (-4.9, 6.6, 7), (3.6, 7.2, 8), (7.9, 6.0, 6), (9.6, 7.5, 9), (17.2, 7.0, 8), (19.9, 6.4, 7)]


def barn_side_holes(s):
    return [hole((3, 2.6, 2.8), (s * 16, y, 6.9)) for y in (-13, 0, 13)] + [hole((3, 0.09, h), (s * 16, y * -s, z)) for y, z, h in GAPS_SIDE]


def barn():
    """Its big door looks to -y."""
    w, l, side = 32, 44, 13
    red = dict(dark=(98, 50, 44), light=(130, 76, 67), scale=(2.2, 2.2, 0.35), contrast=1.1, speck=0.45)
    boards = material("barnred", **red)
    boards_y = material("barnredy", **red)
    white = lambda axis: material(f"trim{axis}", (164, 158, 146), (200, 194, 182), (3, 3, 3), 0.9, speck=0.35)
    tin = material("tin", (118, 112, 106), (156, 152, 148), (0.5, 0.5, 0.5), 0.9, speck=0.4)
    iron = material("iron", (34, 32, 30), (54, 50, 46), (3, 3, 3), 0.9)
    knee, knee_z, top = 9.5, 21.0, 27.0
    outline = [(-w / 2, 1), (w / 2, 1), (w / 2, side - 0.5), (knee, knee_z), (0, top), (-knee, knee_z), (-w / 2, side - 0.5)]
    for y in (-l / 2, l / 2):
        o = prism(outline, y - 0.15, y + 0.15, boards)
        cut(o, hole((6.3, 2, 11.4), (-3.1, y, 6.0)) if y < 0 else hole((4.4, 2, 7.8), (-3.2, y, 4.7)))
        # Boards have shrunk here and there.
        for x, z, h in GAPS_FRONT[y > 0]:
            cut(o, hole((0.09, 2, h), (x, y, z)))
    f = -l / 2 - 0.3
    for s in (-1, 1):
        o = box((0.3, l, side - 1.2), (s * w / 2, 0, 1 + (side - 1.2) / 2), boards_y, bevel=0)
        for h in barn_side_holes(s):
            cut(o, h)
        for (x0, z0), (x1, z1) in (((w / 2 + 1.1, side - 1.0), (knee, knee_z + 0.2)), ((knee + 0.2, knee_z), (0, top + 0.25))):
            a = math.atan2(z1 - z0, x0 - x1)
            long = math.hypot(x1 - x0, z1 - z0)
            box((long + 0.2, l + 3, 0.14), (s * (x0 + x1) / 2, 0, (z0 + z1) / 2), tin, turn=(0, s * a, 0), bevel=0, along=0 if s < 0 else -1)
            # Boards under both ends of the roof
            for y in (-l / 2 - 1.45, l / 2 + 1.45):
                box((long + 0.1, 0.14, 0.62), (s * (x0 + x1) / 2, y, (z0 + z1) / 2 - 0.28), white(0), turn=(0, s * a, 0))
        for i in range(12):
            # Tails of the rafters
            y = -l / 2 + i * l / 11
            box((2.0, 0.25, 0.42), (s * (w / 2 + 0.25), y, side - 0.42), wood(0, **OLD), turn=(0, s * 0.88, 0))
        for y in (-l / 2 - 0.1, l / 2 + 0.1):
            box((0.75, 0.35, side - 1.4), (s * (w / 2 - 0.1), y, 1 + (side - 1.4) / 2), white(2))
            box((0.35, 0.75, side - 1.4), (s * (w / 2 + 0.03), y * 0.992, 1 + (side - 1.4) / 2), white(2))
        field_stones(s * w / 2 - 0.55, s * w / 2 + 0.55, -l / 2 - 0.5, l / 2 + 0.5, -0.9, 1.25, 1.25)
        for y in (-13, 0, 13):
            window(s * (w / 2 + 0.15), y, 6.9, 2.6, 2.8, 1, white(2), wide_open=True)
    field_stones(-w / 2, w / 2, -l / 2 - 0.5, -l / 2 + 0.5, -0.9, 1.05, 1.25)
    field_stones(-w / 2, w / 2, l / 2 - 0.5, l / 2 + 0.5, -0.9, 1.05, 1.25)
    # The door at the back stands open.
    for dx, dz, a, b in ((-2.35, 0, 0.4, 8.0), (2.35, 0, 0.4, 8.0), (0, 4.1, 5.1, 0.4)):
        box((a, 0.6, b), (-3.2 + dx, l / 2 + 0.05, 4.9 + dz), white(2 if b > 1 else 0), bevel=0.03)
    box((0.2, 4.3, 7.5), (-5.55, l / 2 + 2.5, 5.0), material("dooRed", (88, 44, 39), (118, 68, 60), (2.2, 2.2, 0.35), 1.1, speck=0.4), turn=(0, 0, 0.1), along=2)
    for z in (1.9, 5.0, 8.1):
        box((0.34, 4.1, 0.4), (-5.55, l / 2 + 2.5, z), white(1), turn=(0, 0, 0.1), bevel=0.02)
    box((4.6, 1.6, 0.3), (-3.2, l / 2 + 1.1, 0.55), stone(), bevel=0.06)
    inner = material("dooRed", (88, 44, 39), (118, 68, 60), (2.2, 2.2, 0.35), 1.1, speck=0.4)
    for s in (-1, 1):
        # The left one has been pushed open.
        x = -9.05 if s < 0 else 3.12
        box((6.0, 0.25, 11), (x, f, 6.9), inner)
        for dx, dz, a, b in ((-2.75, 0, 0.55, 11), (2.75, 0, 0.55, 11), (0, 5.25, 4.95, 0.55), (0, -5.25, 4.95, 0.55), (0, 0, 4.95, 0.5)):
            box((a, 0.4, b), (x + dx, f - 0.05, 6.9 + dz), white(2 if b > 5 else 0), bevel=0.025)
        for z in (4.27, 9.53):
            for t in (-1, 1):
                box((6.75, 0.3, 0.42), (x, f - 0.08 - 0.02 * t, z), white(0), turn=(0, t * 0.757, 0), bevel=0.02)
        # It hangs from wheels on a rail.
        for d in (-1.9, 1.9):
            box((0.3, 0.12, 1.5), (x + d, f - 0.28, 12.5), iron, bevel=0.02)
            pole((x + d, f - 0.2, 13.1), (x + d, f - 0.42, 13.1), 0.34, iron, sides=14)
        pole((-6.6 if s < 0 else 0.62, f - 0.5, 6.0), (-6.6 if s < 0 else 0.62, f - 0.5, 7.4), 0.06, iron, sides=7)
        for z in (6.0, 7.4):
            pole((-6.6 if s < 0 else 0.62, f - 0.2, z), (-6.6 if s < 0 else 0.62, f - 0.52, z), 0.06, iron, sides=7)
    box((19.6, 0.16, 0.3), (-2.8, f - 0.3, 12.82), iron, bevel=0.02)
    box((19.8, 1.1, 0.16), (-2.8, f - 0.5, 13.75), white(0), turn=(0.35, 0, 0))
    for i in range(7):
        box((1.72, 5.0, 0.24), (-5.4 + i * 1.8, f - 2.5, 0.72), wood(1, **OLD), turn=(0.20, 0, 0), bevel=0.03)
    # Hay loft, with a beam and a pulley over it
    box((4.6, 0.25, 5), (0, f, 18.4), inner)
    for dx, dz, a, b in ((-2.3, 0, 0.45, 5.2), (2.3, 0, 0.45, 5.2), (0, 2.5, 4.2, 0.45), (0, -2.5, 4.2, 0.45)):
        box((a, 0.4, b), (dx, f - 0.05, 18.4 + dz), white(2 if b > 1 else 0), bevel=0.025)
    for t in (-1, 1):
        box((6.1, 0.3, 0.36), (0, f - 0.08 - 0.02 * t, 18.4), white(0), turn=(0, t * 0.82, 0), bevel=0.02)
    for z in (17.2, 19.6):
        box((1.3, 0.1, 0.2), (-1.8, f - 0.3, z), iron, bevel=0.02)
    box((0.6, 4, 0.6), (0, f - 1.6, 24.2), wood(1, **OLD))
    pole((-0.14, f - 3.2, 23.4), (0.14, f - 3.2, 23.4), 0.42, iron, sides=14)
    pole((0, f - 3.2, 24.0), (0, f - 3.2, 23.4), 0.05, iron, sides=5)
    pole((0.3, f - 3.2, 23.4), (0.3, f - 3.2, 14.6), 0.05, material("twine", (92, 72, 44), (120, 98, 62), (4, 4, 4)), sides=6)
    # A cupola with slats, and a weather vane
    box((4.4, 4.4, 3.2), (0, 0, top + 1.0), boards)
    for t in (-1, 1):
        for i in range(6):
            box((3.0, 0.12, 0.42), (0, t * 2.3, top + 0.55 + i * 0.36), white(0), turn=(t * 0.6, 0, 0), bevel=0)
            box((0.12, 3.0, 0.42), (t * 2.3, 0, top + 0.55 + i * 0.36), white(1), turn=(0, -t * 0.6, 0), bevel=0)
        for u in (-1, 1):
            box((0.42, 0.42, 3.2), (t * 2.12, u * 2.12, top + 1.0), white(2))
    mesh([(-2.9, -2.9, top + 2.6), (2.9, -2.9, top + 2.6), (2.9, 2.9, top + 2.6), (-2.9, 2.9, top + 2.6), (0, 0, top + 5.0)], [(0, 1, 2, 3), (0, 1, 4), (1, 2, 4), (2, 3, 4), (3, 0, 4)], tin)
    pole((0, 0, top + 4.8), (0, 0, top + 7.6), 0.07, iron, sides=6)
    pole((-1.4, 0, top + 6.9), (1.5, 0, top + 6.9), 0.06, iron, sides=6)
    prism([(-1.5, top + 6.4), (-0.7, top + 6.9), (-1.5, top + 7.4)], -0.03, 0.03, iron)
    pole((1.4, 0, top + 6.9), (1.95, 0, top + 6.9), 0.2, iron, r2=0.01, sides=6)
    # Along the ridge
    for s in (-1, 1):
        box((0.7, l + 3.05, 0.07), (s * 0.31, 0, top + 0.33), tin, turn=(0, s * 0.56, 0), bevel=0, along=1)
    # In front: a lamp over the door, bales, a ladder and a wheel
    pole((0, f, 15.2), (0, f - 1.3, 15.5), 0.05, iron, sides=6)
    pole((0, f - 1.3, 15.55), (0, f - 1.3, 14.95), 0.12, material("zinc", (120, 124, 126), (156, 160, 162), (2, 2, 2), 0.9, speck=0.2), r2=0.62, sides=14)
    hay(10.6, f - 1.3, 0.75, 0.06)
    hay(13.9, f - 1.5, 0.75, -0.10)
    hay(12.2, f - 1.35, 2.1, 0.03)
    hay(11.0, f - 3.2, 0.7, 0.5)
    for x in (-14.9, -13.2):
        box((0.22, 0.32, 13.4), (x, f - 1.55, 6.3), wood(2, **OLD), turn=(-0.20, 0, 0))
    for i in range(12):
        t = i * 1.05 + 0.9
        pole((-14.9, f - 2.86 + t * 0.203, t), (-13.2, f - 2.86 + t * 0.203, t), 0.075, wood(0, **OLD), sides=7)
    c, lean = Vector((8.0 + 0.0, f - 0.85, 2.35)), 0.2
    at = lambda r, w: c + Vector((r * math.cos(w), r * math.sin(w) * math.sin(lean), r * math.sin(w) * math.cos(lean)))
    n = 20
    for i in range(n):
        pole(at(2.0, i / n * math.tau), at(2.0, (i + 1.08) / n * math.tau), 0.15, wood(0, **OLD), sides=6)
    for i in range(10):
        pole(at(0.2, i / 10 * math.tau), at(1.95, i / 10 * math.tau), 0.075, wood(0, **OLD), sides=6)
    pole(c - Vector((0, 0.3, 0)), c + Vector((0, 0.3, 0)), 0.3, wood(1, **OLD), sides=12)


def blind():
    """A shooting house on legs, with a ladder at -y."""
    old = wood(2, **OLD)
    up = 11.0
    leg = lambda x, y, z: (x * (4.1 - z * 0.108), y * (4.1 - z * 0.108), z)
    iron = material("iron", (34, 32, 30), (54, 50, 46), (3, 3, 3), 0.9)
    for x in (-1, 1):
        for y in (-1, 1):
            pole(leg(x, y, -2.4), leg(x, y, up), 0.29, wood(2, **BARK), r2=0.24, sides=12, rough=0.05, rings=6)
    for a, b in (((-1, -1), (-1, 1)), ((1, -1), (1, 1)), ((-1, 1), (1, 1)), ((-1, -1), (1, -1))):
        for z0, z1 in ((1.6, 6.2), (6.2, 1.6)):
            if a[1] == b[1] == -1:
                continue
            pole(leg(*a, z0), leg(*b, z1), 0.13, old, sides=9, rough=0.05, rings=3)
        p, q = Vector(leg(*a, 8.6)), Vector(leg(*b, 8.6))
        pole(p, q, 0.14, old, sides=9)
        for z in (1.6, 6.2, 8.6):
            v = Vector(leg(*a, z))
            pole(v, v + v.normalized() * 0.0 + Vector((a[0] * 0.24, a[1] * 0.24, 0)), 0.06, iron, sides=6)
    # The floor: planks on beams, longer in front as a step
    for x in (-2.95, 2.95):
        box((0.42, 7.2, 0.55), (x, 0, up - 0.97), wood(1, **OLD))
    for y in (-2.9, 0, 2.9):
        box((7.4, 0.4, 0.55), (0, y, up - 0.42), wood(0, **OLD))
    for i in range(13):
        box((0.56, 8.6 + random.uniform(-0.15, 0.15), 0.2), (-3.6 + i * 0.6, -0.5, up + random.uniform(-0.01, 0.01)), wood(1, **OLD), bevel=0.02)
    planks = material("planks", (88, 84, 68), (124, 118, 98), (2.2, 2.2, 0.5), 1.2, speck=0.4)
    planks_y = material("planksy", (88, 84, 68), (124, 118, 98), (2.2, 2.2, 0.5), 1.2, speck=0.4)
    dark = material("inside", (16, 15, 13), (28, 26, 22))
    z = up + 0.1
    box((6.0, 6.0, 6.2), (0, 0, z + 3.2), dark, bevel=0)
    for s in (-1, 1):
        for low, high in ((0, 3.1), (4.9, 6.6)):
            box((6.6, 0.25, high - low), (0, s * 3.2, z + (low + high) / 2), planks, bevel=0)
            box((0.25, 6.6, high - low), (s * 3.2, 0, z + (low + high) / 2), planks_y, bevel=0)
        for t in (-1, 1):
            box((0.6, 0.6, 6.6), (s * 3.1, t * 3.1, z + 3.3), old)
        # A sill and a frame around each opening, and its shutter, propped open
        for h in (3.1, 4.9):
            box((5.7, 0.42, 0.16), (0, s * 3.24, z + h), wood(0, **OLD), bevel=0.02)
            box((0.42, 5.7, 0.16), (s * 3.24, 0, z + h), wood(1, **OLD), bevel=0.02)
        a = 1.05
        box((0.14, 5.4, 1.75), (s * (3.4 + 0.875 * math.sin(a)), 0, z + 4.95 - 0.875 * math.cos(a) + 0.05), planks_y, turn=(0, -s * a, 0), bevel=0.02)
        for y in (-2.3, 2.3):
            pole((s * 3.35, y, z + 3.2), (s * (3.4 + 1.5 * math.sin(a)), y, z + 4.95 - 1.5 * math.cos(a)), 0.05, old, sides=6)
            box((0.1, 0.3, 0.3), (s * 3.36, y, z + 4.95), iron, bevel=0.02)
    # The door behind the ladder
    for dx, dz, a, b in ((-1.35, 1.55, 0.22, 3.1), (1.35, 1.55, 0.22, 3.1), (0, 0.2, 2.6, 0.22)):
        box((a, 0.14, b), (dx, -3.38, z + dz), old, bevel=0.02)
    for d in (0.6, 2.6):
        box((0.75, 0.06, 0.14), (-0.95, -3.36, z + d), iron, bevel=0.01)
    # A roof of tin on rafters
    tin = material("greentin", (74, 82, 70), (104, 112, 98), (0.6, 0.6, 0.6), 0.9, speck=0.4)
    for x in (-3.4, -1.15, 1.15, 3.4):
        box((0.28, 8.8, 0.36), (x, 0, z + 6.85), wood(1, **OLD), turn=(0.12, 0, 0))
    box((8.6, 9.0, 0.09), (0, 0, z + 7.1), tin, turn=(0.12, 0, 0), bevel=0, along=1)
    # Ladder and grab rails
    for x in (-0.95, 0.95):
        a, b = Vector((x, -7.6, -0.5)), Vector((x, -4.55, up + 0.2))
        box((0.2, 0.34, (b - a).length), (a + b) / 2, wood(2, **NEWER), turn=(-math.atan2(b.y - a.y, b.z - a.z), 0, 0), bevel=0.02)
        pole((x * 1.35, -4.5, up - 0.2), (x * 1.35, -4.5, up + 3.2), 0.09, old, sides=8)
        pole((x * 1.35, -4.5, up + 3.1), (x * 1.35, -3.3, up + 3.1), 0.08, old, sides=8)
        pole((x * 1.35, -4.5, up + 1.7), (x * 1.35, -3.3, up + 1.7), 0.07, old, sides=8)
    for i in range(11):
        t = (i + 0.9) / 11.6
        box((1.9, 0.34, 0.13), (0, -7.6 + 3.05 * t, -0.5 + (up + 0.7) * t), wood(0, **NEWER), bevel=0.02)


def worn(name, dark, light, below, much=1.0, rust_=0.0):
    """Paint that is chipped where it is touched: along edges, down to what is `below`."""
    m = bpy.data.materials.get(name)
    if m:
        return m
    m = material(name, dark, light, (7, 7, 7), 0.8, speck=0.25)
    n, link = m.node_tree.nodes, m.node_tree.links.new
    b = n["Principled BSDF"]
    last = b.inputs["Base Color"].links[0].from_socket
    where = n.new("ShaderNodeNewGeometry")

    def math_(kind, a, c, clamp=False):
        q = n.new("ShaderNodeMath")
        q.operation, q.use_clamp = kind, clamp
        for i, v in enumerate((a, c)):
            if isinstance(v, (int, float)):
                q.inputs[i].default_value = v
            else:
                link(v, q.inputs[i])
        return q.outputs[0]

    def cloud(scale, detail=10):
        q = n.new("ShaderNodeTexNoise")
        q.inputs["Scale"].default_value, q.inputs["Detail"].default_value, q.inputs["Roughness"].default_value = scale, detail, 0.7
        link(where.outputs["Position"], q.inputs["Vector"])
        return q.outputs["Fac"]

    def over(mask, color):
        nonlocal last
        x = n.new("ShaderNodeMix")
        x.data_type = "RGBA"
        link(mask, x.inputs[0])
        link(last, x.inputs[6])
        x.inputs[7].default_value = (*[(c / 255) ** 2.2 for c in color], 1)
        last = x.outputs[2]

    soft = n.new("ShaderNodeBevel")
    soft.samples = 12
    soft.inputs["Radius"].default_value = 0.022
    d = n.new("ShaderNodeVectorMath")
    d.operation = "DOT_PRODUCT"
    link(soft.outputs[0], d.inputs[0])
    link(where.outputs["Normal"], d.inputs[1])
    edge = math_("MULTIPLY", math_("SUBTRACT", 1.0, d.outputs["Value"]), 9.0 * much, True)
    if rust_:
        over(math_("MULTIPLY", math_("MULTIPLY", math_("ADD", edge, 0.25), math_("MULTIPLY", math_("SUBTRACT", cloud(5), 0.47), 9.0, True), True), rust_), (104, 62, 38))
    over(math_("MULTIPLY", edge, math_("MULTIPLY", math_("SUBTRACT", cloud(17), 0.44), 10.0, True), True), below)
    # Scratches and spots
    over(math_("MULTIPLY", math_("MULTIPLY", math_("SUBTRACT", cloud(24, 12), 0.655), 16.0, True), 0.8 * much, True), below)
    link(last, b.inputs["Base Color"])
    return m


def turned_box(at, turn, size, m, z0=0.0, bevel=0.02, **k):
    """A box on a thing that is itself turned on the bench. `at`: of the thing; `size` and its place in it."""
    (sx, sy, sz), (x, y, z) = size
    c, s = math.cos(turn), math.sin(turn)
    return box((sx, sy, sz), (at[0] + x * c - y * s, at[1] + x * s + y * c, at[2] + z + z0), m, turn=(k.pop("tilt", 0), 0, turn), bevel=bevel, **k)


def words(at, turn, what, size, place, m, up=False):
    """Letters on the side of a thing that looks to -y, or on its top."""
    x, y, z = place
    c, s = math.cos(turn), math.sin(turn)
    # Printed: flat, a hair before what is behind.
    y, z = (y, z + 0.004) if up else (y - 0.004, z)
    return text(what, size, (at[0] + x * c - y * s, at[1] + x * s + y * c, at[2] + z), m, (0 if up else math.pi / 2, 0, turn), 0)


def cartridge(p, along, long=0.27, r=0.0195, tip=True):
    brass, copper, lead = material("brass", (150, 112, 58), (192, 152, 86), (9, 9, 9), 0.8), material("copper", (150, 84, 52), (188, 114, 76), (9, 9, 9)), material("lead", (96, 96, 98), (128, 128, 130))
    p, d = Vector(p), Vector(along).normalized()
    pole(p, p + d * 0.010, r * 1.02, brass, sides=14)
    pole(p + d * 0.010, p + d * 0.018, r * 0.84, brass, sides=14)
    pole(p + d * 0.018, p + d * long * 0.58, r, brass, r2=r * 0.95, sides=14)
    pole(p + d * long * 0.58, p + d * long * 0.64, r * 0.95, brass, r2=r * 0.70, sides=14)
    pole(p + d * long * 0.64, p + d * long * 0.76, r * 0.70, brass, sides=14)
    if tip:
        pole(p + d * long * 0.76, p + d * long * 0.88, r * 0.64, copper, r2=r * 0.52, sides=12)
        pole(p + d * long * 0.88, p + d * long, r * 0.52, lead, r2=r * 0.16, sides=12)


def shotshell(p, along, m):
    brass = material("brass", (150, 112, 58), (192, 152, 86), (9, 9, 9), 0.8)
    p, d = Vector(p), Vector(along).normalized()
    pole(p, p + d * 0.008, 0.0375, brass, sides=16)
    pole(p + d * 0.008, p + d * 0.052, 0.034, brass, sides=16)
    pole(p + d * 0.052, p + d * 0.222, 0.0335, m, sides=16)
    pole(p + d * 0.222, p + d * 0.230, 0.0335, m, r2=0.026, sides=16)


def ammo():
    """What lies on a bench of the range: a steel can, an open one and boxes of cartridges. In feet
    from the middle of the bench's top. The one who shoots stands at -y."""
    olive = worn("canolive", (56, 62, 40), (76, 82, 54), (138, 136, 128), 1.0, 0.7)
    dark = worn("canlatch", (46, 52, 34), (62, 68, 46), (146, 144, 136), 1.3, 0.8)
    yellow = material("stencil", (196, 164, 58), (222, 190, 84), (12, 12, 12), 0.7, speck=0.3)
    black = material("canseal", (24, 24, 23), (42, 41, 38), (5, 5, 5))
    ink, white = material("ink", (24, 24, 26), (36, 36, 38)), material("cream", (214, 204, 178), (236, 228, 206), (5, 5, 5), 0.6, speck=0.1)

    def can(at, turn, long, wide, high, lines, open_=False):
        put = lambda size, place, m, **k: turned_box(at, turn, (size, place), m, **k)
        put((long, wide, high), (0, 0, high / 2), olive, bevel=0.035, segments=4)
        # Pressed frames on its sides, and the rim below
        for s in (-1, 1):
            for z in (0.10, high - 0.13):
                put((long - 0.16, 0.022, 0.026), (0, s * wide / 2, z), olive, bevel=0.009, segments=2)
            for x in (-1, 1):
                put((0.026, 0.022, high - 0.205), (x * (long / 2 - 0.093), s * wide / 2, high / 2 - 0.015), olive, bevel=0.009, segments=2)
            for z in (0.12, high - 0.15):
                put((0.022, wide - 0.14, 0.026), (s * long / 2, 0, z), olive, bevel=0.009, segments=2)
        put((long + 0.016, wide + 0.016, 0.035), (0, 0, 0.0175), olive, bevel=0.010, segments=2)
        for k, (what, size) in enumerate(lines):
            words(at, turn, what, size, (0, -wide / 2 - 0.0005, high - 0.235 - 0.105 * k), yellow)
        c, s_ = math.cos(turn), math.sin(turn)
        to = lambda x, y, z: Vector((at[0] + x * c - y * s_, at[1] + x * s_ + y * c, at[2] + z))
        wire = lambda points, r, m: [pole(to(*p), to(*q), r, m, sides=8) for p, q in zip(points, points[1:])]
        if open_:
            put((long - 0.05, wide - 0.05, 0.004), (0, 0, high + 0.001), black, bevel=0)
            for s in (-1, 1):
                put((long - 0.02, 0.020, 0.05), (0, s * (wide / 2 - 0.018), high + 0.015), olive, bevel=0.006)
                put((0.020, wide - 0.02, 0.05), (s * (long / 2 - 0.018), 0, high + 0.015), olive, bevel=0.006)
            # Its lid hangs open behind, on the hinge
            put((long + 0.03, 0.035, wide + 0.03), (0, wide / 2 + 0.050, high - wide / 2 + 0.08), olive, bevel=0.012, segments=2)
            put((long - 0.03, 0.012, wide - 0.03), (0, wide / 2 + 0.028, high - wide / 2 + 0.08), black, bevel=0.003)
        else:
            put((long + 0.034, wide + 0.034, 0.085), (0, 0, high + 0.012), olive, bevel=0.016, segments=3)
            put((long - 0.16, wide - 0.16, 0.014), (0, 0, high + 0.058), olive, bevel=0.007, segments=2)
            # The handle lies on the lid, in two clips
            wire([(-0.19, 0.055, high + 0.066), (-0.19, -0.075, high + 0.088), (-0.165, -0.095, high + 0.092), (0.165, -0.095, high + 0.092), (0.19, -0.075, high + 0.088), (0.19, 0.055, high + 0.066)], 0.0105, dark)
            wire([(-0.09, -0.095, high + 0.092), (0.09, -0.095, high + 0.092)], 0.0185, dark)
            for x in (-0.19, 0.19):
                put((0.055, 0.045, 0.024), (x, 0.055, high + 0.066), dark, bevel=0.006)
        # The latch at one end, the hinge at the other
        x = long / 2 + 0.018
        put((0.016, 0.20, 0.115), (x, 0, high - 0.155), dark, bevel=0.005)
        if not open_:
            put((0.022, 0.165, 0.215), (x + 0.018, 0, high - 0.095), dark, bevel=0.008, segments=2)
            put((0.030, 0.185, 0.030), (x + 0.022, 0, high - 0.205), dark, bevel=0.012, segments=3)
            put((0.010, 0.085, 0.085), (x + 0.028, 0, high - 0.09), olive, bevel=0.004)
        wire([(x + 0.012, -0.112, high - 0.12), (x + 0.012, -0.112, high + 0.02), (x + 0.012, 0.112, high + 0.02), (x + 0.012, 0.112, high - 0.12)], 0.008, dark)
        wire([(-x + 0.004, -0.12, high - 0.02), (-x + 0.004, 0.12, high - 0.02)], 0.014, dark)
        return to

    can((1.72, 0.42, 0), 0.16, 0.92, 0.47, 0.60, (("200 CARTRIDGES", 0.088), ("RIFLE  .30-06", 0.088), ("RANGE USE", 0.066)))
    to = can((0.66, 0.78, 0), -0.10, 0.90, 0.34, 0.50, (("100 CARTRIDGES", 0.080), (".30-30", 0.095)), open_=True)
    for i in range(18):
        a = random.uniform(0, math.pi)
        x, y = random.uniform(-0.27, 0.27), random.uniform(-0.045, 0.045)
        d = Vector((math.cos(a), math.sin(a) * 0.35, random.uniform(-0.12, 0.12))).normalized()
        cartridge(to(x, y, 0.512 + 0.022 * (i // 7)) - d * 0.11, d, 0.21, 0.0185)

    def carton(at, turn, size, main, band, title, number, below, open_=None):
        """A printed box of cardboard. `open_`: draws what is in it, and its lid stands up."""
        long, wide, high = size
        put = lambda q, place, m, **k: turned_box(at, turn, (q, place), m, **k)
        put(size, (0, 0, high / 2), main, bevel=0.005)
        e = 0.011
        # A band all around, and a pale field for the words
        put((long + 0.006, wide + 0.006, high * 0.17), (0, 0, high * 0.13), band, bevel=0.002)
        if not open_:
            put((long * 0.94, wide * 0.80, e), (0, 0, high), white, bevel=0)
            put((long * 0.94, wide * 0.15, e * 1.6), (0, -wide * 0.32, high), band, bevel=0)
            words(at, turn, title, min(wide * 0.145, long * 1.35 / len(title)), (0, wide * 0.27, high + e / 2), ink, True)
            words(at, turn, number, wide * 0.30, (0, wide * 0.035, high + e / 2), main, True)
            words(at, turn, below, min(wide * 0.1, long * 1.35 / len(below)), (0, -wide * 0.32, high + e * 0.8), white, True)
        else:
            open_(lambda x, y, z: Vector((at[0] + x * math.cos(turn) - y * math.sin(turn), at[1] + x * math.sin(turn) + y * math.cos(turn), at[2] + z)))
            put((long, 0.008, wide * 0.92), (0, wide / 2 + 0.030, high + wide * 0.42), main, bevel=0.002, tilt=-0.16)
            put((long * 0.94, 0.004, wide * 0.74), (0, wide / 2 + 0.0215, high + wide * 0.42), white, bevel=0, tilt=-0.16)
        put((long * 0.93, e, high * 0.62), (0, -wide / 2, high * 0.58), white, bevel=0)
        words(at, turn, number, high * 0.40, (0, -wide / 2 - e / 2, high * 0.67), main)
        words(at, turn, title, high * 0.17, (0, -wide / 2 - e / 2, high * 0.38), ink)

    red, green, blue = (material(f"card{c}", d, l, (8, 8, 8), 0.7, speck=0.22) for c, d, l in (("red", (122, 32, 26), (148, 46, 36)), ("green", (36, 62, 44), (50, 80, 56)), ("blue", (34, 48, 76), (48, 64, 96))))
    gold = material("cardgold", (186, 144, 60), (210, 170, 84), (8, 8, 8), 0.7, speck=0.2)
    rifle = (0.33, 0.255, 0.125)
    for x, y, z, a in ((1.92, -0.36, 0, 0.12), (1.90, -0.35, 0.1265, 0.02), (1.95, -0.37, 0.253, 0.22)):
        carton((x, y, z), a, rifle, green, gold, "RIFLE CARTRIDGES", ".30-06", "20 SOFT POINT  180 GRAIN")
    shot = (0.37, 0.36, 0.235)
    carton((1.36, -0.28, 0), -0.14, shot, red, gold, "SHOTGUN SHELLS", "12 GA", "25 SHELLS  BUCKSHOT")

    def rows(to):
        cardboard = material("tray", (150, 122, 86), (182, 154, 114), (6, 6, 6))
        c = to(0, 0, 0)
        turn = 0.10
        box((0.31, 0.236, 0.003), c + Vector((0, 0, 0.1265)), cardboard, turn=(0, 0, turn), bevel=0)
        for i in range(5):
            for j in range(4):
                if (i, j) not in ((4, 0), (3, 0), (4, 1), (2, 0)):
                    p = to(-0.122 + i * 0.061, -0.083 + j * 0.055, 0.134)
                    pole(p - Vector((0, 0, 0.006)), p + Vector((0, 0, 0.006)), 0.0205, material("brass", (150, 112, 58), (192, 152, 86), (9, 9, 9), 0.8), sides=14)
                    pole(p, p + Vector((0, 0, 0.0068)), 0.0085, material("primer", (150, 150, 146), (186, 186, 180)), sides=10)
                else:
                    p = to(-0.122 + i * 0.061, -0.083 + j * 0.055, 0.1282)
                    pole(p, p + Vector((0, 0, 0.0008)), 0.0205, ink, sides=14)

    carton((0.72, 0.12, 0), 0.10, rifle, blue, gold, "RIFLE CARTRIDGES", ".270", "20 SOFT POINT  130 GRAIN", rows)
    for x, y, a in ((0.98, -0.22, 0.5), (1.05, -0.34, 0.2), (0.86, -0.40, 2.4)):
        cartridge((x, y, 0.0195), (math.cos(a), math.sin(a), 0))
    shell = material("shellred", (150, 34, 28), (184, 50, 40), (9, 9, 9))
    for x, y, a in ((1.24, -0.70, 0.9), (1.42, -0.66, -0.3)):
        shotshell((x, y, 0.0375), (math.cos(a), math.sin(a), 0), shell)
    shotshell((1.62, -0.62, 0), (0, 0, 1), shell)
    # A box of ear plugs would be too small to see: a rag to wipe the barrel instead
    cloth_ = material("rag", (118, 108, 92), (156, 146, 126), (4, 4, 4), 1.0, speck=0.4)
    n = 12
    f = lambda i, j: (2.12 + (i / n - 0.5) * 0.52 + 0.03 * math.sin(j * 0.9), 1.02 + (j / n - 0.5) * 0.42 + 0.03 * math.sin(i * 0.8), 0.012 + 0.020 * (1 + math.sin(i * 1.3 + j * 0.7) * math.cos(j * 1.1 - i * 0.4)))
    v = [f(i, j) for i in range(n + 1) for j in range(n + 1)]
    mesh(v, [(i * (n + 1) + j, (i + 1) * (n + 1) + j, (i + 1) * (n + 1) + j + 1, i * (n + 1) + j + 1) for i in range(n) for j in range(n)], cloth_)


def shelter():
    """A roof over the shooting benches, open to +y."""
    iron = material("iron", (34, 32, 30), (54, 50, 46), (3, 3, 3), 0.9)
    slope = math.atan2(1.8, 10)
    roof = lambda y: 9.12 + math.tan(slope) * y
    for x in (-15, -5, 5, 15):
        for y in (-5, 5):
            h = roof(y) - 0.35
            box((0.55, 0.55, h), (x, y, h / 2), wood(2, **NEWER))
            box((0.64, 0.64, 0.3), (x, y, 0.28), iron, bevel=0.02)
            # Braces, to the beam above and to the rafter
            for s in (-1, 1):
                if abs(x + s * 2) < 15.5:
                    pole((x + s * 0.1, y, h - 2.0), (x + s * 1.9, y, h - 0.05), 0.2, wood(2, **NEWER), sides=4)
            pole((x, y, h - 2.0), (x, y - math.copysign(1.9, y), roof(y - math.copysign(1.9, y)) - 0.4), 0.2, wood(2, **NEWER), sides=4)
        box((0.35, 13.0, 0.6), (x, 0, 9.02), wood(1, **NEWER), turn=(slope, 0, 0))
    for y in (-5, 5):
        box((32.4, 0.42, 0.6), (0, y, roof(y) - 0.45), wood(0, **NEWER))
    for k in range(7):
        y = -6 + 2 * k
        box((32.8, 0.42, 0.2), (0, y, roof(y) + 0.27), wood(0, **NEWER), turn=(slope, 0, 0), bevel=0.02)
    tin = material("greentin", (52, 72, 56), (78, 98, 80), (0.6, 0.6, 0.6), 0.9, speck=0.35)
    for k in range(9):
        box((3.82, 13.8, 0.07), (-15.1 + k * 3.775, 0, roof(0) + 0.44 + 0.03 * (k % 2)), tin, turn=(slope, 0, 0), bevel=0, along=1)
    # The wall behind: boards on posts, a cap, and pegs to lean rifles between
    planks = material("backwall", (102, 83, 62), (146, 122, 94), (3, 3, 0.7), 1.0, speck=0.3)
    box((30.5, 0.22, 4.6), (0, -5, 2.6), planks, bevel=0)
    box((31, 0.55, 0.16), (0, -5, 4.98), wood(0, **NEWER), bevel=0.03)
    for z in (0.75, 2.9):
        box((30.4, 0.12, 0.34), (0, -4.83, z), wood(0, **NEWER), bevel=0.02)
    for x in (-10, -8, 8, 10):
        for k in range(-2, 3):
            pole((x + k * 0.34, -4.8, 2.9), (x + k * 0.34, -4.25, 2.98), 0.05, wood(1, **OLD), sides=7)
    slab = material("slab", (124, 122, 116), (150, 148, 142), (1, 1, 1), speck=0.25)
    for x in (-10.35, 0, 10.35):
        box((10.28, 11, 0.36), (x, 0, -0.03), slab, bevel=0.04)
    # Low benches at both sides, so that the middle is free to walk and shoot from.
    bag = material("sandbag", (122, 104, 78), (158, 138, 106), (6, 6, 6), speck=0.2)
    for x in (-10.5, 10.5):
        for k in range(5):
            box((5.1 + random.uniform(-0.05, 0.05), 0.5, 0.2), (x, 1.36 + k * 0.53, 2.95), wood(0, **NEWER), bevel=0.025)
        for s in (-1, 1):
            for y in (1.45, 3.35):
                box((0.36, 0.36, 2.75), (x + s * 2, y, 1.5), wood(2, **NEWER))
            box((0.2, 2.5, 0.42), (x + s * 2.0, 2.4, 2.64), wood(1, **NEWER))
            box((0.18, 2.2, 0.36), (x + s * 2.0, 2.4, 0.75), wood(1, **NEWER))
        box((4.0, 0.2, 0.36), (x, 2.4, 0.75), wood(0, **NEWER))
        for y in (-0.27, 0.27):
            box((4, 0.5, 0.18), (x, y, 1.72), wood(0, **NEWER), bevel=0.025)
        for s in (-1, 1):
            box((0.3, 0.95, 1.5), (x + s * 1.5, 0.0, 0.88), wood(2, **NEWER))
        box((2.8, 0.18, 0.3), (x, 0, 1.3), wood(0, **NEWER))
        # Bags to rest a rifle on. What else lies there is `ammo`.
        for dx, dy, w, a, z in ((-0.6, 3.0, 1.35, 0.06, 3.27), (-0.52, 3.02, 1.05, -0.1, 3.66), (-0.6, 1.75, 0.8, 0.2, 3.24)):
            box((w, 0.62, 0.44), (x + dx, dy, z), bag, turn=(0, 0, a), bevel=0.19, segments=3)
    # A spotting scope on its legs on the left bench
    black = material("black", (26, 27, 28), (48, 48, 48), (3, 3, 3), 0.8)
    p = Vector((-11.95, 3.05, 3.05))
    for k in range(3):
        a = k * math.tau / 3 + 0.5
        pole(p + Vector((0.42 * math.cos(a), 0.42 * math.sin(a), 0)), p + Vector((0, 0, 0.62)), 0.035, black, sides=6)
    pole(p + Vector((0, -0.55, 0.70)), p + Vector((0, 0.35, 0.76)), 0.10, black, r2=0.13, sides=12)
    pole(p + Vector((0, 0.35, 0.76)), p + Vector((0, 0.72, 0.78)), 0.17, black, sides=12)
    pole(p + Vector((0, 0.70, 0.78)), p + Vector((0, 0.735, 0.78)), 0.14, glass(), sides=12)
    # A drum for empty shells and a broom in the corners
    drum = material("tindrum", (54, 70, 84), (84, 102, 116), (1, 1, 1), 0.9, speck=0.5)
    pole((13.6, -3.6, 0.15), (13.6, -3.6, 2.95), 0.92, drum, sides=22)
    for z in (0.2, 1.05, 1.95, 2.9):
        pole((13.6, -3.6, z - 0.05), (13.6, -3.6, z + 0.05), 0.97, drum, sides=22)
    pole((13.6, -3.6, 2.955), (13.6, -3.6, 2.97), 0.86, material("inside", (16, 15, 13), (28, 26, 22)), sides=22)
    pole((-14.0, -4.4, 0.9), (-13.9, -4.8, 5.4), 0.06, wood(2, **NEWER), sides=7)
    pole((-14.02, -4.33, 0.15), (-14.0, -4.4, 0.95), 0.36, material("straw", (150, 124, 70), (196, 168, 106), (8, 8, 1), 1.2), r2=0.13, sides=10)
    # The rules, painted on a board of their own
    paint = material("letters", (226, 220, 200), (240, 234, 216))
    box((19.6, 0.14, 1.35), (0, -4.80, 3.95), material("board", (40, 58, 44), (58, 78, 60), (0.6, 7, 7), 1.0, speck=0.2), bevel=0.03)
    text("KEEP YOUR MUZZLE DOWN RANGE", 1.0, (0, -4.71, 3.93), paint, (math.pi / 2, 0, math.pi))
    paper = material("paper", (206, 200, 182), (230, 225, 208), (2, 2, 2), 0.7)
    for x, z, a in ((-3.2, 2.05, 0.02), (-2.2, 2.1, -0.03), (3.0, 2.05, 0.03)):
        box((0.78, 0.03, 1.0), (x, -4.86, z), paper, turn=(0, a, 0), bevel=0)
        for k in range(6):
            box((0.52 - 0.12 * (k % 3 == 2), 0.01, 0.045), (x, -4.84, z + 0.32 - 0.12 * k), black, turn=(0, a, 0), bevel=0)


def sign():
    """It looks to -y."""
    for x in (-2.4, 2.4):
        pole((x, 0.15, -1), (x, 0.15, 5.6), 0.22, wood(2, **OLD), sides=8, rough=0.05, rings=3)
    board = material("board", (72, 52, 34), (112, 84, 56), (0.6, 7, 7), 1.0, bands=(2, 0.93), speck=0.2)
    box((6.2, 0.24, 2.8), (0, -0.12, 4.0), board, bevel=0.04)
    paint = material("letters", (226, 220, 200), (240, 234, 216))
    text("PUBLIC LAND", 0.72, (0, -0.26, 4.75), paint, (math.pi / 2, 0, 0))
    text("HUNTING AREA", 0.62, (0, -0.26, 4.05), paint, (math.pi / 2, 0, 0))
    text("BE SURE OF YOUR TARGET", 0.32, (0, -0.26, 3.3), paint, (math.pi / 2, 0, 0))


def fence():
    """Twelve feet of split rails."""
    for x in (-6, 6):
        pole((x, 0, -1.0), (x + random.uniform(-0.1, 0.1), 0, 4.6), 0.3, wood(2, **OLD), r2=0.24, sides=7, rough=0.08, rings=3)
    for i, z in enumerate((1.1, 2.4, 3.7)):
        pole((-6.5, random.uniform(-0.1, 0.1), z + random.uniform(-0.15, 0.15)), (6.5, random.uniform(-0.1, 0.1), z + random.uniform(-0.15, 0.15)), 0.21, wood(0, **OLD), sides=6, rough=0.12, rings=5)


def woodpile():
    ends = material("ends", (150, 116, 76), (194, 158, 112), (5, 5, 5), 1.0)
    for row in range(6):
        for i in range(13 - row % 2):
            x, z = -5.2 + i * 0.84 + (row % 2) * 0.42 + random.uniform(-0.05, 0.05), 0.42 + row * 0.7
            r, y = random.uniform(0.36, 0.44), random.uniform(-0.12, 0.12)
            pole((x, -0.9 + y, z), (x, 0.9 + y, z), r, wood(1, **BARK), sides=8, rough=0.06)
            pole((x, -0.93 + y, z), (x, 0.93 + y, z), r * 0.88, ends, sides=8)
    for x in (-5.8, 5.4):
        for y in (-0.6, 0.6):
            pole((x, y, -0.5), (x, y, 5.2), 0.14, wood(2, **OLD), sides=6)
    box((12.6, 3.0, 0.14), (-0.2, 0, 5.2), rust(), turn=(0.1, 0, 0))


def trough():
    hay = material("hay", (136, 116, 78), (186, 166, 122), (7, 2.2, 7), 1.5, speck=0.2)
    twine = material("twine", (110, 60, 36), (140, 80, 46))
    for (x, y, z, a) in ((-3.6, 0, 0.75, 0.1), (-3.3, 1.9, 0.75, 0.0), (-3.5, 0.9, 2.25, 0.35)):
        o = box((3.4, 1.7, 1.5), (x, y, z), hay, turn=(0, 0, a), bevel=0.12, segments=2)
        for s in (-0.8, 0.8):
            c, d = math.cos(a), math.sin(a)
            box((0.07, 1.74, 1.54), (x + s * c, y + s * d, z), twine, turn=(0, 0, a), bevel=0)
    for s in (-1, 1):
        box((6.0, 0.22, 1.2), (3.4, s * 0.95, 1.35), wood(0, **OLD), turn=(s * -0.2, 0, 0))
        box((0.22, 1.7, 1.2), (3.4 + s * 2.9, 0, 1.35), wood(1, **OLD))
        for t in (-1, 1):
            box((0.3, 0.3, 1.9), (3.4 + s * 2.3, t * 1.15, 0.9), wood(2, **OLD))
    box((5.8, 1.6, 0.15), (3.4, 0, 0.85), wood(0, **OLD))


def crag(r, squash, seed, at, detail=4, cuts=13):
    """A broken stone: a ball that planes have cut, with worn edges."""
    from mathutils import noise

    rng = random.Random(seed)
    planes = []
    for _ in range(cuts):
        n = Vector((rng.gauss(0, 1), rng.gauss(0, 1), rng.gauss(0, 0.8))).normalized()
        planes.append((n, rng.uniform(0.52, 0.90)))
    bm = bmesh.new()
    bmesh.ops.create_icosphere(bm, subdivisions=detail, radius=1)
    off = Vector((seed * 7.3, seed * 1.7, 0))
    for v in bm.verts:
        d = v.co.normalized()
        # The nearest plane; close to an edge the two flow into each other.
        k = -math.log(sum(math.exp(-26 * h / max(d.dot(n), 0.05)) for n, h in planes) + math.exp(-26 * 1.05)) / 26
        k *= 1 + 0.16 * noise.noise(d * 1.7 + off) + 0.08 * noise.noise(d * 4.1 + off) + 0.035 * noise.noise(d * 11 + off)
        # Ledges along its layers, on some sides only.
        lie = d.z * 5 + d.x * 1.2 + 0.7 * noise.noise(d * 2 + off)
        k *= 1 - 0.035 * max(0, 1 - abs(lie - round(lie)) * 7) * max(0, noise.noise(d * 1.3 - off) * 2.5)
        v.co = Vector((d.x * squash[0], d.y * squash[1], d.z * squash[2])) * r * k + Vector(at)
    d = bpy.data.meshes.new("part")
    bm.to_mesh(d)
    bm.free()
    o = bpy.data.objects.new("part", d)
    bpy.context.collection.objects.link(o)
    return own(o, material("rock", (80, 78, 73), (134, 130, 121), (1.3, 1.3, 1.3), 1.0, speck=0.4, moss=1.0))


def rock():
    crag(1.9, (1.25, 0.95, 0.80), 3, (0, 0, 0.1))
    crag(0.95, (1.1, 0.9, 0.75), 8, (2.2, 0.9, -0.1), 3)
    crag(0.5, (1.2, 0.9, 0.7), 12, (1.5, -1.6, 0.0), 3)


def boulder():
    crag(6.4, (1.2, 0.95, 0.85), 21, (0, 0, 1.0), 5, 15)
    for i, (x, y, r) in enumerate(((6.2, 1.5, 1.7), (-4.4, 4.6, 1.3), (2.0, -5.4, 1.1), (5.0, -3.2, 0.6))):
        crag(r, (1.2, 1, 0.78), 31 + i, (x, y, -0.2), 4 if r > 1.2 else 3)


def slab():
    """Big flat stones, as they lie in a creek."""
    crag(4.2, (1.45, 0.95, 0.42), 45, (0, 0, 0.5), 4, 15)
    crag(2.3, (1.3, 0.9, 0.50), 46, (4.6, 2.2, 0.1), 4, 13)
    crag(1.3, (1.2, 0.9, 0.55), 47, (-4.4, -2.5, 0.0), 3)
    crag(0.7, (1.2, 1.0, 0.60), 48, (3.0, -3.0, 0.0), 3)


def stone_wall():
    """Ten feet of a wall of flat field stones without mortar, as old farms have them, half fallen here and there."""
    seed = 60
    z = -0.9
    for row in range(6):
        high = random.uniform(0.62, 0.78)
        thick = 1.35 - 0.09 * row
        x = -5.1 + random.uniform(0, 0.5)
        while x < 4.9:
            w = random.uniform(0.95, 2.1) if row < 5 else random.uniform(1.3, 2.4)
            if row < 5 or random.random() < 0.72:
                seed += 1
                # Two beside each other, or one that goes through.
                for side in ((-1, 1) if row < 4 and random.random() < 0.55 else (0,)):
                    crag(1, (w * 0.66, thick * (0.62 if side else 1.12), high * 0.74), seed + 50 * side, (x + w / 2, side * thick * 0.52 + random.uniform(-0.1, 0.1), z + high / 2), 3 if not side else 2, 9)
            x += w
        z += high * 0.92
    for i in range(3):
        crag(random.uniform(0.4, 0.75), (1.2, 0.9, 0.6), 200 + i, (random.uniform(-4, 4), random.choice((-1, 1)) * random.uniform(1.8, 2.8), 0.05), 2)


def trunk(way, m, sides=18, seed=0, bumps=0.05, shape=None, moss_side=None):
    """A piece of a tree along points with their radii. Returns its first and its last ring.
    `shape`: how far out it goes at an angle and a part of the way."""
    from mathutils import noise

    v, long, rings = [], [0.0], len(way)
    x = None
    for j, (p, r) in enumerate(way):
        p = Vector(p)
        d = (Vector(way[min(j + 1, rings - 1)][0]) - Vector(way[max(j - 1, 0)][0])).normalized()
        x = d.orthogonal().normalized() if x is None else (x - d * x.dot(d)).normalized()
        y = d.cross(x)
        if j:
            long.append(long[-1] + (p - Vector(way[j - 1][0])).length)
        for i in range(sides):
            w = i / sides * math.tau
            out = x * math.cos(w) + y * math.sin(w)
            k = 1 + bumps * (noise.noise(out * 1.4 + p * 0.45 + Vector((seed, 0, 0))) * 1.6 + noise.noise(out * 4 + p * 1.3 + Vector((seed, 0, 0))))
            k *= shape(w, j / (rings - 1)) if shape else 1
            v.append(p + out * r * k)
    f = [(j * sides + i, j * sides + (i + 1) % sides, (j + 1) * sides + (i + 1) % sides, (j + 1) * sides + i) for j in range(rings - 1) for i in range(sides)]
    o = mesh(v, f, m)
    d = o.data
    uv, p, q = d.uv_layers["fine"], random.random(), random.random()
    whole = max(1, round(math.tau * max(r for _, r in way) / 4 * 2)) / 2
    for g in d.polygons:
        at = [d.loops[l].vertex_index for l in g.loop_indices]
        turns = [i % sides for i in at]
        for l, i, w in zip(g.loop_indices, at, turns):
            w = w + sides if w == 0 and max(turns) > sides / 2 else w
            uv.data[l].uv = (w / sides * whole + p, long[i // sides] / 4 + q)
    return v[:sides], v[-sides:]


def sawn(ring, m, lift=0.0, up=None):
    """The flat end of a log inside a ring of points, with its year rings."""
    n = len(ring)
    c = sum(ring, Vector()) / n + (up or Vector()) * lift
    o = mesh([*ring, c], [(i, (i + 1) % n, n) for i in range(n)], m)
    d, a = o.data, random.random() * math.tau
    for g in d.polygons:
        d.attributes["kind"].data[g.index].value = FINE["Rings"]
        at = [d.loops[l].vertex_index for l in g.loop_indices]
        for l, i in zip(g.loop_indices, at):
            w, r = i / n * math.tau + a, 0.0 if i == n else 0.47
            d.uv_layers["fine"].data[l].uv = (0.5 + r * math.cos(w), 0.5 + r * math.sin(w))
    return o


def splinters(at, along, r, m, count, high, line=None):
    """Torn fibres that stand out of broken wood."""
    x = along.orthogonal().normalized()
    y = along.cross(x)
    for k in range(count):
        a, q = random.random() * math.tau, r * math.sqrt(random.random())
        p = at + (x * math.cos(a) + y * math.sin(a)) * q if line is None else at + line * random.uniform(-1, 1)
        h, w = high * random.uniform(0.35, 1.0), r * random.uniform(0.10, 0.26)
        lean = Vector((random.uniform(-0.12, 0.12), random.uniform(-0.12, 0.12), random.uniform(-0.12, 0.12)))
        pole(p - along * 0.3, p + (along + lean) * h, w, m, r2=w * 0.12, sides=4)


cutwood = lambda: material("cutwood", (140, 110, 76), (188, 156, 114), (4, 4, 4), 1.0, speck=0.25)
rind = lambda moss=0.8: material("rind" if moss else "rindy", RIND["dark"], RIND["light"], (1.8, 1.8, 1.8), 1.0, speck=0.35, moss=moss)


def stump():
    high = 2.2
    def shape(w, t):
        root = (0.5 + 0.5 * math.cos(w * 3 + 0.7)) ** 2.2 + 0.7 * (0.5 + 0.5 * math.cos(w * 2 + 2.9)) ** 4
        return 1 + (1 - t) ** 1.7 * (0.30 + 1.5 * root) + 0.035 * math.cos(w * 5 + 1)
    way = [((0, 0, -0.8 + (high + 0.8) * j / 9), 1.12 - 0.07 * j / 9) for j in range(10)]
    _, top = trunk(way, rind(), 30, 5, 0.07, shape)
    # Felled from both sides: two levels, and a line of torn wood between them.
    for p in top:
        p.z = high + (0.16 if p.y > 0.18 else 0.0) + p.x * 0.05
    inner = [Vector((p.x * 0.9, p.y * 0.9, p.z)) for p in top]
    n = len(top)
    mesh([*top, *inner], [(i, (i + 1) % n, n + (i + 1) % n, n + i) for i in range(n)], rind(0))
    sawn(inner, cutwood())
    splinters(Vector((0, 0.18, high)), Vector((0, 0, 1)), 0.40, cutwood(), 9, 0.42, Vector((0.6, 0, 0)))
    for x, y, r in ((1.9, 0.6, 0.22), (-1.5, -1.3, 0.16)):
        crag(r, (1.3, 1, 0.6), int(r * 100), (x, y, 0.05), 2, 8)


def log():
    bend = lambda t: (-9 + 19 * t, 0.35 * math.cos(t * 5.2), 0.80 + 0.16 * math.sin(t * 3.1) - 0.32 * t * t)
    size = lambda t: 1.08 - 0.42 * t - 0.12 * t ** 4 + 0.22 * max(0, 0.08 - t) / 0.08
    way = [(bend(j / 26), size(j / 26)) for j in range(27)]
    first, last = trunk(way, rind(), 20, 3, 0.09)
    ends = [Vector(p) for p, _ in way]
    # Sawn off at the thick end.
    back = (ends[0] - ends[1]).normalized()
    sawn(first, cutwood(), 0.02, back)
    # Broken at the other.
    along = (ends[-1] - ends[-2]).normalized()
    sawn(last, cutwood(), -0.35, along)
    splinters(ends[-1] - along * 0.1, along, 0.42, cutwood(), 17, 1.0)
    # What is left of its branches: some broken off short, some with twigs.
    for t, a, long, r in ((0.16, 0.5, 0.35, 0.26), (0.31, 1.9, 0.5, 0.2), (0.43, 1.2, 2.6, 0.23), (0.55, -0.9, 0.4, 0.2), (0.63, 2.3, 2.1, 0.19), (0.75, 0.7, 2.7, 0.17), (0.84, 2.0, 0.5, 0.13), (0.92, 1.0, 1.5, 0.11)):
        p = Vector(bend(t))
        d = Vector((0.55, math.cos(a), math.sin(a))).normalized()
        p0 = p + d * size(t) * 0.7
        knee = p0 + d * (size(t) * 0.3 + long * 0.5)
        tip = knee + (d + Vector((0.3, random.uniform(-0.4, 0.4), 0.15))).normalized() * long * 0.5
        _, end = trunk([(p0, r * 1.7), (p0 + d * size(t) * 0.36, r * 1.12), (knee, r * 0.9), (tip, r * (0.75 if long < 1 else 0.4))], rind(), 9, t * 40, 0.10)
        sawn(end, cutwood())
        if long < 1:
            splinters(tip, (tip - knee).normalized(), r * 0.7, cutwood(), 4, 0.28)
        else:
            for s in (-1, 1):
                q = knee.lerp(tip, 0.45)
                e = q + (d + Vector((0.5, s * 0.8, 0.2))).normalized() * long * 0.38
                pole(q, e, r * 0.38, rind(0), r2=r * 0.12, sides=6)
    # Mushrooms like small shelves on its side
    cap = material("cap", (150, 128, 96), (206, 188, 156), (6, 6, 6), 1.0)
    for k in range(7):
        t = 0.19 + 0.013 * k + random.uniform(-0.01, 0.01)
        a = random.uniform(-0.15, 0.75)
        p = Vector(bend(t)) + Vector((0, math.cos(a), math.sin(a))) * size(t) * 0.99
        pole(p, p + Vector((0, 0, 0.05)), random.uniform(0.13, 0.26), cap, r2=0.09, sides=9)


def firewood(x, z, r, m_ends, turn=None):
    """One piece of the pile, along y: round, or split if it is `turn`ed."""
    y0, y1 = -0.95 + random.uniform(-0.13, 0.13), 0.95 + random.uniform(-0.13, 0.13)
    if turn is None:
        ring = lambda y, k: [Vector((x + r * k[i] * math.cos(i / 12 * math.tau), y, z + r * k[i] * math.sin(i / 12 * math.tau))) for i in range(12)]
        a, b = trunk([((x, y0, z), r), ((x, 0, z), r), ((x, y1, z), r)], rind(0), 12, x * 9 + z, 0.07)
        sawn(a, m_ends)
        sawn(b, m_ends)
        return
    # A quarter or a third of a thicker log, whose bark is on one side.
    big, half = r * 1.62, random.uniform(0.72, 0.95)
    c, s = math.cos(turn), math.sin(turn)
    arc = [(big * math.cos(half * k / 2), big * math.sin(half * k / 2)) for k in range(-2, 3)]
    mid = big * 0.62
    spin = lambda q: (x + (q[0] - mid) * c - q[1] * s, z + (q[0] - mid) * s + q[1] * c)
    flat_ = [(0.0, 0.0), *arc]
    o = prism([spin(q) for q in flat_], y0, y1, m_ends, along=1)
    d = o.data
    n = len(flat_)
    for g in d.polygons:
        at = [d.loops[l].vertex_index for l in g.loop_indices]
        if len(at) == n:
            d.attributes["kind"].data[g.index].value = FINE["Rings"]
            for l, i in zip(g.loop_indices, at):
                q = flat_[i % n]
                d.uv_layers["fine"].data[l].uv = (0.5 + 0.47 * q[0] / big, 0.5 + 0.47 * q[1] / big)
    prism([spin((q[0] * k, q[1] * k)) for k, row in ((0.99, arc), (1.07, arc[::-1])) for q in row], y0 + 0.03, y1 - 0.03, rind(0), along=1)


def woodpile():
    ends = [material(f"ends{'' if k == 0 else k}", d, l, (5, 5, 5), 1.0, speck=0.2) for k, (d, l) in enumerate((((158, 124, 84), (204, 170, 124)), ((130, 104, 76), (174, 146, 112)), ((118, 106, 92), (158, 146, 130))))]
    # The dark between the pieces
    box((9.7, 1.1, 3.7), (-0.35, 0, 2.1), material("inside", (16, 15, 13), (28, 26, 22)), bevel=0)
    for y in (-0.6, 0.6):
        box((11.6, 0.3, 0.3), (-0.2, y, 0.12), wood(0, **OLD))
    for row in range(6):
        x = -5.25 + random.uniform(0, 0.2) + (row % 2) * 0.25
        while x < 4.65:
            r = random.uniform(0.33, 0.43)
            z = 0.62 + row * 0.70 + random.uniform(-0.04, 0.04)
            firewood(x + r, z, r, random.choice(ends), None if random.random() < 0.42 else random.randrange(4) * math.pi / 2 + random.uniform(-0.35, 0.35) + math.pi / 4)
            x += 2 * r + 0.02
    for x in (-5.8, 5.4):
        for y in (-0.75, 0.75):
            pole((x, y, -0.6), (x, y, 5.25 - 0.1 * y), 0.15, wood(2, **BARK), sides=10, rough=0.05, rings=5)
        box((0.24, 2.3, 0.26), (x, 0, 5.1), wood(1, **OLD), turn=(-0.1, 0, 0))
        pole((x, -0.75, 0.5), (x, 0.75, 4.6), 0.08, wood(2, **OLD), sides=7)
    for y in (-0.95, 0.95):
        box((12.4, 0.22, 0.24), (-0.2, y, 5.32 - 0.1 * y), wood(0, **OLD))
    tin = material("tin", (96, 88, 80), (142, 134, 124), (0.7, 0.7, 0.7), 1.0, speck=0.5)
    for k in range(4):
        box((3.35, 3.3, 0.07), (-4.85 + k * 3.1, 0, 5.49 + 0.02 * (k % 2)), tin, turn=(-0.1, 0, random.uniform(-0.01, 0.01)), bevel=0, along=1)
    # A block to split on, with the axe still in it, and what flew off
    at = Vector((3.6, -3.0, 0))
    _, top = trunk([(at + Vector((0, 0, z)), r) for z, r in ((-0.4, 0.95), (0.1, 0.9), (0.8, 0.85), (1.45, 0.86))], rind(0), 18, 4, 0.05)
    sawn(top, ends[1])
    iron = material("iron", (70, 70, 70), (120, 120, 118), (3, 3, 3), 0.9)
    v = [(-0.05, 0.28, 1.95), (0.05, 0.28, 1.95), (0.05, 0.28, 1.62), (-0.05, 0.28, 1.62), (-0.008, -0.42, 2.04), (0.008, -0.42, 2.04), (0.008, -0.44, 1.38), (-0.008, -0.44, 1.38)]
    o = mesh([at + Matrix.Rotation(1.0, 3, "Z") @ Matrix.Rotation(0.5, 3, "X") @ (Vector(q) * 1.0 - Vector((0, 0, 1.4))) * 0.92 + Vector((0, 0.05, 1.48)) for q in v], [(0, 1, 2, 3), (4, 5, 6, 7), (0, 1, 5, 4), (2, 3, 7, 6), (1, 2, 6, 5), (0, 3, 7, 4)], iron)
    turn = Matrix.Rotation(1.0, 3, "Z")
    pole(at + turn @ Vector((0, 0.02, 1.72)), at + turn @ Vector((0.05, 1.45, 3.7)), 0.075, wood(2, **NEWER), r2=0.06, sides=8, rings=2)


ALL = {"Cabin": cabin, "Barn": barn, "TreeStand": blind, "RangeShack": shelter, "RangeAmmo": ammo, "Sign": sign, "Fence": fence, "Woodpile": woodpile, "Trough": trough, "Rock": rock, "Boulder": boulder, "Slab": slab, "StoneWall": stone_wall, "Stump": stump, "Log": log}


# ---- Insides: drawn only from close by, and lit by what comes in through the openings and by lamps

def lit(x, y, z, power, r=0.1, colour=(1.0, 0.74, 0.44)):
    """A flame, for the light in the pictures only."""
    d = bpy.data.lights.new("flame", "POINT")
    d.energy, d.shadow_soft_size, d.color = power * 0.3, r, colour
    o = bpy.data.objects.new("flame", d)
    o.location = (x, y, z)
    lights.append(o)


def straw_on(x, y, z, rx, ry, high=0.02, seed=0):
    """Loose straw on a floor, in a heap if it is high."""
    m = material("straw", (146, 122, 72), (196, 170, 112), (9, 9, 9), 1.5, speck=0.3)
    # Stalks lie all over the place, most in the middle.
    v, f = [], []
    for i in range(int(60 + 30 * rx * ry)):
        w, t, d = random.uniform(0, math.tau), random.random() ** 0.8 * 1.25, random.uniform(0, math.tau)
        q = Vector((x + rx * t * math.cos(w), y + ry * t * math.sin(w), z + 0.012 + max(0, high * (1 - t * t)) + random.uniform(0, 0.03)))
        along, wide = Vector((math.cos(d), math.sin(d), 0)) * random.uniform(0.12, 0.38), Vector((-math.sin(d), math.cos(d), 0)) * random.uniform(0.012, 0.022)
        k = len(v)
        v += [q - along - wide, q + along - wide, q + along + wide + Vector((0, 0, 0.02)), q - along + wide]
        f.append((k, k + 1, k + 2, k + 3))
    o = mesh(v, f, m, along=0)
    for p in o.data.polygons:
        if p.normal.z < 0:
            p.flip()
    if high < 0.05:
        return
    n, rings = 18, 4 if high > 0.1 else 2
    v = [(x, y, z + high)]
    for k in range(1, rings + 1):
        t = k / rings
        for i in range(n):
            w = i / n * math.tau
            q = t * (1 + 0.32 * noise_at(w, seed + k * 0.1) * t)
            v.append((x + rx * q * math.cos(w), y + ry * q * math.sin(w), z + 0.004 + high * (1 - t * t) * random.uniform(0.75, 1.15)))
    f = [(0, 1 + i, 1 + (i + 1) % n) for i in range(n)]
    for k in range(rings - 1):
        a, b = 1 + k * n, 1 + (k + 1) * n
        f += [(a + i, b + i, b + (i + 1) % n, a + (i + 1) % n) for i in range(n)]
    o = mesh(v, f, m, along=0)
    if sum(p.normal.z for p in o.data.polygons) < 0:
        o.data.flip_normals()


def noise_at(w, seed):
    return noise.noise(Vector((math.cos(w) * 1.4, math.sin(w) * 1.4, seed * 7.3)))


def pail(x, y, z, r=0.42, h=0.85):
    zinc = material("zinc", (120, 124, 126), (156, 160, 162), (2, 2, 2), 0.9, speck=0.2)
    pole((x, y, z), (x, y, z + h), r * 0.76, zinc, r2=r, sides=14)
    pole((x, y, z + h - 0.02), (x, y, z + h + 0.02), r * 0.86, material("dark", (20, 19, 17), (34, 31, 28)), sides=14)


def barrel(x, y, z, r=0.95, h=2.9):
    iron = material("iron", (34, 32, 30), (54, 50, 46), (3, 3, 3), 0.9)
    pole((x, y, z), (x, y, z + h / 2), r * 0.84, wood(2, **OLD), r2=r, sides=16)
    pole((x, y, z + h / 2), (x, y, z + h), r, wood(2, **OLD), r2=r * 0.84, sides=16)
    for t in (0.08, 0.3, 0.7, 0.92):
        q = r * (0.84 + 0.16 * (1 - abs(t - 0.5) * 2)) + 0.02
        pole((x, y, z + h * t - 0.07), (x, y, z + h * t + 0.07), q, iron, sides=16)


def sack(x, y, z, turn, m, size=(1.9, 1.15, 0.55)):
    box(size, (x, y, z + size[2] / 2), m, turn=(random.uniform(-0.05, 0.05), random.uniform(-0.05, 0.05), turn), bevel=0.24, segments=3)


def tool(at, high, kind, side=1):
    """Leans or hangs flat before a wall that looks to x, `side` being its direction."""
    x, y, z = at
    iron = material("iron", (34, 32, 30), (54, 50, 46), (3, 3, 3), 0.9)
    pole((x, y, z), (x, y + 0.05, z + high), 0.055, wood(2, **NEWER), sides=7)
    if kind == "fork":
        box((0.07, 0.8, 0.09), (x, y, z), iron, bevel=0.02)
        for k in range(4):
            pole((x, y - 0.36 + k * 0.24, z), (x + side * 0.12, y - 0.33 + k * 0.22, z - 1.0), 0.03, iron, r2=0.012, sides=5)
    elif kind == "shovel":
        box((0.05, 0.75, 1.0), (x, y, z - 0.45), iron, turn=(0, side * 0.1, 0), bevel=0.02)
    elif kind == "rake":
        box((0.12, 2.1, 0.13), (x, y, z), wood(1, **OLD), bevel=0.02)
        for k in range(10):
            pole((x, y - 0.95 + k * 0.21, z), (x + side * 0.4, y - 0.95 + k * 0.21, z - 0.05), 0.025, wood(0, **OLD), sides=5)
    elif kind == "scythe":
        for k in range(6):
            a, b = k / 6, (k + 1) / 6
            box((0.04, 0.46, 0.26 * (1.15 - a)), (x, y - 0.2 - 2.4 * (a + b) / 2, z + 0.1 - 0.5 * a * a), material("blade", (110, 108, 104), (150, 148, 142), (2, 2, 2)), turn=(0.18 + 0.3 * a, 0, 0), bevel=0)
        pole((x, y + 0.02, z + high * 0.55), (x + side * 0.55, y + 0.05, z + high * 0.6), 0.05, wood(0, **NEWER), sides=6)
    elif kind == "broom":
        for k in range(9):
            pole((x, y, z + 0.1), (x + side * random.uniform(0, 0.15), y - 0.4 + k * 0.1, z - 1.0), 0.05, material("straw", (146, 122, 72), (196, 170, 112)), sides=4)


def rope(x, y, z, r, m, side=1):
    """A coil on a peg in a wall that looks to x."""
    for j in range(4):
        q, n = r - 0.05 * j, 16
        ring = [Vector((x + side * (0.07 + 0.045 * j), y + q * 0.8 * math.cos(i / n * math.tau), z - r + q * 1.15 * math.sin(i / n * math.tau))) for i in range(n)]
        for i in range(n):
            pole(ring[i], ring[(i + 1) % n], 0.05, m, sides=5)
    pole((x, y, z + 0.1), (x + side * 0.5, y, z + 0.16), 0.07, wood(0, **OLD), sides=7)


def barn_inside():
    global INDOORS
    INDOORS = True
    w, l, side, f = 32, 44, 13, 1.12
    old = lambda a: wood(a, **OLD)
    iron = material("iron", (34, 32, 30), (54, 50, 46), (3, 3, 3), 0.9)
    planks = material("planks", (104, 92, 76), (146, 130, 108), (2.2, 2.2, 0.5), 1.2, speck=0.4)
    planks_y = material("planksy", (104, 92, 76), (146, 130, 108), (2.2, 2.2, 0.5), 1.2, speck=0.4)
    # The walls from inside, and the roof on its frame
    side_z = f + (side - f) / 2
    for s in (-1, 1):
        o = box((0.1, l - 0.4, side - f + 0.4), (s * (w / 2 - 0.22), 0, side_z - 0.2), planks_y, bevel=0)
        for h in barn_side_holes(s):
            cut(o, h)
        for (x0, z0), (x1, z1) in (((w / 2 - 0.1, side - 0.75), (9.5, 20.75)), ((9.5, 20.75), (0, 26.75))):
            a = math.atan2(z1 - z0, x0 - x1)
            long = math.hypot(x1 - x0, z1 - z0)
            box((long, l - 0.2, 0.1), (s * (x0 + x1) / 2, 0, (z0 + z1) / 2), planks, turn=(0, s * a, 0), bevel=0, along=1)
            for i in range(12):
                box((long, 0.24, 0.5), (s * (x0 + x1) / 2 - s * 0.3 * math.sin(a), -l / 2 + 0.4 + i * (l - 0.8) / 11, (z0 + z1) / 2 - 0.3 * math.cos(a)), old(0), turn=(0, s * a, 0), bevel=0)
        for i in range(13):
            y = -l / 2 + 0.5 + i * (l - 1) / 12
            if min(abs(y - q) for q in (-13, 0, 13)) > 1.6:
                box((0.42, 0.3, side - f - 0.4), (s * (w / 2 - 0.46), y, side_z), old(2), bevel=0)
        box((0.55, l - 0.5, 0.55), (s * (w / 2 - 0.5), 0, side - 0.75), old(1), bevel=0.04)
        box((0.6, l - 0.5, 0.65), (s * 8.7, 0, 20.35), old(1), bevel=0.04)
        for z in (4.6, 9.3):
            for y0, y1 in ((-21.8, -14.5), (-11.5, -1.5), (1.5, 11.5), (14.5, 21.8)):
                box((0.25, y1 - y0, 0.4), (s * (w / 2 - 0.42), (y0 + y1) / 2, z), old(1), bevel=0)
    outline = [(-w / 2 + 0.2, f - 0.4), (w / 2 - 0.2, f - 0.4), (w / 2 - 0.2, side - 0.7), (9.4, 20.7), (0, 26.6), (-9.4, 20.7), (-w / 2 + 0.2, side - 0.7)]
    for y in (-l / 2 + 0.22, l / 2 - 0.22):
        o = prism(outline, y - 0.05, y + 0.05, planks)
        cut(o, hole((6.3, 2, 11.4), (-3.1, y, 6.0)) if y < 0 else hole((4.4, 2, 7.8), (-3.2, y, 4.7)))
        for x, z, h in GAPS_FRONT[y > 0]:
            cut(o, hole((0.09, 2, h), (x, y, z)))
        q = y - math.copysign(0.2, y)
        for x in (-12.2, 0.5, 4.5, 8.7, 12.2) if y < 0 else (-12.2, -8.7, 0.5, 4.5, 8.7, 12.2):
            top = 20.7 - (abs(x) - 9.4) * 1.31 if abs(x) > 9.4 else 26.6 - abs(x) * 0.628
            box((0.32, 0.36, top - f), (x, q, (top + f) / 2), old(2), bevel=0)
        box((w - 1, 0.36, 0.5), (0, q, 13.0), old(0), bevel=0)
    frames = (-21.2, -10.7, 0, 10.7, 21.2)
    for y in frames:
        box((w - 0.9, 0.62, 0.75), (0, y, 12.5), old(0), bevel=0.05)
        for s in (-1, 1):
            box((0.7, 0.7, 20.1 - f), (s * 8.7, y, (20.1 + f) / 2), old(2), bevel=0.05)
            for t in (-1, 1):
                pole((s * 8.7, y, 10.4), (s * 8.7 + t * 2.0, y, 12.3), 0.24, old(2), sides=4)
                if abs(y + t * 2) < 21.5:
                    pole((s * 8.7, y, 18.2), (s * 8.7, y + t * 2.0, 20.2), 0.24, old(2), sides=4)
        box((17.2, 0.45, 0.55), (0, y, 20.0), old(0), bevel=0.04)
    # Planks of the floor
    for i in range(26):
        x = -w / 2 + 0.85 + i * 1.212
        cuts = sorted(random.uniform(-17, 17) for _ in range(2))
        for a, b in zip([-l / 2 + 0.2, *cuts], [*cuts, l / 2 - 0.2]):
            box((1.18, b - a - 0.03, 0.2), (x, (a + b) / 2, f - 0.1 + random.uniform(-0.012, 0.012)), wood(1, **OLD), bevel=0.025)
    box((w - 0.4, l - 0.4, 0.1), (0, 0, f - 0.22), material("dark", (20, 19, 17), (34, 31, 28)), bevel=0)
    # Lofts with hay, one of them half as long
    for s, y0, y1 in ((1, -10.7, 21.6), (-1, 5.0, 21.6)):
        for i in range(6):
            box((1.13, y1 - y0, 0.16), (s * (9.2 + i * 1.18), (y0 + y1) / 2, 13.02), wood(1, **OLD), bevel=0)
        for y in np.arange(y0 + 0.2, y1, 2.6):
            box((7.2, 0.26, 0.6), (s * 12.1, y, 12.62), old(0), bevel=0)
        box((0.3, y1 - y0, 0.75), (s * 8.55, (y0 + y1) / 2, 12.7), old(1), bevel=0.03)
    for y in np.arange(-3.5, 20.5, 1.72):
        for k in range(random.choice((1, 2, 2, 3))):
            hay(random.uniform(11.6, 12.2), y, 13.8 + k * 1.34, random.uniform(-0.06, 0.06), 14)
    for y in np.arange(9.0, 20.5, 1.75):
        hay(-12.0 + random.uniform(-0.3, 0.3), y, 13.8, random.uniform(-0.08, 0.08), 14)
    straw_on(11.5, -7.5, 13.1, 2.4, 2.2, 0.8, 1)
    # A ladder up there
    a, b = Vector((8.0, -13.8, f)), Vector((8.6, -11.0, 15.6))
    for d in (-0.8, 0.8):
        pole(a + Vector((d, 0, 0)), b + Vector((d, 0, 0)), 0.12, wood(2, **NEWER), sides=7)
    for i in range(1, 14):
        c = a.lerp(b, i / 14)
        pole(c - Vector((0.8, 0, 0)), c + Vector((0.8, 0, 0)), 0.065, wood(0, **NEWER), sides=6)
    # Stalls on the right; the first is open
    for y in (-10.7, 0, 10.7):
        for k in range(5):
            box((6.7, 0.14, 0.86), (12.2, y, f + 0.55 + k * 0.92), wood(0, **OLD), bevel=0.02)
        box((6.9, 0.3, 0.2), (12.2, y, f + 5.05), old(0), bevel=0.03)
    for y0, y1, gate in ((-10.7, 0, 1), (0, 10.7, 0), (10.7, 21.2, 0)):
        for a, b in ((y0 + 0.3, y0 + 3.0), (y1 - 3.0, y1 - 0.3)):
            for k in range(4):
                box((0.14, b - a, 0.86), (8.7, (a + b) / 2, f + 0.55 + k * 0.92), wood(1, **OLD), bevel=0.02)
        for y in (y0 + 3.0, y1 - 3.0):
            box((0.42, 0.42, 5.0), (8.7, y, f + 2.5), old(2), bevel=0.03)
        m, long = (y0 + y1) / 2, y1 - y0 - 6.5
        turn = 1.9 if gate else 0.0
        at = lambda v, z: Vector((8.6 - math.sin(turn) * v, y0 + 3.2 + math.cos(turn) * v, f + z))
        for z in (0.7, 1.9, 3.1, 4.2):
            box((0.13, long, 0.62), at(long / 2, z), wood(1, **NEWER), turn=(0, 0, turn), bevel=0.02)
        for v in (0.25, long - 0.25):
            box((0.24, 0.4, 4.2), at(v, 2.45), wood(2, **NEWER), turn=(0, 0, turn), bevel=0.02)
        p, q = at(0.3, 0.8), at(long - 0.3, 4.1)
        pole(p - Vector((0.12, 0, 0)), q - Vector((0.12, 0, 0)), 0.14, wood(2, **NEWER), sides=4)
        straw_on(12.3, m, f, 3.0, 4.0, 0.16, y0)
        # A manger under the window
        box((1.3, 3.4, 0.14), (15.0, m + 3.2, f + 1.9), old(1), bevel=0.02)
        box((0.14, 3.4, 1.1), (14.35, m + 3.2, f + 2.4), old(1), bevel=0.02)
        for t in (-1.7, 1.7):
            box((1.3, 0.14, 2.9), (15.0, m + 3.2 + t, f + 1.45), old(2), bevel=0.02)
        pail(9.6, y0 + 1.4, f)
    # Feed in the corner at the right of the door
    burlap = material("burlap", (138, 116, 82), (174, 150, 112), (7, 7, 7), 1.1, speck=0.25)
    for i, (x, y, z) in enumerate(((14.4, -19.6, 0), (14.3, -18.2, 0), (14.5, -16.9, 0), (14.4, -18.9, 0.5), (14.4, -17.6, 0.5), (14.4, -18.2, 1.0))):
        sack(x, y, f + z, random.uniform(-0.12, 0.12), burlap)
    barrel(11.4, -20.0, f)
    barrel(9.8, -20.1, f, 0.8, 2.4)
    tinny = material("zinc", (120, 124, 126), (156, 160, 162), (2, 2, 2), 0.9, speck=0.2)
    for x, y in ((14.9, -14.9 - 0.2), (13.8, -14.9), (14.4, -13.9 - 0.3)):
        pole((x, y, f), (x, y, f + 1.5), 0.45, tinny, sides=14)
        pole((x, y, f + 1.5), (x, y, f + 1.95), 0.45, tinny, r2=0.26, sides=14)
        pole((x, y, f + 1.95), (x, y, f + 2.2), 0.32, tinny, sides=14)
    # The workbench under the window at the left
    for k in range(4):
        box((0.62, 8.2, 0.24), (-15.0 + k * 0.63, -13.2, f + 3.0), wood(1, **OLD), bevel=0.03)
    for y in (-16.9, -13.2, -9.5):
        for x in (-15.0, -13.1):
            box((0.42, 0.42, 2.9), (x, y, f + 1.45), old(2), bevel=0.03)
        box((2.2, 0.24, 0.4), (-14.05, y, f + 2.65), old(0), bevel=0.02)
    box((2.1, 7.6, 0.14), (-14.05, -13.2, f + 0.8), old(1), bevel=0.02)
    box((0.5, 0.7, 0.55), (-13.0, -15.6, f + 3.4), iron, bevel=0.05)
    pole((-13.6, -15.6, f + 3.4), (-12.4, -15.6, f + 3.4), 0.09, iron, sides=8)
    pole((-12.4, -16.0, f + 3.4), (-12.4, -15.2, f + 3.4), 0.05, iron, sides=6)
    red_box = material("toolbox", (98, 40, 32), (128, 60, 48), (2, 2, 2), 1.0, speck=0.4)
    box((0.9, 1.9, 0.8), (-14.6, -10.6, f + 3.52), red_box, turn=(0, 0, 0.1), bevel=0.04)
    pole((-14.6, -11.3, f + 4.15), (-14.6, -9.9, f + 4.15), 0.06, iron, sides=6)
    box((0.75, 1.3, 0.62), (-14.4, -17.1, f + 3.43), old(1), turn=(0, 0, -0.2), bevel=0.03)
    for k in range(3):
        pole((-13.4 + 0.42 * k, -11.9 - 0.2 * k, f + 3.12), (-13.4 + 0.42 * k, -11.9 - 0.2 * k, f + 3.75), 0.17, tinny, sides=10)
    for x, y, z in ((-14.0, -15.0, 1.3), (-14.2, -12.6, 1.2)):
        box((1.4, 1.5, 0.95), (x, y, f + z + 0.05), old(1), turn=(0, 0, 0.06), bevel=0.03)
    # A saw and hammers over it
    wall = -15.45
    box((0.12, 3.0, 2.2), (wall + 0.1, -17.9, 7.4), old(1), bevel=0.02)
    mesh([(wall + 0.2, -19.0, 7.2), (wall + 0.2, -16.9, 7.0), (wall + 0.2, -16.9, 7.25), (wall + 0.2, -19.0, 7.75), (wall + 0.24, -19.0, 7.2), (wall + 0.24, -16.9, 7.0), (wall + 0.24, -16.9, 7.25), (wall + 0.24, -19.0, 7.75)], [(0, 1, 2, 3), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)], material("blade", (110, 108, 104), (150, 148, 142), (2, 2, 2)), bevel=0)
    box((0.12, 0.5, 0.8), (wall + 0.22, -19.15, 7.5), wood(2, **NEWER), bevel=0.05)
    for y in (-18.6, -17.9, -17.2):
        pole((wall + 0.25, y, 7.95), (wall + 0.25, y, 8.4), 0.05, wood(2, **NEWER), sides=6)
        box((0.16, 0.42, 0.16), (wall + 0.25, y, 8.44), iron, bevel=0.02)
    # Tools along the wall at the left, and what else gathers in a barn
    for y, high, kind in ((-7.4, 4.6, "fork"), (-6.2, 4.4, "shovel"), (-4.4, 5.0, "rake"), (-2.7, 4.9, "broom")):
        tool((wall + 0.35, y, f + 1.15), high, kind)
    tool((wall + 0.35, 5.4, 7.0), 4.6, "scythe")
    hemp = material("twine", (128, 104, 66), (162, 136, 92), (4, 4, 4))
    rope(wall, 6.8, 8.0, 0.85, hemp)
    rope(8.3, -10.7, 9.2, 0.8, hemp, -1)
    # A saddle on a rail
    box((3.2, 0.3, 0.3), (-13.6, 3.6, f + 3.6), old(0), bevel=0.03)
    pole((-12.1, 3.6, f), (-12.1, 3.6, f + 3.5), 0.16, old(2), sides=8)
    leather = material("leather", (70, 42, 26), (104, 66, 42), (3, 3, 3), 1.0, speck=0.3)
    n = 9
    for i in range(n):
        t = (i - (n - 1) / 2) / ((n - 1) / 2)
        a = t * 1.35
        box((1.75 - 0.35 * abs(t), 0.34, 0.12), (-13.1, 3.6 + 1.0 * math.sin(a), f + 3.0 + 1.0 * math.cos(a)), leather, turn=(-a, 0, 0), bevel=0.04)
    box((0.22, 0.95, 0.75), (-12.3, 3.6, f + 4.2), leather, turn=(0, 0.25, 0), bevel=0.1, segments=2)
    pole((-12.2, 3.6, f + 4.5), (-12.1, 3.6, f + 4.95), 0.11, leather, r2=0.15, sides=8)
    box((0.25, 1.3, 0.62), (-14.0, 3.6, f + 4.15), leather, turn=(0, -0.3, 0), bevel=0.12, segments=2)
    for t in (-1, 1):
        box((0.3, 0.07, 1.5), (-12.9, 3.6 + t * 1.08, f + 2.1), leather, bevel=0.02)
        for a, b in (((-0.28, 0), (0.28, 0)), ((-0.28, 0), (0, 0.6)), ((0.28, 0), (0, 0.6))):
            pole((-12.9 + a[0], 3.6 + t * 1.08, f + 0.95 + a[1]), (-12.9 + b[0], 3.6 + t * 1.08, f + 0.95 + b[1]), 0.05, iron, sides=6)
    # Bales on the floor at the back, one behind another
    for i, y in enumerate((16.0, 17.7, 19.4)):
        for k in range(1 + i):
            for x in (-13.8, -10.5):
                hay(x + random.uniform(-0.12, 0.12), y + random.uniform(-0.08, 0.08), f + 0.7 + k * 1.36, random.uniform(-0.05, 0.05), 26)
    hay(-9.7, 12.6, f + 0.7, 1.2, 40)
    straw_on(-11.0, 13.0, f, 2.6, 1.7, 0.1, 9)
    straw_on(-3.5, 6.0, f, 3.4, 2.4, 0.015, 3)
    straw_on(2.6, -5.0, f, 3.0, 4.0, 0.015, 4)
    straw_on(-2.0, -15.5, f, 2.6, 2.0, 0.015, 5)
    # A wheelbarrow
    b = Vector((-10.4, -3.6, f))
    for t in (-0.7, 0.7):
        pole(b + Vector((t * 0.5, 2.0, 0.55)), b + Vector((t * 1.25, -2.9, 1.65)), 0.08, wood(1, **NEWER), sides=6)
        pole(b + Vector((t, -1.1, 0)), b + Vector((t, -0.9, 1.2)), 0.08, wood(2, **NEWER), sides=6)
    mesh([b + Vector(v) for v in ((-0.7, -1.1, 1.25), (0.7, -1.1, 1.25), (0.7, 1.0, 0.95), (-0.7, 1.0, 0.95), (-1.15, -1.6, 2.2), (1.15, -1.6, 2.2), (1.15, 1.7, 2.1), (-1.15, 1.7, 2.1))], [(0, 1, 2, 3), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)], red_box)
    pole(b + Vector((-0.09, 2.2, 0.55)), b + Vector((0.09, 2.2, 0.55)), 0.55, iron, sides=16)
    straw_on(b.x, b.y - 0.05, f + 1.75, 0.95, 1.4, 0.35, 11)
    # Lanterns that burn
    for x, y, z in ((0, 0, 10.2), (-8.3, -10.7, 9.4)):
        pole((x, y, z), (x, y, 12.2), 0.03, hemp, sides=5)
        lantern(x, y, z)
        lit(x, y, z - 0.9, 1600)


def cabin_inside():
    global INDOORS
    INDOORS = True
    lx, ly, r, f = 24, 17, 0.42, 0.95
    rows = int(8.4 / (r * 1.86))
    top = 0.9 + rows * r * 1.86 + 0.2
    ridge = top + 5.6
    ix, iy = lx / 2 - 0.12, ly / 2 - 0.12
    chink = material("chink", (134, 126, 110), (168, 160, 142), (2, 2, 2), 0.9)
    boards = material("gable", (120, 96, 70), (158, 130, 98), (3, 3, 0.7), 1.1, speck=0.25)
    iron = material("iron", (34, 32, 30), (54, 50, 46), (3, 3, 3), 0.9)
    old, newer = (lambda a: wood(a, **OLD)), (lambda a: wood(a, **NEWER))
    trim = dict(dark=(92, 76, 58), light=(134, 114, 90), name="wood")
    holes = [hole((b - a, 2, d - c), ((a + b) / 2, s * ly / 2, (c + d) / 2)) for s, a, b, c, d in CABIN_FRONT] + [hole((2, b - a, d - c), (s * lx / 2, (a + b) / 2, (c + d) / 2)) for s, a, b, c, d in CABIN_SIDE]
    for s in (-1, 1):
        for o in (box((2 * ix, 0.1, top - f + 0.4), (0, s * iy, (top + f) / 2 - 0.2), chink, bevel=0), box((0.1, 2 * iy, top - f + 0.4), (s * ix, 0, (top + f) / 2 - 0.2), chink, bevel=0)):
            for h in holes:
                cut(o, h)
    for i in range(rows):
        z = 0.9 + r + i * r * 1.86
        for s in (-1, 1):
            logs((-ix, ix), lambda v, z=z: (v, s * (iy - 0.1), z), z, r * 0.98, [h[1:] for h in CABIN_FRONT if h[0] == s], 0)
            logs((-iy, iy), lambda v, z=z: (s * (ix - 0.1), v, z + r * 0.93), z + r * 0.93, r * 0.98, [h[1:] for h in CABIN_SIDE if h[0] == s], 1)
    # Nothing shows between the boards of the floor.
    box((2 * ix, 2 * iy, 0.1), (0, 0, f - 0.3), material("dark", (20, 19, 17), (34, 31, 28)), bevel=0)
    # The door: planks on two iron bands. It stands open, into the room.
    swung = Matrix.Rotation(1.72, 3, "Z")
    hinge = Vector((-2.0, -ly / 2 + 0.3, 0))
    leaf = lambda x, y, z: hinge + swung @ Vector((x, y, 0)) + Vector((0, 0, z))
    box((3.9, 0.26, 7.0), leaf(1.95, 0, 4.55), material("door", (70, 78, 62), (98, 106, 86), (3, 3, 0.8), 0.9, speck=0.25), turn=(0, 0, 1.72), bevel=0.04, along=2)
    for z in (2.2, 6.9):
        for y in (-0.16, 0.16):
            box((2.9, 0.06, 0.26), leaf(1.5, y, z), iron, turn=(0, 0, 1.72), bevel=0.02)
    for y in (-0.33, 0.33):
        pole(leaf(3.5, y, 3.9), leaf(3.5, y, 4.7), 0.045, iron, sides=6)
        for z in (3.9, 4.7):
            pole(leaf(3.5, 0, z), leaf(3.5, y, z), 0.045, iron, sides=6)
    # Trim around the openings
    for s, a, b, c, d in CABIN_FRONT:
        y = s * (iy - 0.55)
        c = f if c < 1 else c
        for x in (a - 0.15, b + 0.15):
            box((0.42, 0.3, d - c + 0.4), (x, y, (c + d) / 2), wood(2, **trim), bevel=0.03)
        box((b - a + 0.9, 0.34, 0.42), ((a + b) / 2, y, d + 0.15), wood(0, **trim), bevel=0.03)
        if c > f:
            box((b - a + 0.9, 0.9, 0.16), ((a + b) / 2, s * (iy - 0.45), c - 0.08), wood(0, **trim), bevel=0.03)
    for s, a, b, c, d in CABIN_SIDE:
        x = s * (ix - 0.55)
        for y in (a - 0.15, b + 0.15):
            box((0.3, 0.42, d - c + 0.4), (x, y, (c + d) / 2), wood(2, **trim), bevel=0.03)
        box((0.34, b - a + 0.9, 0.42), (x, (a + b) / 2, d + 0.15), wood(1, **trim), bevel=0.03)
        box((0.9, b - a + 0.9, 0.16), (s * (ix - 0.45), (a + b) / 2, c - 0.08), wood(1, **trim), bevel=0.03)
    # Curtains, drawn aside
    cloth = material("cloth", (124, 62, 52), (160, 92, 78), (5, 5, 5), 1.0)
    def curtain(x, y, z, along, h):
        for k in range(5):
            d = (k - 2) * 0.13
            at = (x + d, y + 0.07 * (-1) ** k, z) if along == 0 else (x + 0.07 * (-1) ** k, y + d, z)
            pole((*at[:2], z - h / 2), (*at[:2], z + h / 2), 0.1, cloth, sides=6)
    for s, a, b, c, d in CABIN_FRONT[1:]:
        y = s * (iy - 0.8)
        pole((a - 0.9, y, d + 0.45), (b + 0.9, y, d + 0.45), 0.05, iron, sides=6)
        for x in (a - 0.45, b + 0.45):
            curtain(x, y, (c + d) / 2 + 0.1, 0, d - c + 0.7)
    for s, a, b, c, d in CABIN_SIDE:
        x = s * (ix - 0.8)
        pole((x, a - 0.9, d + 0.45), (x, b + 0.9, d + 0.45), 0.05, iron, sides=6)
        for y in (a - 0.45, b + 0.45):
            curtain(x, y, (c + d) / 2 + 0.1, 1, d - c + 0.7)
    # The roof from inside: boards on rafters, tie beams, a ridge pole
    slope = (ridge - top) / (ly / 2)
    lean = math.atan(slope)
    for s in (-1, 1):
        box((2 * ix, iy / math.cos(lean) + 0.2, 0.1), (0, s * iy / 2, (top + ridge) / 2 - 0.12), boards, turn=(-s * lean, 0, 0), bevel=0, along=0)
        for i in range(9):
            box((0.26, iy / math.cos(lean), 0.42), (-ix + 0.3 + i * (2 * ix - 0.6) / 8, s * iy / 2, (top + ridge) / 2 - 0.40), wood(1, **LOGS), turn=(-s * lean, 0, 0), bevel=0.02)
        x = s * (ix - 0.02)
        o = mesh([(x + d, y, z) for d in (-0.05, 0.05) for y, z in ((-iy, top), (iy, top), (0, ridge - 0.15))], [(0, 1, 2), (5, 4, 3), (0, 3, 4, 1), (1, 4, 5, 2), (2, 5, 3, 0)], boards)
    pole((-ix, 0, ridge - 0.75), (ix, 0, ridge - 0.75), 0.34, wood(0, **LOGS), sides=12, rough=0.03, rings=4)
    for x in (-6, 0, 6):
        pole((x, -iy, top - 0.05), (x, iy, top - 0.05), 0.33, wood(1, **LOGS), sides=12, rough=0.03, rings=4)
        pole((x, 0, top), (x, 0, ridge - 0.9), 0.24, wood(2, **LOGS), sides=10)
    for i in range(17):
        y = -iy + 0.5 + i * (2 * iy - 0.98) / 16
        c = random.uniform(-8, 8)
        for a, b in ((-ix, c), (c, ix)):
            box((b - a - 0.02, 0.97, 0.16), ((a + b) / 2, y, f - 0.08 + random.uniform(-0.008, 0.008)), wood(0, **NEWER), bevel=0.02)
    # The stove, on a hearth and before a wall of stones
    field_stones(ix - 0.75, ix - 0.05, 0.1, 5.1, f, 7.0, 0.85)
    box((3.9, 4.6, 0.14), (ix - 2.2, 2.6, f + 0.06), material("slab", (104, 102, 98), (134, 132, 126), (1, 1, 1), speck=0.25), bevel=0.04)
    sx, sy = 9.2, 2.6
    for a in (-0.8, 0.8):
        for b in (-0.65, 0.65):
            pole((sx + a, sy + b, f + 0.1), (sx + a * 0.95, sy + b * 0.95, f + 0.75), 0.07, iron, r2=0.11, sides=7)
    box((2.2, 1.8, 1.75), (sx, sy, f + 1.6), iron, bevel=0.07, segments=2)
    box((2.5, 2.05, 0.13), (sx, sy, f + 2.52), iron, bevel=0.04)
    box((0.1, 1.1, 0.95), (sx - 1.13, sy, f + 1.75), iron, bevel=0.03)
    glow = material("glow", (225, 96, 24), (255, 176, 70), (4, 4, 4), 1.4)
    for k in range(4):
        box((0.06, 0.13, 0.55), (sx - 1.18, sy - 0.33 + k * 0.22, f + 1.78), glow, bevel=0)
    pole((sx - 1.2, sy + 0.5, f + 1.4), (sx - 1.42, sy + 0.5, f + 1.4), 0.05, iron, sides=6)
    pole((sx + 0.6, sy, f + 2.55), (sx + 0.6, sy, 6.3), 0.29, iron, sides=14)
    pole((sx + 0.6, sy, 6.1), (ix - 0.5, sy, 6.7), 0.29, iron, sides=14)
    for z in (4.3, 5.9):
        pole((sx + 0.6, sy, z - 0.05), (sx + 0.6, sy, z + 0.05), 0.33, iron, sides=14)
    enamel = material("enamel", (52, 74, 96), (78, 102, 126), (2, 2, 2), 0.8, speck=0.25)
    pole((sx - 0.45, sy - 0.2, f + 2.6), (sx - 0.45, sy - 0.2, f + 3.15), 0.42, enamel, r2=0.3, sides=14)
    pole((sx - 0.45, sy - 0.2, f + 3.15), (sx - 0.45, sy - 0.2, f + 3.25), 0.1, enamel, sides=8)
    pole((sx - 0.8, sy - 0.2, f + 2.8), (sx - 1.15, sy - 0.2, f + 3.15), 0.07, enamel, r2=0.05, sides=7)
    lit(sx - 1.7, sy, f + 1.6, 260, 0.2, (1.0, 0.5, 0.2))
    for k in range(4):
        for j in range(4 - k):
            pole((10.0, 6.0 + j * 0.46 + k * 0.23, f + 0.35 + k * 0.4), (11.3, 6.0 + j * 0.46 + k * 0.23, f + 0.35 + k * 0.4), 0.21, wood(0, **BARK), sides=9)
    pail(7.4, 5.0, f, 0.36, 0.75)
    # Bunks at the back on the left
    x0, x1, y0, y1 = -11.35, -8.75, 1.4, 7.75
    wool = material("wool", (96, 40, 34), (126, 60, 50), (5, 5, 5), 1.0, speck=0.2)
    green = material("green", (52, 64, 48), (78, 92, 68), (5, 5, 5), 1.0, speck=0.2)
    linen = material("linen", (176, 168, 150), (206, 198, 182), (4, 4, 4), 0.8, speck=0.15)
    for x in (x0 + 0.15, x1 - 0.15):
        for y in (y0 + 0.15, y1 - 0.15):
            pole((x, y, f), (x, y, 7.6), 0.17, wood(2, **LOGS), sides=9)
    for z, cover in ((f + 1.2, wool), (f + 4.4, green)):
        for x in (x0 + 0.15, x1 - 0.15):
            box((0.16, y1 - y0, 0.55), (x, (y0 + y1) / 2, z), wood(1, **LOGS), bevel=0.03)
        for y in (y0 + 0.15, y1 - 0.15):
            box((x1 - x0, 0.16, 0.55), ((x0 + x1) / 2, y, z), wood(0, **LOGS), bevel=0.03)
        box((x1 - x0 - 0.35, y1 - y0 - 0.35, 0.5), ((x0 + x1) / 2, (y0 + y1) / 2, z + 0.32), linen, bevel=0.12, segments=2)
        box((x1 - x0 - 0.12, 4.0, 0.2), ((x0 + x1) / 2, y0 + 2.2, z + 0.56), cover, bevel=0.09, segments=2)
        box((x1 - x0 - 0.10, 0.6, 0.24), ((x0 + x1) / 2, y0 + 4.1, z + 0.58), cover, bevel=0.1, segments=2)
        box((1.9, 1.15, 0.42), ((x0 + x1) / 2, y1 - 0.9, z + 0.7), linen, turn=(0.1, 0, 0.05), bevel=0.19, segments=3)
    for k in range(4):
        pole((x1 + 0.02, y0 + 0.1, f + 1.9 + k * 0.85), (x1 + 0.02, y0 + 1.4, f + 1.9 + k * 0.85), 0.07, wood(1, **LOGS), sides=7)
    pole((x1 + 0.02, y0 + 1.4, f), (x1 + 0.02, y0 + 1.4, f + 5.4), 0.09, wood(2, **LOGS), sides=7)
    # A trunk before them
    box((2.6, 1.5, 1.1), (-10.0, 0.2, f + 0.58), wood(0, **OLD), bevel=0.04)
    box((2.7, 1.6, 0.35), (-10.0, 0.2, f + 1.28), wood(0, **OLD), bevel=0.09, segments=2)
    for x in (-10.9, -9.1):
        box((0.16, 1.66, 1.45), (x, 0.2, f + 0.74), iron, bevel=0.02)
    # A table with two chairs
    tx, ty = 0.4, 1.3
    for k in range(4):
        box((4.6, 0.68, 0.14), (tx, ty - 1.05 + k * 0.7, f + 2.55), newer(0), bevel=0.03)
    for a in (-1.9, 1.9):
        for b in (-1.05, 1.05):
            box((0.26, 0.26, 2.5), (tx + a, ty + b, f + 1.25), newer(2), bevel=0.03)
        box((0.14, 2.2, 0.36), (tx + a, ty, f + 2.28), newer(1), bevel=0.02)
    for b in (-1.05, 1.05):
        box((3.8, 0.14, 0.36), (tx, ty + b, f + 2.28), newer(0), bevel=0.02)

    def chair(x, y, turn):
        q = Matrix.Rotation(turn, 3, "Z")
        at = lambda a, b, c: Vector((x, y, f + c)) + q @ Vector((a, b, 0))
        for a in (-0.65, 0.65):
            for b in (-0.65, 0.65):
                pole(at(a, b, 0), at(a, b * 0.95, 1.55 if b < 0 else 3.4), 0.085, newer(2), sides=8)
        box((1.6, 1.55, 0.12), at(0, 0, 1.6), newer(0), turn=(0, 0, turn), bevel=0.03)
        for z in (2.3, 2.8, 3.25):
            box((1.35, 0.09, 0.26), at(0, 0.63, z), newer(0), turn=(0, 0, turn), bevel=0.02)
        for b in (-0.65, 0.65):
            pole(at(-0.65, b, 0.7), at(0.65, b, 0.7), 0.05, newer(0), sides=6)
    chair(tx - 3.0, ty + 0.2, math.pi / 2 + 0.25)
    chair(tx + 3.1, ty - 0.1, -math.pi / 2 + 0.1)
    # On it: a lamp, a mug and plate, a map and cards
    z = f + 2.62
    pole((tx + 0.2, ty + 0.4, z), (tx + 0.2, ty + 0.4, z + 0.3), 0.3, material("brass", (128, 98, 46), (168, 134, 70), (2, 2, 2), 0.8), r2=0.2, sides=12)
    pole((tx + 0.2, ty + 0.4, z + 0.3), (tx + 0.2, ty + 0.4, z + 0.62), 0.13, material("lampglass", (250, 214, 140), (255, 236, 180), (2, 2, 2), 0.8), r2=0.19, sides=10)
    pole((tx + 0.2, ty + 0.4, z + 0.62), (tx + 0.2, ty + 0.4, z + 1.05), 0.19, material("lampglass", (250, 214, 140), (255, 236, 180), (2, 2, 2), 0.8), r2=0.09, sides=10)
    lit(tx + 0.2, ty + 0.4, z + 0.67, 420)
    pole((tx - 1.3, ty + 0.6, z), (tx - 1.3, ty + 0.6, z + 0.36), 0.17, enamel, sides=12)
    pole((tx - 1.45, ty - 0.35, z), (tx - 1.45, ty - 0.35, z + 0.05), 0.36, enamel, r2=0.45, sides=16)
    paper = material("paper", (190, 178, 146), (216, 206, 178), (3, 3, 3), 0.8, speck=0.2)
    box((1.7, 1.2, 0.015), (tx + 1.1, ty - 0.45, z + 0.012), paper, turn=(0, 0, 0.2), bevel=0)
    line = material("ink", (70, 84, 72), (110, 118, 96), (2, 2, 2))
    for k in range(5):
        box((1.2 - 0.12 * k, 0.03, 0.006), (tx + 1.1, ty - 0.85 + k * 0.2, z + 0.024), line, turn=(0, 0, 0.2), bevel=0)
    # A counter at the back with shelves over it
    cy = iy - 1.35
    box((8.6, 1.75, 0.16), (0, cy, f + 2.95), newer(0), bevel=0.03)
    for x in (-4.2, -1.4, 1.4, 4.2):
        box((0.2, 1.5, 2.85), (x, cy + 0.1, f + 1.45), newer(2), bevel=0.02)
    for x in (-2.8, 2.8):
        box((2.6, 0.12, 2.3), (x, cy - 0.68, f + 1.55), material("door", (70, 78, 62), (98, 106, 86), (3, 3, 0.8), 0.9, speck=0.25), bevel=0.03, along=2)
        pole((x + 1.0, cy - 0.75, f + 1.7), (x + 1.0, cy - 0.9, f + 1.7), 0.09, iron, sides=8)
    box((8.4, 1.4, 0.12), (0, cy + 0.1, f + 0.4), newer(0), bevel=0)
    for z in (5.6, 7.0):
        box((8.2, 0.85, 0.12), (0, iy - 0.95, z), newer(0), bevel=0.02)
        for x in (-3.6, 0, 3.6):
            pole((x, iy - 1.3, z), (x, iy - 0.6, z - 0.6), 0.06, newer(1), sides=5)
        x = -3.9
        while x < 3.8:
            k = random.random()
            if k < 0.5:
                m = material(f"can{int(k * 8)}", *(((130, 46, 34), (168, 74, 56)), ((160, 138, 70), (196, 172, 100)), ((60, 84, 58), (88, 112, 80)), ((120, 124, 126), (156, 160, 162)))[int(k * 8)], (2, 2, 2), 0.8, speck=0.2)
                pole((x, iy - 1.0, z + 0.06), (x, iy - 1.0, z + 0.06 + random.uniform(0.38, 0.6)), 0.19, m, sides=11)
                x += 0.46
            elif k < 0.7:
                jar = material("jar", (98, 104, 92), (138, 144, 126), (2, 2, 2), 0.8)
                pole((x + 0.04, iy - 0.95, z + 0.06), (x + 0.04, iy - 0.95, z + 0.56), 0.21, jar, sides=11)
                pole((x + 0.04, iy - 0.95, z + 0.56), (x + 0.04, iy - 0.95, z + 0.66), 0.17, iron, sides=11)
                x += 0.52
            elif k < 0.82:
                box((0.62, 0.5, 0.7), (x + 0.16, iy - 0.95, z + 0.42), burlap_or(k), bevel=0.05)
                x += 0.8
            else:
                x += 0.4
    pole((-2.2, cy, f + 3.05), (-2.2, cy, f + 3.4), 0.55, enamel, r2=0.8, sides=18)
    pole((-2.2, cy, f + 3.33), (-2.2, cy, f + 3.36), 0.70, linen, sides=18)
    pole((0.5, cy + 0.3, f + 3.03), (0.5, cy + 0.3, f + 3.55), 0.3, enamel, sides=12)
    box((1.5, 0.95, 0.08), (2.4, cy, f + 3.08), wood(0, **OLD), bevel=0.02)
    pole((2.3, cy, f + 3.14), (2.95, cy + 0.1, f + 3.14 + 0.1), 0.24, material("bread", (150, 100, 52), (190, 138, 80), (4, 4, 4)), r2=0.2, sides=10)
    # Two rifles on pegs, and antlers over them
    x = ix - 0.62
    for z in (5.0, 6.0):
        pole((x, -5.6, z), (x, -2.7, z + 0.04), 0.045, iron, sides=7)
        box((0.12, 1.6, 0.18), (x, -5.9, z - 0.03), material("walnut", (84, 50, 30), (122, 78, 48), (3, 9, 9), speck=0.2), bevel=0.04)
        box((0.13, 1.1, 0.36), (x, -7.0, z - 0.16), material("walnut", (84, 50, 30), (122, 78, 48), (3, 9, 9), speck=0.2), turn=(0.12, 0, 0), bevel=0.05)
        for y in (-6.3, -3.6):
            pole((ix - 0.3, y, z - 0.18), (x - 0.18, y, z - 0.1), 0.06, wood(0, **NEWER), sides=6)
    bone = material("bone", (150, 132, 104), (190, 172, 142), (3, 3, 3), 0.9, speck=0.3)
    base = Vector((ix - 0.62, -4.2, 7.5))
    box((0.16, 1.1, 1.2), base + Vector((0.1, 0, 0.45)), material("walnut", (84, 50, 30), (122, 78, 48), (3, 9, 9), speck=0.2), bevel=0.05)
    for s in (-1, 1):
        beam = [Vector(v) for v in ((0.12, 0.05, 0.5), (0.55, 0.45, 0.95), (1.15, 0.7, 1.35), (1.55, 1.05, 1.75), (1.5, 1.5, 2.05), (1.2, 1.85, 2.15))]
        flip = lambda v: base + Vector((-v.y, s * v.x, v.z))
        for i in range(5):
            pole(flip(beam[i]), flip(beam[i + 1]), 0.10 - i * 0.013, bone, r2=0.087 - i * 0.013, sides=7)
        for i, up in ((1, 0.5), (2, 0.85), (3, 0.75), (4, 0.5)):
            pole(flip(beam[i]), flip(beam[i] + Vector((0.05, 0.12, up))), 0.06, bone, r2=0.012, sides=6)
    # By the door: coats on pegs, boots, a broom
    box((3.6, 0.12, 0.42), (4.2 - 0.25, -iy + 0.52, 6.5), newer(0), bevel=0.02)
    for x, m in ((2.9, green), (4.0, wool), (5.0, None)):
        pole((x, -iy + 0.55, 6.5), (x, -iy + 0.95, 6.62), 0.05, newer(1), sides=6)
        if m:
            box((0.95, 0.34, 1.0), (x, -iy + 0.85, 5.95), m, bevel=0.16, segments=2)
            box((1.15, 0.42, 1.9), (x, -iy + 0.87, 4.75), m, turn=(0.03, 0, 0.05), bevel=0.17, segments=2)
            for t in (-1, 1):
                pole((x + t * 0.5, -iy + 0.9, 6.15), (x + t * 0.68, -iy + 0.95, 4.35), 0.19, m, r2=0.15, sides=8)
    felt = material("felt", (72, 56, 40), (100, 80, 58), (4, 4, 4), speck=0.2)
    pole((5.0, -iy + 0.72, 6.35), (5.0, -iy + 0.76, 6.35), 0.62, felt, sides=16)
    pole((5.0, -iy + 0.76, 6.35), (5.0, -iy + 1.15, 6.35), 0.36, felt, r2=0.3, sides=14)
    leather = material("leather", (70, 42, 26), (104, 66, 42), (3, 3, 3), 1.0, speck=0.3)
    for x in (3.0, 3.5):
        pole((x, -iy + 0.95, f), (x, -iy + 0.95, f + 1.05), 0.2, leather, r2=0.22, sides=10)
        box((0.36, 0.95, 0.34), (x, -iy + 1.25, f + 0.17), leather, bevel=0.12, segments=2)
    # A rug, and a rocking chair by the stove
    for k, m in enumerate((wool, linen, green, linen, wool, linen, green, linen, wool)):
        box((0.62 if m is not linen else 0.2, 3.9, 0.03), (4.1 - 1.9 + k * 0.42, -3.6, f + 0.02), m, bevel=0)
    cx, cy, turn = 7.3, -2.4, 2.75
    q = Matrix.Rotation(turn, 3, "Z")
    at = lambda a, b, c: Vector((cx, cy, f + c)) + q @ Vector((a, b, 0))
    for a in (-0.8, 0.8):
        arc = [at(a, 2.6 * math.sin(w), 2.75 - 2.6 * math.cos(w)) for w in np.linspace(-0.6, 0.6, 8)]
        for i in range(7):
            pole(arc[i], arc[i + 1], 0.07, newer(1), sides=6)
        pole(at(a, -0.75, 0.3), at(a, -0.75, 2.35), 0.08, newer(2), sides=7)
        pole(at(a, 0.75, 0.3), at(a, 1.15, 4.0), 0.08, newer(2), sides=7)
        box((0.24, 1.9, 0.1), at(a, 0.05, 2.4), newer(1), turn=(0, 0, turn), bevel=0.03)
    box((1.7, 1.75, 0.13), at(0, 0, 1.55), newer(0), turn=(0, 0, turn), bevel=0.04)
    for k in range(5):
        pole(at(-0.55 + k * 0.275, 0.82, 1.6), at(-0.55 + k * 0.275, 1.12, 3.8), 0.045, newer(2), sides=6)
    box((1.75, 0.13, 0.5), at(0, 1.14, 3.8), newer(0), turn=(0, 0, turn), bevel=0.05)
    box((1.5, 1.4, 0.18), at(0, -0.05, 1.7), wool, turn=(0, 0, turn), bevel=0.08, segments=2)
    # Snowshoes on the wall at the left, and a lantern at a beam
    for s in (-1, 1):
        c = Vector((-ix + 0.62, -6.6 + s * 0.55, 5.4))
        ring = [c + Vector((0, 0.42 * math.sin(w) * (1.0 - 0.25 * math.cos(w)) + s * 0.12 * math.cos(w), 1.35 * math.cos(w))) for w in np.linspace(0, math.tau, 15)[:-1]]
        for i in range(14):
            pole(ring[i], ring[(i + 1) % 14], 0.045, newer(2), sides=5)
        for i in range(2, 6):
            pole(ring[i], ring[14 - i], 0.018, leather, sides=4)
            pole(ring[i], ring[13 - i], 0.018, leather, sides=4)
    pole((-6, -2.6, top - 0.2), (-6, -2.6, 8.0), 0.03, iron, sides=5)
    lantern(-6, -2.6, 8.0)
    lit(-6, -2.6, 7.1, 300)


def burlap_or(k):
    return material("burlap", (138, 116, 82), (174, 150, 112), (7, 7, 7), 1.1, speck=0.25) if k < 0.76 else material("boxpaper", (150, 128, 92), (186, 162, 122), (3, 3, 3), 0.8, speck=0.2)


# What is made with another object around it, whose walls keep the light out.
AROUND = {"BarnInside": barn, "CabinInside": cabin}
ALL |= {"BarnInside": barn_inside, "CabinInside": cabin_inside}
lights = []


def room_for_small(o, least=None):
    """Makes thin pieces as wide as a few pixels in the skin, or the light would miss them."""
    from bpy_extras import bmesh_utils
    least = least or 4.4 / SKIN
    bm = bmesh.from_edit_mesh(o.data)
    uv = bm.loops.layers.uv["skin"]
    for faces in bmesh_utils.bmesh_linked_uv_islands(bm, uv):
        all_ = [l[uv] for f in faces for l in f.loops]
        for k in (0, 1):
            low, high = min(q.uv[k] for q in all_), max(q.uv[k] for q in all_)
            if high - low < least:
                for q in all_:
                    q.uv[k] = low + (q.uv[k] - low) * least / max(high - low, 1e-6)
    bmesh.update_edit_mesh(o.data)


# What is made with another object beside it, that only keeps some of the sky from it.
BESIDE = {}
# Made of so many small parts that some would get no point of the skin.
SMALL = set()
# With so many pieces that they need a larger skin.
LARGE = set()


def bake(name):
    global parts, SKIN
    SKIN = 2048 if name in LARGE else 1024
    bpy.ops.wm.read_factory_settings(use_empty=True)
    parts = []
    lights.clear()
    around = 0
    if name in AROUND or name in BESIDE:
        random.seed(name.removesuffix("Inside"))
        (AROUND.get(name) or BESIDE[name])()
        around = len(parts)
    random.seed(name)
    ALL[name]()
    s = bpy.context.scene
    bpy.context.view_layer.update()
    graph = bpy.context.evaluated_depsgraph_get()
    done = []
    for o in parts:
        d = bpy.data.meshes.new_from_object(o.evaluated_get(graph))
        d.transform(o.matrix_world)
        c = d.color_attributes.new("tint", "FLOAT_COLOR", "CORNER")
        v = [random.random() for _ in range(3)]
        c.data.foreach_set("color", [*v, 1.0] * len(d.loops))
        done.append(bpy.data.objects.new("done", d))
    for o in list(bpy.data.objects):
        if o not in done and o not in lights:
            bpy.data.objects.remove(o)
    walls, done = done[:around], done[around:]
    if name in BESIDE:
        around = 0
    for o in walls:
        s.collection.objects.link(o)
    for o in done:
        s.collection.objects.link(o)
        o.select_set(True)
    o = bpy.context.view_layer.objects.active = done[0]
    if len(done) > 1:
        bpy.ops.object.join()
    bm = bmesh.new()
    bm.from_mesh(o.data)
    bmesh.ops.triangulate(bm, faces=bm.faces)
    bm.to_mesh(o.data)
    bm.free()
    o.data.uv_layers.active = o.data.uv_layers.new(name="skin")
    o.data.uv_layers["skin"].active_render = True
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.uv.smart_project(angle_limit=1.15, island_margin=0.0015, area_weight=0.0)
    lay_flat(o)
    if around or name in SMALL:
        room_for_small(o)
        bpy.ops.uv.select_all(action="SELECT")
        bpy.ops.uv.pack_islands(rotate=False, scale=True, margin=0.0022)
    bpy.ops.object.mode_set(mode="OBJECT")

    s.render.engine = "CYCLES"
    s.cycles.samples = 24
    s.cycles.use_denoising = False
    s.world = bpy.data.worlds.new("w")
    # The ground darkens what stands on it.
    bpy.ops.mesh.primitive_plane_add(size=400)
    bpy.context.object.select_set(False)
    o.select_set(True)
    bpy.context.view_layer.objects.active = o
    pictures = []
    if around:
        # The light that comes in, and that of the lamps.
        s.cycles.samples = 256
        s.cycles.diffuse_bounces = 6
        s.world.use_nodes = True
        s.world.node_tree.nodes["Background"].inputs["Color"].default_value = (1, 1, 1, 1)
        for i in lights:
            s.collection.objects.link(i)
        # The glass of lamps throws no shadow.
        for m in bpy.data.materials:
            if m.name in ("lamp", "lampglass"):
                t = m.node_tree
                clear, way, mix = t.nodes.new("ShaderNodeBsdfTransparent"), t.nodes.new("ShaderNodeLightPath"), t.nodes.new("ShaderNodeMixShader")
                t.links.new(way.outputs["Is Shadow Ray"], mix.inputs[0])
                t.links.new(t.nodes["Principled BSDF"].outputs[0], mix.inputs[1])
                t.links.new(clear.outputs[0], mix.inputs[2])
                t.links.new(mix.outputs[0], t.nodes["Material Output"].inputs[0])
    for kind in ("DIFFUSE", "LIGHT" if around else "AO"):
        i = bpy.data.images.new(kind, SKIN, SKIN, float_buffer=True)
        for m in o.data.materials:
            n = m.node_tree.nodes
            t = n.get("bake") or n.new("ShaderNodeTexImage")
            t.name, t.image = "bake", i
            n.active = t
        k = {"pass_filter": {"COLOR"}} if kind == "DIFFUSE" else {"pass_filter": {"DIRECT", "INDIRECT"}} if around else {}
        bpy.ops.object.bake(type="DIFFUSE" if around else kind, margin=6, **k)
        p = np.empty(SKIN * SKIN * 4, "f4")
        i.pixels.foreach_get(p)
        pictures.append(p.reshape(SKIN, SKIN, 4)[::-1, :, :3])
    d = o.data
    v = np.empty(len(d.vertices) * 3, "f4")
    d.vertices.foreach_get("co", v)
    t = np.empty(len(d.loops), "i4")
    d.loops.foreach_get("vertex_index", t)
    uv = np.empty(len(d.loops) * 2, "f4")
    d.uv_layers["skin"].data.foreach_get("uv", uv)
    close = np.empty(len(d.loops) * 2, "f4")
    d.uv_layers["fine"].data.foreach_get("uv", close)
    kind = np.empty(len(d.polygons), "i4")
    d.attributes["kind"].data.foreach_get("value", kind)
    np.savez(f"{OUT}/{name}.npz", v=v.reshape(-1, 3), t=t.reshape(-1, 3), uv=uv.reshape(-1, 3, 2), color=pictures[0], shade=pictures[1], fine=close.reshape(-1, 3, 2), kind=kind)
    print("MADE", name, len(d.vertices), len(d.polygons))


if __name__ == "__main__":
    for name in WANTED or ALL:
        bake(name)
