"""The puff of smoke after a shot: eight pictures."""

import numpy as np
from PIL import Image

from ground import fractal


def make(folder):
    rng = np.random.default_rng(8)
    a, b = fractal(rng, 130), fractal(rng, 60)
    n = 512
    y, x = (np.mgrid[0:n, 0:n] - n / 2) / n
    shown = []
    for i in range(8):
        t = i / 7
        r = np.hypot(x, y * 1.15) + (a - 0.5) * 0.28 + (b - 0.5) * 0.14
        size = 0.13 + 0.25 * t**0.6
        body = np.clip((size - r) / (0.05 + 0.16 * t), 0, 1)
        alpha = body * (0.72 * (1 - t) ** 1.3) * (0.6 + 0.8 * np.roll(b, int(40 * t), 0))
        light = 200 + 40 * (np.roll(a, int(20 * t), 1) - 0.5) - 30 * y
        p = np.dstack([light, light, light * 1.01, np.clip(alpha, 0, 1) * 255]).clip(0, 255).astype("u1")
        Image.fromarray(p).resize((256, 256), Image.LANCZOS).save(folder / f"weapons/smoke{i}.png", optimize=True)
        shown.append({"file": f"weapons/smoke{i}.png", "aim": [128, 128]})
    return {"smoke01": shown}
