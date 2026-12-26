"""Pictures of trees and bushes, 512 pixels square.

The game takes a plant's outline and colours from its picture and builds the branches and leaves
itself (`trees.rs`); far away it shows the picture as it is."""

import numpy as np
from PIL import Image, ImageDraw

N = 512
K = 2  # drawn at twice the size
SUN = np.array([-0.55, -0.75])


class Plant:
    def __init__(self, seed):
        self.rng = np.random.default_rng(seed)
        self.img = Image.new("RGBA", (N * K, N * K), (0, 0, 0, 0))
        self.d = ImageDraw.Draw(self.img)

    def line(self, a, b, wide, c):
        """A round limb, lit from the left."""
        a, b = np.array(a) * K, np.array(b) * K
        steps = max(2, int(np.hypot(*(b - a)) / 3))
        for i in range(steps + 1):
            t = i / steps
            p, w = a + (b - a) * t, max(0.7, (wide[0] + (wide[1] - wide[0]) * t) * K / 2)
            for shift, light in ((0, 0.62), (-0.18, 0.85), (-0.38, 1.08)):
                r = w * (1 + shift)
                x = p[0] + shift * w
                col = tuple(int(min(255, v * light * self.rng.uniform(0.94, 1.06))) for v in c)
                self.d.ellipse([x - r, p[1] - r, x + r, p[1] + r], fill=(*col, 255))

    def dab(self, x, y, s, angle, c, slim=0.5):
        a = np.array([np.cos(angle), np.sin(angle)]) * s * K
        q = np.array([-a[1], a[0]]) * slim
        p = np.array([x, y]) * K
        self.d.polygon([tuple(p - a), tuple(p + q * 0.8 - a * 0.1), tuple(p + a), tuple(p - q * 0.8 - a * 0.1)], fill=(*[int(np.clip(v, 0, 255)) for v in c], 255))

    def done(self):
        p = np.array(self.img, float)
        a = p[..., 3:] / 255
        small = lambda q: q.reshape(N, K, N, K, -1).mean((1, 3))
        alpha = small(a)
        rgb = small(p[..., :3] * a) / np.maximum(alpha, 1e-6)
        # Hard edges: the game cuts it out where it is half see-through.
        return np.dstack([rgb, np.clip((alpha - 0.3) * 2.5, 0, 1) * 255]).astype("u1")


def broadleaf(seed, colours, bark, trunk=12, low=0.62, wide=0.40, top=0.03, blobs=34, leaf=5.5, thin=0.0, shape=0.8):
    """`low` is where the crown starts, from the top; `wide` is half its width."""
    p = Plant(seed)
    rng = p.rng
    base, axis = N * 0.985, N / 2
    colours = np.array(colours, float)
    crown = []
    for i in range(blobs):
        t = (i + 0.5) / blobs
        y = top + 0.07 + (low - top - 0.09) * t
        # Widest a little below the middle.
        full = wide * np.sin(np.pi * np.clip(t * 0.86 + 0.12, 0, 1)) ** shape
        side = rng.uniform(-1, 1)
        r = rng.uniform(0.055, 0.1) * (0.6 + wide)
        x = 0.5 + side * max(full - r * 0.8, 0)
        crown.append((x * N, y * N, r * N * 1.15))
    split = np.array([axis, N * (low + 0.02)])
    p.line((axis, base), split, (trunk * 1.35, trunk), bark)
    p.line(split, (axis + rng.uniform(-8, 8), N * (top + (low - top) * 0.3)), (trunk, trunk * 0.25), bark)
    for x, y, r in crown:
        start = (axis, min(y + abs(x - axis) * 0.8 + 14, N * (low + 0.03)))
        p.line(start, (x, y), (trunk * 0.4, 1.2), bark)
    crown.sort(key=lambda b: b[2] + rng.uniform(-9, 9) - b[1] * 0.02)
    for depth, (x, y, r) in enumerate(crown):
        tint = colours[rng.integers(len(colours))] * rng.uniform(0.9, 1.1)
        count = int(r * r * 0.42 * (1 - thin))
        for i in range(count):
            a, d = rng.uniform(0, 6.283), np.sqrt(rng.uniform(0, 1))
            d *= 1 + 0.12 * np.sin(a * 5 + depth)
            q = np.array([np.cos(a), np.sin(a) * 0.8]) * d
            lit = 0.62 + 0.42 * (q @ SUN) + 0.25 * i / count
            whole = 0.8 + 0.3 * ((x - axis) / N * -0.7 + (0.4 - y / N))
            c = (tint * 0.5 + colours[rng.integers(len(colours))] * 0.5) * lit * whole * rng.uniform(0.75, 1.25)
            p.dab(x + q[0] * r, y + q[1] * r, leaf * rng.uniform(0.6, 1.1), rng.uniform(0, 6.3), c)
    t = trunk / N / 0.28 / 2 * 0.9
    return p.done(), [round(low * 0.9, 3), 0.5 - t, 0.985, 0.5 + t]


