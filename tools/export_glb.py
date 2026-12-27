"""Writes the finished models as GLB files, for other programs and projects.

    python tools/export_glb.py OUT [truck buildings outdoors weapons hands animals deer]

Reads what the game reads: the folder `assets`, and the deer's folder from the variable DH2_DEER.
Files are in metres; y is up and what looks or drives ahead does so along +z. The game paints fine
grain, metal and camouflage while it draws. Here that is part of the pictures. Needs numpy, scipy,
Pillow, and Blender to lay out the weapons' pictures."""

import io
import json
import os
import pathlib
import re
import struct
import subprocess
import sys
import tempfile

import numpy as np
from PIL import Image
from scipy import ndimage
from scipy.spatial.transform import Rotation

HERE = pathlib.Path(__file__).resolve().parent
ASSETS = HERE.parent / "assets"
SHADER = (HERE.parent / "crates/dh2-preview/src/shader.wgsl").read_text(encoding="utf8")
BLENDER = os.environ.get("BLENDER", "C:/Program Files/Blender Foundation/Blender 5.2/blender.exe")
FOOT = 0.3048
# From models that look along +x with z up, and from weapons that point along +y. Both only turn.
AHEAD_X = np.array([(0, 1, 0), (0, 0, 1), (1, 0, 0)], float)
AHEAD_Y = np.array([(-1, 0, 0), (0, 0, 1), (0, 1, 0)], float)


def linear(c):
    return np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)


def shown(c):
    c = np.clip(c, 0, 1)
    return np.where(c < 0.0031308, c * 12.92, 1.055 * np.maximum(c, 1e-9) ** (1 / 2.4) - 0.055)


