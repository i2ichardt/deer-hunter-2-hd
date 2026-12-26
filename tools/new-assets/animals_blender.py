"""Models the fox, the crow, Bigfoot's footprint and what deer leave behind, with bones and movements.

    blender -b --factory-startup --python animals_blender.py -- OUT [NAME ...]

Everything is made here from numbers: bodies are rounded shapes that melt into each other, and
the movements are written as angles. Lengths are in feet, animals face +x and z is up. Writes
NAME.bin in the form that tools/deer-model/bake.py describes, and NAME.png."""

import math
import os
import struct
import sys

import bmesh
import bpy
import numpy as np
import openvdb

OUT, *WANTED = sys.argv[sys.argv.index("--") + 1 :]
SKIN = 1024
V = lambda *a: np.array(a, float)


# ---- Shapes

def smooth(x, a, b):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def rod(p, a, b, ra, rb, flat=(1, 1, 1)):
    """Distance to a rod whose ends are balls of two sizes; `flat` squeezes it."""
    f = 1 / np.array(flat, float)
    q, a, b = (p - a) * f, V(0, 0, 0), (b - a) * f
    t = np.clip(q @ b / max(b @ b, 1e-9), 0, 1)
    return (np.linalg.norm(q - t[..., None] * b, axis=-1) - (ra + (rb - ra) * t)) * min(flat)


def noise(p, scale, seed=0):
    """Smooth noise from 0 to 1."""
    q = p * scale + 1000.0
    i = np.floor(q).astype(np.int64)
    f = q - i
    f = f * f * (3 - 2 * f)
    out = 0
    for c in range(8):
        o = np.array([c & 1, c >> 1 & 1, c >> 2])
        k = i + o
        h = (k[..., 0] * 73856093 ^ k[..., 1] * 19349663 ^ k[..., 2] * 83492791 ^ seed * 2654435761) & 0xFFFFFFFF
        h = (h ^ h >> 13) * 1274126177 & 0xFFFFFFFF
        w = np.prod(np.where(o, f, 1 - f), axis=-1)
        out = out + w * ((h ^ h >> 16) & 0xFFFF) / 65535.0
    return out


class Animal:
    def __init__(self):
        self.names, self.parents, self.at = [], [], []
        self.parts = []  # bone, a, b, ra, rb, flat, how far it melts into others
        self.sheets = []  # bone weights, corners, triangles, places in the picture

    def bone(self, name, parent, *at):
        self.names.append(name)
        self.parents.append(self.names.index(parent) if parent else -1)
        self.at.append(V(*at))

    def part(self, bone, a, b, ra, rb, flat=(1, 1, 1), melt=0.05):
        self.parts.append((self.names.index(bone), V(*a), V(*b), ra, rb, flat, melt))

    def field(self, p):
        d = None
        for _, a, b, ra, rb, flat, k in self.parts:
            e = rod(p, a, b, ra, rb, flat)
            if d is None:
                d = e
            else:
                h = np.clip(0.5 + 0.5 * (d - e) / k, 0, 1)
                d = d + (e - d) * h - k * h * (1 - h)
        return d

    def weights(self, p, soft):
        """How much each bone carries of a place: the nearer its part, the more."""
        w = np.zeros((len(p), len(self.names)))
        for bone, a, b, ra, rb, flat, _ in self.parts:
            w[:, bone] = np.maximum(w[:, bone], np.exp(-np.maximum(rod(p, a, b, ra, rb, flat), -0.04) / soft))
        return w / w.sum(1, keepdims=True)


def skin(animal, voxel, faces, extra=None):
    """The surface of an animal: corners and triangles, and their places in the picture."""
    lo = np.min([np.minimum(a, b) - max(ra, rb) for _, a, b, ra, rb, *_ in animal.parts], 0) - voxel * 4
    hi = np.max([np.maximum(a, b) + max(ra, rb) for _, a, b, ra, rb, *_ in animal.parts], 0) + voxel * 4
    n = np.ceil((hi - lo) / voxel).astype(int)
    grid = np.stack(np.meshgrid(*[np.arange(k) for k in n], indexing="ij"), -1) * voxel + lo
    d = np.concatenate([animal.field(g[None])[0][None] for g in grid]).astype("f4")
    vdb = openvdb.FloatGrid(1.0)
    vdb.copyFromArray(d)
    points, tris, quads = vdb.convertToPolygons(isovalue=0.0)
    me = bpy.data.meshes.new("body")
    me.from_pydata((points * voxel + lo).tolist(), [], [list(map(int, f)) for f in [*tris, *quads]])
    o = bpy.data.objects.new("body", me)
    bpy.context.collection.objects.link(o)
    bpy.context.view_layer.objects.active = o
    o.select_set(True)
    m = o.modifiers.new("fewer", "DECIMATE")
    m.ratio = min(1, faces / sum(len(p.vertices) - 2 for p in me.polygons))
    m.use_collapse_triangulate = True
    bpy.ops.object.modifier_apply(modifier="fewer")
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.uv.smart_project(angle_limit=math.radians(66), island_margin=0.006)
    bpy.ops.object.mode_set(mode="OBJECT")
    me = o.data
    me.calc_loop_triangles()
    v = np.array([p.co for p in me.vertices])
    t = np.array([x.vertices for x in me.loop_triangles])
    uv = np.array([x.uv for x in me.uv_layers[0].data])[np.array([x.loops for x in me.loop_triangles])]
    # The outside is where the distance grows.
    mid, face = v[t].mean(1), np.cross(v[t[:, 1]] - v[t[:, 0]], v[t[:, 2]] - v[t[:, 0]])
    if (animal.field(mid + face / np.linalg.norm(face, axis=1)[:, None] * voxel) < 0).mean() > 0.5:
        t, uv = t[:, ::-1], uv[:, ::-1]
    uv[..., 1] = 1 - uv[..., 1]
    return v, t, uv


def normals(v, t):
    face = np.cross(v[t[:, 1]] - v[t[:, 0]], v[t[:, 2]] - v[t[:, 0]])
    n = np.zeros_like(v)
    for k in range(3):
        np.add.at(n, t[:, k], face)
    return n / np.maximum(np.linalg.norm(n, axis=1), 1e-12)[:, None]