def conifer(seed, colours, bark, trunk=9, low=0.93, wide=0.25, top=0.015, rows=62, gaps=0.15, power=0.85, droop=0.3):
    p = Plant(seed)
    rng = p.rng
    base, axis = N * 0.985, N / 2
    colours = np.array(colours, float)
    p.line((axis, base), (axis, N * (top + 0.03)), (trunk * 1.25, 1.5), bark)
    for layer in range(2):
        for i in range(rows):
            t = (i + rng.uniform(0, 0.9)) / rows
            y = N * (top + (low - top) * t)
            for side in (-1, 1):
                if rng.random() < gaps * (0.4 + t):
                    continue
                long = N * wide * (t**power) * rng.uniform(0.72, 1.05) * (1 if layer else 0.8) + 4
                if layer:
                    long *= rng.uniform(0.35, 1.0)
                drop = droop * rng.uniform(0.5, 1.2)
                tint = colours[rng.integers(len(colours))] * rng.uniform(0.8, 1.15) * (0.55 if layer == 0 else 1.0)
                n = int(long * 1.5) + 6
                for j in range(n):
                    u = rng.uniform(0, 1)
                    x = axis + side * long * u
                    z = y + long * drop * u * (1.2 - 0.5 * u)
                    thick = 3 + long * 0.075 * (1 - u)
                    v = rng.uniform(-0.6, 1)
                    lit = (0.98 - 0.3 * v) * (1.04 if side < 0 else 0.84) * (0.72 + 0.35 * u)
                    p.dab(x, z + v * thick, rng.uniform(3, 6), np.pi / 2 + side * rng.uniform(-0.2, 1.1), tint * lit * rng.uniform(0.75, 1.2), 0.24)
    t = trunk / N / 0.28 / 2 * 0.9
    return p.done(), [0.35, 0.5 - t, 0.985, 0.5 + t]


def bare(seed, bark, trunk=10, long=0.27, depth=7, spread=0.5, low=0.0, stems=1, leaves=None):
    p = Plant(seed)
    rng = p.rng
    tips = []

    def grow(at, angle, long, wide, depth):
        middle = at + long * 0.5 * np.array([np.cos(angle), np.sin(angle)])
        bend = angle + rng.uniform(-0.18, 0.18)
        end = middle + long * 0.5 * np.array([np.cos(bend), np.sin(bend)])
        p.line(at, middle, (wide, wide * 0.86), bark)
        p.line(middle, end, (wide * 0.86, wide * 0.72), bark)
        if depth == 0 or not (8 < end[0] < N - 8 and end[1] > 8):
            tips.append(end)
            return
        for i in range(3 if rng.random() < 0.5 else 2):
            a = bend + rng.uniform(0.18, 1.0) * spread * (1.7 if i == 0 else -1.7 if i == 1 else rng.uniform(-1, 1))
            a = a + (-np.pi / 2 - a) * 0.12
            s = at + (end - at) * (1.0 if i < 2 else rng.uniform(0.5, 0.9))
            grow(s, a, long * rng.uniform(0.62, 0.86), max(wide * rng.uniform(0.5, 0.7), 0.9), depth - 1)

    base = np.array([N / 2, N * 0.985])
    for i in range(stems):
        lean = (i - (stems - 1) / 2) * 0.35
        grow(base + [(i - (stems - 1) / 2) * 7, 0], -np.pi / 2 + lean, N * long * rng.uniform(0.85, 1), trunk, depth)
    if leaves:
        cs = np.array(leaves, float)
        for q in tips:
            for _ in range(5):
                x, y = q + rng.normal(0, 7, 2)
                p.dab(x, y, rng.uniform(3, 5.5), rng.uniform(0, 6.3), cs[rng.integers(len(cs))] * rng.uniform(0.6, 1.2))
    t = trunk / N / 0.28 / 2 * 0.9
    return p.done(), [0.5 + low, 0.5 - t, 0.985, 0.5 + t]


