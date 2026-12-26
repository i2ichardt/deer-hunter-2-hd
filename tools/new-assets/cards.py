"""The sheets of boughs, leaves and grass: runs `cards_blender.py` and packs what it renders."""

import os
import pathlib
import subprocess
import tempfile

import numpy as np
from PIL import Image
from scipy import ndimage

from objects import BLENDER


def sheet(raw, out):
    p = np.load(raw).astype("f4")
    alpha = np.clip(p[..., 3], 0, 1)
    rgb = p[..., :3] / np.maximum(alpha, 1e-4)[..., None]
    # The colour of the nearest solid pixel where there is nothing, so that edges don't darken.
    near = ndimage.distance_transform_edt(alpha < 0.35, return_distances=False, return_indices=True)
    rgb = rgb[near[0], near[1]]
    # The smooth colour far from anything packs well.
    c = np.where(rgb < 0.0031308, rgb * 12.92, 1.055 * np.clip(rgb, 1e-9, 1) ** (1 / 2.4) - 0.055)
    far = ndimage.distance_transform_edt(alpha < 0.02) > 24
    c[far] = c[alpha > 0.5].mean(0)
    Image.fromarray((np.dstack([c, alpha]) * 255).clip(0, 255).round().astype("u1")).save(out, optimize=True)


def make(folder):
    from concurrent.futures import ThreadPoolExecutor

    only = os.environ.get("ONLY", "").split() or ["spruce", "spruce_snow", "spruce_near", "spruce_snow_near", "pine", "twigs", "twigs_frost", "maple", "oak", "oval", "grass_dry", "grass_green"]
    import sheets

    cut = sheets.make_cards(folder)
    if "ONLY" not in os.environ:
        only += list(cut)
    [cut[n]() for n in only if n in cut]
    only = [n for n in only if n not in cut]
    script = pathlib.Path(__file__).with_name("cards_blender.py")
    (folder / "cards").mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory() as raw:

        def one(name):
            run = subprocess.run([BLENDER, "-b", "--factory-startup", "--python", str(script), "--", raw, name], capture_output=True, text=True)
            if f"MADE {name}" not in run.stdout:
                raise SystemExit(run.stdout[-3000:] + run.stderr[-3000:])
            sheet(f"{raw}/{name}.npy", folder / f"cards/{name}.png")

        with ThreadPoolExecutor(3) as pool:
            list(pool.map(one, only))
