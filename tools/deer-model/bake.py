"""Writes deer.bin: the ten kinds of deer (racks.py), their bones and their movements. See README.md.

Little endian. "DEER", version, then counts of bones, kinds, clips. For each bone its parent (i32,
-1 for none) and the inverse of its rest matrix (16 f32, by columns). For each kind the number of
corners, then per corner: position 3 f32, normal 3 f32, u, v (u above 2: a drawn antler, u - 2 is
how far toward its tip), 4 bones and 4 weights as bytes. For each clip the number of frames, 30 a
second, then per frame and bone: position 3, turn as a quaternion x y z w, size 3, relative to the
parent. The deer stands at the origin, faces +x, z is up, and the buck with its antlers is about
0.75 high."""
import math, os, struct, sys
import bpy
import numpy as np
from mathutils import Matrix

glb, scripts, work, out = sys.argv[sys.argv.index("--") + 1:]
work = os.path.join(work, "")
sys.path[:0] = [scripts, os.path.dirname(os.path.abspath(__file__))]
import kinds
import racks

CLIPS = ["deer_idle", "deer_walk", "dog_chigouliang", "cattle_Frun", "wolf_dead", "fox_mon_xiaohuli_01_xiuwen", "cattle_idle", "cattle_idle01", "horse_Jump_Sprint"]
KINDS = list(racks.KINDS)
FACE = Matrix.Rotation(math.radians(90), 4, "Z")


def start():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=glb)
    arm, mesh = bpy.data.objects["purebind_armature"], bpy.data.objects["Mesh_0"]
    # The shapes of the kinds count from the hooves, some downloads from the belly.
    up = Matrix.Translation((0, 0, -min(v.co.z for v in mesh.data.vertices)))
    return arm, mesh, up


def ramp(x, a, b):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def hang(co, W, tri, same, bones):
    """The model's belly hangs on its legs, and stretches like a bag when they spread: hang it on
    the spine. Then smooth how the trunk and the tail's root follow their bones."""
    x, y, z = co.T
    side = np.abs(y - 0.02)
    # Between the legs all the way round; under the breast only the middle, for beside it are legs.
    flank = ramp(x, -0.27, -0.17) * (1 - ramp(x, -0.09, -0.01))
    under = ramp(x, -0.24, -0.14) * (1 - ramp(x, 0.10, 0.17)) * (1 - ramp(side, 0.03, 0.07))
    part = np.maximum(flank, under) * ramp(z, 0.25, 0.29)
    legs = [i for i, b in enumerate(bones) if b.startswith(("front", "rear"))]
    moved = W[:, legs] * part[:, None]
    W[:, legs] -= moved
    spine = ["spine2", "spine_03", "spine_04", "chest"]
    middles = [-0.205, -0.135, -0.065, 0.015]
    for k, b in enumerate(spine):
        W[:, bones.index(b)] += np.interp(x, middles, np.eye(4)[k]) * moved.sum(1)
    trunk = ramp(x, -0.30, -0.22) * (1 - ramp(x, 0.14, 0.20)) * ramp(z, 0.25, 0.31)
    tail = (1 - ramp(x, -0.38, -0.33)) * ramp(z, 0.30, 0.36)
    soft = np.maximum(trunk, tail)
    n = same.max() + 1
    count = np.bincount(same, minlength=n)[:, None]
    mean = lambda v: np.stack([np.bincount(same, c, n) for c in v.T], 1) / count
    V, soft = mean(W), mean(soft[:, None])
    t = same[tri]
    e = np.unique(np.sort(np.concatenate([t[:, [0, 1]], t[:, [1, 2]], t[:, [2, 0]]]), 1), axis=0)
    e = e[e[:, 0] != e[:, 1]]
    e = np.concatenate([e, e[:, ::-1]])
    around = np.maximum(np.bincount(e[:, 0], minlength=n), 1)[:, None]
    for _ in range(20):
        near = np.stack([np.bincount(e[:, 0], c[e[:, 1]], n) for c in V.T], 1) / around
        V += (near - V) * 0.6 * soft
    return V[same]


