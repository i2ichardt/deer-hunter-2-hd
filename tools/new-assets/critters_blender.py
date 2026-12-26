"""Models the small animals that bring life to the woods: squirrels, chipmunks, rabbits and birds.

    blender -b --factory-startup --python critters_blender.py -- OUT [NAME ...]

As in `animals_blender.py`, whose shapes these use. An animal has one shape and a coat for each
kind of it: NAME.bin, and NAME_COAT.png for each coat."""

import math
import os
import pathlib
import sys

import bpy
import numpy as np

sys.path.insert(0, str(pathlib.Path(__file__).parent))
import animals_blender as base
from animals_blender import Animal, V, noise, normals, paint, png, skin, smooth, write


def mixer(fine):
    return lambda c, to, m: c + (V(*to) * (0.80 + 0.38 * fine)[:, None] - c) * np.clip(m, 0, 1)[:, None]


def hairs(animal, meshes, rand, count, long, line, bone_at, wide=0.012):
    """Tufts that stand off the tail, so that its outline is of hair. `line(t)` is the middle and
    the thickness of it at `t`; they lean back along it."""
    v, t, uv, w = [], [], [], []
    for i in range(count):
        k = (i + rand.random()) / count
        mid, r = line(k)
        ahead = line(min(k + 0.03, 1.0))[0] - line(max(k - 0.03, 0.0))[0]
        ahead /= np.linalg.norm(ahead)
        a = rand.random() * 2 * math.pi
        side = np.cross(ahead, V(0, 1, 0))
        out = side * math.cos(a) + V(0, 1, 0) * math.sin(a) * 1.15
        root = mid + out * r * 0.72
        tip = mid + out * (r + long * rand.uniform(0.5, 1.0)) + ahead * long * rand.uniform(0.7, 1.6)
        across = np.cross(tip - root, out)
        across *= wide * rand.uniform(0.7, 1.3) / max(np.linalg.norm(across), 1e-6)
        n = len(v)
        v += [root - across, root + across, tip]
        t.append((n, n + 1, n + 2))
        # All of them show one strip of the picture, from the root to the tip
        x = 0.90 + 0.08 * rand.random()
        uv.append([(x, 0.05 + 0.9 * k), (x + 0.01, 0.05 + 0.9 * k), (x + 0.005, 0.05 + 0.9 * k)])
        weight = np.zeros(len(animal.names))
        for b, much in bone_at(k):
            weight[animal.names.index(b)] += much
        w += [weight] * 3
    meshes.append((np.array(v), np.array(t), np.array(uv), np.array(w)))


# Woods are dark, and brown fur too: these are lifted a little.
LIGHTER = {"cottontail": 0.70, "red": 0.80, "gray": 0.85, "douglas": 0.78, "fox": 0.90}


def quiet(p, share=0.76, dark=0.88):
    """The light of the game makes colours stronger."""
    grey = (p @ V(0.30, 0.59, 0.11))[..., None]
    return (grey + (p - grey) * share) * dark


def coats(name, meshes, all_):
    """A picture of each coat; `all_` has what paints the skin and the colour of the loose hairs."""
    v, t, uv, _ = meshes[0]
    n = normals(v, t)
    for coat, (color, strip) in all_.items():
        p = paint(v, t, uv, n, color)
        x0 = int(0.885 * base.SKIN)
        k = np.arange(base.SKIN) / base.SKIN
        p[:, x0:] = strip(k)[:, None, :] * (0.75 + 0.5 * np.random.default_rng(3).random((1, base.SKIN - x0, 1)))
        png(f"{name}_{coat}", quiet(p ** LIGHTER.get(coat, 1)))
    os.remove(os.path.join(base.OUT, name + ".png"))



def more(pose, **by):
    out = dict(pose)
    for n, d in by.items():
        out[n] = tuple(p + q for p, q in zip(out.get(n, (0, 0, 0)), d))
    return out


# ---- Squirrels and chipmunks

RUN, NIBBLE, DIG, WATCH, CLIMB, CLING = range(6)