def post():
    """What is only built by the game: its picture says no more than how high it is."""
    p = Plant(1)
    p.line((N / 2, N * 0.985), (N / 2, 4), (12, 10), [92, 78, 64])
    return p.done(), [0.35, 0.49, 0.985, 0.51]


# Heights in feet, smallest and largest.
GREEN = [[78, 104, 48], [92, 116, 54], [70, 94, 46], [106, 122, 58]]
BARK = [92, 78, 64]
GREY = [112, 104, 96]
ALL = {
    # Michigan
    "Maple_Sugar": ((38, 64), lambda: broadleaf(31, [[204, 112, 34], [212, 136, 44], [186, 88, 32], [220, 158, 60]], BARK, 13, 0.66, 0.38, blobs=44)),
    "Maple_Red": ((32, 54), lambda: broadleaf(32, [[172, 50, 32], [188, 72, 36], [148, 40, 32], [200, 96, 42]], GREY, 11, 0.68, 0.31, blobs=38)),
    "Birch": ((34, 56), lambda: broadleaf(33, [[214, 172, 60], [198, 154, 50], [226, 188, 80], [176, 146, 58]], [206, 198, 184], 8, 0.62, 0.23, blobs=32, leaf=4.5, thin=0.25, shape=0.7)),
    "Oak_Red": ((38, 62), lambda: broadleaf(34, [[146, 78, 40], [128, 62, 36], [166, 100, 50], [112, 72, 42]], BARK, 14, 0.65, 0.41, blobs=42)),
    "Pine_White": ((44, 80), lambda: conifer(35, [[74, 98, 66], [86, 110, 72], [64, 88, 60]], [98, 84, 74], 10, 0.84, 0.27, rows=44, power=0.6, droop=0.02, gaps=0.22)),
    "Sumac_Bush": ((4, 9), lambda: broadleaf(36, [[176, 52, 32], [196, 84, 38], [158, 42, 34]], BARK, 5, 0.92, 0.40, top=0.25, blobs=30, leaf=7, thin=0.2)),
    "Maple_Young": ((9, 20), lambda: broadleaf(37, [[210, 130, 44], [196, 96, 38], [218, 160, 64]], GREY, 7, 0.80, 0.28, blobs=28, leaf=7)),
    # The thick woods of Michigan
    "Maple_Gold": ((24, 40), lambda: broadleaf(61, [[204, 112, 34]], BARK, 12, 0.66, 0.38, blobs=20)),
    "Maple_Scarlet": ((20, 34), lambda: broadleaf(62, [[172, 50, 32]], GREY, 11, 0.68, 0.31, blobs=20)),
    "Oak_Rust": ((24, 40), lambda: broadleaf(63, [[146, 78, 40]], BARK, 14, 0.65, 0.41, blobs=20)),
    "Birch_White": ((20, 35), lambda: broadleaf(64, [[214, 172, 60]], [206, 198, 184], 7, 0.62, 0.23, blobs=20)),
    "Birch_Clump": ((20, 34), lambda: broadleaf(65, [[214, 172, 60]], [206, 198, 184], 17, 0.62, 0.23, blobs=20)),
    "Maple_Pole": ((13, 25), lambda: broadleaf(66, [[204, 112, 34]], GREY, 5, 0.62, 0.23, blobs=20)),
    "Pine_East": ((32, 54), lambda: conifer(67, [[74, 98, 66]], [98, 84, 74], 11, 0.60, 0.2, rows=30)),
    "Pine_Sapling": ((1.8, 11), lambda: post()),
    "Maple_Sapling": ((3, 11), lambda: post()),
    "Log_Fallen": ((9, 24), lambda: post()),
    "Stump_Cut": ((0.9, 1.7), lambda: post()),
    # The longleaf woods of Georgia
    "Pine_Longleaf": ((34, 52), lambda: conifer(71, [[88, 104, 52]], [118, 86, 66], 7, 0.52, 0.15, rows=30, power=0.45, droop=-0.12, gaps=0.2)),
    "Pine_Longleaf_Pole": ((17, 32), lambda: conifer(72, [[88, 104, 52]], [118, 86, 66], 5, 0.60, 0.14, rows=30, power=0.45, droop=-0.12, gaps=0.2)),
    "Pine_Bottlebrush": ((1.6, 9), lambda: post()),
    "Oak_Turkey": ((13, 26), lambda: broadleaf(73, [[146, 78, 40]], BARK, 10, 0.75, 0.40, blobs=20)),
    "Oak_Turkey_Twin": ((13, 24), lambda: broadleaf(74, [[146, 78, 40]], BARK, 12, 0.75, 0.40, blobs=20)),
    "Oak_Scrub": ((3, 8), lambda: post()),
    "Pine_Fallen": ((12, 30), lambda: post()),
    "Branch_Fallen": ((2.2, 6), lambda: post()),
    "Pine_Stump": ((0.8, 1.6), lambda: post()),
    # The swamps of Louisiana
    "Cypress_Bald": ((58, 92), lambda: conifer(81, [[150, 84, 44]], [120, 104, 92], 12, 0.62, 0.17, rows=30, power=0.4, droop=0.0)),
    "Cypress_Pole": ((30, 56), lambda: conifer(82, [[150, 84, 44]], [120, 104, 92], 8, 0.70, 0.15, rows=30, power=0.5, droop=0.0)),
    "Cypress_Young": ((5, 20), lambda: conifer(83, [[150, 84, 44]], [120, 104, 92], 5, 0.90, 0.2, rows=30, droop=0.0)),
    "Tupelo": ((40, 64), lambda: broadleaf(84, [[190, 140, 50]], GREY, 12, 0.60, 0.22, blobs=20)),
    "Tupelo_Young": ((7, 24), lambda: post()),
    "Bay_Young": ((6, 18), lambda: post()),
    "Oak_Live": ((30, 46), lambda: broadleaf(85, [[70, 92, 50]], BARK, 24, 0.80, 0.46, blobs=30)),
    "Palmetto": ((2.6, 5.4), lambda: post()),
    "Cypress_Knees": ((0.9, 3.4), lambda: post()),
    "Log_Mossy": ((9, 26), lambda: post()),
    # The rainforest of the Oregon coast
    "Spruce_Sitka": ((96, 150), lambda: conifer(91, [[62, 84, 62], [54, 74, 58]], [104, 90, 80], 20, 0.72, 0.11, rows=60, power=0.6, droop=0.35, gaps=0.08)),
    "Hemlock_Old": ((70, 112), lambda: conifer(92, [[70, 96, 54], [60, 84, 50]], [94, 80, 68], 14, 0.80, 0.12, rows=66, power=0.7, droop=0.4, gaps=0.04)),
    "Hemlock_Pole": ((24, 58), lambda: conifer(93, [[74, 102, 56]], [94, 80, 68], 8, 0.90, 0.16, rows=70, power=0.85, gaps=0, droop=0.35)),
    "Hemlock_Young": ((5, 18), lambda: conifer(94, [[80, 110, 60]], [94, 80, 68], 7, 0.96, 0.27, rows=60, power=0.92, gaps=0, droop=0.25)),
    "Maple_Bigleaf": ((38, 62), lambda: broadleaf(95, [[96, 120, 44], [170, 140, 44]], [84, 92, 46], 22, 0.78, 0.42, blobs=30)),
    "Maple_Mossy": ((20, 40), lambda: broadleaf(96, [[96, 120, 44], [170, 140, 44]], [84, 92, 46], 12, 0.70, 0.34, blobs=22)),
    "Maple_Vine": ((7, 17), lambda: post()),
    "Log_Nurse": ((26, 60), lambda: post()),
    "Stump_Nurse": ((3.0, 9.0), lambda: post()),
    # The brush country of South Texas
    "Mesquite": ((13, 22), lambda: broadleaf(86, [[150, 140, 60]], BARK, 20, 0.75, 0.46, blobs=26)),
    "Mesquite_Young": ((5, 11), lambda: broadleaf(87, [[150, 140, 60]], BARK, 20, 0.85, 0.46, blobs=22)),
    "Brush_Thorn": ((4, 8.5), lambda: post()),
    "Brush_Guajillo": ((4, 8), lambda: post()),
    "Oak_Motte": ((20, 32), lambda: broadleaf(88, [[70, 84, 50]], BARK, 24, 0.80, 0.46, blobs=30)),
    "Juniper": ((7, 15), lambda: post()),
    "Pear": ((2.6, 5.2), lambda: post()),
    "Mesquite_Fallen": ((6, 14), lambda: post()),
    # Pennsylvania
    "Bare_Oak": ((36, 62), lambda: bare(41, [104, 90, 78], 15, 0.225, 7, 0.55)),
    "Bare_Beech": ((34, 56), lambda: bare(42, [134, 126, 118], 10, 0.235, 7, 0.40)),
    "Bare_Birch": ((30, 50), lambda: bare(43, [176, 168, 158], 7, 0.25, 6, 0.34)),
    "Bare_Pole": ((14, 32), lambda: bare(48, [122, 114, 106], 4, 0.25, 6, 0.26)),
    "Bush_Brown": ((2.2, 5.5), lambda: bare(58, [116, 94, 76], 4, 0.22, 5, 0.55, stems=4)),
    "Branch_Oak": ((2.5, 8), lambda: post()),
    "Beech_Young": ((2.5, 11), lambda: post()),
    "Beech_Holding": ((8, 17), lambda: post()),
    "Oak_Holding": ((12, 26), lambda: broadleaf(49, [[134, 88, 54]], BARK, 10, 0.70, 0.34, blobs=20)),
    "Oak_Rusty": ((26, 44), lambda: broadleaf(44, [[134, 88, 54], [116, 72, 46], [150, 104, 66]], [104, 90, 78], 12, 0.72, 0.36, blobs=32, thin=0.45)),
    "Spruce_Hemlock": ((14, 72), lambda: conifer(45, [[62, 82, 60], [74, 94, 68], [54, 72, 56]], [88, 74, 64], 9, 0.88, 0.19, rows=76, power=0.7, gaps=0, droop=0.32)),
    "Spruce_Young": ((6, 18), lambda: conifer(46, [[74, 96, 70], [86, 108, 78]], [88, 74, 64], 7, 0.96, 0.29, rows=60, power=0.92, gaps=0, droop=0.25)),
    "Bare_Bush": ((4, 9), lambda: bare(47, [116, 94, 76], 4, 0.22, 5, 0.55, stems=4)),
    # Washington
    "Fir_Old": ((78, 124), lambda: conifer(56, [[60, 82, 58], [52, 72, 54]], [94, 76, 64], 16, 0.70, 0.09, rows=60, power=0.6, droop=0.3, gaps=0.08)),
    "Cedar_Old": ((62, 102), lambda: conifer(57, [[78, 98, 58], [66, 86, 54]], [124, 88, 68], 22, 0.74, 0.12, rows=60, power=0.7, droop=0.5, gaps=0.05)),
    "Log_Giant": ((18, 44), lambda: post()),
    "Stump_Giant": ((1.6, 3.4), lambda: post()),
    "Fir_Douglas": ((18, 100), lambda: conifer(51, [[60, 82, 58], [70, 94, 64], [52, 72, 54]], [94, 76, 64], 9, 0.90, 0.15, rows=80, power=0.92, droop=0.3, gaps=0)),
    "Cedar_Red": ((18, 84), lambda: conifer(52, [[78, 98, 58], [90, 110, 64], [66, 86, 54]], [124, 88, 68], 12, 0.92, 0.16, rows=76, power=0.92, gaps=0, droop=0.5)),
    "Spruce_Blue": ((12, 56), lambda: conifer(53, [[76, 98, 84], [88, 110, 94], [64, 84, 74]], [90, 76, 68], 8, 0.95, 0.19, rows=70, power=0.95, gaps=0, droop=0.22)),
    "Bare_Alder": ((26, 44), lambda: bare(54, [142, 136, 130], 7, 0.245, 6, 0.42, stems=2)),
    "Fir_Young": ((7, 20), lambda: conifer(55, [[70, 94, 64], [82, 106, 72]], [94, 76, 64], 7, 0.96, 0.26, rows=60, power=0.92, gaps=0, droop=0.2)),
}


