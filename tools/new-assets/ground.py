"""Ground pictures: 512 pixels for 32 feet, and they repeat without a seam.

The alpha says how much grass the game grows there: 255 is a meadow, 20 is nearly none."""

import numpy as np
from PIL import Image, ImageDraw

N = 512


def noise(rng, scale, n=N, power=1.0):
    """Smooth noise from 0 to 1 that wraps around; `scale` is the size of its blobs in pixels."""
    f = np.hypot(*np.meshgrid(np.fft.fftfreq(n), np.fft.fftfreq(n)))
    a = np.fft.ifft2(np.fft.fft2(rng.standard_normal((n, n))) * np.exp(-((f * scale) ** 2) * 2.2)).real
    a = (a - a.mean()) / (a.std() + 1e-9)
    return np.clip(0.5 + a * 0.2 * power, 0, 1)


def fractal(rng, scale, n=N):
    return sum(noise(rng, scale / 2**k, n) * 0.5**k for k in range(5)) / 1.9375


def mix(a, b, t):
    t = np.asarray(t)[..., None]
    return np.asarray(a, float) * (1 - t) + np.asarray(b, float) * t


class Canvas:
    """Draws small stamps, wrapped around the edges."""

    def __init__(self, base):
        self.p = np.array(base, float)

    def stamp(self, rgba, x, y):
        h, w = rgba.shape[:2]
        ys, xs = np.arange(y, y + h) % N, np.arange(x, x + w) % N
        i = np.ix_(ys, xs)
        a = rgba[..., 3:4]
        self.p[i] = self.p[i] * (1 - a) + rgba[..., :3] * a

    def shade(self, a, x, y):
        h, w = a.shape
        i = np.ix_(np.arange(y, y + h) % N, np.arange(x, x + w) % N)
        self.p[i] *= 1 - a[..., None]


def leaf_shape(kind, size, angle, curl):
    """Coverage, and light on it, of a leaf lying on the ground."""
    k = 4
    s = int(size * 1.5) + 4
    y, x = (np.mgrid[0 : s * k, 0 : s * k] + 0.5) / k - s / 2
    c, si = np.cos(angle), np.sin(angle)
    u, v = (x * c + y * si) / size, (y * c - x * si) / size
    if kind == "maple":
        r, a = np.hypot(u + 0.1, v), np.arctan2(v, u + 0.1)
        edge = (0.2 + 0.34 * np.abs(np.cos(a * 2.5)) ** 1.3 + 0.03 * np.cos(a * 15)) * (1 - 0.25 * np.abs(a) / 3.14)
        d, vein = edge - r, np.abs(np.sin(a * 2.5)) * r
    elif kind == "oak":
        t = np.clip(u + 0.5, 0, 1)
        edge = 0.24 * np.sin(np.pi * t**0.7) * (1 + 0.33 * np.cos(t * 26))
        d, vein = np.where(np.abs(u) < 0.5, edge - np.abs(v), -1), np.abs(v)
    else:
        t = np.clip(u + 0.5, 0, 1)
        d, vein = np.where(np.abs(u) < 0.5, 0.21 * np.sin(np.pi * t**0.8) - np.abs(v), -1), np.abs(v)
    stem = (np.abs(v) < 0.02) & (u < -0.3) & (u > -0.72)
    cover = ((d > 0) | stem).astype(float)
    light = 1 + curl * np.sin(v * 7 + u * 3) + np.where(vein < 0.022, -0.16, 0)
    small = lambda a: a.reshape(s, k, s, k).mean((1, 3))
    c = small(cover)
    return c, small(light * cover) / np.maximum(c, 1e-6)


def leaves(cv, rng, count, kinds, colours, size=(9, 15), dark=0.45):
    """Leaves from the bottom of the pile up: the lower ones are darker."""
    shapes = []
    for _ in range(170):
        kind = kinds[rng.integers(len(kinds))]
        s = rng.uniform(*size)
        cover, light = leaf_shape(kind, s, rng.uniform(0, 6.3), rng.uniform(0.05, 0.25))
        shadow = np.array(Image.fromarray((cover * 255).astype("u1")).resize(cover.shape[::-1])) / 255
        shapes.append((cover, light, shadow * 0.4))
    colours = np.array(colours, float)
    for i in range(count):
        cover, light, shadow = shapes[rng.integers(len(shapes))]
        x, y = rng.integers(0, N, 2)
        cv.shade(shadow, x + 1, y + 2)
        t = i / count
        c = colours[rng.integers(len(colours))] * rng.uniform(0.75, 1.2) * (dark + (1 - dark) * t)
        cv.stamp(np.dstack([light[..., None] * c, cover * 0.96]), x, y)