def rodent(name, tail, tail_long, paints, ears=1.0, fringe=520):
    """Nose to rump 0.85 feet. Its clips are named above."""
    a = Animal()
    a.bone("hips", None, -0.24, 0, 0.27)
    a.bone("spine", "hips", -0.10, 0, 0.29)
    a.bone("chest", "spine", 0.08, 0, 0.26)
    a.bone("neck", "chest", 0.20, 0, 0.27)
    a.bone("head", "neck", 0.29, 0, 0.32)
    line = [(-0.36, 0.25), (-0.50, 0.24), (-0.66, 0.26), (-0.82, 0.29), (-0.97, 0.31), (-1.12, 0.31)]
    line = [(-0.36 + (x + 0.36) * tail_long, z) for x, z in line]
    for i in range(5):
        a.bone(f"tail{i}", f"tail{i - 1}" if i else "hips", line[i][0], 0, line[i][1])
    for s, y in (("L", 0.075), ("R", -0.075)):
        a.bone("arm" + s, "chest", 0.12, y, 0.21)
        a.bone("elbow" + s, "arm" + s, 0.075, y, 0.115)
        a.bone("paw" + s, "elbow" + s, 0.15, y, 0.025)
        a.bone("thigh" + s, "hips", -0.24, y, 0.22)
        a.bone("knee" + s, "thigh" + s, -0.10, y * 1.25, 0.13)
        a.bone("foot" + s, "knee" + s, -0.27, y * 1.25, 0.035)
    # A round rump, a slim waist, a long low chest
    a.part("hips", (-0.27, 0, 0.245), (-0.17, 0, 0.255), 0.118, 0.125, (1, 0.92, 1))
    a.part("spine", (-0.15, 0, 0.255), (-0.02, 0, 0.25), 0.120, 0.108, (1, 0.90, 1), 0.07)
    a.part("chest", (0.0, 0, 0.245), (0.14, 0, 0.235), 0.105, 0.092, (1, 0.90, 1), 0.07)
    a.part("neck", (0.15, 0, 0.25), (0.27, 0, 0.31), 0.082, 0.070, melt=0.06)
    a.part("head", (0.30, 0, 0.330), (0.345, 0, 0.325), 0.076, 0.066, (1, 0.94, 0.96), 0.03)
    a.part("head", (0.36, 0, 0.312), (0.435, 0, 0.292), 0.047, 0.022, melt=0.03)
    for y in (1, -1):
        a.part("head", (0.325, 0.034 * y, 0.292), (0.36, 0.028 * y, 0.290), 0.038, 0.030, melt=0.03)
        a.part("head", (0.277, 0.040 * y, 0.378), (0.262, 0.052 * y, 0.378 + 0.062 * ears), 0.028, 0.012, (0.5, 1, 1), 0.012)
        a.part("head", (0.366, 0.052 * y, 0.340), (0.367, 0.052 * y, 0.340), 0.0165, 0.0165, melt=0.003)
    for i in range(5):
        (x, z), (u, w) = line[i], line[i + 1]
        a.part(f"tail{i}", (x, 0, z), (u, 0, w), tail[i], tail[i + 1], (1, 1.12, 0.80), melt=0.03)
    for s, y in (("L", 0.075), ("R", -0.075)):
        a.part("arm" + s, (0.115, y * 0.8, 0.215), (0.075, y, 0.12), 0.052, 0.030, (1, 0.8, 1), 0.03)
        a.part("elbow" + s, (0.075, y, 0.115), (0.145, y, 0.035), 0.028, 0.017, melt=0.02)
        a.part("paw" + s, (0.155, y, 0.020), (0.195, y, 0.014), 0.019, 0.013, (1, 1.15, 0.8), 0.01)
        a.part("thigh" + s, (-0.235, y * 0.85, 0.215), (-0.12, y * 1.2, 0.14), 0.090, 0.050, (1, 0.62, 1), 0.04)
        a.part("knee" + s, (-0.11, y * 1.25, 0.13), (-0.26, y * 1.25, 0.045), 0.040, 0.021, (1, 0.85, 1), 0.03)
        a.part("foot" + s, (-0.265, y * 1.25, 0.022), (-0.135, y * 1.3, 0.014), 0.022, 0.015, (1, 1.15, 0.75), 0.012)
    v, t, uv = skin(a, 0.0075, 6000)
    w = a.weights(v, 0.010)
    uv = uv * V(0.87, 1)
    meshes = [(v, t, uv, w)]

    def along(k):
        f = min(k * 5, 4.999)
        i = int(f)
        p, q = line[i], line[i + 1]
        return V(p[0] + (q[0] - p[0]) * (f - i), 0, p[1] + (q[1] - p[1]) * (f - i)), tail[i] + (tail[i + 1] - tail[i]) * (f - i)

    def on(k):
        f = min(max(k * 5 - 0.5, 0), 4)
        i = min(int(f), 3)
        return [(f"tail{i}", 1 - (f - i)), (f"tail{i + 1}", f - i)]

    hairs(a, meshes, np.random.default_rng(5), fringe, tail[2] * 0.95, along, on)

    legs = ("L", "R")

    # Bounds: both hind feet land ahead of where the forefeet were.
    def bound(q, wide=0.0, low=1.0, wave=1.0):
        q *= 2 * math.pi
        c = lambda shift, a_, b=0.0: b + a_ * math.cos(q - shift * 2 * math.pi)
        bend = c(0.0, 24 * low)
        pose = {
            "move": (0, 0, 0.02 * low + c(0.60, 0.050 * low)),
            "hips": (0, c(0.05, -13 * low), 0),
            "spine": (0, bend * 0.9, 0),
            "chest": (0, bend * 0.5, 0),
            "neck": (0, -bend * 0.8, 0),
            "head": (0, -bend * 0.4 + 3, 0),
        }
        for i in range(5):
            pose[f"tail{i}"] = (0, [6, -4, -5, -3, 4][i] + c(0.15 + 0.13 * i, [9, 10, 11, 11, 10][i] * low), c(0.1 * i, 5 * wave))
        for s, late in (("L", 0.0), ("R", 0.06)):
            y = 1 if s == "L" else -1
            f = lambda sh, a_, b=0.0: c(sh + late, a_, b)
            pose["arm" + s] = (wide * y, f(0.03, 52, 0), 0)
            pose["elbow" + s] = (0, f(0.88, -36, -26), 0)
            pose["paw" + s] = (0, f(0.12, 40, 22), 0)
            pose["thigh" + s] = (wide * y, f(0.0, -46, 14), 0)
            pose["knee" + s] = (0, f(0.80, 38, 16), 0)
            pose["foot" + s] = (0, f(0.74, 40, 16), 0)
        return pose

    run = [bound(i / 10) for i in range(11)]

    # On its haunches: the body stands up, and the tail lies along the back like a question mark.
    up = {"move": (-0.02, 0, -0.045), "hips": (0, -42, 0), "spine": (0, -16, 0), "chest": (0, 6, 0), "neck": (0, 24, 0), "head": (0, 24, 0),
          "tail0": (0, 78, 0), "tail1": (0, 40, 0), "tail2": (0, 12, 0), "tail3": (0, -34, 0), "tail4": (0, -56, 0)}
    for s, y in (("L", 1), ("R", -1)):
        up.update({"arm" + s: (4 * y, -20, -14 * y), "elbow" + s: (0, -66, -10 * y), "paw" + s: (0, 40, 0), "thigh" + s: (3 * y, 22, 4 * y), "knee" + s: (0, 18, 0), "foot" + s: (0, 2, 0)})
    loop = lambda n, f: [f(i / n, math.sin(i / n * 2 * math.pi)) for i in range(n + 1)]

    def nibble(k, s_):
        fast = math.sin(k * 2 * math.pi * 14)
        slow = math.sin(k * 2 * math.pi * 2)
        turn = 10 * smooth(np.array(math.sin(k * 2 * math.pi)), 0.6, 0.9)
        return more(up, head=(0, 6 + 2.2 * fast, float(turn)), neck=(0, 3 * slow, 0), elbowL=(0, 3 * fast, 0), elbowR=(0, -3 * fast, 0), tail3=(0, 5 * slow, 4 * s_), tail4=(0, 8 * slow, 5 * s_))

    def watch(k, s_):
        jerk = lambda at, long: float(np.exp(-(((k - at) / long) ** 2)))
        look = 34 * (smooth(np.array(k), 0.18, 0.21) - smooth(np.array(k), 0.52, 0.55)) - 30 * (smooth(np.array(k), 0.68, 0.71) - smooth(np.array(k), 0.93, 0.96))
        flick = (jerk(0.10, 0.012) + jerk(0.14, 0.012) + jerk(0.60, 0.012) + jerk(0.64, 0.012) + jerk(0.68, 0.012)) * 24
        return more(up, hips=(0, -7, 0), chest=(0, -4, 0), head=(0, -12, float(look)), armL=(0, 22, 0), armR=(0, 22, 0), elbowL=(0, 16, 0), elbowR=(0, 16, 0), tail1=(0, -flick * 0.6, 0), tail2=(0, -flick, 0), tail3=(0, flick * 0.7, 0))

    # On all fours with its nose in the leaves
    four = {"move": (0, 0, -0.015), "hips": (0, 8, 0), "spine": (0, 14, 0), "chest": (0, 8, 0), "neck": (0, 26, 0), "head": (0, 20, 0),
            "tail0": (0, -8, 0), "tail1": (0, 14, 0), "tail2": (0, 22, 0), "tail3": (0, 6, 0), "tail4": (0, -26, 0)}
    for s in legs:
        four.update({"arm" + s: (0, -42, 0), "elbow" + s: (0, 0, 0), "paw" + s: (0, 12, 0), "thigh" + s: (0, -8, 0), "knee" + s: (0, 0, 0), "foot" + s: (0, 0, 0)})

    def dig(k, s_):
        busy = smooth(np.array(math.sin(k * 2 * math.pi * 2)), -0.2, 0.3)
        fast = math.sin(k * 2 * math.pi * 16) * float(busy)
        return more(four, armL=(0, 20 * fast, 0), armR=(0, -20 * fast, 0), pawL=(0, 24 * max(fast, 0), 0), pawR=(0, 24 * max(-fast, 0), 0), head=(0, 4 * math.sin(k * 2 * math.pi * 6), 9 * s_), neck=(0, -4 * (1 - float(busy)), 5 * s_), tail3=(0, 0, 8 * s_), tail4=(0, 6 * fast, 10 * s_))

    # On bark the feet reach out to the sides.
    def climb(q):
        return more(bound(q, 26, 0.62, 0.6), move=(0, 0, -0.075), tail0=(0, 6, 0), tail1=(0, -2, 0))

    def cling(k, s_):
        jerk = lambda at, long: float(np.exp(-(((k - at) / long) ** 2)))
        flick = (jerk(0.30, 0.012) + jerk(0.34, 0.012) + jerk(0.38, 0.012) + jerk(0.80, 0.012)) * 22
        pose = {"move": (0, 0, -0.095), "hips": (0, 2, 0), "spine": (0, 5, 0), "chest": (0, -4, 0), "neck": (0, -26, 0), "head": (0, 6, 26 * float(smooth(np.array(s_), 0.2, 0.5))),
                "tail0": (0, 6, 0), "tail1": (0, 6 + flick * 0.5, 0), "tail2": (0, 2 + flick, 0), "tail3": (0, -4, 6 * s_), "tail4": (0, -8 + flick, 8 * s_)}
        for s, y in (("L", 1), ("R", -1)):
            pose.update({"arm" + s: (34 * y, -34 if y > 0 else -12, 0), "elbow" + s: (0, -14, 0), "paw" + s: (0, 34, 0), "thigh" + s: (34 * y, 10 if y > 0 else 26, 0), "knee" + s: (0, 12, 0), "foot" + s: (0, 20, 0)})
        return pose

    clips = [run, loop(90, nibble), loop(75, dig), loop(120, watch), [climb(i / 9) for i in range(10)], loop(105, cling)]
    write(name, a, meshes, clips, lambda p, n: np.zeros_like(p))
    coats(name, meshes, paints(tail))