def smooth(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def bright(c):
    return c @ np.array((0.3, 0.59, 0.11))


# ---- Files

class Glb:
    def __init__(self):
        self.j = {"asset": {"version": "2.0", "generator": "Deer Hunter II HD, export_glb.py"}, "scene": 0, "scenes": [{"nodes": []}], "nodes": [], "meshes": [], "accessors": [], "bufferViews": [], "materials": []}
        self.data = bytearray()

    def add(self, kind, thing):
        self.j.setdefault(kind, []).append(thing)
        return len(self.j[kind]) - 1

    def view(self, raw, target=None):
        self.data += b"\0" * (-len(self.data) % 4)
        v = {"buffer": 0, "byteOffset": len(self.data), "byteLength": len(raw)} | ({"target": target} if target else {})
        self.data += raw
        return self.add("bufferViews", v)

    def numbers(self, a, target=None, ends=False, unit=False):
        kind = {"float32": 5126, "uint32": 5125, "uint16": 5123, "uint8": 5121}[a.dtype.name]
        form = "SCALAR" if a.ndim == 1 else "MAT4" if a.shape[1] == 16 else f"VEC{a.shape[1]}"
        one = {"bufferView": self.view(a.tobytes(), target), "componentType": kind, "count": len(a), "type": form}
        if ends:
            one |= {"min": np.atleast_1d(a.min(0)).tolist(), "max": np.atleast_1d(a.max(0)).tolist()}
        if unit:
            one["normalized"] = True
        return self.add("accessors", one)

    def picture(self, a, name, form="JPEG"):
        f = io.BytesIO()
        Image.fromarray((np.clip(a, 0, 1) * 255).round().astype("u1")).save(f, form, **({"quality": 93, "subsampling": 0} if form == "JPEG" else {"optimize": True}))
        image = self.add("images", {"bufferView": self.view(f.getvalue()), "mimeType": f"image/{form.lower()}", "name": name})
        return {"index": self.add("textures", {"source": image})}

    def material(self, name, color=None, orm=None, metal=0.0, rough=1.0, both=False, alpha=1.0, form="JPEG", bumps=None):
        p = {"metallicFactor": metal, "roughnessFactor": rough}
        m = {"name": name, "pbrMetallicRoughness": p}
        if color is not None:
            p["baseColorTexture"] = self.picture(color, name, form)
        if orm is not None:
            t = self.picture(orm, name + " surface")
            p |= {"metallicRoughnessTexture": t, "metallicFactor": 1.0, "roughnessFactor": 1.0}
            m["occlusionTexture"] = dict(t)
        if bumps is not None:
            m["normalTexture"] = self.picture(bumps, name + " bumps") | {"scale": 0.7}
        if alpha < 1:
            p["baseColorFactor"] = [1, 1, 1, alpha]
            m["alphaMode"] = "BLEND"
        if both:
            m["doubleSided"] = True
        return self.add("materials", m)

    def mesh(self, name, pieces):
        """Each piece: a material and pictures of corners, three for each triangle: place, normal,
        uv, and perhaps bones, weights and colours."""
        out = []
        for material, p, n, uv, *more in pieces:
            all_ = [np.ascontiguousarray(a) for a in (p.astype("f4"), n.astype("f4"), uv.astype("f4"), *more)]
            raw = np.concatenate([a.view("u1").reshape(len(a), -1) for a in all_], 1)
            _, first, of = np.unique(raw.view(f"V{raw.shape[1]}").ravel(), return_index=True, return_inverse=True)
            at = {"POSITION": self.numbers(all_[0][first], 34962, ends=True), "NORMAL": self.numbers(all_[1][first], 34962), "TEXCOORD_0": self.numbers(all_[2][first], 34962)}
            if len(all_) > 3:
                at |= {"JOINTS_0": self.numbers(all_[3][first], 34962), "WEIGHTS_0": self.numbers(all_[4][first], 34962, unit=True)}
            if len(all_) > 5:
                at["COLOR_0"] = self.numbers(all_[5][first], 34962)
            out.append({"attributes": at, "indices": self.numbers(of.ravel().astype("u4"), 34963), "material": material})
        return self.add("meshes", {"name": name, "primitives": out})

    def node(self, name, up=None, **what):
        i = self.add("nodes", {"name": name} | what)
        (self.j["scenes"][0]["nodes"] if up is None else self.j["nodes"][up].setdefault("children", [])).append(i)
        return i

    def save(self, path):
        self.j["buffers"] = [{"byteLength": len(self.data)}]
        text = json.dumps(self.j, separators=(",", ":")).encode()
        text += b" " * (-len(text) % 4)
        data = bytes(self.data) + b"\0" * (-len(self.data) % 4)
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(struct.pack("<4sII", b"glTF", 2, 28 + len(text) + len(data)) + struct.pack("<I4s", len(text), b"JSON") + text + struct.pack("<I4s", len(data), b"BIN\0") + data)
        count = sum(self.j["accessors"][p["indices"]]["count"] // 3 for m in self.j["meshes"] for p in m["primitives"])
        at = np.array([[self.j["accessors"][p["attributes"]["POSITION"]][k] for k in ("min", "max")] for m in self.j["meshes"] for p in m["primitives"]])
        print("GLB", path.name, count, "triangles", [round(float(v), 2) for v in at[:, 1].max(0) - at[:, 0].min(0)], "m", path.stat().st_size // 1024, "KB", flush=True)


# ---- What lies where on a picture

def spread(uv, size):
    """For each point of a picture its triangle (-1: none) and where in it, a little past the edges."""
    which = np.full((size, size), -1, "i4")
    where = np.zeros((size, size, 3), "f4")
    for i, t in enumerate(uv * size - 0.5):
        lo = np.maximum(np.floor(t.min(0)).astype(int), 0)
        hi = np.minimum(np.ceil(t.max(0)).astype(int) + 1, size)
        (ax, ay), (bx, by), (cx, cy) = t
        d = (by - cy) * (ax - cx) + (cx - bx) * (ay - cy)
        if (hi <= lo).any() or abs(d) < 1e-9:
            continue
        y, x = np.mgrid[lo[1] : hi[1], lo[0] : hi[0]]
        a = ((by - cy) * (x - cx) + (cx - bx) * (y - cy)) / d
        b = ((cy - ay) * (x - cx) + (ax - cx) * (y - cy)) / d
        k = (a >= -1e-6) & (b >= -1e-6) & (a + b <= 1 + 1e-6)
        s = (slice(lo[1], hi[1]), slice(lo[0], hi[0]))
        which[s][k] = i
        where[s][k] = np.stack([a, b, 1 - a - b], -1)[k]
    far, near = ndimage.distance_transform_edt(which < 0, return_indices=True)
    near = tuple(near)
    which, where = which[near], where[near]
    which[far > 12] = -1
    return which, where


# ---- Objects

def read_d2m(name):
    b = (ASSETS / f"objects/{name}.d2m").read_bytes()
    n, m = struct.unpack_from("<II", b, 4)
    v = np.frombuffer(b, "<f4", n * 3, 12).reshape(-1, 3).astype(float)
    row = np.frombuffer(b, np.dtype([("v", "<u2", 3), ("x", "<u2"), ("uv", "<f4", (3, 2))]), m, 12 + n * 12)
    fine = np.frombuffer(b, "<f4", m * 6, 12 + n * 12 + m * 32).reshape(-1, 3, 2) if b[:4] == b"D2MF" else None
    return v, row["v"].astype(int), row["uv"].astype(float), row["x"].astype(int) if fine is not None else np.zeros(m, int), fine


def normals(v, t):
    """Smooth across gentle edges and sharp across hard ones, as in scene.rs."""
    f = np.cross(v[t[:, 1]] - v[t[:, 0]], v[t[:, 2]] - v[t[:, 0]])
    u = f / np.maximum(np.linalg.norm(f, axis=1, keepdims=True), 1e-12)
    corner = t.ravel()
    order = np.argsort(corner, kind="stable")
    first = np.searchsorted(corner[order], np.arange(len(v) + 1))
    out = np.repeat(u, 3, 0)
    for k in range(len(v)):
        own = order[first[k] : first[k + 1]]
        g = own // 3
        s = ((u[g] @ u[g].T) > 0.7).astype(float) @ f[g]
        n = np.linalg.norm(s, axis=1, keepdims=True)
        out[own] = np.where(n > 1e-12, s / np.maximum(n, 1e-12), out[own])
    return out


FINE = ["Grain", "Siding", "Shingle", "Stone", "Metal", "Rings", "Bark", "Burlap"]
FINES = {}


def fine(kind):
    """The fine picture in ever smaller sizes."""
    if kind not in FINES:
        a = linear(np.asarray(Image.open(ASSETS / f"objects/Fine{FINE[kind - 1]}.png").convert("RGB")) / 255.0)
        FINES[kind] = [a]
        while len(a) > 4:
            a = a.reshape(len(a) // 2, 2, len(a) // 2, 2, 3).mean((1, 3))
            FINES[kind].append(a)
    return FINES[kind]


def skin(g, name, file, uv, kinds, close):
    """The object's skin with the fine picture laid over it, as `thing` in shader.wgsl does it."""
    i = np.asarray(Image.open(ASSETS / f"objects/{file}.png")) / 255.0
    alpha = i[..., 3] if i.shape[-1] == 4 else np.ones(i.shape[:2])
    c = linear(i[..., :3])
    inside = name.endswith("Inside") and name != "TruckInside" or name == "MineEntrance"
    if close is not None and kinds.any():
        size = 4096
        k = size / len(c)
        big = lambda a: np.clip(ndimage.zoom(a, k, order=1, mode="nearest", grid_mode=True), 0, 1)
        c = np.dstack([big(c[..., j]) for j in range(3)])
        which, where = spread(uv, size)
        area = lambda p: np.abs((p[:, 1, 0] - p[:, 0, 0]) * (p[:, 2, 1] - p[:, 0, 1]) - (p[:, 1, 1] - p[:, 0, 1]) * (p[:, 2, 0] - p[:, 0, 0]))
        # Points of the fine picture for each point of this one say which size of it fits.
        level = np.clip(np.round(np.log2(np.maximum(np.sqrt(area(close) / np.maximum(area(uv), 1e-14)) * 512 / size, 1))), 0, 6).astype(int)
        sort = np.where(which >= 0, (kinds * 7 + level)[which], 0)
        for s in np.unique(sort[sort >= 7]):
            t = fine(s // 7)[s % 7]
            y, x = np.nonzero(sort == s)
            at = (where[y, x][:, :, None] * close[which[y, x]]).sum(1) % 1.0 * len(t) - 0.5
            f = np.column_stack([ndimage.map_coordinates(t[..., j], at.T[::-1], order=1, mode="grid-wrap") for j in range(3)])
            c[y, x] *= 1 + (f * 2 - 1) * (0.68 if inside else 0.9)
    c = np.clip(c, 0, 1) ** 0.85 * 1.35
    if inside:
        surface = np.dstack([np.clip(alpha * 1.6, 0, 1), np.full(alpha.shape, 0.9), np.zeros(alpha.shape)])
    else:
        gloss = np.clip((1 - alpha) / 0.43, 0, 1)
        d = linear(i[..., :3]) ** 0.85 * 1.35
        surface = np.dstack([np.ones(alpha.shape), np.clip(0.95 - 0.8 * gloss, 0.08, 1), smooth(0.75, 0.9, gloss) * smooth(0.18, 0.4, bright(d))])
        if gloss.max() < 0.02:
            surface = None
    glass = name == "TruckGlass"
    return g.material(name, shown(c), surface, 0.0, 0.92, both=True, alpha=0.35 if glass else 1.0)


def objects(path, name, unit, extra=()):
    """An object with all its parts. `extra`: more of them, and where."""
    world = json.loads((ASSETS / "world.json").read_text())["models"]
    g, made = Glb(), {}
    own = world[f"Object-{name}--19-0"]
    scale = own["scale"]
    parts = [(name, (0, 0, 0), 0.0)] + [(p["model"][7:-6], p["at"], p.get("turn", 0.0)) for p in own.get("parts", [])] + list(extra)
    top = g.node(path.stem)
    for part, at, turn in parts:
        if part not in made:
            v, t, uv, kinds, close = read_d2m(world[f"Object-{part}--19-0"]["mesh"][8:-4])
            n = normals(v, t)
            m = skin(g, part, world[f"Object-{part}--19-0"]["skin"][5:-5], uv, kinds, close)
            made[part] = g.mesh(part, [(m, v[t].reshape(-1, 3) @ AHEAD_X.T * unit, n @ AHEAD_X.T, uv.reshape(-1, 2))])
        place = (AHEAD_X @ np.array(at, float)) / scale * unit
        # Around the upright axis
        g.node(part, top, mesh=made[part], translation=place.tolist(), **({"rotation": [0, float(np.sin(turn / 2)), 0, float(np.cos(turn / 2))]} if turn else {}))
    g.save(path)


# ---- Weapons: what `fs_held` in shader.wgsl paints

def table(name, width):
    text = re.search(rf"const {name} = array<[^(]*>\((.*?)\);\n", SHADER, re.S)[1]
    return np.array([float(x) for x in re.findall(r"\d+\.\d+", re.sub(r"vec4f", "", text))]).reshape(-1, width)


STUFF, METAL = table("STUFF", 4), table("METAL", 1)[:, 0]
CLOTH = []


def corner_hash(x, y):
    h = (x.astype("i8").astype("u4") * np.uint32(0x8DA6B343)) ^ (y.astype("i8").astype("u4") * np.uint32(0xD8163841))
    h = (h ^ (h >> np.uint32(15))) * np.uint32(0x2C1B3C6D)
    h = (h ^ (h >> np.uint32(12))) * np.uint32(0x297A2D39)
    return ((h ^ (h >> np.uint32(15))) >> np.uint32(8)) / 16777216.0


def noise(x, y):
    i, j = np.floor(x), np.floor(y)
    u, v = x - i, y - j
    u, v = u * u * (3 - 2 * u), v * v * (3 - 2 * v)
    a, b = corner_hash(i, j), corner_hash(i + 1, j)
    c, d = corner_hash(i, j + 1), corner_hash(i + 1, j + 1)
    a = a + (b - a) * u
    return a + (c + (d - c) * u - a) * v


def noise3(p):
    z = np.floor(p[:, 2])
    f = p[:, 2] - z
    a = noise(p[:, 0] + z * 37, p[:, 1] + z * 17)
    return a + (noise(p[:, 0] + (z + 1) * 37, p[:, 1] + (z + 1) * 17) - a) * f * f * (3 - 2 * f)


def wood(q, dark, light):
    x, y, z = q.T
    c = np.column_stack
    bend = noise3(c([y * 5, z * 16, x * 16])) + 0.4 * noise3(c([y * 13, z * 45, x * 45]))
    across = z + x * 0.35 + bend * 0.034
    t = 0.20 + noise(across * 150, y * 2.5) * 0.38 + noise(across * 480, y * 7) * 0.22 + noise3(q * (30, 7, 30)) * 0.20
    dark, light = np.array(dark), np.array(light)
    return (dark + (light - dark) * np.clip(t, 0, 1)[:, None]) * (0.80 + 0.26 * smooth(0.12, 0.5, noise((z + x * 0.8) * 1700, y * 45)))[:, None]


def cloth(x, y):
    if not CLOTH:
        CLOTH.append(linear(np.asarray(Image.open(ASSETS / "weapons/cloth.png").convert("RGB")) / 255.0))
    at = np.stack([y % 1.0 * 1024 - 0.5, x % 1.0 * 1024 - 0.5])
    return np.column_stack([ndimage.map_coordinates(CLOTH[0][..., j], at, order=1, mode="grid-wrap") for j in range(3)])


def mix(a, b, t):
    t = np.asarray(t)
    return a + (np.asarray(b) - a) * (t[:, None] if t.ndim else t)


def looks(q, n, kind):
    """The colour, the roughness and the metal of points of one stuff, by where they are."""
    s = STUFF[kind]
    c, one = np.tile(s[:3], (len(q), 1)), np.ones(len(q))
    x, y, z = q.T
    if kind in (6, 22):
        c = wood(q, (0.016, 0.0075, 0.005), (0.185, 0.078, 0.036))
    if kind == 7:
        c = wood(q, (0.14, 0.050, 0.014), (0.42, 0.20, 0.070)) * (0.85 + 0.3 * np.sin(y * 520 + 5 * noise3(q * 60)))[:, None]
    if kind == 28:
        curl = np.sin(y * 430 + 7 * noise3(q * (38, 14, 38)) + 3 * noise3(q * 130))
        c = wood(q, (0.085, 0.022, 0.007), (0.30, 0.100, 0.028)) * (0.80 + 0.30 * curl * noise3(q * 22 + 4))[:, None]
    if kind == 30:
        c = wood(q, (0.150, 0.052, 0.015), (0.40, 0.175, 0.058))
    if kind == 29:
        c = c * (0.7 + 0.5 * noise3(q * (40, 12, 40)))[:, None]
    if kind == 13:
        c = wood(q, (0.050, 0.018, 0.008), (0.155, 0.062, 0.026))
    if kind in (22, 23):
        w = [np.abs((y + k * z * 1.7) * 400 % 1.0 - 0.5) * 2 for k in (1, -1)]
        c = c * (0.20 + 0.95 * smooth(0, 0.5, np.minimum(1 - w[0], 1 - w[1])))[:, None]
    if kind in (17, 18, 27):
        w = np.abs(n) ** 5 + 1e-4
        k = {17: 3.4, 18: 3.6, 27: 6.5}[kind]
        c = (cloth(y * k + 0.31, z * k + 0.31) * w[:, :1] + cloth(y * k + 0.57, x * k + 0.57) * w[:, 2:] + cloth(x * k, z * k) * w[:, 1:2]) / w.sum(1, keepdims=True)
        bark = np.array((0.150, 0.124, 0.092))
        if kind != 27:
            grey = (c @ np.array((0.3, 0.6, 0.1)))[:, None] * (1.16, 0.98, 0.76)
            c = mix(grey, c, 0.30 if kind == 17 else 0.38)
            c = mix(bark, c, 0.75) * 1.15 if kind == 17 else mix(bark, c, 0.72)
        u = q / 1.12
        if kind == 17:
            tip = np.maximum(u[:, 1] - 0.150, (u - (-0.030, 0.050, -0.013)) @ np.array((-0.62, 0.78, 0.0)) - 0.052 - 9.0 * (u[:, 0] >= -0.045))
            plain = np.maximum(smooth(0.0060, 0.0068, -u[:, 2]), smooth(0, 0.0008, tip))
            blot = noise3(u * 34 + 3) * 0.65 + noise3(u * 90) * 0.35
            c = mix(c, (0.040, 0.034, 0.028), 0.60 * smooth(0.52, 0.60, blot))
            c = mix(c, (0.215, 0.140, 0.082), 0.45 * smooth(0.32, 0.40, 0.72 - blot))
            c = mix(c, (0.098, 0.084, 0.060), np.maximum(plain * 0.45, smooth(0, 0.0008, tip) * 0.85))
            seam = np.minimum(np.minimum(np.abs(u[:, 2] + 0.0064), np.abs(tip)), np.abs(u[:, 1] - 0.006))
            c = c * (1 - 0.65 * np.exp(-((seam / 0.0006) ** 2)))[:, None]
        if kind == 18:
            a, back = np.arctan2(u[:, 2], u[:, 0]), -0.016 - u[:, 1]
            edge = np.maximum(np.abs(back - 0.0255) - 0.0150, (np.abs(a + 2.33) - 0.72) * 0.045)
            tab = np.array((0.112, 0.098, 0.060)) * (0.7 + 0.6 * noise3(q * 900))[:, None]
            c = c + (tab - c) * (0.9 * smooth(0, 0.0006, -edge))[:, None]
            seam = np.minimum(np.abs(edge), np.minimum(np.abs(back - 0.0480), np.abs(back - 0.0050)))
            seam = np.where(back > 0.048, np.minimum(seam, np.abs(a + 1.25 + 0.35 * np.sin(back * 9)) * 0.06), seam)
            c = c * (1 - 0.6 * np.exp(-((seam / 0.0006) ** 2)))[:, None]
        c = np.maximum(c, 0.012) * s[:3]
        if kind != 27:
            c = c * (1 + noise3(q * 700) * 0.3 - 0.15)[:, None]
        if kind == 17:
            c = c * (1 - 0.13 * (1 - smooth(0, 0.030, np.abs(noise3(u * (95, 60, 95)) - 0.5))))[:, None]
        rough = one * s[3]
    elif kind == 16:
        rough = one * s[3]
    else:
        rough = np.clip(s[3] * (0.72 + 0.56 * (noise3(q * (60, 25, 60)) * 0.6 + noise3(q * 420) * 0.4)), 0.05, 1)
    return c, rough, one * METAL[kind]


LAYOUT = r'''
import bpy, sys, numpy as np
a, b, gap = sys.argv[-3:]
z = np.load(a)
bpy.ops.wm.read_factory_settings(use_empty=True)
d = bpy.data.meshes.new("m")
d.from_pydata(z["v"].tolist(), [], z["t"].tolist())
assert len(d.polygons) == len(z["t"])
o = bpy.data.objects.new("m", d)
bpy.context.scene.collection.objects.link(o)
bpy.context.view_layer.objects.active = o
o.select_set(True)
bpy.ops.object.mode_set(mode="EDIT")
bpy.ops.mesh.select_all(action="SELECT")
bpy.ops.uv.smart_project(angle_limit=1.15, island_margin=float(gap), area_weight=0.0, correct_aspect=False, scale_to_bounds=False)
bpy.ops.object.mode_set(mode="OBJECT")
uv = np.empty(len(d.loops) * 2, "f4")
d.uv_layers.active.data.foreach_get("uv", uv)
np.save(b, uv.reshape(-1, 3, 2))
'''


def layout(v, t):
    """Where each corner of each triangle is on a picture, in Blender."""
    with tempfile.TemporaryDirectory() as d:
        d = pathlib.Path(d)
        np.savez(d / "a.npz", v=v, t=t)
        (d / "s.py").write_text(LAYOUT)
        run = subprocess.run([BLENDER, "-b", "--factory-startup", "--python-exit-code", "1", "--python", str(d / "s.py"), "--", str(d / "a.npz"), str(d / "b.npy"), "0.001"], capture_output=True, text=True)
        if run.returncode:
            raise SystemExit(run.stdout[-2000:] + run.stderr[-2000:])
        uv = np.load(d / "b.npy").astype(float)
    uv[..., 1] = 1 - uv[..., 1]
    return uv


CORNER = np.dtype([("p", "<f4", 3), ("n", "i1", 4), ("uv", "<u2", 2), ("rest", "<i2", 3), ("what", "<i2")])


def painted(g, name, places, faces, stuff, open_, size=4096):
    """Lays out, paints and returns the material and the places on the picture.
    `places`: of the three corners of each triangle."""
    flat = places.reshape(-1, 3)
    # Corners with other normals are the same place. Parts that only touch stay apart.
    _, first, of = np.unique(np.column_stack([np.round(flat * 1e6), np.repeat(faces, 3)]), axis=0, return_index=True, return_inverse=True)
    t = of.reshape(-1, 3)
    good = (t[:, 0] != t[:, 1]) & (t[:, 1] != t[:, 2]) & (t[:, 0] != t[:, 2])
    _, once = np.unique(np.sort(t, 1), axis=0, return_index=True)
    keep = np.zeros(len(t), bool)
    keep[once] = True
    keep &= good
    uv = np.zeros((len(t), 3, 2))
    uv[keep] = layout(flat[first], t[keep])
    which, where = spread(uv, size)
    which[~keep[which] & (which >= 0)] = -1
    n = np.cross(places[:, 1] - places[:, 0], places[:, 2] - places[:, 0])
    n /= np.maximum(np.linalg.norm(n, axis=1, keepdims=True), 1e-15)
    color = np.zeros((size, size, 3), "f4")
    orm = np.ones((size, size, 3), "f4")
    of = np.where(which >= 0, stuff[which], -1)
    for kind in np.unique(stuff):
        yy, xx = np.nonzero(of == kind)
        for s in range(0, len(yy), 1 << 20):
            y, x = yy[s : s + (1 << 20)], xx[s : s + (1 << 20)]
            w, i = where[y, x].astype(float), which[y, x]
            c, r, m = looks((w[:, :, None] * places[i]).sum(1), n[i], kind)
            color[y, x] = c
            orm[y, x] = np.column_stack([(w * open_[i]).sum(1), r, m])
    print("  ", name, f"{(which >= 0).mean():.0%} of the picture used", flush=True)
    orm = orm.reshape(size // 2, 2, size // 2, 2, 3).mean((1, 3))
    return g.material(name, shown(color), orm), uv, keep


def turn(a):
    """Up, clockwise and to the left, in degrees, as `turned` in held.rs: a quaternion."""
    x, y, z = np.radians(a) / 2
    q = lambda k, v: np.array([*(np.sin(v) * np.eye(3)[k]), np.cos(v)])
    return times(times(q(2, z), q(1, y)), q(0, x))


def times(a, b):
    return np.array([*(a[3] * b[:3] + b[3] * a[:3] + np.cross(a[:3], b[:3])), a[3] * b[3] - a[:3] @ b[:3]])


def rotated(q, v):
    return v + 2 * np.cross(q[:3], np.cross(q[:3], v) + q[3] * v)


WEAPONS = {"rifle3006": "Rifle 30-06 with scope", "rifle243": "Lever rifle 243", "pump": "Pump shotgun", "auto": "Automatic shotgun", "recurve": "Recurve bow", "compound": "Compound bow", "crossbow": "Crossbow", "flintlock": "Flintlock", "magnum": "Revolver 44 with scope"}
# What isn't always there lies beside the weapon.
LOOSE = ("shell", "case", "arrow", "ball", "horn")


def weapon(out, name):
    b = (ASSETS / f"weapons/{name}.bin").read_bytes()
    moves = json.loads((ASSETS / "weapons/moves.json").read_text())[name]
    raised = next(iter(moves["moves"].values()))
    parts, p = [], 12
    for _ in range(struct.unpack_from("<I", b, 8)[0]):
        l = struct.unpack_from("<I", b, p)[0]
        part = b[p + 4 : p + 4 + l].decode()
        n, i = struct.unpack_from("<II", b, p + 4 + l)
        p += 12 + l
        c = np.frombuffer(b, CORNER, n, p)
        p += n * 28
        t = np.frombuffer(b, "<u4", i, p).reshape(-1, 3)
        p += i * 4
        if part not in ("flash", "spark"):
            parts.append((part, c[t]))
    c = np.concatenate([q for _, q in parts])
    of = np.repeat(np.arange(len(parts)), [len(q) for _, q in parts])
    g = Glb()
    title = WEAPONS[name]
    m, uv, keep = painted(g, title, c["p"].astype(float), of, c["what"][:, 0].astype(int), c["n"][..., 3] / 127.0)
    top, beside = g.node(title), 0.10
    for k, (part, _) in enumerate(parts):
        own = keep & (of == k)
        pivot = np.array(moves["pivots"].get(part, (0, 0, 0)), float)
        at, q, longer = pivot, np.array((0, 0, 0, 1.0)), 1.0
        key = raised.get("parts", {}).get(part)
        if part in LOOSE:
            middle = c["p"][own].reshape(-1, 3)
            middle = (middle.min(0) + middle.max(0)) / 2
            beside += 0.05
            at = np.array((beside, 0.0, 0.0)) - (middle[0] - pivot[0], middle[1] - pivot[1], 0)
        elif key:
            at, q, longer = pivot + key[0][1:4], turn(key[0][4:7]), key[0][7]
        local = (c["p"][own].reshape(-1, 3) - pivot) @ AHEAD_Y.T
        n = c["n"][own][..., :3].reshape(-1, 3) / 127.0
        n /= np.maximum(np.linalg.norm(n, axis=1, keepdims=True), 1e-9)
        mesh = g.mesh(part, [(m, local, n @ AHEAD_Y.T, uv[own].reshape(-1, 2))])
        g.node(part, top, mesh=mesh, translation=(AHEAD_Y @ at).tolist(), rotation=[*(AHEAD_Y @ q[:3]).tolist(), float(q[3])], scale=[1, 1, float(longer)])
    g.save(out / f"{title}.glb")


def hands(out):
    b = (ASSETS / "weapons/hands.bin").read_bytes()
    poses, each, n = struct.unpack_from("<3I", b, 8)
    t = np.frombuffer(b, "<u4", n, 20).reshape(-1, 3)
    p, g, m = 20 + n * 4, Glb(), None
    top = g.node("Hands")
    for k in range(poses):
        l = struct.unpack_from("<I", b, p)[0]
        name = b[p + 4 : p + 4 + l].decode()
        c = np.frombuffer(b, CORNER, each, p + 4 + l + 64)[t]
        p += 4 + l + 64 + each * 28
        if m is None:
            # All poses share the picture, which is laid out on the open hand.
            m, uv, keep = painted(g, "Hand", c["rest"] / 32767.0, np.zeros(len(t), int), c["what"][:, 0].astype(int), np.ones(c["rest"].shape[:2]))
        nn = c["n"][keep][..., :3].reshape(-1, 3) / 127.0
        nn /= np.maximum(np.linalg.norm(nn, axis=1, keepdims=True), 1e-9)
        mesh = g.mesh("hand " + name, [(m, c["p"][keep].reshape(-1, 3) @ AHEAD_Y.T, nn @ AHEAD_Y.T, uv[keep].reshape(-1, 2))])
        g.node("hand " + name, top, mesh=mesh, translation=[-0.3 * k, 0, 0])
    g.save(out / "Gloved right hand, six poses.glb")


# ---- Animals

NAMES = r'''
import json, pathlib, sys
folder, out = sys.argv[-2:]
sys.argv[-2:] = [out, "none"]
sys.path.insert(0, folder)
import animals_blender as a
import critters_blender as c
found = {}
class Done(Exception): pass
def write(name, animal, *_):
    found[name] = list(animal.names)
    raise Done
a.write = c.write = c.base.write = write
for make in (a.fox, a.crow, *c.ALL.values()):
    try: make()
    except Done: pass
pathlib.Path(out, "names.json").write_text(json.dumps(found))
'''


def bone_names():
    with tempfile.TemporaryDirectory() as d:
        (pathlib.Path(d) / "n.py").write_text(NAMES)
        run = subprocess.run([BLENDER, "-b", "--factory-startup", "--python-exit-code", "1", "--python", d + "/n.py", "--", str(HERE / "new-assets"), d], capture_output=True, text=True)
        if run.returncode:
            raise SystemExit(run.stdout[-2000:] + run.stderr[-2000:])
        return json.loads((pathlib.Path(d) / "names.json").read_text())


def read_rig(path):
    b = pathlib.Path(path).read_bytes()
    _, bones, kinds, clips = struct.unpack_from("<4I", b, 4)
    row = np.frombuffer(b, np.dtype([("up", "<i4"), ("m", "<f4", (4, 4))]), bones, 20)
    p, shapes, moves = 20 + bones * 68, [], []
    corner = np.dtype([("p", "<f4", 3), ("n", "<f4", 3), ("uv", "<f4", 2), ("b", "u1", 4), ("w", "u1", 4)])
    for _ in range(kinds):
        n = struct.unpack_from("<I", b, p)[0]
        shapes.append(np.frombuffer(b, corner, n, p + 4))
        p += 4 + n * 40
    for _ in range(clips):
        n = struct.unpack_from("<I", b, p)[0]
        moves.append(np.frombuffer(b, "<f4", n * bones * 10, p + 4).reshape(n, bones, 10).astype(float))
        p += 4 + n * bones * 40
    assert p == len(b), path
    return row["up"], row["m"].transpose(0, 2, 1).astype(float), shapes, moves


def animal(path, rig, shape, picture, names, clips, unit, bumps=None):
    """A shape with its bones and movements. `unit`: metres in one of its lengths."""
    up, inverse, _, moves = rig
    g = Glb()
    C = np.eye(4)
    C[:3, :3] = AHEAD_X
    size = np.diag([unit, unit, unit, 1.0])
    rest = [C @ size @ np.linalg.inv(m) @ np.linalg.inv(size) @ C.T for m in inverse]
    title = path.stem
    form = np.asarray(Image.open(picture).convert("RGB")) / 255.0
    skin_ = g.material(title, form, None, 0.0, 0.9, bumps=None if bumps is None else np.asarray(Image.open(bumps).convert("RGB")) / 255.0)
    n = shape["n"].astype(float)
    n /= np.maximum(np.linalg.norm(n, axis=1, keepdims=True), 1e-9)
    drawn = shape["uv"][:, 0] > 1.5
    pieces = []
    for antler in (False, True):
        k = drawn == antler
        if not k.any():
            continue
        s = shape[k]
        piece = [skin_, s["p"].astype(float) @ AHEAD_X.T * unit, n[k] @ AHEAD_X.T, s["uv"], s["b"], s["w"]]
        if antler:
            # As in `fs_deer`: dark at the foot, pale at the tips.
            t = s["uv"][:, 0] - 2.0
            c = mix(mix(np.tile((0.12, 0.072, 0.042), (len(t), 1)), (0.27, 0.19, 0.13), np.clip(t / 0.35, 0, 1)), (0.5, 0.41, 0.32), np.maximum(t - 0.35, 0) / 0.65)
            piece[0] = g.material("Antlers", None, None, 0.0, 0.6)
            piece[3] = np.zeros((len(t), 2))
            piece.append(np.column_stack([c, np.ones(len(t))]).astype("f4"))
        pieces.append(piece)
    top = g.node(title)
    mesh = g.mesh(title, pieces)
    joints = []
    for i, m in enumerate(rest):
        local = m if up[i] < 0 else np.linalg.inv(rest[up[i]]) @ m
        joints.append(g.node(names[i], top if up[i] < 0 else joints[up[i]]))
        far = np.linalg.norm(local[:3, :3], axis=0)
        g.j["nodes"][joints[-1]] |= {"translation": local[:3, 3].tolist(), "rotation": Rotation.from_matrix(local[:3, :3] / far).as_quat().tolist(), "scale": far.tolist()}
    binds = g.numbers(np.array([np.linalg.inv(m).T.ravel() for m in rest], "f4"))
    skin_at = g.add("skins", {"joints": joints, "inverseBindMatrices": binds, "name": title})
    g.node(title + " skin", top, mesh=mesh, skin=skin_at)
    for name, m in zip(clips, moves, strict=True):
        times_ = g.numbers((np.arange(len(m)) / 30).astype("f4"), ends=True)
        a = {"name": name, "samplers": [], "channels": []}
        q = m[:, :, 3:7].copy()
        for f in range(1, len(q)):
            q[f] *= np.where((q[f] * q[f - 1]).sum(1, keepdims=True) < 0, -1, 1)
        q /= np.linalg.norm(q, axis=2, keepdims=True)
        for i in range(len(up)):
            for what, v in (("translation", m[:, i, :3] @ AHEAD_X.T * unit), ("rotation", np.column_stack([q[:, i, :3] @ AHEAD_X.T, q[:, i, 3]])), ("scale", m[:, i, 7:] @ AHEAD_X.T)):
                a["samplers"].append({"input": times_, "output": g.numbers(v.astype("f4"))})
                a["channels"].append({"sampler": len(a["samplers"]) - 1, "target": {"node": joints[i], "path": what}})
        g.add("animations", a)
    g.save(path)


def still(path, rig, picture, unit):
    s = rig[2][0]
    g = Glb()
    n = s["n"] / np.maximum(np.linalg.norm(s["n"], axis=1, keepdims=True), 1e-9)
    m = g.material(path.stem, np.asarray(Image.open(picture).convert("RGB")) / 255.0, None, 0.0, 0.95)
    g.node(path.stem, None, mesh=g.mesh(path.stem, [(m, s["p"].astype(float) @ AHEAD_X.T * unit, n @ AHEAD_X.T, s["uv"])]))
    g.save(path)


RODENT = ["run", "nibble", "dig", "watch", "climb", "cling"]
SMALL = {
    "fox": ({"Fox": ""}, ["gallop", "fall"]),
    "crow": ({"Crow": ""}, ["fly", "glide", "tumble", "lie"]),
    "squirrel": ({"Gray squirrel": "_gray", "Fox squirrel": "_fox", "Douglas squirrel": "_douglas"}, RODENT),
    "chipmunk": ({"Chipmunk": "_red"}, RODENT),
    "rabbit": ({"Cottontail rabbit": "_cottontail", "Snowshoe hare": "_snowshoe"}, ["bound", "feed", "listen"]),
    "bird": ({"Cardinal": "_cardinal", "Blue jay": "_jay", "Steller's jay": "_steller"}, ["hop", "peck", "look"]),
    "bird_flying": ({"Cardinal flying": "_cardinal", "Blue jay flying": "_jay", "Steller's jay flying": "_steller"}, ["fly"]),
}


def animals(out):
    names = bone_names()
    for file, (coats, clips) in SMALL.items():
        rig = read_rig(ASSETS / f"animals/{file}.bin")
        for title, coat in coats.items():
            animal(out / f"{title}.glb", rig, rig[2][0], ASSETS / f"animals/{file}{coat}.png", names[file], clips, FOOT)
    for file, title in (("droppings", "Deer droppings"), ("scrape", "Deer scrape"), ("footprint", "Bigfoot's footprint")):
        still(out / f"{title}.glb", read_rig(ASSETS / f"animals/{file}.bin"), ASSETS / f"animals/{file}.png", FOOT)


def deer(out):
    folder = pathlib.Path(os.environ["DH2_DEER"])
    rig = read_rig(folder / "deer.bin")
    clips = ["idle", "walk", "feed", "run", "fall", "scrape", "shift", "look", "jump"]
    sizes = [0.87, 0.90, 0.92, 0.95, 0.97, 0.99, 1.0, 1.02, 1.03, 1.04]
    titles = ["Doe", *(f"Buck {n} points" for n in range(4, 20, 2)), "Buck 18 points with drop tines"]
    for k, title in enumerate(titles):
        # A grown buck is a metre high at the shoulder, which is at 0.53 of the model.
        bare = "_doe" if k < 2 else ""
        animal(out / f"{title}.glb", rig, rig[2][k], folder / f"brown{bare}.png", [f"bone {i:02}" for i in range(len(rig[0]))], clips, sizes[k] / 0.53, folder / f"normal{bare}.png")
    coats = out / "Coats"
    coats.mkdir(exist_ok=True)
    for f in sorted(folder.glob("*.png")):
        (coats / f.name).write_bytes(f.read_bytes())
    (out / "LICENSE.txt").write_bytes((folder / "LICENSE.txt").read_bytes())


BUILDINGS = {"Barn": "Barn", "Cabin": "Cabin", "Farmhouse": "Farmhouse", "FireTower": "Fire tower", "RuinedCabin": "Ruined cabin", "StoneShelter": "Stone shelter", "TrapperCabin": "Trapper's cabin", "LogBridge": "Log bridge", "MineEntrance": "Mine entrance", "FishingShack": "Fishing shack", "LineShack": "Line shack", "Windmill": "Windmill", "StoneTank": "Stone water tank", "Bunkhouse": "Bunkhouse", "DonkeyEngine": "Donkey engine", "Trestle": "Trestle", "RangeShack": "Range shack"}
OUTDOORS = {"TreeStand": "Tree stand", "Sign": "Sign", "Fence": "Fence", "CedarFence": "Cedar fence", "StoneWall": "Stone wall", "Woodpile": "Woodpile", "Trough": "Trough", "Log": "Log", "Stump": "Stump", "Rock": "Rock", "RockPale": "Rock, pale", "Boulder": "Boulder", "BoulderPale": "Boulder, pale", "Slab": "Slab", "SlabPale": "Slab, pale"}


def main():
    out, *wanted = sys.argv[1:]
    out = pathlib.Path(out)
    only = os.environ.get("ONLY", "").split()
    pick = lambda names: [n for n in names if not only or n in only]
    on = lambda name: not wanted or name in wanted
    if on("truck"):
        objects(out / "Truck/Farm pickup.glb", "Truck", 1.0)
    for group, folder, names in (("buildings", "Buildings and places", BUILDINGS), ("outdoors", "Outdoors", OUTDOORS)):
        if on(group):
            for name in pick(names):
                objects(out / folder / f"{names[name]}.glb", name, FOOT)
    if on("weapons"):
        for name in pick(WEAPONS):
            weapon(out / "Weapons", name)
    if on("hands"):
        hands(out / "Weapons")
    if on("animals"):
        animals(out / "Animals")
    if on("deer"):
        deer(out / "Animals/Deer")


main()