def strokes(cv, rng, count, colours, long, wide=1.0, dark=0.45, lean=None):
    """Blades of grass or needles."""
    colours = np.array(colours, float)
    k, tile = 3, 48
    shapes = []
    for _ in range(260):
        s = rng.uniform(*long)
        a = rng.uniform(0, 6.3) if lean is None else rng.normal(lean, 0.6)
        img = Image.new("L", (tile * k, tile * k))
        p0 = np.array([tile / 2, tile / 2]) - s / 2 * np.array([np.cos(a), np.sin(a)])
        bend = rng.uniform(-0.6, 0.6)
        pts = []
        for j in range(7):
            pts.append(tuple(p0 * k))
            p0 = p0 + s / 6 * np.array([np.cos(a + bend * j / 6), np.sin(a + bend * j / 6)])
        ImageDraw.Draw(img).line(pts, fill=255, width=max(1, round(wide * k * rng.uniform(0.7, 1.3))))
        shapes.append(np.array(img.resize((tile, tile), Image.BOX)) / 255)
    for i in range(count):
        m = shapes[rng.integers(len(shapes))]
        x, y = rng.integers(0, N, 2)
        cv.shade(m * 0.3, x + 1, y + 1)
        c = colours[rng.integers(len(colours))] * rng.uniform(0.75, 1.25) * (dark + (1 - dark) * i / count)
        cv.stamp(np.dstack([np.broadcast_to(c, m.shape + (3,)), m]), x, y)


def stones(cv, rng, count, colour, size):
    for _ in range(count):
        s = rng.uniform(*size) if rng.random() < 0.3 else size[0]
        n = int(s * 2) + 4
        y, x = np.mgrid[0:n, 0:n] - n / 2 + 0.5
        a = np.arctan2(y, x)
        p = rng.uniform(0, 6.3, 3)
        edge = s * 0.5 * (1 + 0.13 * np.cos(a * 2 + p[0]) + 0.08 * np.cos(a * 3 + p[1]) + 0.05 * np.cos(a * 5 + p[2]))
        d = np.clip(edge - np.hypot(x, y) + 0.5, 0, 1)
        light = 1.0 - 0.45 * (x + y) / s / 1.4
        px, py = rng.integers(0, N, 2)
        cv.shade(d * 0.45, px + 1, py + 2)
        cv.stamp(np.dstack([light[..., None] * np.array(colour) * rng.uniform(0.7, 1.2), d]), px, py)


def leafy(seed, colours, kinds, grass, soil, count=5200):
    rng = np.random.default_rng(seed)
    cv = Canvas(mix(np.array(soil) * 0.6, soil, fractal(rng, 90)))
    strokes(cv, rng, 1500, grass, (8, 20), 1.1)
    leaves(cv, rng, count, kinds, colours)
    strokes(cv, rng, 900, grass, (8, 22), 1.0, 0.8)
    strokes(cv, rng, 90, [[70, 56, 42], [90, 74, 58]], (20, 40), 2.0, 0.8)
    return cv.p * (0.86 + 0.28 * fractal(rng, 150)[..., None]), 150


def meadow(seed, colours, soil, alpha=255, count=15000):
    rng = np.random.default_rng(seed)
    cv = Canvas(mix(np.array(soil) * 0.6, soil, fractal(rng, 60)))
    strokes(cv, rng, count, colours, (12, 30), 1.2, 0.4)
    return cv.p * (0.82 + 0.36 * fractal(rng, 120)[..., None]), alpha


def track(seed, soil, alpha=8):
    rng = np.random.default_rng(seed)
    soil = np.array(soil, float)
    cv = Canvas(mix(soil * 0.75, soil * 1.12, fractal(rng, 70)))
    cv.p *= 0.9 + 0.2 * noise(rng, 2.5)[..., None]
    stones(cv, rng, 1500, soil * 1.12, (2.5, 9))
    strokes(cv, rng, 350, [[104, 92, 54], [120, 104, 62]], (6, 16), 1.0, 0.8)
    leaves(cv, rng, 120, ["oval", "oak"], [[122, 82, 44], [98, 66, 38]])
    return cv.p, alpha