def eyes(c, p, mix, ring):
    for s in (1, -1):
        far = np.linalg.norm(p - V(0.367, 0.058 * s, 0.341), axis=1)
        c = mix(c, ring, 1 - smooth(far, 0.020, 0.029))
        c = mix(c, (0.012, 0.010, 0.010), 1 - smooth(far, 0.013, 0.017))
        glint = np.linalg.norm(p - V(0.374, 0.068 * s, 0.347), axis=1)
        c = np.where(glint[:, None] < 0.0045, V(0.8, 0.8, 0.8), c)
    return c


def squirrels(tail):
    def kind(back, flank, belly, ring, tip, face=None, ear=None):
        def color(p, n):
            x, y, z = p.T
            flow = p * V(1, 2.4, 2.4)
            fine = noise(flow, 95, 1) * 0.5 + noise(flow, 220, 2) * 0.5
            mix = mixer(fine)
            rough = (noise(p, 24, 3) - 0.5) * 0.05
            c = V(*flank) * (0.62 + 0.75 * fine)[:, None]
            c = mix(c, back, smooth(n[:, 2] + rough * 3, 0.1, 0.7) * 0.85)
            tail_ = x < -0.37
            low = smooth(-n[:, 2] + rough * 4, 0.05, 0.45) * ~tail_ * (z > 0.09)
            front = smooth(x + rough, 0.13, 0.19) * smooth(0.27 + (x - 0.2) * 0.25 - z + rough, 0, 0.02) * (z > 0.09)
            chin = (x > 0.29) * smooth(0.297 - z + rough * 0.3, 0, 0.012)
            c = mix(c, belly, np.maximum(np.maximum(low, front), chin))
            if face:
                c = mix(c, face, smooth(x, 0.30, 0.34) * (z > 0.30) * 0.9)
            # Rings of dark hair in the tail, with pale ends
            r = np.abs(y) / 0.09
            c = np.where(tail_[:, None], V(*flank) * (0.55 + 0.7 * fine)[:, None], c)
            c = mix(c, (0.13, 0.11, 0.095), tail_ * smooth(r, 0.25, 0.7) * 0.5)
            c = mix(c, tip, tail_ * smooth(r, 0.78, 1.05) * 0.7)
            ear_ = smooth(z, 0.39, 0.40) * (x < 0.31) * (x > 0.2)
            c = mix(c, ear or belly, ear_ * (n[:, 0] > 0.0) * 0.6)
            c = mix(c, (0.07, 0.05, 0.05), smooth(x, 0.449, 0.454))
            c = mix(c, tuple(0.75 * k for k in flank), smooth(0.05 - z, 0, 0.02) * 0.5)
            return eyes(c, p, mix, ring)

        return color, lambda k: V(*tip) * (0.9 + 0.1 * np.sin(k * 40))[:, None]

    return {
        "gray": kind((0.33, 0.27, 0.215), (0.40, 0.375, 0.345), (0.80, 0.78, 0.74), (0.74, 0.69, 0.60), (0.47, 0.455, 0.43)),
        "fox": kind((0.30, 0.215, 0.135), (0.43, 0.30, 0.18), (0.66, 0.40, 0.19), (0.68, 0.50, 0.30), (0.62, 0.37, 0.16)),
        "douglas": kind((0.21, 0.155, 0.115), (0.27, 0.215, 0.165), (0.68, 0.40, 0.20), (0.72, 0.55, 0.36), (0.50, 0.44, 0.36)),
    }