def paint(v, t, uv, n, color):
    """A picture of the skin: `color(places, normals)` for every pixel that the skin uses."""
    where = np.zeros((SKIN, SKIN, 3))
    which = np.zeros((SKIN, SKIN, 3))
    used = np.zeros((SKIN, SKIN), bool)
    for tri, q in zip(t, uv * SKIN - 0.5):
        (x0, y0), (x1, y1) = np.floor(q.min(0)).astype(int), np.ceil(q.max(0)).astype(int) + 1
        x0, y0, x1, y1 = max(x0, 0), max(y0, 0), min(x1, SKIN), min(y1, SKIN)
        x, y = np.meshgrid(np.arange(x0, x1), np.arange(y0, y1))
        a, b, c = q
        det = (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1])
        if abs(det) < 1e-9:
            continue
        s = ((x - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (y - a[1])) / det
        r = ((b[0] - a[0]) * (y - a[1]) - (x - a[0]) * (b[1] - a[1])) / det
        # A little over the edge, so that no gaps show.
        edge = 0.6 * (abs(b - a).max() + abs(c - a).max()) / abs(det)
        inside = (s >= -edge) & (r >= -edge) & (s + r <= 1 + edge)
        w = np.stack([1 - s - r, s, r], -1)[inside]
        yy, xx = y[inside], x[inside]
        where[yy, xx], which[yy, xx], used[yy, xx] = w @ v[tri], w @ n[tri], True
    out = np.zeros((SKIN, SKIN, 3))
    out[used] = color(where[used], which[used])
    # Spread into the gaps between the pieces.
    for _ in range(12):
        near, count = np.zeros_like(out), np.zeros((SKIN, SKIN))
        for ax, by in ((0, 1), (0, -1), (1, 1), (1, -1)):
            near += np.roll(out * used[..., None], by, ax)
            count += np.roll(used, by, ax)
        new = ~used & (count > 0)
        out[new] = near[new] / count[new][:, None]
        used |= new
    out[~used] = out[used].mean(0)
    return out


def png(name, p):
    i = bpy.data.images.new(name, SKIN, SKIN, alpha=False)
    i.colorspace_settings.name = "Non-Color"
    i.pixels.foreach_set(np.dstack([np.clip(p, 0, 1), np.ones((SKIN, SKIN))])[::-1].astype("f4").ravel())
    i.filepath_raw = os.path.join(OUT, name + ".png")
    i.file_format = "PNG"
    s = bpy.context.scene.render.image_settings
    s.color_mode = "RGB"
    i.save()


# ---- Bones: a pose is a turn for each bone, in degrees around x, y, z of the standing animal

def turned(x=0, y=0, z=0):
    a, b, c = (math.radians(v) for v in (x, y, z))
    X = np.array([[1, 0, 0], [0, math.cos(a), -math.sin(a)], [0, math.sin(a), math.cos(a)]])
    Y = np.array([[math.cos(b), 0, math.sin(b)], [0, 1, 0], [-math.sin(b), 0, math.cos(b)]])
    Z = np.array([[math.cos(c), -math.sin(c), 0], [math.sin(c), math.cos(c), 0], [0, 0, 1]])
    return Z @ Y @ X


def quaternion(m):
    w = math.sqrt(max(0, 1 + m[0, 0] + m[1, 1] + m[2, 2])) / 2
    x = math.copysign(math.sqrt(max(0, 1 + m[0, 0] - m[1, 1] - m[2, 2])) / 2, m[2, 1] - m[1, 2])
    y = math.copysign(math.sqrt(max(0, 1 - m[0, 0] + m[1, 1] - m[2, 2])) / 2, m[0, 2] - m[2, 0])
    z = math.copysign(math.sqrt(max(0, 1 - m[0, 0] - m[1, 1] + m[2, 2])) / 2, m[1, 0] - m[0, 1])
    return x, y, z, w


def places(animal, pose):
    """Where each bone is, as a 4 x 4 matrix. `pose["move"]` moves the whole animal."""
    all_ = []
    for i, (name, p, at) in enumerate(zip(animal.names, animal.parents, animal.at)):
        m = np.eye(4)
        m[:3, :3] = turned(*pose.get(name, (0, 0, 0)))
        m[:3, 3] = at + (V(*pose.get("move", (0, 0, 0))) if p < 0 else -animal.at[p])
        all_.append(m if p < 0 else all_[p] @ m)
    return all_


def write(name, animal, meshes, clips, coat):
    v = np.concatenate([m[0] for m in meshes])
    offs = np.cumsum([0] + [len(m[0]) for m in meshes])
    t = np.concatenate([m[1] + o for m, o in zip(meshes, offs)])
    uv = np.concatenate([m[2] for m in meshes])
    w = np.concatenate([m[3] for m in meshes])
    n = np.concatenate([normals(m[0], m[1]) for m in meshes])
    best = np.argsort(-w, 1)[:, :4]
    if best.shape[1] < 4:
        best = np.pad(best, ((0, 0), (0, 4 - best.shape[1])))
    share = np.take_along_axis(w, best, 1)
    if w.shape[1] < 4:
        share[:, w.shape[1] :] = 0
    share = np.round(share / share.sum(1, keepdims=True) * 255).astype(int)
    share[:, 0] += 255 - share.sum(1)
    d = np.zeros(t.size, [("p", "<f4", 3), ("n", "<f4", 3), ("uv", "<f4", 2), ("b", "u1", 4), ("w", "u1", 4)])
    i = t.ravel()
    d["p"], d["n"], d["uv"], d["b"], d["w"] = v[i], n[i], uv.reshape(-1, 2), best[i], share[i]
    data = [b"DEER", struct.pack("<4I", 1, len(animal.names), 1, len(clips))]
    for p, at in zip(animal.parents, animal.at):
        m = np.eye(4)
        m[:3, 3] = -at
        data.append(struct.pack("<i16f", p, *m.T.ravel()))
    data += [struct.pack("<I", len(d)), d.tobytes()]
    for clip in clips:
        data.append(struct.pack("<I", len(clip)))
        for pose in clip:
            for b, (bone, p, at) in enumerate(zip(animal.names, animal.parents, animal.at)):
                move = at + (V(*pose.get("move", (0, 0, 0))) if p < 0 else -animal.at[p])
                data.append(struct.pack("<10f", *move, *quaternion(turned(*pose.get(bone, (0, 0, 0)))), 1, 1, 1))
    with open(os.path.join(OUT, name + ".bin"), "wb") as f:
        f.write(b"".join(data))
    png(name, paint(v, t, uv, n, coat))
    print("MADE", name, len(t), "triangles", len(animal.names), "bones", [len(c) for c in clips])
    return v, w


# ---- The fox

def fox():
    a = Animal()
    a.bone("hips", None, -0.62, 0, 1.04)
    a.bone("spine", "hips", -0.22, 0, 1.07)
    a.bone("chest", "spine", 0.24, 0, 1.06)
    a.bone("neck", "chest", 0.56, 0, 1.13)
    a.bone("head", "neck", 0.86, 0, 1.36)
    for i, (x, z) in enumerate([(-0.82, 1.07), (-1.12, 0.94), (-1.45, 0.80), (-1.80, 0.72)]):
        a.bone(f"tail{i}", f"tail{i - 1}" if i else "hips", x, 0, z)
    for s, y in (("L", 0.13), ("R", -0.13)):
        a.bone("arm" + s, "chest", 0.40, y, 0.93)
        a.bone("elbow" + s, "arm" + s, 0.30, y, 0.63)
        a.bone("wrist" + s, "elbow" + s, 0.40, y, 0.27)
        a.bone("paw" + s, "wrist" + s, 0.44, y, 0.06)
        a.bone("thigh" + s, "hips", -0.64, y, 0.95)
        a.bone("knee" + s, "thigh" + s, -0.46, y, 0.62)
        a.bone("hock" + s, "knee" + s, -0.80, y, 0.35)
        a.bone("foot" + s, "hock" + s, -0.72, y, 0.06)
    # Trunk: deep chest, narrow waist
    a.part("hips", (-0.66, 0, 1.00), (-0.42, 0, 1.00), 0.195, 0.20, (1, 0.86, 1))
    a.part("spine", (-0.40, 0, 1.01), (0.05, 0, 0.99), 0.195, 0.215, (1, 0.84, 1), 0.12)
    a.part("chest", (0.05, 0, 0.98), (0.42, 0, 1.00), 0.225, 0.225, (1, 0.84, 1), 0.12)
    a.part("neck", (0.46, 0, 1.05), (0.80, 0, 1.30), 0.205, 0.150, (1, 0.92, 1), 0.12)
    # A foxes' ruff under the chin
    a.part("neck", (0.62, 0, 1.06), (0.80, 0, 1.20), 0.13, 0.11, (1, 1.1, 1), 0.10)
    # Head
    a.part("head", (0.89, 0, 1.36), (0.98, 0, 1.36), 0.140, 0.128, (1, 1.05, 0.92), 0.08)
    a.part("head", (1.02, 0, 1.325), (1.27, 0, 1.285), 0.078, 0.036, (1, 0.95, 0.9), 0.07)
    a.part("head", (0.98, 0, 1.275), (1.21, 0, 1.250), 0.055, 0.028, (1, 0.9, 1), 0.04)
    a.part("head", (1.29, 0, 1.295), (1.305, 0, 1.293), 0.024, 0.022, melt=0.012)
    for y in (1, -1):
        a.part("head", (0.95, 0.085 * y, 1.30), (0.90, 0.115 * y, 1.27), 0.060, 0.055, melt=0.06)
        a.part("head", (0.885, 0.085 * y, 1.43), (0.865, 0.115 * y, 1.625), 0.062, 0.010, (0.45, 1, 1), 0.02)
        a.part("head", (1.045, 0.066 * y, 1.385), (1.05, 0.066 * y, 1.385), 0.018, 0.018, melt=0.008)
    # Brush
    radii = [0.055, 0.125, 0.165, 0.15, 0.03]
    at = [(-0.80, 1.05), (-1.12, 0.94), (-1.45, 0.80), (-1.80, 0.72), (-2.12, 0.71)]
    for i in range(4):
        (x, z), (u, w) = at[i], at[i + 1]
        a.part(f"tail{i}", (x, 0, z), (u, 0, w), radii[i], radii[i + 1], melt=0.06)
    for s, y in (("L", 0.13), ("R", -0.13)):
        a.part("arm" + s, (0.36, y * 0.75, 0.98), (0.30, y, 0.66), 0.125, 0.068, (1, 0.72, 1), 0.07)
        a.part("elbow" + s, (0.30, y, 0.64), (0.40, y, 0.29), 0.062, 0.037, melt=0.04)
        a.part("wrist" + s, (0.40, y, 0.28), (0.44, y, 0.07), 0.037, 0.034, melt=0.03)
        a.part("paw" + s, (0.45, y, 0.045), (0.53, y, 0.036), 0.046, 0.036, (1, 1.05, 0.9), 0.03)
        a.part("thigh" + s, (-0.62, y * 0.75, 0.96), (-0.48, y, 0.66), 0.165, 0.085, (1, 0.66, 1), 0.07)
        a.part("knee" + s, (-0.49, y, 0.63), (-0.78, y, 0.36), 0.078, 0.036, (1, 0.8, 1), 0.05)
        a.part("hock" + s, (-0.79, y, 0.35), (-0.73, y, 0.07), 0.038, 0.032, melt=0.03)
        a.part("foot" + s, (-0.72, y, 0.044), (-0.63, y, 0.036), 0.045, 0.036, (1, 1.05, 0.9), 0.03)
    v, t, uv = skin(a, 0.0165, 9000)
    w = a.weights(v, 0.022)

    def coat(p, n):
        x, y, z = p.T
        flow = p * V(1, 2.4, 2.4)
        fine = noise(flow, 55, 1) * 0.5 + noise(flow, 120, 2) * 0.5
        big = noise(p, 7, 3)
        red = V(0.58, 0.31, 0.145) * (0.80 + 0.28 * fine + 0.18 * (big - 0.5))[:, None]
        # Darker and greyer along the back
        ridge = smooth(n[:, 2], 0.35, 0.95) * smooth(z, 0.95, 1.2) * (x < 0.8)
        c = red * (1 - 0.30 * ridge[:, None])
        mix = lambda c, to, m: c + (V(*to) * (0.84 + 0.30 * fine)[:, None] - c) * np.clip(m, 0, 1)[:, None]
        rough = (big - 0.5) * 0.07 + (fine - 0.5) * 0.05
        tail = x < -0.84 - (z - 0.95) * 0.6
        legs = z + rough
        # White under the belly, on breast, throat and cheeks
        under = smooth(-n[:, 2] + rough * 3, 0.35, 0.75) * (z > 0.68) * ~tail * (x < 0.65)
        breast = smooth(x + rough, 0.50, 0.60) * smooth(1.13 + (x - 0.6) * 0.75 - z + rough, -0.02, 0.05) * (z > 0.72)
        cheeks = (x > 0.84) * smooth(1.318 - (x - 1.0) * 0.16 - z + rough * 0.5, -0.012, 0.018)
        c = mix(c, (0.86, 0.80, 0.70), np.maximum(np.maximum(under, breast), cheeks))
        # Black stockings
        c = mix(c, (0.075, 0.055, 0.045), smooth(0.54 - legs, -0.05, 0.10) * ~tail)
        # Brush: dark hairs over red, with a white tip
        c = mix(c, (0.20, 0.11, 0.07), tail * smooth(-x, 1.0, 1.5) * (0.25 + 0.6 * smooth(fine, 0.4, 0.75)))
        c = mix(c, (0.90, 0.87, 0.80), smooth(-x + rough * 1.5, 1.83, 1.90))
        # Ears: black behind, pale in front
        ear = smooth(z, 1.475, 1.52) * (x < 0.95) * (x > 0.75)
        c = mix(c, (0.07, 0.05, 0.045), ear * (n[:, 0] < 0.25))
        c = mix(c, (0.70, 0.60, 0.50), ear * (n[:, 0] >= 0.25))
        # Nose, the line from it to the eyes, and eyes
        c = mix(c, (0.03, 0.025, 0.025), smooth(x, 1.292, 1.302))
        for s in (1, -1):
            far = np.linalg.norm(p - V(1.052, 0.075 * s, 1.386), axis=1)
            c = mix(c, (0.10, 0.06, 0.04), 1 - smooth(far, 0.026, 0.042))
            c = mix(c, (0.38, 0.20, 0.04), 1 - smooth(far, 0.014, 0.020))
            c = mix(c, (0.01, 0.01, 0.01), 1 - smooth(far, 0.006, 0.010))
            line = np.abs(np.linalg.norm(p - V(1.15, 0.045 * s, 1.335), axis=1))
            c = mix(c, (0.22, 0.10, 0.05), (1 - smooth(line, 0.012, 0.045)) * 0.7)
        return c

    # A gallop: 13 pictures of 1/30 s. Both hind legs push nearly together, then the forelegs land.
    def run(q):
        q *= 2 * math.pi
        wave = lambda shift, a, b=0.0: b + a * math.cos(q - shift * 2 * math.pi)
        bend = wave(0.0, 17)  # + gathers, - stretches
        # Turns around y: + swings what hangs down to the back, and what points forward downwards.
        pose = {
            "move": (0, 0, 0.05 + wave(0.62, 0.07)),
            "hips": (0, wave(0.05, -9, -2), 0),
            "spine": (0, bend * 0.75, 0),
            "chest": (0, bend * 0.55 + wave(0.3, 4), 0),
            "neck": (0, -bend * 0.75 + 6, 0),
            "head": (0, -bend * 0.35 - 4, 0),
        }
        for i in range(4):
            pose[f"tail{i}"] = (0, [16, 4, -3, -6][i] + wave(0.12 + 0.12 * i, [7, 8, 9, 9][i]), wave(0.1 * i, 3))
        for s, late in (("L", 0.0), ("R", 0.09)):
            # Forelegs reach forward when the back is stretched
            f = lambda sh, a, b=0.0: wave(sh + late, a, b)
            pose["arm" + s] = (0, f(0.03, 46, 2), 0)
            pose["elbow" + s] = (0, f(0.90, -40, -34) if True else 0, 0)
            pose["wrist" + s] = (0, f(0.12, 38, 26), 0)
            pose["paw" + s] = (0, f(0.12, 26, 16), 0)
            # Hind legs reach forward when it is bent
            h = lambda sh, a, b=0.0: wave(sh + late * 0.7, a, b)
            pose["thigh" + s] = (0, h(0.0, -48, 6), 0)
            pose["knee" + s] = (0, h(0.78, 34, 16), 0)
            pose["hock" + s] = (0, h(0.80, -36, -10), 0)
            pose["foot" + s] = (0, h(0.72, 30, 14), 0)
        return pose

    gallop = [run(i / 13) for i in range(14)]
    # A shot fox tumbles on its side: the chest goes down first, the legs go slack.
    down = {"move": (0, -0.35, -0.90), "hips": (84, 0, 0), "spine": (0, 8, 4), "chest": (6, 6, 4), "neck": (0, 26, -8), "head": (0, 14, 0),
            "tail0": (0, -14, 12), "tail1": (0, -6, 16), "tail2": (0, 0, 10), "tail3": (0, 0, 6)}
    slack = dict(armL=(-14, 32), elbowL=(0, -40), wristL=(0, 22), pawL=(0, 30), thighL=(-14, -26), kneeL=(0, 24), hockL=(0, -18), footL=(0, 26),
                 armR=(4, -12), elbowR=(0, -28), wristR=(0, 30), pawR=(0, 24), thighR=(4, 16), kneeR=(0, 14), hockR=(0, -20), footR=(0, 28))
    down.update({k: (x, y, 0) for k, (x, y) in slack.items()})
    fall = []
    for i in range(28):
        s = i / 27
        part = float(smooth(np.array(s), 0, 0.72))
        begin = gallop[6]
        mix = {k: tuple(b * (1 - part) + e * part for b, e in zip(begin.get(k, (0, 0, 0)), down.get(k, (0, 0, 0)))) for k in {*begin, *down}}
        # The nose dives, then all of it settles.
        dive = math.sin(math.pi * min(s / 0.6, 1))
        mix["hips"] = tuple(p + q for p, q in zip(mix["hips"], (0, 14 * dive, 0)))
        settle = math.sin(math.pi * min(max((s - 0.66) / 0.25, 0), 1)) * 0.05
        mix["move"] = tuple(p + q for p, q in zip(mix["move"], (0, 0, settle)))
        fall.append(mix)
    lay(a, v, w, fall)
    write("fox", a, [(v, t, uv, w)], [gallop, fall], coat)


def lay(a, v, w, clip):
    """Lifts or lowers every pose that would be under the ground, and the last ones onto it."""
    rest = [np.linalg.inv(m) for m in places(a, {})]
    for i, pose in enumerate(clip):
        m = np.array([p @ r for p, r in zip(places(a, pose), rest)])
        q = np.einsum("vb,bij,vj->vi", w, m, np.c_[v, np.ones(len(v))])
        low = np.percentile(q[:, 2], 0.5)
        part = max(0, i / (len(clip) - 1) * 2 - 1)
        up = -low if low < 0 else -low * part
        x, y, z = pose["move"]
        pose["move"] = (x, y, z + up)


# ---- The crow

def crow():
    a = Animal()
    a.bone("body", None, 0, 0, 0)
    a.bone("neck", "body", 0.30, 0, 0.05)
    a.bone("head", "neck", 0.46, 0, 0.09)
    a.bone("tail", "body", -0.34, 0, 0.0)
    for s, y in (("L", 1), ("R", -1)):
        a.bone("wing" + s, "body", 0.17, 0.11 * y, 0.08)
        a.bone("fore" + s, "wing" + s, 0.12, 0.46 * y, 0.10)
        a.bone("hand" + s, "fore" + s, 0.20, 0.86 * y, 0.10)
    a.part("body", (-0.30, 0, -0.01), (0.10, 0, -0.01), 0.075, 0.150, (1, 0.95, 0.92))
    a.part("body", (0.10, 0, -0.01), (0.24, 0, 0.02), 0.150, 0.125, (1, 0.95, 0.95), 0.08)
    a.part("tail", (-0.32, 0, -0.01), (-0.46, 0, 0.0), 0.070, 0.030, (1, 1.2, 0.6), 0.06)
    a.part("neck", (0.27, 0, 0.04), (0.44, 0, 0.08), 0.110, 0.085, melt=0.08)
    a.part("head", (0.46, 0, 0.09), (0.51, 0, 0.095), 0.084, 0.076, (1, 0.94, 0.94), 0.05)
    a.part("head", (0.55, 0, 0.085), (0.735, 0, 0.060), 0.038, 0.010, (1, 0.72, 1), 0.02)
    for s, y in (("L", 1), ("R", -1)):
        # The arm in the wing, thin and flat, and the feet drawn up under the tail
        a.part("wing" + s, (0.17, 0.10 * y, 0.07), (0.13, 0.46 * y, 0.10), 0.060, 0.036, (1, 1, 0.62), 0.05)
        a.part("fore" + s, (0.13, 0.46 * y, 0.10), (0.20, 0.86 * y, 0.10), 0.036, 0.022, (1, 1, 0.62), 0.03)
        a.part("hand" + s, (0.20, 0.86 * y, 0.10), (0.14, 1.12 * y, 0.10), 0.022, 0.010, (1, 1, 0.6), 0.02)
        a.part("body", (-0.10, 0.05 * y, -0.12), (-0.32, 0.045 * y, -0.085), 0.020, 0.012, melt=0.015)
    v, t, uv = skin(a, 0.0095, 3600)
    w = a.weights(v, 0.02)
    uv = uv * V(0.72, 1)
    meshes = [(v, t, uv, w)]
    B = a.names.index

    def feather(root, tip, wide, bones, up=0.0, lift=0.0, blunt=0.55):
        """A narrow leaf from root to tip, with a ridge along its shaft."""
        root, tip = V(*root), V(*tip)
        way = tip - root
        side = np.cross(way, V(0, 0, 1))
        side /= np.linalg.norm(side)
        rows, vs, ts, us, ws = 7, [], [], [], []
        for i in range(rows):
            k = i / (rows - 1)
            half = wide / 2 * (0.55 + 0.45 * min(k / 0.4, 1)) * math.sqrt(max(0.0, 1 - max(0, (k - blunt) / (1.02 - blunt)) ** 2))
            mid = root + way * k + V(0, 0, lift * k * (1 - k) * 4 * 0.5)
            for j, s in enumerate((-1, 0, 1)):
                vs.append(mid + side * half * s + V(0, 0, up - 0.010 * abs(s)))
                us.append((0.86 + 0.115 * s, 0.03 + 0.94 * k))
                weight = np.zeros(len(a.names))
                for bone, much in bones:
                    weight[B(bone)] += much
                ws.append(weight)
            if i:
                for j in (0, 1):
                    p = (i - 1) * 3 + j
                    ts += [(p, p + 1, p + 4), (p, p + 4, p + 3)]
        ts, us = np.array(ts), np.array(us)
        vs = np.array(vs)
        if normals(vs, ts)[:, 2].mean() < 0:
            ts = ts[:, ::-1]
        meshes.append((vs, ts, us[ts], np.array(ws)))

    for s, y in (("L", 1), ("R", -1)):
        # Ten primaries spread like fingers, then the shorter ones along the arm.
        for i in range(9):
            k = i / 8
            ang = math.radians(8 + 78 * (1 - k) ** 1.0)
            r = V(0.18 - 0.02 * (1 - k), (0.90 + 0.20 * k) * y, 0.095 + 0.004 * i)
            long = 0.52 + 0.17 * math.sin(math.pi * min(k * 1.05, 1) * 0.72)
            feather(r, r + V(-math.sin(ang) * long, math.cos(ang) * long * y, 0.0), 0.098, [("hand" + s, 1)], lift=0.02, blunt=0.62)
        for i in range(9):
            k = i / 8
            r = V(0.12 + 0.07 * k, (0.20 + 0.68 * k) * y, 0.085 + 0.002 * i)
            long = 0.50 + 0.05 * math.sin(math.pi * k)
            near = min(max((k - 0.30) / 0.25, 0), 1)
            feather(r, r + V(-long, 0.07 * k * y, -0.01), 0.125, [("wing" + s, 1 - near), ("fore" + s, near)], lift=0.05)
        # Coverts: a second, shorter layer over their roots
        for i in range(10):
            k = i / 9
            r = V(0.17 + 0.06 * k, (0.16 + 0.80 * k) * y, 0.118)
            near, far = min(max((k - 0.30) / 0.25, 0), 1), min(max((k - 0.85) / 0.1, 0), 1)
            feather(r, r + V(-0.27, 0.03 * y, -0.012), 0.125, [("wing" + s, 1 - near), ("fore" + s, near - far), ("hand" + s, far)], lift=0.04)
    for i in range(9):
        k = i / 4 - 1
        ang = math.radians(12 * k)
        long = 0.55 - 0.07 * k * k
        r = V(-0.30, 0.055 * k, 0.02 - 0.006 * abs(k))
        feather(r, r + V(-math.cos(ang) * long, math.sin(ang) * long, -0.01), 0.10, [("tail", 1)], lift=0.01, blunt=0.75)

    def coat(p, n):
        x, y, z = p.T
        flow = p * V(0.6, 1.5, 1.5)
        fine = noise(flow, 60, 5) * 0.6 + noise(flow, 140, 6) * 0.4
        scales = noise(p * V(1, 1.4, 1.4), 26, 8)
        c = V(0.075, 0.080, 0.095) * (0.62 + 0.55 * fine + 0.45 * scales)[:, None]
        # Violet and blue sheen on the back and the wings
        sheen = smooth(n[:, 2], 0.1, 0.9)[:, None]
        c = c + sheen * V(0.012, 0.018, 0.045) * (0.6 + 0.8 * scales)[:, None]
        beak = smooth(x, 0.555, 0.575)[:, None]
        c = c * (1 - beak) + V(0.055, 0.052, 0.05) * (0.8 + 0.3 * fine)[:, None] * beak
        for s in (1, -1):
            far = np.linalg.norm(p - V(0.525, 0.066 * s, 0.112), axis=1)[:, None]
            c = np.where(far < 0.016, V(0.02, 0.015, 0.012), c)
            c = np.where((far < 0.016) & (z[:, None] > 0.117), V(0.5, 0.5, 0.5), c)
        return c

    # Two beats a second and a glide
    def beat(q, strength=1.0):
        q *= 2 * math.pi
        up = math.sin(q)
        trail = math.sin(q - 0.75)
        pose = {"move": (0, 0, -0.045 * trail * strength), "body": (0, -4, 0), "neck": (0, 2 + 2 * trail, 0), "head": (0, 3, 0), "tail": (0, 3 * trail, 0)}
        folded = max(0.0, math.sin(q + 1.2)) * strength
        for s, y in (("L", 1), ("R", -1)):
            pose["wing" + s] = ((34 * up * strength + 6) * y, -5 * math.cos(q) * strength, 0)
            # On the way up the wrists come forward and the hands fold back.
            pose["fore" + s] = ((20 * trail * strength - 5) * y, 0, -16 * folded * y)
            pose["hand" + s] = ((18 * math.sin(q - 1.3) * strength - 2) * y, 0, 34 * folded * y)
        return pose

    fly = [beat(i / 12) for i in range(13)]
    glide = [beat(0.0 + 0.02 * math.sin(i / 30 * 2 * math.pi), 0.12) for i in range(31)]
    # Shot, it tumbles with its wings blown up, and lies with them half open.
    tumble = []
    for i in range(25):
        k = i / 24
        flap = math.sin(k * 6 * math.pi)
        pose = {"move": (0, 0, 0), "body": (360 * k, 40, 0), "neck": (0, 30, 15 * flap), "head": (0, 20, 0), "tail": (0, 10 * flap, 0)}
        for s, y in (("L", 1), ("R", -1)):
            pose["wing" + s] = ((52 + 9 * flap) * y, 0, 8 * y)
            pose["fore" + s] = (16 * y, 0, -22 * y)
            pose["hand" + s] = ((10 - 9 * flap) * y, 0, 36 * y)
        tumble.append(pose)
    lying = {"move": (0, 0, 0.10), "body": (172, 0, 0), "neck": (0, -8, 34), "head": (0, 0, 20), "tail": (0, 4, 6),
             "wingL": (-4, 0, 12), "foreL": (-6, 0, -20), "handL": (-3, 0, 30), "wingR": (3, 0, -48), "foreR": (6, 0, 74), "handR": (4, 0, -84)}
    lie = [dict(lying), dict(lying)]
    all_v, all_w = np.concatenate([m[0] for m in meshes]), np.concatenate([m[3] for m in meshes])
    lay(a, all_v, all_w, lie)
    lie[0] = dict(lie[1])

    def both(p, n):
        # Feathers are painted by their place in the picture afterwards.
        return coat(p, n)

    write("crow", a, meshes, [fly, glide, tumble, lie], both)
    # The strip that all feathers share: barbs that slant away from a pale shaft
    i = bpy.data.images["crow"]
    p = np.empty(SKIN * SKIN * 4, "f4")
    i.pixels.foreach_get(p)
    p = p.reshape(SKIN, SKIN, 4)[::-1].copy()
    x0 = int(0.735 * SKIN)
    yy, xx = np.meshgrid(np.arange(SKIN) / SKIN, np.arange(x0, SKIN) / SKIN, indexing="ij")
    off = np.abs(xx - 0.86) / 0.115
    slant = np.stack([(yy * 26 - off * 3.2) * 1.0, off * 0.9, xx * 0 + 0.5], -1)
    barbs = noise(slant, 3.0, 4) * 0.55 + noise(slant * V(5, 1, 1), 3.0, 5) * 0.45
    c = V(0.070, 0.074, 0.092) * (0.55 + 0.75 * barbs)[..., None] * (1.05 - 0.40 * off)[..., None]
    c += V(0.012, 0.015, 0.045) * (1 - off)[..., None]
    shaft = (1 - smooth(off, 0.02, 0.06))[..., None]
    c = c * (1 - shaft) + V(0.12, 0.11, 0.11) * shaft
    p[:, x0:, :3] = c
    png("crow", p[..., :3])


# ---- Bigfoot's footprint: a hollow in the ground, seen from above

def footprint():
    a = Animal()
    a.bone("print", None, 0, 0, 0)
    # A left foot 17 inches long: heel, sole, ball and five toes, as one outline
    long = 1.42
    outline = [(-0.70, 0.0), (-0.66, 0.15), (-0.52, 0.215), (-0.30, 0.20), (-0.05, 0.215), (0.18, 0.275), (0.36, 0.30), (0.46, 0.22),
               (0.49, 0.05), (0.47, -0.12), (0.40, -0.25), (0.26, -0.305), (0.08, -0.24), (-0.14, -0.155), (-0.36, -0.15), (-0.54, -0.185), (-0.66, -0.13)]
    blobs = [(np.array(outline) * V(1, 1), 0)]
    for x, y, r in ((0.640, -0.175, 0.112), (0.645, -0.005, 0.082), (0.605, 0.115, 0.070), (0.545, 0.212, 0.062), (0.470, 0.290, 0.054)):
        k = np.linspace(0, 2 * math.pi, 18, endpoint=False)
        blobs.append((np.stack([x + 1.12 * r * np.cos(k), y + 0.92 * r * np.sin(k)], 1), 1))
    meshes = []
    for line, _ in blobs:
        # Smoothed closed line, then rings toward the middle
        n = len(line)
        fine = []
        for i in range(n):
            p0, p1, p2, p3 = (line[(i + k) % n] for k in (-1, 0, 1, 2))
            for u in np.linspace(0, 1, 4, endpoint=False):
                fine.append(0.5 * (2 * p1 + (p2 - p0) * u + (2 * p0 - 5 * p1 + 4 * p2 - p3) * u * u + (3 * p1 - p0 - 3 * p2 + p3) * u**3))
        fine = np.array(fine) * long / 1.42
        mid, m = fine.mean(0), len(fine)
        # The rim is trodden up a little and slopes into the hollow, which has to look deep though flat.
        rings = [(1.10, 0.004), (1.0, 0.030), (0.90, 0.016), (0.70, 0.010), (0.35, 0.010)]
        v = np.concatenate([np.c_[mid + (fine - mid) * k, np.full(m, z)] for k, z in rings] + [np.array([[*mid, 0.010]])])
        t = []
        for r in range(len(rings) - 1):
            for i in range(m):
                p, q = r * m + i, r * m + (i + 1) % m
                t += [(p, q, q + m), (p, q + m, p + m)]
        last = (len(rings) - 1) * m
        t += [(last + i, last + (i + 1) % m, len(v) - 1) for i in range(m)]
        t = np.array(t)
        if normals(v, t)[:, 2].mean() < 0:
            t = t[:, ::-1]
        # The colour comes from how deep it is, for which the picture has the rings from left to right.
        depth = np.concatenate([np.full(m, k) for k in (0.02, 0.22, 0.45, 0.75, 0.95)] + [[0.98]])
        round_ = np.concatenate([np.arange(m) / m * 4 % 1.0] * 5 + [[0.5]])
        meshes.append((v, t, np.stack([depth, 0.1 + 0.8 * np.abs(round_ * 2 - 1)], 1)[t], np.ones((len(v), 1))))
    write("footprint", a, meshes, [[{}, {}]], lambda p, n: np.zeros_like(p))
    yy, xx = np.meshgrid(np.arange(SKIN) / SKIN, np.arange(SKIN) / SKIN, indexing="ij")
    grain = noise(np.stack([xx * 3, yy, xx * 0], -1), 38, 9) * 0.6 + noise(np.stack([xx * 3, yy, xx * 0], -1), 110, 10) * 0.4
    dark, light = V(0.21, 0.155, 0.105), V(0.38, 0.30, 0.21)
    m = 1 - smooth(xx + (grain - 0.5) * 0.12, 0.18, 0.40)
    png("footprint", (dark + (light - dark) * m[..., None]) * (0.65 + 0.7 * grain)[..., None])


# ---- What deer leave behind

def droppings():
    """A heap of pellets, some rolled away from it, about nine inches across."""
    a = Animal()
    a.bone("heap", None, 0, 0, 0)
    rand = np.random.default_rng(4)
    rings, round_ = 7, 10
    meshes, lying = [], []
    for i in range(46):
        # Most in the middle. Each comes down on whatever lies there already.
        far = 0.30 * (rand.random() ** 0.9 if i < 38 else 0.85 + 0.55 * rand.random())
        angle = rand.random() * 2 * math.pi
        x, y = far * math.cos(angle) * 1.2, far * math.sin(angle) * 0.85
        long, thick = 0.046 + 0.012 * rand.random(), 0.030 + 0.006 * rand.random()
        z = thick * 0.85
        for u, v, w in lying:
            d = math.hypot(x - u, y - v)
            if d < 0.062:
                z = max(z, w + math.sqrt(0.062**2 - d * d) * 0.85)
        lying.append((x, y, z))
        up = np.linspace(0, math.pi, rings)
        k = np.linspace(0, 2 * math.pi, round_, endpoint=False)
        # One end is pointed, the other has a dimple.
        shape = np.sin(up) ** 0.85 * (1 - 0.22 * np.cos(up))
        length = np.cos(up) * long
        length[-1] += 0.010
        v = np.stack([np.repeat(length, round_), np.outer(shape, np.cos(k)).ravel() * thick, np.outer(shape, np.sin(k)).ravel() * thick], 1)
        v *= 1 + 0.10 * (noise(v + i, 40, 5)[:, None] - 0.5)
        v = v @ turned(rand.random() * 360, rand.normal() * 16, rand.random() * 360).T + V(x, y, z)
        t = []
        for r in range(rings - 1):
            for j in range(round_):
                p, q = r * round_ + j, r * round_ + (j + 1) % round_
                t += [(p, q, q + round_), (p, q + round_, p + round_)]
        t = np.array(t)
        if ((v[t].mean(1) - V(x, y, z)) * np.cross(v[t[:, 1]] - v[t[:, 0]], v[t[:, 2]] - v[t[:, 0]])).sum() < 0:
            t = t[:, ::-1]
        # Each has its own place in the picture.
        corner = V(i % 8, i // 8) / 8 + 0.006
        place = np.stack([np.repeat(np.linspace(0, 1, rings), round_), np.tile(1 - np.abs(np.linspace(-1, 1, round_)), rings)], 1) * 0.113 + corner
        meshes.append((v, t, place[t], np.ones((len(v), 1))))
    write("droppings", a, meshes, [[{}, {}]], lambda p, n: np.zeros_like(p))
    yy, xx = np.meshgrid(np.arange(SKIN) / SKIN, np.arange(SKIN) / SKIN, indexing="ij")
    q = np.stack([xx, yy, xx * 0], -1)
    grain, own = noise(q, 160, 3), noise(np.floor(q * 8), 7.3, 4)
    dark, light = V(0.19, 0.145, 0.10), V(0.34, 0.265, 0.18)
    png("droppings", (dark + (light - dark) * (0.65 * own + 0.35 * noise(q, 60, 6))[..., None]) * (0.72 + 0.56 * grain)[..., None])


def scrape():
    """Earth that a buck pawed bare, four feet long, with the clods thrown out behind it. Its edge
    dips under the ground, so that the ground itself draws a ragged outline."""
    a = Animal()
    a.bone("earth", None, 0, 0, 0)
    n, m = 61, 41
    x, y = (g.ravel() for g in np.meshgrid(np.linspace(-2.7, 2.3, n), np.linspace(-1.55, 1.55, m), indexing="ij"))
    q = np.stack([x, y, x * 0], 1)
    wild = noise(q, 1.6, 1) * 0.45 + noise(q, 4.2, 2) * 0.35 + noise(q, 9, 14) * 0.2 - 0.5
    # From 0 in the middle to 1 at the edge
    r = np.sqrt((x / 1.95) ** 2 + (y / (1.02 + 0.10 * x / 2)) ** 2) + wild * 0.75
    # Hooves drew furrows along it, each a little askew.
    furrow = np.zeros(len(x))
    for at, slant, wide in ((-0.62, 0.05, 0.12), (-0.33, -0.04, 0.10), (-0.06, 0.03, 0.13), (0.24, -0.06, 0.11), (0.50, 0.04, 0.12), (0.72, -0.02, 0.09)):
        furrow += np.exp(-(((y - at - slant * x + (noise(q, 1.3, 3) - 0.5) * 0.16) / wide) ** 2)) * smooth(noise(q * V(0.5, 3, 1), 2.0, 4), 0.25, 0.6)
    furrow *= 1 - smooth(r, 0.6, 0.95)
    clods = noise(q, 5.5, 6) * 0.6 + noise(q, 12, 7) * 0.4
    rim = np.exp(-(((r - 0.80) / 0.17) ** 2)) * (0.55 + 0.9 * smooth(-x, -0.8, 1.6))
    z = 0.075 + 0.09 * rim * (0.2 + 1.5 * clods) - 0.034 * furrow + 0.035 * (clods - 0.5) - 0.24 * smooth(r, 0.80, 1.25)
    v = np.stack([x, y, z], 1)
    keep = r < 1.3
    i, j = (g.ravel() for g in np.meshgrid(np.arange(n - 1), np.arange(m - 1), indexing="ij"))
    p = i * m + j
    t = np.concatenate([np.stack([p, p + m, p + m + 1], 1), np.stack([p, p + m + 1, p + 1], 1)])
    t = t[keep[t].all(1)]
    used, t = np.unique(t, return_inverse=True)
    v, t = v[used], t.reshape(-1, 3)
    place = np.stack([(v[:, 0] + 2.7) / 5.0, (v[:, 1] + 1.55) / 3.1], 1) * 0.98 + 0.01
    meshes = [(v, t, place[t], np.ones((len(v), 1)))]
    # Clods lie around it, most of them where the hooves threw them.
    rand = np.random.default_rng(8)
    ball = np.array([(1, 0, 0), (0, 1, 0), (-1, 0, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1), *[(x, y, z) for x in (-0.6, 0.6) for y in (-0.6, 0.6) for z in (-0.6, 0.6)]], float)
    hull = bmesh.new()
    for c in ball:
        hull.verts.new(c)
    bmesh.ops.convex_hull(hull, input=hull.verts)
    bmesh.ops.triangulate(hull, faces=hull.faces)
    hull.verts.index_update()
    faces = np.array([[c.index for c in f.verts] for f in hull.faces])
    ball = np.array([c.co for c in hull.verts])
    turn = (np.cross(ball[faces[:, 1]] - ball[faces[:, 0]], ball[faces[:, 2]] - ball[faces[:, 0]]) * ball[faces].mean(1)).sum(1) < 0
    faces[turn] = faces[turn][:, ::-1]
    for _ in range(90):
        angle = rand.normal(math.pi, 1.15)
        far = 0.78 + abs(rand.normal()) * 0.30
        size = 0.028 + 0.05 * rand.random() ** 2
        at = V(1.95 * far * math.cos(angle), 1.05 * far * math.sin(angle), size * 0.25)
        c = ball * size * rand.uniform(0.6, 1.2, (len(ball), 1)) * V(1.2, 1, 0.75) @ turned(z=rand.random() * 360).T + at
        spot = rand.random(2) * 0.9
        meshes.append((c, faces, (ball[:, :2] * 0.02 + spot + 0.04)[faces], np.ones((len(c), 1))))
    write("scrape", a, meshes, [[{}, {}]], lambda p, n: np.zeros_like(p))
    yy, xx = np.meshgrid(np.arange(SKIN) / SKIN, np.arange(SKIN) / SKIN, indexing="ij")
    q = np.stack([xx * 5, yy * 3.1, xx * 0], -1)
    grain = noise(q, 70, 8) * 0.5 + noise(q, 24, 9) * 0.5
    streak = noise(q * V(0.35, 3.2, 1), 5, 10)
    dark, earth, dry = V(0.25, 0.175, 0.12), V(0.43, 0.32, 0.215), V(0.56, 0.45, 0.33)
    c = dark + (earth - dark) * smooth(streak * 0.65 + noise(q, 3, 11) * 0.35, 0.25, 0.75)[..., None]
    c = c + (dry - c) * (0.6 * smooth(noise(q, 13, 12), 0.68, 0.85))[..., None]
    png("scrape", c * (0.62 + 0.76 * grain)[..., None])


if __name__ == "__main__":
    for name, make in (("fox", fox), ("crow", crow), ("footprint", footprint), ("droppings", droppings), ("scrape", scrape)):
        if not WANTED or name in WANTED:
            bpy.ops.wm.read_factory_settings(use_empty=True)
            make()
