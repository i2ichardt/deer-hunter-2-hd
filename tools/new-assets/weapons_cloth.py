"""Paints the camouflage of the hunter's clothes: bark, twigs and leaves, made up from nothing."""

import math
import random

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

SIZE = 2048


def cloud(seed, cells, octaves=5):
    """Soft noise that goes on over the edges."""
    r, out, total = np.random.default_rng(seed), np.zeros((SIZE, SIZE)), 0
    for o in range(octaves):
        n = cells * 2**o
        g = r.random((n, n)).astype("f4")
        big = Image.fromarray(np.pad(g, 2, "wrap")).resize((SIZE * (n + 4) // n,) * 2, Image.BICUBIC)
        at = 2 * SIZE // n
        out += np.asarray(big)[at : at + SIZE, at : at + SIZE] / 2**o
        total += 1 / 2**o
    out /= total
    return (out - out.min()) / (out.max() - out.min())


def oak(long, wide, r):
    """The outline of an oak leaf, along x."""
    top, n = [], 4
    for k in range(n * 6 + 1):
        t = k / (n * 6)
        env = math.sin(math.pi * min(t * 1.05, 1)) ** 0.7
        top.append((t * long, wide * env * (0.62 + 0.38 * math.cos(2 * math.pi * t * n + 2.6))))
    low = [(x, -y * r.uniform(0.85, 1.1)) for x, y in reversed(top)]
    return [(-0.16 * long, 0.012 * long), *top, *low, (-0.16 * long, -0.012 * long)]


def willow(long, wide, r):
    top = [(t / 12 * long, wide * 0.55 * math.sin(math.pi * t / 12) ** 0.8) for t in range(13)]
    return top + [(x, -y) for x, y in reversed(top)]


def paint(seed=11):
    r = random.Random(seed)
    # Bark: pale and dark brown, in streaks.
    a, b = cloud(1, 3), np.roll(cloud(2, 24, 4), 300, 0)
    streak = np.asarray(Image.fromarray((cloud(3, 32, 4) * 255).astype("u1")).resize((SIZE, SIZE * 4), Image.BICUBIC).crop((0, 0, SIZE, SIZE)), "f4") / 255
    # A strip taken out of a tall picture doesn't meet its other end: fold it.
    fold = np.minimum(np.arange(SIZE), SIZE - 1 - np.arange(SIZE))
    streak = streak[fold]
    t = np.clip(a * 0.55 + streak * 0.45, 0, 1)[..., None]
    base = np.array([58, 49, 38]) * (1 - t) + np.array([134, 119, 93]) * t
    base = base * (0.78 + 0.44 * b[..., None])
    moss = np.clip((cloud(4, 4) - 0.55) * 5, 0, 1)[..., None] * 0.6
    base = base * (1 - moss) + np.array([84, 86, 52]) * moss
    im = Image.fromarray(np.clip(base, 0, 255).astype("u1"))

    def stamp(shape, color, shade, vein=None):
        nonlocal im
        xs, ys = [p[0] for p in shape], [p[1] for p in shape]
        x0, y0, x1, y1 = int(min(xs)) - 24, int(min(ys)) - 24, int(max(xs)) + 25, int(max(ys)) + 25
        w, h = x1 - x0, y1 - y0
        m = Image.new("L", (w * 2, h * 2))
        ImageDraw.Draw(m).polygon([((x - x0) * 2, (y - y0) * 2) for x, y in shape], fill=255)
        m = m.resize((w, h), Image.LANCZOS)
        g = np.random.default_rng(int(abs(xs[0] * 7 + ys[0]))).random((max(h // 9, 2), max(w // 9, 2))).astype("f4")
        g = np.asarray(Image.fromarray(g).resize((w, h), Image.BICUBIC))[..., None]
        leaf = Image.fromarray(np.clip(np.array(color) * (0.62 + 0.72 * g), 0, 255).astype("u1"))
        if vein:
            d = ImageDraw.Draw(leaf)
            for line in vein:
                d.line([(x - x0, y - y0) for x, y in line], fill=tuple(int(c * 0.55) for c in color), width=3)
        dark = m.filter(ImageFilter.GaussianBlur(7)).point(lambda v: int(v * shade))
        for dx in (-SIZE, 0, SIZE):
            for dy in (-SIZE, 0, SIZE):
                if x1 + dx > -20 and x0 + dx < SIZE + 20 and y1 + dy > -20 and y0 + dy < SIZE + 20:
                    im.paste((16, 13, 10), (x0 + dx + 9, y0 + dy + 11), dark)
                    im.paste(leaf, (x0 + dx, y0 + dy), m)

    def turned(p, a, x, y):
        c, s = math.cos(a), math.sin(a)
        return [(x + u * c - v * s, y + u * s + v * c) for u, v in p]

    def twig(x, y, a, long, w):
        up, low = [], []
        for k in range(14):
            t = k / 13
            a += r.uniform(-0.16, 0.16)
            x, y = x + math.cos(a) * long / 13, y + math.sin(a) * long / 13
            q = w * (1 - 0.75 * t)
            up.append((x - math.sin(a) * q, y + math.cos(a) * q))
            low.append((x + math.sin(a) * q, y - math.cos(a) * q))
            if k in (5, 9) and w > 7:
                twig(x, y, a + r.choice((-0.7, 0.7)), long * 0.45, w * 0.45)
        stamp(up + low[::-1], r.choice([(74, 60, 46), (46, 37, 29), (104, 90, 71)]), 0.55)

    browns = [(126, 88, 50), (99, 65, 36), (150, 120, 78), (72, 50, 32), (118, 104, 74)]
    greens = [(74, 78, 42), (96, 96, 56), (52, 58, 34)]
    for layer in range(3):
        for _ in range(11):
            twig(r.uniform(0, SIZE), r.uniform(0, SIZE), r.uniform(1.0, 2.1), r.uniform(500, 1100), r.uniform(8, 22))
        for _ in range(58):
            make, long = r.choice(((oak, r.uniform(150, 290)), (oak, r.uniform(150, 290)), (willow, r.uniform(110, 210))))
            wide = long * (0.30 if make is oak else 0.32)
            a, x, y = r.uniform(0, 6.28), r.uniform(0, SIZE), r.uniform(0, SIZE)
            veins = [[(0, 0), (long * 0.95, 0)]] + [[(long * t, 0), (long * (t + 0.12), s * wide * 0.55)] for t in (0.2, 0.42, 0.64) for s in (-1, 1)]
            stamp(turned(make(long, wide, r), a, x, y), r.choice(browns if r.random() < 0.68 else greens), 0.6, [turned(v, a, x, y) for v in veins])
    return im.resize((1024, 1024), Image.LANCZOS)


if __name__ == "__main__":
    import sys

    paint().save(sys.argv[1])