def chipmunk(tail):
    def color(p, n):
        x, y, z = p.T
        flow = p * V(1, 2.4, 2.4)
        fine = noise(flow, 95, 1) * 0.5 + noise(flow, 220, 2) * 0.5
        mix = mixer(fine)
        rough = (noise(p, 24, 3) - 0.5) * 0.02
        c = V(0.62, 0.39, 0.21) * (0.62 + 0.75 * fine)[:, None]
        tail_ = x < -0.37
        body = ~tail_ * (x < 0.22) * smooth(x, -0.36, -0.24)
        # From the middle of the back down: dark, grey-brown, dark, cream, dark
        turn = np.degrees(np.arctan2(np.abs(y), np.maximum(z - 0.21, 0.001))) + rough * 300
        band = lambda a_, b: smooth(turn, a_ - 2, a_ + 2) * (1 - smooth(turn, b - 2, b + 2)) * body
        c = mix(c, (0.66, 0.50, 0.34), band(5, 36))
        c = mix(c, (0.20, 0.13, 0.09), (1 - smooth(turn, 3, 6)) * body)
        c = mix(c, (0.17, 0.11, 0.075), band(36, 44))
        c = mix(c, (0.86, 0.79, 0.64), band(44, 57))
        c = mix(c, (0.17, 0.11, 0.075), band(57, 65))
        low = smooth(-n[:, 2] + rough * 4, 0.0, 0.4) * ~tail_ * (z > 0.07)
        c = mix(c, (0.83, 0.79, 0.71), np.maximum(low, (x > 0.29) * smooth(0.295 - z, 0, 0.012)))
        # A pale line above and below the eye
        head = x > 0.27
        for h, tone in ((0.366, (0.84, 0.74, 0.56)), (0.340, (0.16, 0.09, 0.06)), (0.317, (0.84, 0.74, 0.56))):
            c = mix(c, tone, head * (np.abs(y) > 0.025) * (1 - smooth(np.abs(z - h + (x - 0.36) * 0.35), 0.006, 0.012)) * 0.9)
        c = mix(c, (0.26, 0.17, 0.11), tail_ * smooth(fine, 0.4, 0.7) * 0.6)
        c = mix(c, (0.07, 0.05, 0.05), smooth(x, 0.449, 0.454))
        return eyes(c, p, mix, (0.84, 0.74, 0.56))

    return {"red": (color, lambda k: np.full((len(k), 3), 1.0) * V(0.52, 0.36, 0.23))}


def make_squirrel():
    rodent("squirrel", (0.040, 0.062, 0.078, 0.085, 0.080, 0.045), 1.0, squirrels)


def make_chipmunk():
    rodent("chipmunk", (0.030, 0.034, 0.036, 0.034, 0.030, 0.012), 0.82, chipmunk, ears=0.75, fringe=260)


# ---- Rabbits and hares