def snow(seed, through=0.0, trodden=False):
    rng = np.random.default_rng(seed)
    h = fractal(rng, 110) + 0.07 * noise(rng, 9) + 0.012 * noise(rng, 3)
    if trodden:
        for _ in range(420):
            x, y = rng.integers(0, N, 2)
            r = rng.uniform(5, 11)
            yy, xx = np.mgrid[-16:16, -16:16]
            i = np.ix_((yy[:, 0] + y) % N, (xx[0] + x) % N)
            h[i] -= 0.05 * np.exp(-((xx**2 + yy**2) / r**2) * 2)
    slope = (np.roll(h, 1, 0) - np.roll(h, -1, 0)) + (np.roll(h, 1, 1) - np.roll(h, -1, 1))
    light = np.clip(0.5 + slope * 6, 0, 1)
    p = mix([184, 194, 210], [226, 227, 228], light)
    if through:
        cv = Canvas(p)
        strokes(cv, rng, int(2600 * through), [[128, 104, 66], [104, 84, 56], [146, 122, 82]], (8, 24), 1.0, 0.9)
        leaves(cv, rng, int(420 * through), ["oak", "oval"], [[116, 78, 46], [96, 66, 42]])
        drift = np.clip((fractal(rng, 80) - 0.42) * 7, 0, 1)
        p = mix(cv.p, p, drift)
    if trodden:
        p = mix(p, p * [0.86, 0.84, 0.82], np.clip((fractal(rng, 60) - 0.45) * 4, 0, 1))
    return p, 255


def litter(seed, mix, count, soil, needles_, straw, alpha, **more):
    import sheets

    tones = {"cherry": (0, (0.80, 0.80, 0.7)), "birch": (1, (0.78, 0.78, 0.9)), "maple_gold": (3, (0.80, 0.80, 0.9)), "maple_red": (2, (0.80, 0.95, 0.72)), "oak": (4, (0.88, 0.86, 0.84))}
    return sheets.litter(seed, [(*tones[n], share) for n, share in mix], count, soil, needles_, straw, **more), alpha


def under_snow(seed):
    import sheets

    return sheets.litter(seed, [(i, (1, 1, 1), 1) for i in range(6)], 1700, (0.20, 0.145, 0.105), 700, 1500, kinds="loose_pa", dull=0.10, bright=1.12, twigs=30, heights=True)


def needle_floor(seed, mix, count, soil, needles_, straw, alpha, **more):
    """As `litter`, with needles as long as those of the longleaf pine, its cones and leaves of turkey oaks."""
    import sheets

    tones = {"needles": (0, (0.92, 1.0, 0.98)), "cone": (1, (1.0, 0.95, 0.9)), "red": (2, (0.95, 1.1, 0.9)), "brown": (3, (0.95, 0.98, 0.92))}
    return sheets.litter(seed, [(*tones[n], share) for n, share in mix], count, soil, needles_, straw, kinds="loose_ga", long=(0.6, 1.1), **more), alpha


def swamp_floor(seed, mix, count, soil, needles_, straw, alpha, **more):
    """As `litter`, with leaves of live oaks and bays, and the rusty needles of cypresses."""
    import sheets

    tones = {"leaf": (0, (0.86, 0.84, 0.86)), "tan": (0, (1.15, 1.15, 1.15)), "dark": (1, (0.70, 0.72, 0.8)), "needles": (2, (0.95, 0.90, 0.85)), "heap": (3, (0.8, 0.8, 0.8))}
    return sheets.litter(seed, [(*tones[n], share) for n, share in mix], count, soil, needles_, straw, kinds="loose_la", long=(0.10, 0.22), **more), alpha


def dry_floor(seed, mix, count, soil, straw, alpha, **more):
    """As `litter`, with the pale stones, pods and dry straw of the brush country."""
    import sheets

    tones = {"stone": (0, (0.95, 0.90, 0.84)), "small": (1, (0.92, 0.86, 0.78)), "flat": (2, (0.86, 0.80, 0.74)), "pod": (3, (0.62, 0.55, 0.45))}
    return sheets.litter(seed, [(*tones[n], share) for n, share in mix], count, soil, 1500, straw, kinds="loose_tx", long=(0.05, 0.15), **more), alpha


