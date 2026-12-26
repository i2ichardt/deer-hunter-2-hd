"""Fine pictures of what objects are made of: 512 pixels for 4 feet, and they repeat without a seam.

The game lays them over an object's own skin, which is too small to be sharp from close by. Their
colour is grey around the middle and only makes the skin brighter or darker; the alpha is height.
The grain of wood runs from top to bottom."""

import numpy as np
from PIL import Image

from ground import N, noise

# In the order of the numbers in the models: see `docs/FORMATS.md`.
KINDS = ["Grain", "Siding", "Shingle", "Stone", "Metal", "Rings", "Bark", "Burlap"]
Y, X = np.mgrid[0:N, 0:N] / N


def streaks(rng, across, along):
    """Noise from 0 to 1 that is stretched from top to bottom."""
    fy, fx = np.meshgrid(np.fft.fftfreq(N), np.fft.fftfreq(N), indexing="ij")
    a = np.fft.ifft2(np.fft.fft2(rng.standard_normal((N, N))) * np.exp(-((fx * across) ** 2 + (fy * along) ** 2) * 2.2)).real
    return np.clip(0.5 + (a - a.mean()) / a.std() * 0.2, 0, 1)


def step(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def grain(rng, knots=3):
    """Colour and height of weathered wood."""
    wide, fine, hair = streaks(rng, 26, 330), streaks(rng, 5, 150), streaks(rng, 1.7, 60)
    # Dark lines of the late wood, which swing around the knots.
    lines = step(0.50, 0.66, streaks(rng, 2.2, 330)) * (0.4 + 0.6 * wide)
    crack = step(0.74, 0.80, streaks(rng, 2.4, 300)) * step(0.45, 0.65, streaks(rng, 50, 140))
    worn = noise(rng, 44)
    c = 0.60 + 0.34 * wide + 0.55 * (fine - 0.5) + 0.85 * (hair - 0.5) - 0.34 * lines + 0.20 * (worn - 0.5)
    h = 0.55 - 0.14 * lines + 0.30 * (fine - 0.5) + 0.16 * (hair - 0.5)
    for _ in range(knots):
        # A knot, with the grain bent around it.
        x, y, r = rng.random(), rng.random(), rng.uniform(0.012, 0.026)
        dx, dy = (X - x + 0.5) % 1 - 0.5, ((Y - y + 0.5) % 1 - 0.5) * 0.7
        d = np.hypot(dx, dy) / r
        c = c * (1 - 0.6 * np.exp(-(d**4))) * (1 - 0.30 * np.exp(-(((d - 1.4) / 0.25) ** 2))) * (1 - 0.16 * np.exp(-(((d - 2.2) / 0.3) ** 2)))
        h = h - 0.2 * np.exp(-(((d - 1.1) / 0.25) ** 2))
    for _ in range(3):
        # Holes of old nails, and the rust below them.
        x, y = rng.random(), rng.random()
        dx, dy = (X - x + 0.5) % 1 - 0.5, (Y - y + 0.5) % 1 - 0.5
        hole = np.exp(-((np.hypot(dx, dy) / 0.0042) ** 4))
        c = c * (1 - 0.85 * hole) * (1 - 0.3 * np.exp(-((dx / 0.005) ** 2)) * step(0, 0.01, dy) * (1 - step(0.03, 0.12, dy)))
        h = h - 0.4 * hole
    return c * (1 - 0.7 * crack), h - 0.5 * crack


def boards(rng, count, gap):
    """Which board, and how far across it."""
    at = X * count
    i = at.astype(int)
    return i, at - i, step(0.0, gap, at - i) * step(0.0, gap, 1 - (at - i))


def make_kind(kind, rng):
    if kind == "Grain":
        return grain(rng)
    if kind == "Siding":
        i, u, open_ = boards(rng, 6, 0.045)
        c, h = np.zeros((N, N)), np.zeros((N, N))
        for k in range(6):
            a, b = grain(rng, int(k % 3 == 1))
            c, h = np.where(i == k, a * rng.uniform(0.80, 1.15), c), np.where(i == k, b + rng.uniform(-0.06, 0.06), h)
        c, h = c * (0.22 + 0.78 * open_), h * (0.15 + 0.85 * open_)
        # Two nails across each board, and rust that ran down from them.
        for k in range(6):
            for y in (0.22, 0.72):
                for s in (0.22, 0.78):
                    dx, dy = X - (k + s) / 6, (Y - y + 0.5) % 1 - 0.5
                    c = c * (1 - 0.75 * np.exp(-((np.hypot(dx, dy) / 0.0045) ** 4))) * (1 - 0.28 * np.exp(-((dx / 0.004) ** 2)) * step(0, 0.01, dy) * (1 - step(0.02, 0.13, dy)))
        return c, h
    if kind == "Shingle":
        c, h = np.zeros((N, N)), np.zeros((N, N))
        wood, high = grain(rng)
        rows = 8
        for r in range(rows):
            edges = np.sort((np.arange(10) + rng.uniform(-0.28, 0.28, 10)) / 10)
            low = rng.uniform(-0.10, 0.10, 10)
            j = np.searchsorted(edges, X[0]) % 10
            d = np.min(np.abs((X[0][None] - edges[:, None] + 0.5) % 1 - 0.5), 0)
            t = (Y * rows - r + low[j][None]) % rows
            on = t < 1
            shift = np.roll(wood, int(rng.integers(N)), 1)
            # Each lies on the one below: thick at its lower end, with a shadow under it.
            c1 = shift * rng.uniform(0.72, 1.2, 10)[j][None] * (0.35 + 0.65 * step(0.002, 0.007, d)[None]) * (0.42 + 0.58 * step(0.0, 0.20, t))
            h1 = 0.25 + 0.6 * t * step(0.001, 0.006, d)[None]
            c, h = np.where(on, c1, c), np.where(on, h1, h)
        return c, h
    if kind == "Stone":
        a, b, s = noise(rng, 60), noise(rng, 14), noise(rng, 3.5)
        pit = step(0.68, 0.8, noise(rng, 7))
        lichen = step(0.62, 0.7, noise(rng, 34)) * step(0.4, 0.6, b)
        return 0.62 + 0.35 * a + 0.32 * (b - 0.5) + 0.4 * (s - 0.5) - 0.3 * pit + 0.16 * lichen, 0.4 + 0.5 * a + 0.35 * b + 0.18 * s - 0.25 * pit
    if kind == "Metal":
        # Corrugated: twelve waves, with a joint and screws.
        wave = 0.5 + 0.5 * np.cos(X * 12 * 2 * np.pi)
        run = streaks(rng, 9, 260)
        c = 0.80 + 0.12 * wave + 0.3 * (run - 0.5) + 0.12 * (noise(rng, 5) - 0.5)
        c *= 1 - 0.45 * step(0.70, 0.85, run) * step(0.4, 0.6, noise(rng, 40))
        joint = (Y - 0.5) * N
        c, h = c * (1 - 0.55 * np.exp(-(((joint - 2) / 2.2) ** 2))), 0.1 + 0.8 * wave + 0.1 * step(-1, 1, -joint)
        for k in range(0, 12, 3):
            c = c * (1 - 0.6 * np.exp(-((np.hypot((X - k / 12 + 0.5) % 1 - 0.5, Y - 0.47) / 0.006) ** 4)))
        return c, h
    if kind == "Bark":
        # Long plates between deep furrows that part and join, each plate in thin layers.
        a, b = streaks(rng, 34, 150), streaks(rng, 15, 80)
        way = np.abs(a - 0.5) + 0.35 * np.abs(b - 0.5)
        plate = step(0.02, 0.13, way)
        across = step(0.02, 0.06, np.abs(noise(rng, 30) - 0.5) + 0.06 * noise(rng, 6))
        plate = plate * (0.55 + 0.45 * across)
        layer, hair = streaks(rng, 6, 34), noise(rng, 2.6)
        c = (0.20 + 0.62 * plate) * (0.75 + 0.5 * layer) + 0.22 * (hair - 0.5) * plate + 0.12 * (noise(rng, 50) - 0.5)
        return c, 0.10 + 0.62 * plate + 0.22 * layer * plate + 0.08 * hair
    if kind == "Burlap":
        # Coarse threads over and under each other, thicker here and there.
        count, bend = 56, 0.004 * (noise(rng, 40) - 0.5)
        u, v = (X + bend) * count, (Y + 0.004 * (noise(rng, 34) - 0.5)) * count
        over = (np.floor(u) + np.floor(v)) % 2
        a, b = np.sin(np.pi * (u % 1)) ** 0.7, np.sin(np.pi * (v % 1)) ** 0.7
        thick, thin = 0.75 + 0.5 * streaks(rng, 5, 200), 0.75 + 0.5 * streaks(rng, 5, 200).T
        h = np.where(over > 0, np.maximum(a * thick, 0.62 * b * thin), np.maximum(b * thin, 0.62 * a * thick))
        return 0.42 + 0.50 * h + 0.25 * (noise(rng, 60) - 0.5) + 0.2 * (noise(rng, 3) - 0.5), 0.3 + 0.35 * h
    # The end of a log: rings, and cracks from its middle.
    r, a = np.hypot(X - 0.5, Y - 0.5) * 2, np.arctan2(Y - 0.5, X - 0.5)
    rough = noise(rng, 26)
    ring = 0.5 + 0.5 * np.sin((r + 0.05 * rough) * 95)
    crack = np.zeros((N, N))
    for k in range(7):
        w = rng.uniform(-np.pi, np.pi)
        d = np.abs((a - w + 0.10 * (rough - 0.5) + np.pi) % (2 * np.pi) - np.pi) * r
        crack = np.maximum(crack, (1 - step(0.004, 0.018, d)) * (1 - step(rng.uniform(0.4, 0.9), 1, r)))
    return (0.95 - 0.22 * r + 0.16 * (ring - 0.5) + 0.25 * (noise(rng, 4) - 0.5)) * (1 - 0.7 * crack), 0.5 + 0.1 * ring - 0.4 * crack


def make(folder):
    textures = {}
    for i, kind in enumerate(KINDS):
        c, h = make_kind(kind, np.random.default_rng(700 + i))
        # On the average it changes nothing: the game divides by 0.5.
        c = np.clip(c, 0.02, 2)
        for _ in range(4):
            c = np.clip(c * 0.5 / c.mean(), 0.02, 1)
        s = np.where(c < 0.0031308, c * 12.92, 1.055 * c ** (1 / 2.4) - 0.055)
        p = np.dstack([s, s, s, np.clip(h, 0.01, 1)])
        Image.fromarray((p * 255).round().astype("u1")).save(folder / f"objects/Fine{kind}.png", optimize=True)
        textures[f"Fine-{kind}--5-0"] = {"file": f"objects/Fine{kind}.png"}
    return textures