def rabbit():
    """Nose to rump 1.25 feet. Its clips: it bounds, feeds, and sits up to listen."""
    a = Animal()
    a.bone("hips", None, -0.34, 0, 0.38)
    a.bone("spine", "hips", -0.14, 0, 0.44)
    a.bone("chest", "spine", 0.10, 0, 0.36)
    a.bone("neck", "chest", 0.26, 0, 0.38)
    a.bone("head", "neck", 0.36, 0, 0.47)
    a.bone("tail", "hips", -0.52, 0, 0.34)
    for s, y in (("L", 1), ("R", -1)):
        a.bone("ear" + s, "head", 0.35, 0.035 * y, 0.57)
        a.bone("arm" + s, "chest", 0.18, 0.085 * y, 0.28)
        a.bone("elbow" + s, "arm" + s, 0.12, 0.085 * y, 0.17)
        a.bone("paw" + s, "elbow" + s, 0.22, 0.085 * y, 0.035)
        a.bone("thigh" + s, "hips", -0.32, 0.12 * y, 0.34)
        a.bone("knee" + s, "thigh" + s, -0.08, 0.15 * y, 0.17)
        a.bone("foot" + s, "knee" + s, -0.38, 0.15 * y, 0.05)
    a.part("hips", (-0.36, 0, 0.34), (-0.20, 0, 0.37), 0.190, 0.205, (1, 0.90, 1))
    a.part("spine", (-0.18, 0, 0.37), (0.0, 0, 0.34), 0.200, 0.170, (1, 0.88, 1), 0.10)
    a.part("chest", (0.02, 0, 0.33), (0.20, 0, 0.32), 0.165, 0.130, (1, 0.90, 1), 0.10)
    a.part("neck", (0.20, 0, 0.36), (0.33, 0, 0.45), 0.110, 0.092, melt=0.08)
    a.part("head", (0.37, 0, 0.480), (0.44, 0, 0.470), 0.098, 0.083, (1, 0.90, 1), 0.04)
    a.part("head", (0.46, 0, 0.455), (0.545, 0, 0.440), 0.066, 0.045, (1, 0.95, 1), 0.04)
    a.part("tail", (-0.53, 0, 0.35), (-0.565, 0, 0.37), 0.058, 0.055, melt=0.02)
    for s, y in (("L", 1), ("R", -1)):
        a.part("head", (0.47, 0.030 * y, 0.425), (0.52, 0.026 * y, 0.428), 0.038, 0.030, melt=0.03)
        a.part("head", (0.452, 0.070 * y, 0.500), (0.454, 0.070 * y, 0.500), 0.023, 0.023, melt=0.005)
        a.part("ear" + s, (0.345, 0.038 * y, 0.560), (0.285, 0.062 * y, 0.72), 0.026, 0.044, (0.42, 1, 1), 0.02)
        a.part("ear" + s, (0.285, 0.062 * y, 0.72), (0.235, 0.078 * y, 0.865), 0.044, 0.016, (0.42, 1, 1), 0.02)
        a.part("arm" + s, (0.17, 0.07 * y, 0.29), (0.12, 0.085 * y, 0.18), 0.075, 0.042, (1, 0.8, 1), 0.04)
        a.part("elbow" + s, (0.12, 0.085 * y, 0.17), (0.215, 0.085 * y, 0.045), 0.040, 0.025, melt=0.02)
        a.part("paw" + s, (0.225, 0.085 * y, 0.030), (0.275, 0.085 * y, 0.024), 0.030, 0.022, (1, 1.1, 0.85), 0.015)
        a.part("thigh" + s, (-0.31, 0.105 * y, 0.31), (-0.12, 0.14 * y, 0.19), 0.155, 0.085, (1, 0.60, 1), 0.05)
        a.part("knee" + s, (-0.10, 0.15 * y, 0.17), (-0.36, 0.15 * y, 0.07), 0.062, 0.035, (1, 0.85, 1), 0.04)
        a.part("foot" + s, (-0.37, 0.15 * y, 0.036), (-0.10, 0.155 * y, 0.028), 0.036, 0.030, (1, 1.15, 0.80), 0.02)
    v, t, uv = skin(a, 0.0105, 6500)
    w = a.weights(v, 0.013)
    meshes = [(v, t, uv * V(0.87, 1), w)]

    def bound(q):
        q *= 2 * math.pi
        c = lambda shift, a_, b=0.0: b + a_ * math.cos(q - shift * 2 * math.pi)
        bend = c(0.0, 25)
        pose = {"move": (0, 0, 0.03 + c(0.60, 0.10)), "hips": (0, c(0.05, -15), 0), "spine": (0, bend * 0.8, 0), "chest": (0, bend * 0.5, 0),
                "neck": (0, -bend * 0.8 + 4, 0), "head": (0, -bend * 0.3 + 2, 0), "tail": (0, c(0.2, 14), 0)}
        for s, late in (("L", 0.0), ("R", 0.07)):
            f = lambda sh, a_, b=0.0: c(sh + late, a_, b)
            pose["ear" + s] = (0, -24 + c(0.25, 10), 0)
            pose["arm" + s] = (0, f(0.03, 50, 0), 0)
            pose["elbow" + s] = (0, f(0.88, -34, -24), 0)
            pose["paw" + s] = (0, f(0.12, 36, 20), 0)
            pose["thigh" + s] = (0, f(0.0, -46, 12), 0)
            pose["knee" + s] = (0, f(0.80, 36, 14), 0)
            pose["foot" + s] = (0, f(0.74, 38, 14), 0)
        return pose

    loop = lambda n, f: [f(i / n, math.sin(i / n * 2 * math.pi)) for i in range(n + 1)]
    jerk = lambda k, at, long: float(np.exp(-(((k - at) / long) ** 2)))
    crouch = {"move": (0, 0, -0.02), "hips": (0, -4, 0), "spine": (0, 12, 0), "chest": (0, 4, 0)}

    def feed(k, s_):
        chew = math.sin(k * 2 * math.pi * 16)
        up = float(smooth(np.array(k), 0.55, 0.62) - smooth(np.array(k), 0.93, 0.99))
        return more(crouch, neck=(0, 40 * (1 - up) - 4, 6 * s_ * (1 - up)), head=(0, 14 * (1 - up) + 2 + 1.6 * chew, 0), earL=(0, -28 + 16 * up + 14 * jerk(k, 0.3, 0.02), 0), earR=(0, -28 + 16 * up + 14 * jerk(k, 0.42, 0.02), 0))

    def listen(k, s_):
        sit = {"move": (-0.02, 0, -0.03), "hips": (0, -30, 0), "spine": (0, -4, 0), "chest": (0, 4, 0), "neck": (0, 6, 0), "head": (0, 24, 16 * float(smooth(np.array(s_), 0.3, 0.6) - smooth(np.array(-s_), 0.3, 0.6)))}
        for s in ("L", "R"):
            sit.update({"arm" + s: (0, 14, 0), "elbow" + s: (0, 6, 0), "paw" + s: (0, 8, 0), "thigh" + s: (0, 28, 0), "knee" + s: (0, 2, 0), "foot" + s: (0, 0, 0)})
        sit["earL"], sit["earR"] = (0, 6 - 20 * jerk(k, 0.2, 0.015), 18 * jerk(k, 0.6, 0.05)), (0, 6 - 20 * jerk(k, 0.75, 0.015), 0)
        return sit

    clips = [[bound(i / 11) for i in range(12)], loop(150, feed), loop(120, listen)]
    write("rabbit", a, meshes, clips, lambda p, n: np.zeros_like(p))

    def kind(back, flank, belly, neck, ear, white):
        def color(p, n):
            x, y, z = p.T
            flow = p * V(1, 2.0, 2.0)
            fine = noise(flow, 70, 1) * 0.5 + noise(flow, 160, 2) * 0.5
            mix = mixer(fine)
            rough = (noise(p, 16, 3) - 0.5) * 0.06
            c = V(*flank) * (0.62 + 0.75 * fine)[:, None]
            c = mix(c, back, smooth(n[:, 2] + rough * 3, 0.1, 0.8) * (0.4 + 0.6 * smooth(fine, 0.35, 0.65)))
            c = mix(c, belly, smooth(-n[:, 2] + rough * 4, 0.15, 0.55) * (z > 0.13) * (x < 0.55))
            c = mix(c, neck, smooth(x + rough, 0.17, 0.24) * (1 - smooth(x, 0.30, 0.34)) * smooth(z, 0.36, 0.42) * 0.85)
            c = mix(c, belly, (x > 0.42) * smooth(0.445 - z, 0, 0.015))
            c = mix(c, white, smooth(-x, 0.500, 0.520) * smooth(z, 0.27, 0.30))
            ear_ = smooth(z, 0.575, 0.60)
            c = mix(c, (0.62, 0.45, 0.38), ear_ * (n[:, 0] > 0.35) * 0.75)
            c = mix(c, ear, smooth(z, 0.835, 0.855))
            c = mix(c, belly, smooth(0.065 - z, 0, 0.02) * 0.5)
            c = mix(c, (0.42, 0.27, 0.22), smooth(x, 0.578, 0.585))
            for s in (1, -1):
                far = np.linalg.norm(p - V(0.455, 0.080 * s, 0.502), axis=1)
                c = mix(c, belly, (1 - smooth(far, 0.028, 0.038)) * 0.6)
                c = mix(c, (0.10, 0.055, 0.03), 1 - smooth(far, 0.019, 0.025))
                c = mix(c, (0.012, 0.010, 0.010), 1 - smooth(far, 0.013, 0.017))
                glint = np.linalg.norm(p - V(0.463, 0.092 * s, 0.511), axis=1)
                c = np.where(glint[:, None] < 0.006, V(0.8, 0.8, 0.8), c)
            return c

        return color, lambda k: np.ones((len(k), 3)) * V(*white)

    coats("rabbit", meshes, {
        "cottontail": kind((0.24, 0.185, 0.135), (0.45, 0.36, 0.265), (0.80, 0.76, 0.70), (0.50, 0.30, 0.17), (0.20, 0.15, 0.11), (0.90, 0.89, 0.87)),
        # In its winter coat
        "snowshoe": kind((0.80, 0.78, 0.75), (0.86, 0.85, 0.83), (0.92, 0.92, 0.91), (0.84, 0.82, 0.79), (0.10, 0.085, 0.08), (0.93, 0.93, 0.92)),
    })