def rain_floor(seed, mix, count, soil, moss, needles_, alpha, **more):
    """The wet floor of the rainforest: `moss` of it is a carpet of moss, with sorrel, twigs and maple leaves on it."""
    import sheets

    M = 1024
    rng = np.random.default_rng(seed + 500)
    pile = np.tile(sheets.moss_pile(M // 4, 3), (4, 4, 1))
    other = np.tile(sheets.moss_pile(M // 4, 5)[::-1, ::-1].transpose(1, 0, 2), (4, 4, 1))
    pick = fractal(rng, 60, M)[..., None]
    pile = np.where(pick > np.median(pick), pile, other)
    earth = np.array(soil)[None, None] * (0.55 + 0.9 * fractal(rng, 90, M)[..., None])
    high = fractal(rng, 210, M) + 0.35 * fractal(rng, 40, M)
    line = np.quantile(high, 1 - moss) if moss < 1 else -9
    k = np.clip((high - line) / 0.05 + 0.5, 0, 1)[..., None]
    tones = {"maple": (0, (0.86, 0.80, 0.72)), "brown": (0, (0.52, 0.40, 0.36)), "sorrel": (1, (0.80, 0.92, 0.66)), "twig": (2, (0.75, 0.66, 0.60)), "red": (3, (0.72, 0.66, 0.70))}
    return sheets.litter(seed, [(*tones[n], share) for n, share in mix], count, soil, needles_, 0, kinds="loose_or", long=(0.05, 0.12), below=earth * (1 - k) + pile * k, **more), alpha


ALL = {
    # Oregon: under maples, moss under spruces, glades of sorrel and moss, and a muddy trail with leaves on it
    "MapleMoss": lambda: rain_floor(31, [("maple", 2.0), ("brown", 2.4), ("sorrel", 4), ("twig", 4), ("red", 0.8)], 760, (0.17, 0.115, 0.075), 0.55, 5000, 200, dull=0.10, bright=1.0, twigs=50),
    "MossFloor": lambda: rain_floor(32, [("maple", 0.4), ("brown", 1.2), ("sorrel", 9), ("twig", 3)], 700, (0.16, 0.105, 0.07), 0.80, 4000, 215, dull=0.06, bright=1.0, twigs=45),
    "SorrelGlade": lambda: rain_floor(33, [("sorrel", 20), ("maple", 0.4), ("brown", 0.6)], 1300, (0.15, 0.11, 0.07), 0.95, 600, 250, dull=0.05, bright=1.0, twigs=15),
    "RedMud": lambda: rain_floor(34, [("maple", 3), ("brown", 6), ("twig", 3), ("red", 1)], 170, (0.235, 0.135, 0.085), 0.0, 7000, 8, dull=0.12, bright=0.95, twigs=60),
    # South Texas: sand with straw and stones on it, dry grass, bare ground, and the ruts of a road
    "BrushFloor": lambda: dry_floor(21, [("small", 6), ("flat", 2), ("stone", 0.6), ("pod", 1.5)], 260, (0.60, 0.475, 0.355), 5200, 225, dull=0.12, bright=1.0, twigs=70),
    "GoldFloor": lambda: dry_floor(22, [("small", 3), ("pod", 1)], 60, (0.54, 0.43, 0.30), 15000, 252, dull=0.12, bright=0.95, twigs=40),
    "CrustSoil": lambda: dry_floor(23, [("small", 8), ("flat", 3), ("stone", 1.2), ("pod", 0.6)], 520, (0.65, 0.525, 0.40), 1600, 150, dull=0.12, bright=1.02, twigs=30),
    "SandTrack": lambda: dry_floor(24, [("small", 6), ("flat", 1)], 110, (0.67, 0.535, 0.41), 900, 8, dull=0.12, bright=1.0, twigs=8),
    # Louisiana: dry ridges under live oaks, the rusty floor under cypresses, the bed of the water, and trails
    "OakRidge": lambda: swamp_floor(17, [("leaf", 5), ("tan", 1.5), ("dark", 3), ("needles", 2)], 5200, (0.20, 0.15, 0.11), 2500, 300, 215, dull=0.30, bright=1.15),
    "CypressFloor": lambda: swamp_floor(18, [("needles", 6), ("leaf", 1.2), ("dark", 1), ("heap", 1)], 3000, (0.17, 0.12, 0.085), 9000, 200, 200, dull=0.22, bright=1.15),
    "SwampBed": lambda: swamp_floor(19, [("dark", 4), ("needles", 2)], 900, (0.10, 0.085, 0.06), 3000, 100, 60, dull=0.45, bright=0.75),
    "MudTrail": lambda: swamp_floor(20, [("leaf", 3), ("tan", 1), ("dark", 2), ("needles", 2)], 900, (0.24, 0.185, 0.14), 2500, 200, 8, dull=0.35, bright=1.05),
    # Georgia: the ground of the longleaf woods at its real size
    "NeedleFloor": lambda: needle_floor(12, [("needles", 20), ("cone", 0.5), ("red", 1), ("brown", 2)], 620, (0.37, 0.27, 0.185), 9000, 2600, 215, dull=0.28, bright=1.2),
    "TurkeyFloor": lambda: needle_floor(13, [("needles", 5), ("cone", 0.2), ("red", 3), ("brown", 5)], 1100, (0.36, 0.27, 0.185), 6000, 1800, 190, dull=0.28, bright=1.2),
    "WireField": lambda: needle_floor(14, [("needles", 6), ("brown", 1)], 160, (0.36, 0.28, 0.17), 2500, 8000, 255, dull=0.28),
    "SandTrail": lambda: needle_floor(15, [("needles", 20), ("cone", 0.3), ("brown", 1)], 210, (0.70, 0.62, 0.52), 5200, 500, 8, dull=0.25, twigs=14),
    # The target range
    "RedWoods": lambda: leafy(5, [[168, 84, 34], [176, 112, 40], [140, 56, 30], [184, 134, 52], [118, 72, 40]], ["maple", "maple", "oval"], [[118, 104, 52]], [74, 56, 40]),
    "OakWoods": lambda: leafy(6, [[132, 84, 44], [112, 68, 38], [150, 102, 56], [94, 58, 36], [160, 116, 60]], ["oak"], [[122, 104, 58]], [70, 54, 40]),
    "GoldField": lambda: meadow(7, [[142, 122, 82], [122, 102, 70], [158, 140, 100], [104, 98, 62]], [84, 70, 50]),
    "BrownTrack": lambda: track(8, [116, 94, 70]),
    # Michigan: the litter of leaves at its real size, 10 feet of it in a picture
    "MapleLitter": lambda: litter(5, [("maple_gold", 3), ("maple_red", 3), ("birch", 2), ("cherry", 2), ("oak", 1.5)], 4300, (0.27, 0.20, 0.14), 1200, 260, alpha=215),
    "OakLitter": lambda: litter(6, [("oak", 4), ("maple_red", 0.7), ("maple_gold", 0.8), ("birch", 1)], 2700, (0.31, 0.22, 0.15), 9000, 200, alpha=190),
    "OldField": lambda: litter(7, [("oak", 1), ("birch", 1), ("maple_gold", 1)], 420, (0.34, 0.27, 0.18), 200, 9000, alpha=255),
    "LeafTrail": lambda: litter(8, [("maple_red", 3), ("maple_gold", 2), ("cherry", 2), ("oak", 2), ("birch", 1)], 2700, (0.27, 0.20, 0.145), 1500, 60, alpha=8),
    # Pennsylvania: what lies below the first snow, with how high it lies in place of its alpha
    "UnderSnow": lambda: under_snow(16),
    # Pennsylvania and Washington: snow
    "Snow": lambda: snow(9),
    "ThinSnow": lambda: snow(10, 1.0),
    "SnowTrack": lambda: snow(11, 0.25, True),
}


def make(folder):
    names = {}
    for name, f in ALL.items():
        p, alpha = f()
        rgba = np.dstack([np.clip(p, 0, 255), np.full((N, N), alpha)]).astype("u1")
        Image.fromarray(rgba).save(folder / f"ground/{name}.png", optimize=True)
        names[f"Ground-{name}--5-0"] = {"file": f"ground/{name}.png"}
    return names
