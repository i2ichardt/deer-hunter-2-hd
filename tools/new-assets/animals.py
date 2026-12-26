"""The fox, the crow, Bigfoot's footprint and what deer leave behind, made by `animals_blender.py` into `animals`,
and the small animals that only bring life to the woods, made by `critters_blender.py`."""

import pathlib
import subprocess

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

from objects import BLENDER


def print_of(pads, side):
    """How deep a left foot presses into soft ground, seen from above: 256 x 256, toes toward the
    top, white is untouched and black is deepest. `side` is what the picture measures, and each
    of `pads` is a depth and an outline of (forward, left) places, or an oval (forward, left,
    half length, half width, turned to the left in degrees)."""
    big = 1024
    deep = np.zeros((big, big))
    to = lambda f, l: (big / 2 - l / side * big, big / 2 - f / side * big)
    for depth, shape in pads:
        if len(shape) == 5 and np.isscalar(shape[0]):
            f, l, a, b, turn = shape
            k, t = np.linspace(0, 2 * np.pi, 60), np.radians(turn)
            x, y = a * np.cos(k), b * np.sin(k)
            shape = np.stack([f + x * np.cos(t) - y * np.sin(t), l + x * np.sin(t) + y * np.cos(t)], 1)
        else:
            # A smooth closed line through the places
            p = np.array(shape, float)
            u = np.linspace(0, 1, 8, endpoint=False)[None, :, None]
            a, b, c, d = (np.roll(p, -i, 0)[:, None] for i in (-1, 0, 1, 2))
            shape = (0.5 * (2 * b + (c - a) * u + (2 * a - 5 * b + 4 * c - d) * u**2 + (3 * b - a - 3 * c + d) * u**3)).reshape(-1, 2)
        i = Image.new("L", (big, big))
        ImageDraw.Draw(i).polygon([to(*q) for q in shape], fill=255)
        # Steep at the edge, and deeper toward the middle
        edge, bowl = (np.asarray(i.filter(ImageFilter.GaussianBlur(r)), float) / 255 for r in (7, 40))
        deep = np.maximum(deep, depth * np.clip(edge * (0.55 + 0.45 * bowl), 0, 1))
    return Image.fromarray(np.uint8(255 - 255 * deep)).resize((256, 256), Image.LANCZOS)


# In feet
SOLE = [(-0.70, 0.0), (-0.66, 0.15), (-0.52, 0.215), (-0.30, 0.20), (-0.05, 0.215), (0.18, 0.275), (0.36, 0.30), (0.46, 0.22), (0.49, 0.05),
        (0.47, -0.12), (0.40, -0.25), (0.26, -0.305), (0.08, -0.24), (-0.14, -0.155), (-0.36, -0.15), (-0.54, -0.185), (-0.66, -0.13)]
BIGFOOT = [(0.62, SOLE), (0.95, (-0.48, 0.01, 0.17, 0.15, 0)), (0.9, (0.28, 0.0, 0.14, 0.25, -8))]
BIGFOOT += [(0.85, (x, y, 1.12 * r, 0.92 * r, 0)) for x, y, r in ((0.640, -0.175, 0.112), (0.645, -0.005, 0.082), (0.605, 0.115, 0.070), (0.545, 0.212, 0.062), (0.470, 0.290, 0.054))]
# Two toes ahead of two others, each with a claw, and a small three-cornered pad
FOX = [(0.9, [(-0.075, 0.0), (-0.085, 0.032), (-0.055, 0.045), (-0.012, 0.018), (-0.004, 0.0), (-0.012, -0.018), (-0.055, -0.045), (-0.085, -0.032)])]
for s in (1, -1):
    FOX += [(1.0, (0.062, 0.021 * s, 0.030, 0.017, -6 * s)), (0.95, (0.010, 0.052 * s, 0.029, 0.017, -14 * s)), (0.7, (0.103, 0.017 * s, 0.010, 0.004, 0)), (0.6, (0.049, 0.045 * s, 0.009, 0.004, -20 * s))]


def make(folder):
    tracks = folder / "tracks"
    tracks.mkdir(exist_ok=True)
    print_of(BIGFOOT, 1.7).save(tracks / "bigfoot.png")
    print_of(FOX, 0.25).save(tracks / "fox.png")
    out = folder / "animals"
    out.mkdir(exist_ok=True)
    for name in ("animals_blender.py", "critters_blender.py"):
        script = pathlib.Path(__file__).parent / name
        run = subprocess.run([BLENDER, "-b", "--factory-startup", "--python", str(script), "--", str(out)], capture_output=True, text=True)
        made = [l for l in run.stdout.splitlines() if l.startswith("MADE")]
        if run.returncode or len(made) != 5:
            raise SystemExit(run.stdout[-3000:] + run.stderr[-3000:])
        print(*made, sep="\n")
    for p in out.glob("*.png"):
        Image.open(p).convert("RGB").save(p, optimize=True)
