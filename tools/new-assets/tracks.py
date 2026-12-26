"""Pictures of how deep feet press into soft ground: see `tracks.rs`.

256 pixels square, toes toward the top, a left foot; white is untouched and black deepest."""

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

BIG = 1024


def smooth(p):
    """A smooth closed line through the points."""
    p = np.array(p, float)
    u = np.linspace(0, 1, 8, endpoint=False)[None, :, None]
    a, b, c, d = (np.roll(p, -i, 0)[:, None] for i in (-1, 0, 1, 2))
    return (0.5 * (2 * b + (c - a) * u + (2 * a - 5 * b + 4 * c - d) * u**2 + (3 * b - a - 3 * c + d) * u**3)).reshape(-1, 2)


def mask(shape, blur=5):
    """`shape`: points from -1 to 1, to the right and forward."""
    i = Image.new("L", (BIG, BIG))
    ImageDraw.Draw(i).polygon([((x + 1) * BIG / 2, (1 - y) * BIG / 2) for x, y in smooth(shape)], fill=255)
    return np.asarray(i.filter(ImageFilter.GaussianBlur(blur)), float) / 255


def save(deep, path):
    Image.fromarray(np.uint8(255 - 255 * np.clip(deep, 0, 1))).resize((256, 256), Image.LANCZOS).save(path, optimize=True)


def boot():
    # The big toe of a left foot is on the right.
    sole = mask([(-0.24, 0.05), (-0.34, 0.34), (-0.27, 0.66), (-0.02, 0.84), (0.21, 0.76), (0.29, 0.50), (0.24, 0.20), (0.16, -0.06), (0.17, -0.12), (-0.17, -0.12)])
    heel = mask([(-0.20, -0.30), (-0.23, -0.55), (-0.15, -0.77), (0.02, -0.83), (0.18, -0.75), (0.24, -0.54), (0.21, -0.30)])
    arch = mask([(-0.17, -0.02), (-0.18, -0.36), (0.18, -0.36), (0.17, -0.02)])
    y, x = np.mgrid[0:BIG, 0:BIG]
    x, y = x / BIG * 2 - 1, 1 - y / BIG * 2
    # Lugs: the tread leaves ridges between them.
    slant = np.abs((y * 7.5 + np.abs(x - 0.0) * 4.0) % 1 - 0.5) * 2
    lugs = np.clip((slant - 0.28) * 6, 0, 1) * np.clip((np.abs(x + 0.01) - 0.025) * 60, 0, 1)
    return np.maximum(np.maximum(sole, heel) * (0.72 + 0.28 * lugs), arch * 0.55)


def hoof():
    """Two pointed halves, and the marks of the dew claws behind them."""
    deep = np.zeros((BIG, BIG))
    for s in (-1, 1):
        half = mask([(s * 0.045, -0.42), (s * 0.05, 0.05), (s * 0.07, 0.42), (s * 0.12, 0.66), (s * 0.27, 0.48), (s * 0.38, 0.12), (s * 0.40, -0.22), (s * 0.29, -0.48), (s * 0.14, -0.54)], 9)
        claw = mask([(s * 0.18, -0.74), (s * 0.27, -0.70), (s * 0.31, -0.80), (s * 0.24, -0.88)], 7)
        deep = np.maximum(deep, np.maximum(half, claw * 0.45))
    return deep


def make(folder):
    out = folder / "tracks"
    out.mkdir(exist_ok=True)
    save(boot(), out / "boot.png")
    save(hoof(), out / "hoof.png")
    return {}
