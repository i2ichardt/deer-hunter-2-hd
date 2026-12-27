"""The picture shown while the game starts, and its title: python splash.py PICTURE FONTS.
They stay two files, so that the title is sharp and clear of the buck on every shape of screen;
`splash.rs` puts them together."""

import pathlib
import sys

import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont

A = pathlib.Path(__file__).resolve().parents[2] / "assets"
W = 2000


def letters(size, draw):
    m = Image.new("L", size, 0)
    draw(ImageDraw.Draw(m))
    return m


def title(fonts):
    slab = lambda s: ImageFont.truetype(str(fonts / "AlfaSlabOne-Regular.ttf"), s)
    pad, words = 90, "Deer Hunter"
    big = next(slab(s) for s in range(400, 100, -2) if slab(s).getlength(words) <= W - 2 * pad)
    low = slab(round(big.size * 0.72))
    size = (W, round(big.size * 2.35) + pad)
    y1, y2 = pad + big.size * 0.42, pad + big.size * 1.42

    def draw(d):
        d.text((W / 2, y1), words, 255, big, anchor="mm")
        d.text((W / 2, y2), "II HD", 255, low, anchor="mm")
        # The menus' headings have such lines at both sides.
        half = low.getlength("II HD") / 2 + 60
        for s in (-1, 1):
            a, b = W / 2 + s * half, W / 2 + s * (W / 2 - pad - 20)
            d.line([(a, y2), (b, y2)], 255, 9)
            d.ellipse([a - 17, y2 - 17, a + 17, y2 + 17], 255)

    m = letters(size, draw)
    out = np.zeros((size[1], W, 4), float)
    # Darkness behind it: far and soft, and near.
    a = np.asarray(m, float) / 255
    blur = lambda r: np.asarray(m.filter(ImageFilter.GaussianBlur(r)), float) / 255
    drop = np.roll(blur(9), (9, 5), (0, 1))
    shade = 1 - (1 - np.clip(blur(34) * 1.0, 0, 0.62)) * (1 - np.clip(drop * 1.3, 0, 0.85))
    edge = np.asarray(m.filter(ImageFilter.MaxFilter(9)).filter(ImageFilter.GaussianBlur(1.2)), float) / 255
    # Warm light from above, as on the wooden signs.
    t = np.clip((np.arange(size[1]) - pad) / (size[1] - 1.5 * pad), 0, 1)[:, None, None]
    face = np.array([255, 240, 205]) * (1 - t) + np.array([240, 178, 88]) * t
    ink = np.array([44, 22, 10])
    c, k = np.zeros((size[1], W, 3)) + [14, 9, 5], shade[..., None]
    for colour, cover in ((ink, edge), (face, a)):
        cover = cover[..., None]
        total = cover + k * (1 - cover)
        c = (colour * cover + c * k * (1 - cover)) / np.maximum(total, 1e-6)
        k = total
    out[..., :3], out[..., 3:] = c, k * 255
    return Image.fromarray(out.round().astype("uint8"), "RGBA")


if __name__ == "__main__":
    picture, fonts = map(pathlib.Path, sys.argv[1:3])
    Image.open(picture).convert("RGB").save(A / "splash.jpg", quality=91, optimize=True)
    title(fonts).save(A / "splash-title.png", optimize=True)