def corners(o, bones):
    me = o.data
    me.calc_loop_triangles()
    # Not matrix_world: a clip moves the whole deer, and which one is on isn't certain here.
    M = np.array(FACE)
    co = np.array([v.co for v in me.vertices]) @ M[:3, :3].T + M[:3, 3]
    tri = np.array([t.vertices for t in me.loop_triangles])
    loops = np.array([t.loops for t in me.loop_triangles])
    # The model's corners are doubled along the seams of its picture: smooth across them.
    _, same = np.unique(np.round(co, 5), axis=0, return_inverse=True)
    same = same.ravel()
    face = np.cross(co[tri[:, 1]] - co[tri[:, 0]], co[tri[:, 2]] - co[tri[:, 0]])
    n = np.zeros((same.max() + 1, 3))
    for k in range(3):
        np.add.at(n, same[tri[:, k]], face)
    n = (n / np.maximum(np.linalg.norm(n, axis=1), 1e-12)[:, None])[same]
    if me.uv_layers:
        uv = np.array([d.uv for d in me.uv_layers[0].data])[loops]
        uv[..., 1] = 1 - uv[..., 1]
    else:
        t = np.array([c.color[0] for c in me.color_attributes["t"].data])[tri]
        uv = np.stack([2 + t, 0 * t], -1)
    names = [g.name for g in o.vertex_groups]
    W = np.zeros((len(co), 4), np.uint8)
    B = np.zeros((len(co), 4), np.uint8)
    every = np.zeros((len(co), len(bones)))
    for v in me.vertices:
        for e in v.groups:
            if names[e.group] in bones:
                every[v.index, bones.index(names[e.group])] = e.weight
    if me.uv_layers:
        every = hang(co, every, tri, same, bones)
    for v in me.vertices:
        g = sorted(((w, b) for b, w in enumerate(every[v.index]) if w > 0), reverse=True)[:4]
        w = np.array([x[0] for x in g] + [0] * (4 - len(g)))
        w = np.round(w / w.sum() * 255).astype(int)
        w[0] += 255 - w.sum()
        W[v.index] = w
        B[v.index] = [x[1] for x in g] + [0] * (4 - len(g))
    # Every bone must lie near the skin that hangs on it.
    if me.uv_layers:
        rest = np.array([(FACE @ b.matrix_local).translation for b in bpy.data.objects["purebind_armature"].data.bones])
        for b, name in enumerate(bones):
            on = (B[:, 0] == b) & (W[:, 0] > 150)
            if on.any():
                far = np.linalg.norm(co[on].mean(0) - rest[b])
                assert far < 0.2, f"{name} is {far:.2f} away from its skin"
    d = np.zeros(tri.size, [("p", "<f4", 3), ("n", "<f4", 3), ("uv", "<f4", 2), ("b", "u1", 4), ("w", "u1", 4)])
    i = tri.ravel()
    d["p"], d["n"], d["uv"], d["b"], d["w"] = co[i], n[i], uv.reshape(-1, 2), B[i], W[i]
    return d.tobytes()


meshes = []
for kind in KINDS:
    arm, mesh, up = start()
    arm.data.transform(up)
    mesh.data.transform(up)
    # Parents come before their children in Blender's list.
    bones = [b.name for b in arm.data.bones]
    extra = racks.shape(mesh, arm, kind, work, kinds)
    bpy.context.view_layer.update()
    meshes.append(b"".join(corners(o, bones) for o in [mesh, *extra]))

arm, mesh, up = start()
kinds.feed(arm)
# A whitetail runs with its tail up, and the white of it showing.
flag = bpy.data.actions["cattle_Frun"]
for bone, turn, wide in [("tail1", 70, 1.15), ("tail2", 15, 1.2), ("tail3", 6, 1.0)]:
    kinds.turn(arm, flag, bone, turn)
    kinds.widen(flag, bone, wide)
# In every clip the head looks 30 degrees to the side.
for clip in CLIPS:
    for bone, part in dict(neck_01=0.2, neck1=0.25, neck2=0.25, head=0.3).items():
        kinds.turn(arm, bpy.data.actions[clip], bone, 30 * part, "Z")
sc = bpy.context.scene
sc.render.fps = 30
parents = [bones.index(b.parent.name) if b.parent else -1 for b in arm.data.bones]
assert all(p < i for i, p in enumerate(parents))
flat = lambda m: struct.pack("<16f", *[m[r][c] for c in range(4) for r in range(4)])
data = [b"DEER", struct.pack("<4I", 1, len(bones), len(KINDS), len(CLIPS))]
for b, p in zip(arm.data.bones, parents):
    data += [struct.pack("<i", p), flat((FACE @ up @ b.matrix_local).inverted())]
for m in meshes:
    data += [struct.pack("<I", len(m) // 40), m]
for clip in CLIPS:
    act = bpy.data.actions[clip]
    arm.animation_data.action = act
    arm.animation_data.action_slot = act.slots[0]
    first, last = act.frame_range
    # The importer uses the scene's 24 frames a second.
    step = 24 / 30
    count = round((last - first) / step) + 1
    print("CLIP", clip, first, last, count)
    data.append(struct.pack("<I", count))
    toe = []
    for f in range(count):
        t = first + f * step
        sc.frame_set(math.floor(t), subframe=t - math.floor(t))
        bpy.context.view_layer.update()
        base = FACE @ arm.matrix_world
        if clip == "fox_mon_xiaohuli_01_xiuwen":
            base = Matrix.Translation((0, 0, -0.022)) @ base
        if clip == "horse_Jump_Sprint":
            # A horse's jump is as high as a deer's back: not that high over nothing.
            low = min((base @ arm.pose.bones[b].matrix).translation.z for b in bones if "Toe" in b)
            base = Matrix.Translation((0, 0, -0.45 * max(0, low - 0.05))) @ base
        pose = [arm.pose.bones[b].matrix for b in bones]
        for i, p in enumerate(parents):
            m = base @ pose[i] if p < 0 else pose[p].inverted() @ pose[i]
            at, q, s = m.decompose()
            if bones[i] == "frontToe.L":
                toe.append((base @ pose[i]).translation.copy())
            data.append(struct.pack("<10f", *at, q.x, q.y, q.z, q.w, *s))
    # How far a hoof goes, for STRIDE in deer.rs.
    print("TOE", clip, [(round(t.x, 3), round(t.z, 3)) for t in toe[::3]])
os.makedirs(out, exist_ok=True)
with open(os.path.join(out, "deer.bin"), "wb") as f:
    f.write(b"".join(data))
print("DONE", [len(m) // 40 for m in meshes], bones)