def grown():
    """How the game builds each one: see `Grown` in pack.rs."""
    lin = lambda c: [round((v / 255) ** 2.2, 4) for v in c]
    oak, brown, grey, red = [98, 86, 76], [92, 74, 60], [132, 124, 116], [128, 88, 66]
    spruce = lambda **k: dict(form="spruce", cards="spruce", snowy="spruce_snow", bark=lin(brown), **k)
    leafy = lambda sheet, tint, bark=oak, **k: dict(form="leafy", cards=sheet, tint=tint, bark=lin(bark), **k)
    bare = lambda bark, cards="twigs", **k: dict(form="bare", cards=cards, bark=lin(bark), **k)
    birch = [222, 216, 206]
    needles = lambda sheet, wood, **k: dict(dict(form="rings", cards=sheet, snowy=f"{sheet}_snow", wood=["bark_mi", wood], long=5.2, hang=0.8), **k)
    open_ = lambda sheet, wood, **k: dict(dict(form="open", cards=sheet, wood=["bark_mi", wood], long=6.2, droop=0.12), **k)
    turkey = lambda **k: dict(open_("oak_turkey", 2, spread=1.7, **k), wood=["bark_ga", 2])
    long_ = lambda **k: dict(dict(form="tall", cards="pine_long", wood=["bark_ga", 0], long=5.6), **k)
    all = {
        "Maple_Sugar": leafy("maple", [0.84, 0.50, 0.20]),
        "Maple_Red": leafy("maple", [0.64, 0.25, 0.17], grey),
        "Birch": leafy("oval", [0.88, 0.72, 0.32], birch, birch=True, full=0.8),
        "Oak_Red": leafy("oak", [0.56, 0.35, 0.21]),
        "Pine_White": dict(form="pine", cards="pine", bark=lin(oak)),
        "Sumac_Bush": leafy("oval", [0.68, 0.26, 0.17]),
        "Maple_Young": leafy("maple", [0.88, 0.60, 0.25], grey),
        "Maple_Gold": open_("maple_gold", 1, girth=0.72, clear=0.22, wide=0.29),
        "Maple_Scarlet": open_("maple_red", 1, girth=0.58, clear=0.18, wide=0.30),
        "Oak_Rust": open_("oak_rust", 2, girth=0.80, clear=0.22, wide=0.32),
        "Birch_White": open_("birch_gold", 0, birch=True, girth=0.42, clear=0.26, wide=0.22, droop=0.35, lean=0.16, long=7.4),
        "Birch_Clump": open_("birch_gold", 0, birch=True, girth=0.42, clear=0.28, wide=0.24, droop=0.35, stems=3, lean=0.20, long=7.4),
        "Maple_Pole": open_("maple_gold", 1, girth=0.24, clear=0.24, wide=0.22, lean=0.05),
        "Maple_Sapling": open_("maple_gold", 1, girth=0.085, clear=0.14, wide=0.32, lean=0.08, long=4.4, soft=True),
        "Pine_East": dict(form="rings", cards="pine_white", wood=["bark_mi", 3], girth=0.85, clear=0.24, wide=0.20, long=5.2),
        "Pine_Sapling": dict(form="rings", cards="pine_white", wood=["bark_mi", 3], girth=0.11, clear=0.03, wide=0.34, long=5.2, soft=True),
        "Log_Fallen": dict(form="log", cards="pine_white", wood=["bark_mi", 2], girth=0.62, soft=True),
        "Stump_Cut": dict(form="stump", cards="pine_white", wood=["bark_mi", 2], girth=0.80, soft=True),
        "Pine_Longleaf": long_(girth=0.80, clear=0.52, wide=0.225, lean=0.03),
        "Pine_Longleaf_Pole": long_(wood=["bark_ga", 1], girth=0.42, clear=0.44, wide=0.22, lean=0.05, long=5.2),
        "Pine_Bottlebrush": dict(form="tall", cards="pine_bottle", wood=["bark_ga", 0], girth=0.10, clear=0.05, wide=0.20, long=2.6, lean=0.06, soft=True),
        "Oak_Turkey": turkey(girth=0.50, clear=0.20, wide=0.38, lean=0.08, droop=0.05),
        "Oak_Turkey_Twin": turkey(girth=0.44, clear=0.22, wide=0.38, stems=2, lean=0.20, droop=0.05),
        "Oak_Scrub": turkey(girth=0.09, clear=0.12, wide=0.34, lean=0.10, long=4.2, soft=True),
        "Pine_Fallen": dict(form="log", cards="pine_long", wood=["bark_ga", 3], girth=0.68, soft=True),
        "Branch_Fallen": dict(form="log", cards="pine_long", wood=["bark_ga", 3], girth=0.15, soft=True),
        "Pine_Stump": dict(form="stump", cards="pine_long", wood=["bark_ga", 3], girth=0.62, soft=True),
        "Cypress_Bald": dict(form="cypress", cards="cypress_rust", wood=["bark_la", 0], girth=1.75, flare=1.9, clear=0.20, wide=0.27, lean=0.03, long=7.0, droop=0.16, drape=["moss_hanging", 3.0], wet=[-3.4, 1.4]),
        "Cypress_Pole": dict(form="cypress", cards="cypress_rust", wood=["bark_la", 1], girth=0.66, flare=1.9, clear=0.22, wide=0.24, lean=0.05, long=5.8, droop=0.16, drape=["moss_hanging", 1.6], wet=[-2.6, 2.4]),
        "Cypress_Young": dict(form="cypress", cards="cypress_rust", wood=["bark_la", 1], girth=0.16, flare=0.8, clear=0.10, wide=0.25, lean=0.06, long=3.8, droop=0.10, drape=["moss_hanging", 0.0], wet=[-1.0, 3.0], soft=True),
        "Tupelo": dict(open_("tupelo_gold", 1, girth=0.95, flare=1.6, clear=0.30, wide=0.26, lean=0.06, long=5.4, droop=0.10), wood=["bark_la", 2], wet=[-2.6, 2.2]),
        "Tupelo_Young": dict(open_("tupelo_gold", 1, girth=0.10, clear=0.12, wide=0.34, lean=0.10, long=4.0, soft=True), wood=["bark_la", 2], wet=[0.3, 99]),
        "Bay_Young": dict(open_("oak_live", 1, girth=0.09, clear=0.08, wide=0.36, lean=0.10, long=3.8, soft=True), wood=["bark_la", 2], wet=[0.5, 99]),
        "Oak_Live": dict(form="sprawl", cards="oak_live", wood=["bark_la", 2], girth=1.9, flare=0.55, clear=0.17, wide=0.47, long=4.7, drape=["moss_hanging", 1.0], wet=[1.0, 99]),
        "Palmetto": dict(form="palm", cards="palm_leaf", soft=True, wet=[0.5, 99]),
        "Cypress_Knees": dict(form="knees", cards="cypress_rust", wood=["bark_la", 0], girth=0.42, soft=True, wet=[-1.5, 0.9]),
        "Log_Mossy": dict(form="log", cards="cypress_rust", wood=["bark_la", 2], girth=0.72, soft=True, wet=[-1.2, 99]),
        "Mesquite": dict(form="thorn", cards="mesquite", wood=["bark_tx", 0], girth=0.46, stems=3, clear=0.20, wide=0.56, long=3.1, droop=0.30),
        "Mesquite_Young": dict(form="thorn", cards="mesquite", wood=["bark_tx", 1], girth=0.15, stems=5, clear=0.12, wide=0.52, long=3.0, droop=0.24, soft=True),
        "Brush_Thorn": dict(form="thorn", cards="scrub", wood=["bark_tx", 3], girth=0.09, stems=7, clear=0.05, wide=0.60, long=2.9, droop=0.02, soft=True),
        "Brush_Guajillo": dict(form="thorn", cards="mesquite", wood=["bark_tx", 1], girth=0.08, stems=8, clear=0.05, wide=0.62, long=2.4, droop=0.05, tint=[0.80, 0.95, 0.80], soft=True),
        "Spruce_Sitka": dict(form="rings", cards="sitka", wood=["bark_or", 0], girth=3.6, flare=0.55, clear=0.28, wide=0.115, long=11.0, hang=0.9, drape=["moss_or", 0.30]),
        "Hemlock_Old": dict(form="rings", cards="western", wood=["bark_or", 1], girth=2.1, flare=0.45, clear=0.26, wide=0.13, long=9.6, hang=1.0, drape=["moss_or", 0.30]),
        "Hemlock_Pole": dict(form="rings", cards="western", wood=["bark_or", 1], girth=0.62, clear=0.12, wide=0.17, long=7.4, hang=0.9),
        "Hemlock_Young": dict(form="rings", cards="western", wood=["bark_or", 1], girth=0.14, clear=0.04, wide=0.27, long=5.2, hang=0.7, soft=True),
        "Maple_Bigleaf": dict(form="sprawl", cards="maple_or", wood=["bark_or", 3], girth=1.7, flare=0.5, clear=0.20, wide=0.42, long=7.4, drape=["moss_or", 0.75], droop=0.1),
        "Maple_Mossy": dict(open_("maple_or", 1, girth=0.50, clear=0.26, wide=0.34, stems=2, lean=0.30, long=6.4), wood=["bark_or", 3]),
        "Maple_Vine": dict(open_("vine_or", 1, girth=0.13, clear=0.12, wide=0.42, stems=4, lean=0.42, long=4.2, soft=True), wood=["bark_or", 3]),
        "Log_Nurse": dict(form="log", cards="western", wood=["bark_or", 0], girth=2.3, stems=2, drape=["moss_or", 1.0]),
        "Stump_Nurse": dict(form="stump", cards="western", wood=["bark_or", 0], girth=2.7),
        "Oak_Motte": dict(form="sprawl", cards="oak_tx", wood=["bark_tx", 2], girth=1.15, flare=0.40, clear=0.15, wide=0.50, long=4.6, full=1.6, droop=0.1),
        "Juniper": dict(form="thorn", cards="juniper", wood=["bark_tx", 1], girth=0.22, stems=5, clear=0.04, wide=0.40, long=3.3, droop=0.0),
        "Pear": dict(form="pear", cards="pear_pads", soft=True),
        "Mesquite_Fallen": dict(form="log", cards="mesquite", wood=["bark_tx", 3], girth=0.34, soft=True),
        "Bare_Oak": bare(oak, cards="twigs_pa", wood=["bark_mi", 2], girth=0.62),
        "Bare_Beech": bare(grey, cards="twigs_pa", spread=0.85, wood=["bark_mi", 1], girth=0.52),
        "Bare_Birch": bare(birch, cards="twigs_pa", birch=True, spread=0.5, wood=["bark_mi", 0], girth=0.34),
        "Bare_Pole": bare(grey, cards="twigs_pa", spread=0.6, wood=["bark_mi", 1], girth=0.15),
        "Bush_Brown": dict(form="shrub", cards="low_pa_more"),
        "Branch_Oak": dict(form="log", cards="twigs_pa", wood=["bark_mi", 2], girth=0.16, soft=True),
        "Beech_Young": open_("beech_tan", 1, girth=0.10, clear=0.12, wide=0.36, lean=0.08, long=4.2, droop=0.04, soft=True),
        "Beech_Holding": open_("beech_tan", 1, girth=0.32, clear=0.10, wide=0.40, lean=0.07, long=5.6, droop=0.05),
        "Oak_Holding": open_("oak_rust", 2, girth=0.40, clear=0.20, wide=0.27, lean=0.05),
        "Oak_Rusty": leafy("oak", [0.52, 0.42, 0.35], full=0.3),
        "Spruce_Hemlock": needles("hemlock", 2, girth=0.85, clear=0.13, wide=0.18, lean=0.03, long=5.6),
        "Spruce_Young": needles("hemlock", 2, girth=0.16, clear=0.05, wide=0.29, long=4.2, hang=0.6),
        "Bare_Bush": dict(form="shrub", cards="twigs", snowy="twigs_frost"),
        "Fir_Old": needles("fir", 2, girth=2.6, clear=0.26, wide=0.085, long=8.5),
        "Cedar_Old": needles("cedar", 1, girth=3.2, clear=0.22, wide=0.11, long=8.5, hang=1.0),
        "Log_Giant": dict(form="log", cards="pine_white", wood=["bark_mi", 3], girth=1.5, soft=False),
        "Stump_Giant": dict(form="stump", cards="pine_white", wood=["bark_mi", 2], girth=2.3, soft=False),
        "Fir_Douglas": needles("fir", 2, girth=1.0, clear=0.11, wide=0.145, long=7.0),
        "Cedar_Red": needles("cedar", 1, girth=1.1, clear=0.10, wide=0.155, long=7.0, hang=1.0),
        "Spruce_Blue": needles("fir", 2, girth=0.6, clear=0.06, wide=0.18, long=6.0),
        "Bare_Alder": bare(grey, cards="twigs_alder", stems=2, spread=0.7, wood=["bark_mi", 1], girth=0.36),
        "Fir_Young": needles("fir", 2, girth=0.20, clear=0.04, wide=0.25, long=4.6, hang=0.6),
    }
    # Next to the hunter and the deer, 4 units of the world are a foot, not 8. Where leaves have their
    # real size, trees do too.
    feet = lambda n, g: round(sum(ALL[n][0]) / 2 * (2 if "wood" in g and g["form"] not in ("bare", "spruce") else 2 if g["form"] in ("palm", "pear") else 1), 2)
    return {f"Plant-{n}--5-0": dict(g, feet=feet(n, g)) for n, g in all.items()}


def make(folder):
    names, sizes = {}, {}
    for name, (size, f) in ALL.items():
        p, outline = f()
        Image.fromarray(p).save(folder / f"plants/{name}.png", optimize=True)
        # The game's size is for 128 pixels of a picture, and these have 512. Few of them fill it.
        rows = np.nonzero((p[..., 3] > 128).any(1))[0]
        tall = (0.985 * N - rows[0]) / N
        names[f"Plant-{name}--5-0"] = {"file": f"plants/{name}.png", "size": [round(s / 4 / tall, 3) for s in size], "outline": [round(float(v), 4) for v in outline]}
    return names