# ---- Birds of the size of a jay or a cardinal, both of which have a crest

def bird(flying):
    """Perched: it hops, pecks and looks around. Flying: a few beats, then a short glide with half
    closed wings."""
    a = Animal()
    a.bone("body", None, 0, 0, 0.0 if flying else 0.21)
    o = V(0, 0, 0 if flying else 0.21)
    b = lambda name, parent, x, y, z: a.bone(name, parent, *(V(x, y, z) + o))
    # A perched bird holds its body at a slant.
    turned = base.turned(0, 0 if flying else -28, 0)
    q = lambda x, y, z: tuple(turned @ V(x, y, z) + o)
    a.bone("head", "body", *q(0.155, 0, 0.045))
    a.bone("tail", "body", *q(-0.17, 0, 0.0))
    for s, y in (("L", 1), ("R", -1)):
        if flying:
            a.bone("wing" + s, "body", *q(0.07, 0.05 * y, 0.03))
            a.bone("hand" + s, "wing" + s, *q(0.10, 0.24 * y, 0.04))
        else:
            a.bone("leg" + s, "body", 0.0, 0.035 * y, 0.13)
    a.part("body", q(-0.12, 0, -0.005), q(0.02, 0, 0.0), 0.050, 0.092, (1, 0.94, 1))
    a.part("body", q(0.02, 0, 0.0), q(0.10, 0, 0.02), 0.092, 0.080, (1, 0.94, 1), 0.05)
    a.part("tail", q(-0.13, 0, 0.0), q(-0.21, 0, 0.005), 0.042, 0.022, (1, 1.1, 0.7), 0.04)
    h = V(0.175, 0, 0.055)
    # Upright, the head looks level again.
    level = lambda x, y, z: tuple((turned @ h + V(x, y, z)) + o)
    a.part("head", level(-0.01, 0, 0.0), level(0.025, 0, 0.005), 0.066, 0.058, (1, 0.94, 1), 0.04)
    a.part("head", level(0.06, 0, -0.005), level(0.135, 0, -0.020), 0.030, 0.006, (1, 0.8, 1), 0.010)
    a.part("head", level(-0.005, 0, 0.045), level(-0.075, 0, 0.115), 0.036, 0.007, (1, 0.6, 1), 0.02)
    for s, y in (("L", 1), ("R", -1)):
        a.part("head", level(0.038, 0.045 * y, 0.018), level(0.039, 0.045 * y, 0.018), 0.0125, 0.0125, melt=0.003)
        if flying:
            a.part("wing" + s, q(0.07, 0.05 * y, 0.03), q(0.08, 0.24 * y, 0.04), 0.030, 0.017, (1, 1, 0.65), 0.03)
            a.part("hand" + s, q(0.08, 0.24 * y, 0.04), q(0.05, 0.36 * y, 0.04), 0.017, 0.006, (1, 1, 0.65), 0.015)
        else:
            # Folded wings, thighs, and thin legs with toes
            a.part("body", q(0.08, 0.068 * y, 0.010), q(-0.17, 0.040 * y, 0.022), 0.050, 0.016, (1, 0.42, 0.95), 0.010)
            a.part("body", (0.0, 0.035 * y, 0.16), (0.0, 0.035 * y, 0.115), 0.032, 0.014, melt=0.02)
            a.part("leg" + s, (0.0, 0.035 * y, 0.12), (0.012, 0.035 * y, 0.010), 0.0068, 0.0062, melt=0.004)
            for away in (-0.022, 0.0, 0.022):
                a.part("leg" + s, (0.012, 0.035 * y, 0.008), (0.062, 0.035 * y + away, 0.005), 0.0060, 0.0045, melt=0.003)
            a.part("leg" + s, (0.012, 0.035 * y, 0.008), (-0.030, 0.035 * y, 0.005), 0.0060, 0.0045, melt=0.003)
    v, t, uv = skin(a, 0.0050, 4200)
    w = a.weights(v, 0.007)
    meshes = [(v, t, uv * V(0.72, 1), w)]
    B = a.names.index

    def feather(root, tip, wide, bones, blunt=0.6):
        root, tip = V(*root), V(*tip)
        way = tip - root
        side = np.cross(way, turned @ V(0, 0, 1))
        side *= 1 / np.linalg.norm(side)
        vs, ts, us, ws = [], [], [], []
        for i in range(5):
            k = i / 4
            half = wide / 2 * (0.6 + 0.4 * min(k / 0.4, 1)) * math.sqrt(max(0.0, 1 - max(0, (k - blunt) / (1.03 - blunt)) ** 2))
            for s in (-1, 0, 1):
                vs.append(root + way * k + side * half * s - turned @ V(0, 0, 0.004) * abs(s))
                us.append((0.86 + 0.11 * s, 0.03 + 0.94 * k))
                weight = np.zeros(len(a.names))
                for bone, much in bones:
                    weight[B(bone)] += much
                ws.append(weight)
            if i:
                for j in (0, 1):
                    p = (i - 1) * 3 + j
                    ts += [(p, p + 1, p + 4), (p, p + 4, p + 3)]
        meshes.append((np.array(vs), np.array(ts), np.array(us)[np.array(ts)], np.array(ws)))

    for i in range(7):
        k = i / 3 - 1
        ang = math.radians((11 if flying else 4) * k)
        r = V(-0.17, 0.016 * k, 0.008 - 0.003 * abs(k))
        feather(q(*r), q(*(r + V(-math.cos(ang) * 0.32, math.sin(ang) * 0.32, 0))), 0.050, [("tail", 1)], 0.8)
    for s, y in (("L", 1), ("R", -1)):
        if flying:
            for i in range(8):
                k = i / 7
                ang = math.radians(12 + 72 * (1 - k))
                r = V(0.07 - 0.02 * k, (0.25 + 0.10 * k) * y, 0.040 + 0.002 * i)
                long = 0.21 + 0.06 * math.sin(math.pi * k * 0.8)
                feather(r, r + V(-math.sin(ang) * long, math.cos(ang) * long * y, 0), 0.050, [("hand" + s, 1)])
            for i in range(7):
                k = i / 6
                r = V(0.05 + 0.03 * k, (0.06 + 0.19 * k) * y, 0.036)
                feather(r, r + V(-0.20, 0.02 * k * y, -0.004), 0.056, [("wing" + s, 1)])
                feather(r + V(0.02, 0, 0.012), r + V(-0.09, 0.01 * y, 0.006), 0.056, [("wing" + s, 1)])
        else:
            for i in range(4):
                feather(q(-0.02 - 0.03 * i, 0.075 * y, 0.040 - 0.012 * i), q(-0.24 + 0.012 * i, 0.036 * y, 0.030 - 0.008 * i), 0.034, [("body", 1)])

    loop = lambda n, f: [f(i / n, math.sin(i / n * 2 * math.pi)) for i in range(n + 1)]
    step = lambda k, *at: float(sum(s * smooth(np.array(k), x, x + 0.02) for x, s in at))
    if flying:
        def beat(k, _):
            # Three beats, then a third of the time with its wings drawn in
            busy = float(1 - smooth(np.array(k), 0.66, 0.72) + smooth(np.array(k), 0.96, 1.0))
            f = k / 0.66 * 3 * 2 * math.pi
            up, late = math.sin(f) * busy, math.sin(f - 0.8) * busy
            shut = 1 - busy
            pose = {"move": (0, 0, -0.02 * late), "body": (0, -6 * busy + 5 * shut, 0), "head": (0, 4 - 3 * shut, 0), "tail": (0, 5 * late, 0)}
            for s, y in (("L", 1), ("R", -1)):
                pose["wing" + s] = ((46 * up + 6) * y, 0, -46 * shut * y)
                pose["hand" + s] = ((26 * late) * y, 0, (-24 * max(0.0, math.sin(f + 1.2)) * busy - 62 * shut) * y)
            return pose

        clips = [loop(16, beat)]
        name = "bird_flying"
    else:
        def hop(k, s_):
            off = math.sin(math.pi * k)
            return {"move": (0, 0, 0.075 * off), "body": (0, 10 * math.cos(math.pi * k) * off, 0), "head": (0, -6 * off, 0), "tail": (0, 14 * off, 0), "legL": (0, 34 * math.cos(math.pi * k) * off, 0), "legR": (0, 34 * math.cos(math.pi * k) * off, 0)}

        def peck(k, s_):
            down = step(k, (0.10, 1), (0.17, -1), (0.24, 1), (0.31, -1), (0.36, 1), (0.42, -1), (0.70, 1), (0.77, -1))
            turn = step(k, (0.50, 28), (0.60, -52), (0.68, 24))
            return {"body": (0, 46 * down, 0), "head": (0, 24 * down, turn), "tail": (0, -10 * down, 0), "legL": (0, -46 * down, 0), "legR": (0, -46 * down, 0)}

        def look(k, s_):
            turn = step(k, (0.08, 40), (0.30, -78), (0.46, 30), (0.62, 40), (0.90, -32))
            tilt = step(k, (0.38, 14), (0.62, -14))
            flick = step(k, (0.20, 16), (0.23, -16), (0.54, 16), (0.57, -16))
            return {"body": (0, -4, 0), "head": (tilt, 0, turn), "tail": (0, flick, 0), "legL": (0, 4, 0), "legR": (0, 4, 0)}

        clips = [loop(8, hop), loop(90, peck), loop(120, look)]
        name = "bird"
    write(name, a, meshes, clips, lambda p, n: np.zeros_like(p))
    back_ = np.linalg.inv(turned)

    def place(p):
        """Where it is on the bird: along the body, across it, and next to the middle of the head."""
        r = (p - o) @ back_.T
        head = p - o - turned @ h
        return r, head

    def dark_eye(c, d, mix):
        for s in (1, -1):
            far = np.linalg.norm(d - V(0.039, 0.050 * s, 0.018), axis=1)
            c = mix(c, (0.012, 0.010, 0.010), 1 - smooth(far, 0.010, 0.014))
            glint = np.linalg.norm(d - V(0.044, 0.057 * s, 0.023), axis=1)
            c = np.where(glint[:, None] < 0.0036, V(0.85, 0.85, 0.85), c)
        return c

    def start(p, n, tone):
        r, d = place(p)
        fine = noise(p * V(1, 1.8, 1.8), 130, 1) * 0.6 + noise(p * V(1, 1.8, 1.8), 280, 2) * 0.4
        mix = mixer(fine)
        c = V(*tone) * (0.72 + 0.55 * fine)[:, None]
        wing = (np.abs(r[:, 1]) > 0.056) * (r[:, 0] < 0.10) * (r[:, 2] > -0.035) * (np.linalg.norm(d, axis=1) > 0.085) if not flying else (np.abs(r[:, 1]) > 0.085)
        legs = (p[:, 2] < 0.112) if not flying else np.zeros(len(p), bool)
        beak = smooth(d[:, 0], 0.066, 0.072) * (np.abs(d[:, 1]) < 0.03)
        return r, d, mix, c, wing, legs, beak

    def cardinal(p, n):
        r, d, mix, c, wing, legs, beak = start(p, n, (0.68, 0.15, 0.11))
        c = mix(c, (0.47, 0.15, 0.12), wing * 0.85)
        c = mix(c, (0.50, 0.14, 0.11), smooth(n[:, 2], 0.3, 0.9) * (r[:, 0] < 0.08) * 0.7)
        # A black mask around the red beak
        c = mix(c, (0.030, 0.022, 0.022), (1 - smooth(np.linalg.norm(d - V(0.062, 0, -0.012), axis=1), 0.050, 0.060)))
        c = mix(c, (0.72, 0.20, 0.10), beak)
        c = mix(c, (0.26, 0.13, 0.11), legs * 1.0)
        return dark_eye(c, d, mix)

    def jay(p, n):
        r, d, mix, c, wing, legs, beak = start(p, n, (0.70, 0.71, 0.73))
        top = np.maximum(smooth(n[:, 2] + (r[:, 0] - 0.05) * 0.5, 0.15, 0.45) * (np.linalg.norm(d, axis=1) > 0.05), wing)
        c = mix(c, (0.20, 0.33, 0.62), top)
        bars = smooth(np.sin(r[:, 0] * 190), 0.35, 0.7) * wing * (r[:, 0] < 0.02)
        c = mix(c, (0.045, 0.055, 0.09), bars)
        c = mix(c, (0.86, 0.87, 0.88), wing * (np.abs(r[:, 0] - 0.012) < 0.010))
        c = mix(c, (0.27, 0.38, 0.66), smooth(d[:, 2], 0.030, 0.046))
        face = np.linalg.norm(d, axis=1) < 0.080
        c = mix(c, (0.84, 0.85, 0.87), face * (d[:, 2] < 0.028) * (d[:, 0] > -0.02))
        # A black collar from the crest down around the throat
        ring = np.abs(np.linalg.norm((d - V(0.03, 0, 0.01)) * V(1, 0.9, 1), axis=1) - 0.084)
        c = mix(c, (0.03, 0.03, 0.035), (1 - smooth(ring, 0.005, 0.010)) * (d[:, 2] < 0.05) * (d[:, 0] < 0.075))
        c = mix(c, (0.045, 0.045, 0.05), np.maximum(beak, legs))
        return dark_eye(c, d, mix)

    def steller(p, n):
        r, d, mix, c, wing, legs, beak = start(p, n, (0.16, 0.31, 0.61))
        front = smooth(r[:, 0], 0.02, 0.09)
        c = mix(c, (0.11, 0.115, 0.135), np.maximum(front, np.linalg.norm(d, axis=1) < 0.09) * ~wing)
        bars = smooth(np.sin(r[:, 0] * 210), 0.45, 0.8) * wing * (r[:, 0] < 0.02)
        c = mix(c, (0.03, 0.045, 0.10), bars)
        c = mix(c, (0.035, 0.035, 0.04), np.maximum(beak, legs))
        return dark_eye(c, d, mix)

    for coat, color, (feather_, bar) in (("cardinal", cardinal, ((0.55, 0.14, 0.11), 0.0)), ("jay", jay, ((0.16, 0.29, 0.60), 1.0)), ("steller", steller, ((0.15, 0.30, 0.62), 0.8))):
        p = paint(v, t, meshes[0][2], normals(v, t), color)
        x0 = int(0.735 * base.SKIN)
        yy, xx = np.meshgrid(np.arange(base.SKIN) / base.SKIN, np.arange(x0, base.SKIN) / base.SKIN, indexing="ij")
        off = np.abs(xx - 0.86) / 0.11
        barbs = noise(np.stack([yy * 30 - off * 3, off, xx * 0], -1), 3.0, 4)
        c = V(*feather_) * (0.66 + 0.6 * barbs)[..., None] * (1.05 - 0.35 * off)[..., None]
        c *= (1 - 0.72 * bar * smooth(np.sin(yy * 62), 0.55, 0.85))[..., None]
        if coat == "jay":
            c = np.where((yy > 0.90)[..., None], V(0.85, 0.86, 0.88), c)
        p[:, x0:] = c
        png(f"{name}_{coat}", quiet(p, 0.84, 0.80))
    os.remove(os.path.join(base.OUT, name + ".png"))


ALL = {"squirrel": make_squirrel, "chipmunk": make_chipmunk, "rabbit": rabbit, "bird": lambda: bird(False), "bird_flying": lambda: bird(True)}

if __name__ == "__main__":
    for name, make in ALL.items():
        if not base.WANTED or name in base.WANTED:
            bpy.ops.wm.read_factory_settings(use_empty=True)
            make()
