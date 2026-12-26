"""Makes the menus of the new version: python menus.py ART

ART is the folder with the pictures the menus are cut from (table, wall, main, meadow, gear,
mounts_*), the fonts and `states.geojson` of Natural Earth. See docs/MENUS.md for where
they come from. Nothing comes from the original game. Needs Pillow and numpy."""

import json
import math
import pathlib
import random
import re
import sys

import numpy as np
from PIL import Image, ImageChops, ImageDraw, ImageEnhance, ImageFilter, ImageFont

ART = pathlib.Path(sys.argv[1])
ASSETS = pathlib.Path(__file__).resolve().parents[2] / "assets"
OUT = ASSETS / "menus"
K = 2  # pixels for each one of the menus, across and down
INK, CREAM, GOLD, RED = (58, 36, 20), (246, 230, 198), (255, 214, 120), (128, 42, 24)
OUT.mkdir(parents=True, exist_ok=True)


def font(name, size, weight=None):
    f = ImageFont.truetype(str(ART / "fonts" / name), round(size * K))
    if weight:
        f.set_variation_by_axes([weight])
    return f


SLAB = lambda s: font("AlfaSlabOne-Regular.ttf", s)
TEXT = lambda s, w=600: font("Bitter%5Bwght%5D.ttf", s, w)
BOLD = lambda s, w=700: font("RobotoSlab%5Bwght%5D.ttf", s, w)


def art(name):
    f = next((ART / "pics").glob(name + ".*"))
    return Image.open(f)


def cover(im, size, box=(0, 0, 1, 1)):
    """The part `box` of a picture, filling `size`."""
    w, h = im.size
    im = im.crop([round(v) for v in (box[0] * w, box[1] * h, box[2] * w, box[3] * h)])
    want, w, h = size[0] / size[1], *im.size
    if w / h > want:
        d = (w - h * want) / 2
        im = im.crop((round(d), 0, round(w - d), h))
    else:
        d = (h - w / want) / 2
        im = im.crop((0, round(d), w, round(h - d)))
    return im.resize(size, Image.LANCZOS)


TABLE, WALL, MEADOW = (art(n).convert("RGB") for n in ("table", "wall", "meadow"))
PLANK = TABLE.crop((330, 470, 2100, 860))


def save(im, name):
    im.save(OUT / (name + ".png"), optimize=True)
    return f"menus/{name}.png"


def noise(w, h, scale, seed):
    r = np.random.default_rng(seed)
    a = r.random((h // scale + 2, w // scale + 2)).astype("float32")
    im = Image.fromarray((a * 255).astype("uint8")).resize((w + scale, h + scale), Image.BICUBIC).crop((0, 0, w, h))
    return np.asarray(im).astype("float32") / 255 - 0.5


def paper(w, h, seed=1, tint=(233, 214, 176)):
    """Old paper, with a slightly worn edge."""
    n = noise(w, h, 90, seed) * 26 + noise(w, h, 22, seed + 1) * 12 + noise(w, h, 2, seed + 2) * 10
    y, x = np.mgrid[0:h, 0:w].astype("float32")
    edge = np.minimum(np.minimum(x, w - 1 - x), np.minimum(y, h - 1 - y))
    dark = np.exp(-edge / 16) * (30 + 40 * noise(w, h, 30, seed + 3))
    rgb = np.stack([c + n - dark * s for c, s in zip(tint, (0.9, 1.1, 1.35))], -1)
    rough = 2.2 + 2.6 * noise(w, h, 7, seed + 4) + 2.0 * noise(w, h, 3, seed + 5)
    alpha = np.clip((edge - rough) * 0.9 + 0.5, 0, 1) * 255
    return Image.fromarray(np.dstack([np.clip(rgb, 0, 255), alpha]).astype("uint8"), "RGBA")


def shadow(to, shape, at, blur=7, strength=0.62, off=(3, 5)):
    """Darkens what is under a picture's shape."""
    pad = blur * 3 * K
    a = Image.new("L", (shape.width + 2 * pad, shape.height + 2 * pad))
    a.paste(shape.getchannel("A"), (pad, pad))
    a = a.filter(ImageFilter.GaussianBlur(blur * K / 2)).point(lambda v: int(v * strength))
    black = Image.new("RGB", a.size, (18, 9, 3))
    to.paste(black, (at[0] - pad + off[0] * K, at[1] - pad + off[1] * K), a)


def tack(to, x, y, colour=(176, 132, 56)):
    r = 4 * K
    s = Image.new("RGBA", (r * 8, r * 8))
    d = ImageDraw.Draw(s)
    d.ellipse((r * 2, r * 2, r * 6, r * 6), fill=(*[c // 3 for c in colour], 255))
    for i in range(20):
        t = i / 20
        e = r * 2 * (1 - t)
        c = [int(v * (0.65 + 0.6 * t)) for v in colour]
        d.ellipse((r * 4 - e - t * r * 0.7, r * 4 - e - t * r * 0.7, r * 4 + e - t * r * 0.7, r * 4 + e - t * r * 0.7), fill=(*[min(255, v) for v in c], 255))
    s = s.resize((r * 4, r * 4), Image.LANCZOS)
    at = (x * K - r * 2, y * K - r * 2)
    shadow(to, s, at, 3, 0.7, (1, 2))
    to.paste(s, at, s)


def sheet(to, r, seed=1, tacks=True, tint=(233, 214, 176)):
    x0, y0, x1, y1 = [v * K for v in r]
    p = paper(x1 - x0, y1 - y0, seed, tint)
    shadow(to, p, (x0, y0))
    to.paste(p, (x0, y0), p)
    if tacks:
        for x in (r[0] + 11, r[2] - 11):
            tack(to, x, r[1] + 11)


def write(to, text, xy, f, fill=INK, anchor="mm", light=None):
    d = ImageDraw.Draw(to)
    x, y = xy[0] * K, xy[1] * K
    if light:
        d.text((x, y + K), text, font=f, fill=light, anchor=anchor)
    d.text((x, y), text, font=f, fill=fill, anchor=anchor)


def heading(to, text, r, y, size=21):
    x = (r[0] + r[2]) / 2
    write(to, text, (x, y), SLAB(size), RED)
    w = ImageDraw.Draw(to).textlength(text, SLAB(size)) / 2 + 8 * K
    d = ImageDraw.Draw(to)
    for s in (-1, 1):
        e = (r[2] - r[0]) / 2 * K - 24 * K
        if e > w + 6 * K:
            d.line((x * K + s * w, y * K, x * K + s * e, y * K), fill=(150, 104, 62), width=K)
            d.ellipse((x * K + s * w - 2 * K, (y - 2) * K, x * K + s * w + 2 * K, (y + 2) * K), fill=(150, 104, 62))


def field(to, r, lines=False):
    """A place on a sheet where the game writes."""
    a = Image.new("RGBA", to.size)
    d = ImageDraw.Draw(a)
    box = [v * K for v in r]
    d.rounded_rectangle(box, 4 * K, fill=(120, 78, 36, 34), outline=(110, 70, 34, 150), width=K)
    to.paste(a, (0, 0), a)


def button(name, text, size, px=15, icon=None):
    """A wooden button: as it is, pressed, and with the mouse on it."""
    w, h = size[0] * K, size[1] * K
    r = random.Random(name)
    x, y = r.randrange(0, PLANK.width - w * 2), r.randrange(0, max(1, 330 - int(h * 1.6)))
    wood = PLANK.crop((x, y, x + int(w * 1.6), y + int(h * 1.6))).resize((w, h), Image.LANCZOS)
    pad = Image.new("L", (w * 4, h * 4))
    m = 1.5 * K * 4
    ImageDraw.Draw(pad).rounded_rectangle((m, m, w * 4 - m - 1, h * 4 - m - 1), min(7 * K, h // 5) * 4, fill=255)
    mask = pad.resize((w, h), Image.LANCZOS)
    inner = np.asarray(mask.filter(ImageFilter.GaussianBlur(1.6 * K))).astype("float32") / 255
    gy, gx = np.gradient(inner)
    all_ = []
    for state in ("nor", "push", "foc"):
        light = {"nor": 0.74, "push": 0.52, "foc": 1.0}[state]
        a = np.asarray(wood).astype("float32") * light * np.array([1.12, 0.98, 0.82])
        bevel = (gy + gx * 0.5) * (430 if state != "push" else -300)
        a = np.clip(a + bevel[..., None] * np.array([1, 0.85, 0.6]), 0, 255)
        im = Image.fromarray(a.astype("uint8")).convert("RGBA")
        im.putalpha(mask)
        d = ImageDraw.Draw(im)
        if state == "foc":
            d.rounded_rectangle((3 * K, 3 * K, w - 3 * K - 1, h - 3 * K - 1), min(5 * K, h // 6), outline=(*GOLD, 210), width=K)
        colour = GOLD if state != "nor" else CREAM
        off = (1 if state == "push" else 0) * K
        if icon:
            p = [((a_ * 0.5 + 0.5) * w + off, (b * 0.5 + 0.5) * h + off) for a_, b in icon]
            d.polygon([(q[0] + K, q[1] + K) for q in p], fill=(30, 14, 4, 230))
            d.polygon(p, fill=colour)
        else:
            f = BOLD(px)
            while d.textlength(text, f) > w - 12 * K:
                px -= 0.5
                f = BOLD(px)
            c = (w / 2 + off, h / 2 + off - 0.5 * K)
            d.text((c[0] + K, c[1] + K), text, font=f, fill=(30, 14, 4, 235), anchor="mm")
            d.text(c, text, font=f, fill=colour, anchor="mm")
        all_.append(save(im, f"{name}-{state}"))
    return all_


def cut(name, cols, rows, i):
    """One picture of a sheet, without the empty space around it."""
    s = art(name).convert("RGBA")
    w, h = s.width / cols, s.height / rows
    c = s.crop([round(v) for v in (i % cols * w, i // cols * h, (i % cols + 1) * w, (i // cols + 1) * h)])
    a = c.getchannel("A").point(lambda v: 255 if v > 24 else 0)
    return c.crop(a.getbbox())


def fit(im, w, h):
    k = min(w / im.width, h / im.height)
    return im.resize((max(1, round(im.width * k)), max(1, round(im.height * k))), Image.LANCZOS)


def tile(name, size, thing=None, turn=0, margin=5):
    w, h = size[0] * K, size[1] * K
    im = Image.new("RGBA", (w, h))
    d = ImageDraw.Draw(im)
    d.rounded_rectangle((K, K, w - K - 1, h - K - 1), 4 * K, fill=(250, 238, 210, 120), outline=(110, 70, 34, 200), width=K)
    if thing is not None:
        t = fit(thing, w - 2 * margin * K, h - 2 * margin * K)
        at = ((w - t.width) // 2, (h - t.height) // 2)
        under = Image.new("RGBA", im.size)
        dark = Image.new("RGBA", t.size, (40, 20, 5, 255))
        dark.putalpha(t.getchannel("A").point(lambda v: v // 2))
        under.paste(dark, (at[0] + K, at[1] + 2 * K))
        im = Image.alpha_composite(im, under.filter(ImageFilter.GaussianBlur(K)))
        over = Image.new("RGBA", im.size)
        over.paste(t, at)
        im = Image.alpha_composite(im, over)
    return save(im, name)


# ---------------------------------------------------------------- pieces

ARROW = lambda s: [(-0.42 * s, 0), (0.30 * s, -0.55), (0.30 * s, 0.55)]
LEFT = button("left", "", (37, 25), icon=ARROW(1))
RIGHT = button("right", "", (37, 25), icon=ARROW(-1))
WIDE = (180, 40)
DONE = button("done", "Done", WIDE, 17)
CONTINUE = button("continue", "Continue", WIDE, 17)
BACK = button("back", "Back", WIDE, 17)
TO_MAIN = button("to-main", "Main Menu", WIDE, 17)
SEASONS = [button(n, t, (86, 22), 11.5) for n, t in (("pre-rut", "Pre-rut"), ("rut", "Rut"), ("post-rut", "Post-rut"))]
TIMES = [button(n, t, (86, 22), 11.5) for n, t in (("morning", "Morning"), ("midday", "Midday"), ("afternoon", "Afternoon"))]


def gun(name):
    """A picture that weapons_blender.py took of the model of a weapon. Bows lie down, string up."""
    im = Image.open(ART / "pics" / "guns" / f"{name}.png").convert("RGBA")
    if im.height > im.width:
        im = im.transpose(Image.ROTATE_90)
    return im.crop(im.getchannel("A").point(lambda v: 255 if v > 24 else 0).getbbox())


def lit(im):
    """Lighter, most of all where it is black, to be seen on the dark display."""
    *rgb, a = ImageEnhance.Color(im).enhance(1.3).split()
    return Image.merge("RGBA", [c.point(lambda v: round(14 + 241 * (v / 255) ** 0.8)) for c in rgb] + [a])


WEAPONS = [gun(n) for n in ("rifle3006", "rifle243", "pump", "auto", "recurve", "compound", "crossbow menu", "flintlock", "magnum")]
GUNS = [tile(f"weapon-{i + 1}", (193, 54), g, margin=5) for i, g in enumerate(WEAPONS)]
# In the order of the game: binoculars, antlers, drip bag, GPS, decoy, buck call, doe call, rut
# call, stand, two scents, cover scent, jacket.
GEAR = [0, 1, 2, 3, 11, 4, 5, 6, 12, 7, 8, 9, 10]
ITEMS = [tile("item-0", (55, 55))] + [tile(f"item-{i + 1}", (55, 55), cut("gear", 4, 4, g)) for i, g in enumerate(GEAR)]
# The same for the display in a hunt, on nothing and larger: they are shown up to 4K.
for n, thing, size in [(f"weapon-{i + 1}", lit(g), (640, 170)) for i, g in enumerate(WEAPONS)] + [(f"item-{i + 1}", cut("gear", 4, 4, g), (144, 144)) for i, g in enumerate(GEAR)]:
    im, t = Image.new("RGBA", size), fit(thing, *size)
    im.paste(t, ((size[0] - t.width) // 2, (size[1] - t.height) // 2))
    (ASSETS / "hud").mkdir(exist_ok=True)
    im.save(ASSETS / "hud" / f"{n}.png", optimize=True)
DECOY = tile("decoy", (113, 55), cut("gear", 4, 4, 11), margin=3)
STAND = tile("stand", (55, 113), cut("gear", 4, 4, 12), margin=4)


def mount(name, sheet_, i):
    size = (226 * K, 253 * K)
    im = Image.new("RGBA", size)
    t = cut(sheet_, 3, 2, i)
    # All mounts of a sheet have the same scale, so that antlers grow and heads don't.
    k = min(size[1] * 0.97 / 780, size[0] * 0.96 / t.width, size[1] * 0.97 / t.height) if sheet_ != "mounts_odd" else min(size[0] * 0.92 / t.width, size[1] * 0.95 / t.height)
    t = t.resize((round(t.width * k), round(t.height * k)), Image.LANCZOS)
    at = ((size[0] - t.width) // 2, size[1] - t.height - 3 * K)
    dark = Image.new("RGBA", size)
    black = Image.new("RGBA", t.size, (12, 5, 0, 255))
    black.putalpha(t.getchannel("A").point(lambda v: int(v * 0.6)))
    dark.paste(black, (at[0] + 4 * K, min(at[1] + 5 * K, size[1] - t.height)))
    im = Image.alpha_composite(im, dark.filter(ImageFilter.GaussianBlur(4 * K)))
    over = Image.new("RGBA", size)
    over.paste(t, at)
    return save(Image.alpha_composite(im, over), name)


SMALL = {n: mount(f"mount-{n}", "mounts_small", i) for i, n in enumerate(("doe", "spike", "4", "6", "8", "10"))}
BIG = {n: mount(f"mount-{n}", "mounts_big", i) for i, n in enumerate(("12", "14", "16", "18", "20", "24"))}
ODD = {n: mount(f"mount-{n}", "mounts_odd", i) for i, n in enumerate(("fox", "crow", "odd", "button", "red-nose", "santa"))}
EMPTY = save(Image.new("RGBA", (226 * K, 253 * K)), "mount-none")
MOUNTS = [EMPTY, SMALL["doe"], ODD["button"], SMALL["spike"], SMALL["4"], SMALL["6"], SMALL["8"], SMALL["10"],
          BIG["12"], BIG["14"], BIG["16"], BIG["18"], BIG["20"], BIG["24"], BIG["24"], ODD["odd"], ODD["fox"], ODD["crow"], ODD["red-nose"], ODD["santa"]]


def pin():
    out = []
    for state, c in (("nor", (176, 44, 26)), ("on", (255, 196, 60))):
        s = Image.new("RGBA", (12 * K * 4, 12 * K * 4))
        d = ImageDraw.Draw(s)
        e = 12 * K * 4
        d.ellipse((e * 0.08, e * 0.12, e * 0.98, e * 0.98), fill=(30, 12, 4, 110))
        d.ellipse((e * 0.04, e * 0.04, e * 0.88, e * 0.88), fill=(40, 16, 6, 255))
        d.ellipse((e * 0.12, e * 0.12, e * 0.80, e * 0.80), fill=(*c, 255))
        d.ellipse((e * 0.24, e * 0.20, e * 0.46, e * 0.42), fill=(255, 240, 220, 190))
        out.append(save(s.resize((12 * K, 12 * K), Image.LANCZOS), f"pin-{state}"))
    return [out[0], out[1], out[1]]


PIN = pin()


# ---------------------------------------------------------------- pages

# What screens wider than 4:3 show on each side.
SIDE = 107


def wide(im, name, top):
    """The background of a page, cut from a picture that goes on beside it."""
    h = im.width * 480 / (640 + 2 * SIDE)
    y = im.height * top
    im = im.crop((0, round(y), im.width, round(y + h))).resize(((640 + 2 * SIDE) * K, 480 * K), Image.LANCZOS)
    middle = (SIDE * K, 0, (SIDE + 640) * K, 480 * K)
    page_ = im.crop(middle)
    # The page itself covers the middle.
    im.paste((40, 24, 12), (middle[0] + 4 * K, 0, middle[2] - 4 * K, 480 * K))
    WIDE_ONES[name] = save(im, name + "-wide")
    return page_


WIDE_ONES = {}


def table():
    return wide(ImageEnhance.Brightness(TABLE).enhance(0.86), "table", 0.1)


LEFT_SHEET, RIGHT_SHEET = (26, 22, 346, 396), (396, 26, 616, 368)


def right_side(to):
    """What the hunter has chosen: place, season and time, weapon, pack."""
    sheet(to, RIGHT_SHEET, 21)
    write(to, "YOUR HUNT", (506, 48), BOLD(12, 800), RED)
    field(to, (420, 64, 593, 92))
    field(to, (412, 231, 601, 354))


def lodge():
    p = table()
    sheet(p, (26, 22, 346, 316), 3)
    heading(p, "Hunting Lodge", LEFT_SHEET, 60)
    right_side(p)
    return save(p, "lodge")


def hunters():
    p = table()
    sheet(p, LEFT_SHEET, 4)
    heading(p, "Choose Hunter", LEFT_SHEET, 60)
    field(p, (50, 90, 322, 117))
    field(p, (50, 126, 322, 332))
    sheet(p, (396, 32, 614, 226), 5)
    return save(p, "hunters")


def chooser(name, title, seed, picture):
    p = table()
    sheet(p, LEFT_SHEET, seed)
    heading(p, title, LEFT_SHEET, 60)
    field(p, (50, 90, 322, 119))
    field(p, (50, 199, 322, 332))
    right_side(p)
    return save(p, name)


def trophies():
    p = wide(ImageEnhance.Brightness(WALL).enhance(0.9), "wall", 0.215)
    sheet(p, (33, 30, 353, 408), 8)
    heading(p, "Trophy Room", (33, 30, 353, 408), 72)
    field(p, (57, 116, 329, 344))
    return save(p, "trophies")


def albers(lon, lat):
    r = math.radians
    p1, p2, p0, l0 = r(29.5), r(45.5), r(37.5), r(-96)
    n = (math.sin(p1) + math.sin(p2)) / 2
    c = math.cos(p1) ** 2 + 2 * n * math.sin(p1)
    rho = lambda p: math.sqrt(c - 2 * n * math.sin(p)) / n
    t = n * (r(lon) - l0)
    return rho(r(lat)) * math.sin(t), rho(p0) - rho(r(lat)) * math.cos(t)


# Where the pins of the maps in `maps.py` are, and where those places are in the world.
KNOWN = [((243 + 41, 160 + 127), (-83.2, 32.6)), ((217 + 41, 84 + 127), (-84.6, 44.2)), ((254 + 41, 96 + 127), (-77.8, 41.0)), ((38 + 41, 34 + 127), (-121.3, 47.6))]
REGIONS = {"GA": "Georgia", "LA": "Louisiana", "MI": "Michigan", "OR": "Oregon", "PA": "Pennsylvania", "TX": "Texas", "WA": "Washington"}


def location():
    p = table()
    r = (26, 22, 352, 412)
    sheet(p, r, 9)
    heading(p, "Choose Location", r, 58)
    k = [(*albers(*w), *s) for s, w in KNOWN]
    a = np.array([[x, 1] for x, _, _, _ in k]), np.array([[y, 1] for _, y, _, _ in k])
    fx = np.linalg.lstsq(a[0], np.array([v[2] for v in k]), rcond=None)[0]
    fy = np.linalg.lstsq(a[1], np.array([v[3] for v in k]), rcond=None)[0]
    at = lambda lon, lat: ((lambda q: ((q[0] * fx[0] + fx[1]) * K * 2, (q[1] * fy[0] + fy[1]) * K * 2))(albers(lon, lat)))
    for s, w in KNOWN:
        q = at(*w)
        print("pin", s, "map", [round(v / K / 2) for v in q])
    big = Image.new("RGBA", (640 * K * 2, 480 * K * 2))
    d = ImageDraw.Draw(big)
    # Those that have areas in `maps.py`
    code = (pathlib.Path(__file__).parent / "maps.py").read_text(encoding="utf8")
    has = {a for a in re.findall(r'^    \("([A-Z]{2})-[\w-]+", "\1"', code, re.M)}
    open_ = {REGIONS[a] for a in has}
    land = []
    for f in json.loads((ART / "map/states.geojson").read_text(encoding="utf8"))["features"]:
        n = f["properties"]["name"]
        if f["properties"].get("iso_a2") != "US" or n in ("Alaska", "Hawaii"):
            continue
        g = f["geometry"]
        for poly in [g["coordinates"]] if g["type"] == "Polygon" else g["coordinates"]:
            land.append((n, [at(*c[:2]) for c in poly[0]]))
    box = [min(q[0] for _, l in land for q in l), min(q[1] for _, l in land for q in l), max(q[0] for _, l in land for q in l), max(q[1] for _, l in land for q in l)]
    print("map", [round(v / K / 2) for v in box])
    for n, l in land:
        d.polygon(l, fill=(196, 116, 48, 235) if n in open_ else (150, 142, 92, 225))
    for n, l in land:
        d.line(l + l[:1], fill=(92, 62, 34, 255), width=3 * K // 2 * 2, joint="curve")
    big = big.resize(p.size, Image.LANCZOS)
    n = noise(*p.size, 9, 40) * 40 + noise(*p.size, 40, 41) * 30
    b = np.asarray(big).astype("float32").copy()
    b[..., :3] = np.clip(b[..., :3] + n[..., None], 0, 255)
    big = Image.fromarray(b.astype("uint8"), "RGBA")
    p.paste(big, (0, 0), big)
    write(p, "The marked states are open for hunting.", (189, 366), TEXT(10.5, 500), INK)
    sheet(p, (396, 26, 616, 256), 10)
    field(p, (408, 50, 604, 76))
    sheet(p, (396, 264, 616, 390), 11, tacks=False)
    return save(p, "location")


def dialog(name, title, lines=(), edit=False):
    im = Image.new("RGB", (379 * K, 210 * K), (60, 36, 18))
    wood = cover(ImageEnhance.Brightness(PLANK).enhance(0.62), im.size)
    im.paste(wood)
    d = ImageDraw.Draw(im)
    d.rectangle((0, 0, im.width - 1, im.height - 1), outline=(24, 12, 4), width=2 * K)
    sheet(im, (12, 12, 367, 198), len(name) + 30)
    heading(im, title, (12, 12, 367, 198), 40, 18)
    for i, t in enumerate(lines):
        write(im, t, (189, 74 + i * 19 - (len(lines) - 1) * 4), TEXT(13), INK)
    if edit:
        field(im, (56, 70, 322, 96))
    return save(im, name)


def results():
    im = Image.new("RGB", (500 * K, 378 * K))
    im.paste(cover(ImageEnhance.Brightness(PLANK).enhance(0.62), im.size))
    ImageDraw.Draw(im).rectangle((0, 0, im.width - 1, im.height - 1), outline=(24, 12, 4), width=2 * K)
    r = (14, 14, 486, 364)
    sheet(im, r, 50)
    heading(im, "After the Hunt", r, 48, 20)
    return save(im, "results")


def wrap(d, text, f, width):
    lines, line = [], ""
    for w in text.split():
        t = (line + " " + w).strip()
        if d.textlength(t, f) > width * K and line:
            lines.append(line)
            t = w
        line = t
    return lines + [line]


def help_():
    p = table()
    r = (22, 14, 618, 474)
    sheet(p, r, 60)
    heading(p, "How to Play", r, 44, 22)
    d = ImageDraw.Draw(p)
    left = [
        ("Before the hunt", "Create a hunter first. In the lodge you choose a place, a season, a time of day, a weapon and what goes into your pack."),
        ("Know your weapon", "Every weapon shoots differently. Try it out on the target range before you rely on it in the woods."),
        ("Mind the wind", "Deer smell you long before they see you. Come at them against the wind, and use cover scent."),
        ("Be quiet", "Running scares deer from far away. Walk, crouch, stop often and watch. Calls, rattling antlers, scents and a decoy can bring a buck to you."),
        ("One good shot", "Wait until the deer stands sideways and aim behind the shoulder. A wounded deer leaves a trail of blood: follow it, and walk up to the deer to add it to your trophy room."),
    ]
    y = 72
    for t, b in left:
        write(p, t, (46, y), BOLD(12.5, 800), RED, "ls")
        for line in wrap(d, b, TEXT(11, 500), 262):
            y += 14
            write(p, line, (46, y), TEXT(11, 500), INK, "ls")
        y += 24
    x = 336
    write(p, "Keys", (x, 72), BOLD(12.5, 800), RED, "ls")
    write(p, "Change them in the settings.", (x, KEYS_Y + HELP_ROWS * KEYS_H + 14), TEXT(10.5, 700), (128, 42, 24), "ls")
    return save(p, "help")


# The game writes the list, with the player's own keys (help in keys.rs).
HELP_ROWS = 23
KEYS_Y, KEYS_H = 78, 16


def credits():
    p = wide(MEADOW, "meadow", 0.18)
    r = (120, 22, 520, 400)
    sheet(p, r, 70)
    heading(p, "Credits", r, 54, 22)
    y = 84
    for t, lines in (
        ("Rebuilt for today's PCs by", ["i2ichardt, with Claude"]),
        ("Voice and sound effects", ["Made for this version with ElevenLabs"]),
        ("Pictures in the menus", ["Made for this version with Google Gemini", "Map: Natural Earth"]),
        ("Deer", ["Made with Meshy, CC BY 4.0"]),
        ("Lettering", ["Alfa Slab One by JM Sole, Bitter by Sol Matas,", "Roboto Slab by Christian Robertson"]),
        ("The original Deer Hunter II, 1998", ["Sunstorm Interactive and WizardWorks.", "This version is not made or endorsed by them."]),
    ):
        write(p, t, (320, y), BOLD(12.5, 800), RED)
        for l in lines:
            y += 15
            write(p, l, (320, y), TEXT(11.5, 500), INK)
        y += 23
    return save(p, "credits")


def tribute():
    """The sign over the fireplace: the original has its makers' name carved into a tree there."""
    im = art("tribute").convert("RGB")
    a = np.asarray(im).astype(float)
    # It was painted on green.
    green = np.clip((a[..., 1] - np.maximum(a[..., 0], a[..., 2])) / 60, 0, 1)
    a[..., 1] = np.minimum(a[..., 1], np.maximum(a[..., 0], a[..., 2]))
    im = Image.fromarray(np.dstack([a, 255 * (1 - green)]).round().astype(np.uint8))
    im = im.crop(im.getchannel("A").point(lambda v: 255 if v > 128 else 0).getbbox())
    im = im.resize((TRIBUTE[2], round(TRIBUTE[2] * im.height / im.width)), Image.LANCZOS)
    # As dark as the stones at the top, where little light comes.
    shade = Image.linear_gradient("L").resize(im.size).point(lambda v: round(150 + v * 0.33))
    rgb = ImageChops.multiply(im.convert("RGB"), Image.merge("RGB", [shade] * 3))
    rgb.putalpha(im.getchannel("A"))
    return rgb


# Where it hangs in the wide picture, and how wide it is.
TRIBUTE = (1290, 44, 240)


def fire(im):
    """What the shader needs to move the flames (FIRE in overlay.wgsl), from the wide picture. Four
    parts side by side: the place without flames, the picture, where the light of the fire falls,
    and where flames may be, embers are and the painted flames are."""
    x0, y0, x1, y1 = FIRE
    a = np.asarray(im.convert("RGB").crop(FIRE)).astype(float)
    yy, xx = np.mgrid[y0:y1, x0:x1]
    # The flames above the logs: the edge of the log below, the stones to the right.
    log = np.interp(xx[0], [1362, 1366, 1390, 1442, 1446], [790, 787, 780, 766, 764])
    above = np.clip(log[None] - yy, 0, 1) * np.clip(1441.5 - xx, 0, 1) * np.clip((xx - 1346) / 6, 0, 1) * np.clip((yy - 628) / 24, 0, 1)
    r, g, b = np.moveaxis(a, -1, 0)
    hot = np.clip((r + 0.6 * g - 215) / 90, 0, 1) * (above > 0)
    hot = blur(np.maximum(hot, grow(hot, 4)), 1.2)
    # Behind the flames goes on what is around them.
    keep = (1 - hot) * (above > 0) * np.clip((750 - yy) / 20, 0.02, 1)
    plate, weight = np.zeros_like(a), np.zeros_like(hot)
    for s in (3, 7, 16, 40):
        w = blur(keep, s)
        part = np.dstack([blur(a[..., c] * keep, s) for c in range(3)])
        k = (1 - weight) * np.clip(w * 6, 0, 1)
        plate += (part / np.maximum(w, 1e-6)[..., None]) * k[..., None]
        weight += k
    plate /= np.maximum(weight, 1e-6)[..., None]
    rough = np.random.default_rng(3).normal(0, 5, hot.shape)
    plate = plate + blur(rough, 0.7)[..., None] * 1.5
    plate = np.clip(a + (plate - a) * (hot * (above >= 1))[..., None], 0, 255)
    hot = hot * (above > 0)
    # The edges of the flames have the color of the flames, not of the wall, or moved ones get rims.
    sure = np.clip(hot * 2 - 1, 0, 1) + 1e-4
    near = np.dstack([blur(a[..., c] * sure, 2.5) for c in range(3)]) / blur(sure, 2.5)[..., None]
    flames = near + (a - near) * np.clip(hot * 2 - 1, 0, 1)[..., None]
    # They go on behind the stones, or a gap would open there.
    edge = 1441 - x0
    for i in range(edge, min(a.shape[1], 2 * edge)):
        if 2 * edge - 1 - i >= 0:
            flames[:, i], hot[:, i] = flames[:, 2 * edge - 1 - i], hot[:, 2 * edge - 1 - i]
    # Where light falls: near the fire, on what is lit warmly already.
    far = np.hypot((xx - 1415) / 1.35, yy - 770)
    warm = np.clip((r - b) / 110, 0, 1) * np.clip(r / 150, 0, 1)
    light = np.clip(1 - far / 230, 0, 1) ** 1.2 * (0.35 + 0.65 * blur(warm, 2))
    border = np.minimum.reduce([xx - x0, x1 - 1 - xx, yy - y0, y1 - 1 - yy])
    light *= np.clip(border / 40, 0, 1)
    # Embers, and the small flames between the logs, only glow.
    glow = blur(np.clip((r - 1.35 * b - 60) / 90, 0, 1) * (yy > 765) * (xx > 1340) * (xx < 1462) * (yy < 885), 1.0) * (1 - above)
    places = np.dstack([above * 255, glow * 255, hot * 255])
    parts = [plate, flames, np.dstack([light * 255] * 3), places]
    Image.fromarray(np.concatenate(parts, 1).round().clip(0, 255).astype(np.uint8)).save(OUT / "main-fire.png", optimize=True)


def blur(a, s):
    n = math.ceil(3 * s)
    k = np.exp(-0.5 * (np.arange(-n, n + 1) / s) ** 2)
    for axis in (0, 1):
        a = np.apply_along_axis(lambda v: np.convolve(np.pad(v, n, "edge"), k / k.sum(), "valid"), axis, a)
    return a


def grow(a, n):
    im = Image.fromarray((a * 255).astype(np.uint8)).filter(ImageFilter.MaxFilter(2 * n + 1))
    return np.asarray(im) / 255


# The part of the wide picture that the fire changes.
FIRE = (1140, 560, 1640, 960)


def main_page():
    im = art("main").convert("RGB")
    all_ = 1280 + 2 * SIDE
    h = im.width * 480 / all_
    top = (im.height - h) * 0.42
    im = im.crop((0, round(top), im.width, round(top + h))).resize((all_ * K, 480 * K), Image.LANCZOS)
    sign = tribute()
    shadow(im, sign, TRIBUTE[:2], 10, 0.8)
    im.paste(sign, TRIBUTE[:2], sign)
    fire(im)
    p = im.crop((SIDE * K, 0, (SIDE + 1280) * K, 480 * K))
    # The name of the game, burnt into the wall beside the fireplace.
    board = Image.new("RGBA", (400 * K, 128 * K))
    wood = cover(ImageEnhance.Brightness(PLANK).enhance(0.55), board.size)
    m = Image.new("L", board.size)
    ImageDraw.Draw(m).rounded_rectangle((0, 0, board.width - 1, board.height - 1), 9 * K, fill=255)
    board.paste(wood, (0, 0), m)
    d = ImageDraw.Draw(board)
    d.rounded_rectangle((5 * K, 5 * K, board.width - 5 * K, board.height - 5 * K), 6 * K, outline=(206, 160, 92, 220), width=K)
    for t, y, s in (("DEER HUNTER", 48, 43), ("II", 98, 38)):
        f = SLAB(s)
        d.text((200 * K + 2 * K, y * K + 3 * K), t, font=f, fill=(16, 7, 2, 235), anchor="mm")
        d.text((200 * K, y * K), t, font=f, fill=CREAM, anchor="mm")
    for s in (-1, 1):
        d.line((200 * K + s * 34 * K, 99 * K, 200 * K + s * 150 * K, 99 * K), fill=(206, 160, 92, 255), width=2 * K)
    at = (866 * K, 12 * K)
    shadow(p, board, at, 8, 0.75)
    p.paste(board, at, board)
    # The buttons too: what is beside the page is seen while it moves.
    w = im.copy()
    w.paste(p, (SIDE * K, 0))
    for n, (f, _, x) in enumerate(MAIN):
        nor = Image.open(ASSETS / button(f, x, MAIN_SIZE, 15.5)[0]).convert("RGBA")
        w.paste(nor, ((SIDE + MAIN_AT[0]) * K, (MAIN_AT[1] + MAIN_STEP * n) * K), nor)
    WIDE_ONES["main"] = save(w, "main-wide")
    return save(p, "main")


MAIN = [("start", 1000, "Start a Hunt"), ("how", 1001, "How to Play"), ("settings-button", 1002, "Settings"), ("credits-button", 1003, "Credits"), ("leave", 1004, "Leave Game")]
MAIN_AT, MAIN_STEP, MAIN_SIZE = (1127, 168), 47, (144, 38)


def settings(tab):
    """The page of a tab: the paper, and that tab in front."""
    p = table()
    r = (56, 20, 584, 408)
    sheet(p, r, 80)
    heading(p, "Settings", r, 48, 22)
    d = ImageDraw.Draw(p)
    y = (TAB_Y + TAB[1] - 1) * K
    d.line((76 * K, y, 564 * K, y), fill=(150, 104, 62), width=K)
    x = TABS[tab]
    d.rounded_rectangle((x * K, (TAB_Y - 1) * K, (x + TAB[0]) * K, y + 4 * K), 5 * K, fill=(150, 104, 62))
    d.rounded_rectangle(((x + 1) * K, TAB_Y * K, (x + TAB[0] - 1) * K, y + 4 * K), 4 * K, fill=(250, 236, 204))
    d.rectangle((x * K, y + K, (x + TAB[0]) * K, y + 5 * K), fill=(238, 220, 178))
    write(p, ("Game", "Controls")[tab], (x + TAB[0] / 2, TAB_Y + TAB[1] / 2), BOLD(13, 800), RED)
    if tab == 0:
        for i in range(1, ROWS):
            y = ROW_Y + i * ROW_H
            d.line((84 * K, (y - 9) * K, 556 * K, (y - 9) * K), fill=(196, 168, 124), width=1)
    else:
        d.line((320 * K, (KEY_Y + 2) * K, 320 * K, (KEY_Y + COLUMN * KEY_H - 4) * K), fill=(196, 168, 124), width=1)
        write(p, "Choose one to change it. Esc or Start leaves it as it is.", (320, 389), TEXT(10.5, 600), (92, 52, 20))
    return save(p, ("settings", "controls")[tab])


ROWS, ROW_Y, ROW_H = 7, 112, 40
TAB, TAB_Y, TABS = (110, 25), 68, (206, 324)
# Rows of keys on the controls page, as many as in keys.rs, and in each column.
KEYS, COLUMN = 25, 13
KEY_Y, KEY_H, KEY = 102, 21, (108, 20)


def keycap():
    """The field with a key on the controls page: as it is, pressed, and with the mouse on it."""
    w, h = KEY[0] * K, KEY[1] * K
    all_ = []
    for state, fill, line in (("nor", (250, 238, 210), (110, 70, 34)), ("push", (255, 214, 120), (128, 42, 24)), ("foc", (255, 246, 222), (176, 98, 28))):
        im = Image.new("RGBA", (w * 4, h * 4))
        d = ImageDraw.Draw(im)
        d.rounded_rectangle((2, 2, w * 4 - 3, h * 4 - 3), 16 * K, fill=(*line, 255))
        d.rounded_rectangle((6, 6, w * 4 - 7, h * 4 - (7 if state == "push" else 16)), 14 * K, fill=(*fill, 255))
        all_.append(save(im.resize((w, h), Image.LANCZOS), f"key-{state}"))
    return all_


def letters():
    """Cells of 15x15, 8 across, from the space on."""
    c = 15 * K
    im = Image.new("RGBA", (8 * c, 12 * c))
    f = TEXT(12, 600)
    base = 11.2 * K
    for i in range(1, 95):
        t = Image.new("L", (c * 2, c))
        left = ImageDraw.Draw(t).textbbox((0, base), chr(32 + i), font=f, anchor="ls")[0]
        ImageDraw.Draw(t).text((-left, base), chr(32 + i), font=f, fill=255, anchor="ls")
        t = t.crop((0, 0, c, c))
        g = Image.new("RGBA", (c, c), (*INK, 0))
        g.putalpha(t)
        # The space after a letter is part of it.
        w = t.point(lambda v: 255 if v > 40 else 0).getbbox()[2]
        for x in range(w, min(c, w + K // 2)):
            g.putpixel((x, 0), (*INK, 41))
        im.paste(g, (i % 8 * c, i // 8 * c))
    im.save(OUT / "letters.png", optimize=True)


def cursor():
    """A brass arrow that points at (3, 4)."""
    k = 8
    s = Image.new("RGBA", (32 * K * k, 32 * K * k))
    q = [(3, 4), (3, 25), (8.2, 20.2), (11.8, 28), (15.4, 26.4), (11.9, 18.9), (18.8, 18.4)]
    u = K * k
    sh = Image.new("RGBA", s.size)
    ImageDraw.Draw(sh).polygon([((x + 1.5) * u, (y + 2) * u) for x, y in q], fill=(0, 0, 0, 130))
    s = Image.alpha_composite(s, sh.filter(ImageFilter.GaussianBlur(u)))
    d = ImageDraw.Draw(s)
    p = [(x * u, y * u) for x, y in q]
    d.polygon(p, fill=(248, 214, 140, 255))
    d.line(p + p[:2], fill=(58, 30, 10, 255), width=round(1.5 * u), joint="curve")
    s.resize((32 * K, 32 * K), Image.LANCZOS).save(OUT / "cursor.png", optimize=True)


# ---------------------------------------------------------------- what is where

def at(x, y, w, h):
    return [x, y, x + w, y + h]


def b(id_, rect, pictures):
    return {"class": "SButton", "id": id_, "rect": rect, "pictures": pictures}


def many(id_, rect, pictures):
    return {"class": "SMultiImage", "id": id_, "rect": rect, "pictures": pictures}


def t(id_, rect, style=0, text=""):
    return {"class": "STextCtrl", "id": id_, "rect": rect, "style": style, "text": text}


def page(picture, children, size=(640, 480)):
    return {"rect": [0, 0, *size], "text": "", "pictures": [picture], "children": children}


def chosen(place, season, time, weapon, slots):
    nor = lambda all_: [v[0] for v in all_]
    xs = (421, 479, 537)
    return [t(place, [425, 69, 588, 89]), many(season, at(419, 123, 86, 22), nor(SEASONS)), many(time, at(508, 123, 86, 22), nor(TIMES)),
            many(weapon, at(410, 166, 193, 54), GUNS)] + [many(slots + i, at(xs[i % 3], 236 + i // 3 * 58, 55, 55), ITEMS) for i in range(6)] + [
            b(15, at(0, 481, 113, 55), [DECOY]), b(16, at(150, 481, 55, 113), [STAND])]


# Texts whose places aren't in the original's list: names, descriptions, values.
TITLE, ABOUT = 90, 91


def menus():
    big = lambda x, y: at(x, y, *WIDE)
    lines = [t(201, [60, 96, 310, 116])] + [t(202 + i, at(73, 138 + 23 * i, 225, 20)) for i in range(8)]
    m = {}
    m["IntroScreen-Intro--14-0"] = page(main_page(), [b(i, at(MAIN_AT[0], MAIN_AT[1] + MAIN_STEP * n, *MAIN_SIZE), button(f, x, MAIN_SIZE, 15.5)) for n, (f, i, x) in enumerate(MAIN)], (1280, 480))
    m["HelpScreen-Help--14-0"] = page(help_(), [t(first + n, [x, KEYS_Y + n * KEYS_H + 2, end, KEYS_Y + n * KEYS_H + 20]) for first, x, end in ((960, 336, 456), (900, 464, 604)) for n in range(HELP_ROWS)] + [b(1, [536, 442, 593, 467], button("ok-small", "OK", (57, 25), 13))])
    m["GameCreditsScreen-gc--14-0"] = page(credits(), [b(1, at(230, 420, *WIDE), TO_MAIN)])
    m["ChooseHunterScreen-ch--14-0"] = page(hunters(), [
        b(2006, at(236, 345, 37, 25), LEFT), b(2005, at(279, 345, 37, 25), RIGHT), b(2000, big(415, 54), button("new-hunter", "New Hunter", WIDE, 16)),
        b(2001, big(415, 109), button("delete-hunter", "Delete Hunter", WIDE, 16)), b(2002, big(415, 164), button("trophy-room", "Trophy Room", WIDE, 16)),
        b(2003, big(71, 418), BACK), b(2004, big(415, 418), CONTINUE)] + lines)
    m["TrophyRoomScreen-tr--14-0"] = page(trophies(), [
        b(3001, big(417, 417), DONE), b(3000, at(63, 358, 70, 26), button("delete", "Delete", (70, 26), 12.5)), b(3002, at(140, 358, 92, 26), button("save-picture", "Save Picture", (92, 26), 11.5)), b(3003, at(281, 358, 37, 25), RIGHT), b(3004, at(239, 358, 37, 25), LEFT),
        t(65535, [57, 123, 329, 143], 1, "Statistics"), many(17, at(394, 40, 226, 253), MOUNTS)])
    m["HuntingLodgeScreen-hl--14-0"] = page(lodge(), [b(i, at(96, 90 + 53 * n, *WIDE), button(f, x, WIDE, 16)) for n, (f, i, x) in enumerate(
        (("choose-weapon", 4001, "Weapon"), ("choose-location", 4002, "Location"), ("choose-gear", 4003, "Accessories"), ("range", 4000, "Target Range")))]
        + [b(4004, big(71, 418), TO_MAIN), b(4005, big(415, 418), button("go-hunting", "Go Hunting", WIDE, 17))] + chosen(4007, 4008, 4015, 4006, 4009))
    m["ChooseWeaponScreen-cw--14-0"] = page(chooser("weapon", "Choose Weapon", 6, 0), [
        b(7000, big(417, 418), DONE), b(7001, at(236, 345, 37, 25), LEFT), b(7002, at(279, 345, 37, 25), RIGHT), b(7012, at(54, 344, 70, 26), button("use", "Use", (70, 26), 13)),
        many(12, at(90, 131, 193, 54), GUNS), t(TITLE, [58, 97, 314, 117]), t(ABOUT, [62, 208, 312, 328])] + chosen(7004, 7005, 7013, 7003, 7006))
    m["ChooseEquipmentScreen-ce--14-0"] = page(chooser("equipment", "Accessories", 7, 0), [
        b(5002, big(417, 418), DONE), b(5003, at(236, 345, 37, 25), LEFT), b(5004, at(279, 345, 37, 25), RIGHT),
        b(5000, at(128, 344, 70, 26), button("add", "Add", (70, 26), 13)), b(5001, at(54, 344, 70, 26), button("remove", "Remove", (70, 26), 12)),
        many(5014, at(158, 131, 55, 55), ITEMS), t(TITLE, [58, 97, 314, 117]), t(ABOUT, [62, 208, 312, 328])] + chosen(5006, 5007, 5015, 5005, 5008))
    m["ChooseLocationScreen-cl--14-0"] = page(location(), [
        b(6000, big(417, 418), DONE), b(6002, at(239, 378, 37, 25), LEFT), b(6001, at(281, 378, 37, 25), RIGHT)]
        + [b(6003 + i, at(414, y, 86, 22), SEASONS[i]) for i, y in enumerate((279, 316, 353))] + [b(6006 + i, at(514, y, 86, 22), TIMES[i]) for i, y in enumerate((279, 316, 353))]
        + [b(13, [51, 484, 63, 496], PIN), t(TITLE, [416, 56, 600, 74]), t(ABOUT, [414, 84, 602, 246])])
    yes, no = button("yes", "Yes", (144, 36), 15), button("no", "No", (144, 36), 15)
    ok, cancel = button("ok", "OK", (144, 36), 15), button("cancel", "Cancel", (144, 36), 15)
    small = (379, 210)
    ask = lambda: [b(1, at(34, 139, 144, 36), yes), b(2, at(196, 139, 144, 36), no)]
    m["CreateHunterDialog-nh--11-0"] = page(dialog("dialog-new", "Name Your Hunter", edit=True), [b(1, at(37, 127, 144, 36), ok), b(2, at(197, 127, 144, 36), cancel), {"class": "SEditBox", "id": 300, "rect": [60, 74, 317, 91]}], small)
    m["IdenticalHunterDialog-ih--11-0"] = page(dialog("dialog-same", "Name Taken", ("Another hunter already has this name.", "Please choose a different one.")), [b(1, at(117, 139, 144, 36), ok)], small)
    m["DeleteHunterDialog-dh--11-0"] = page(dialog("dialog-hunter", "Delete Hunter?", ("This hunter and all of their trophies", "will be gone for good.")), ask(), small)
    m["DeleteTrophyDialog-dt--11-0"] = page(dialog("dialog-trophy", "Delete Trophy?", ("This trophy will be gone for good.",)), ask(), small)
    m["HuntResultsDialog-hr--11-0"] = page(results(), [b(1, at(160, 318, 180, 40), DONE)], (500, 378))
    rows = []
    for i in range(ROWS):
        y = ROW_Y + i * ROW_H
        rows += [t(800 + i, [88, y + 5, 330, y + 24]), b(810 + 2 * i, at(350, y, 37, 25), LEFT), t(830 + i, [390, y + 5, 506, y + 24], 1), b(811 + 2 * i, at(509, y, 37, 25), RIGHT)]
    tab = lambda i, id_, name, text: b(id_, at(TABS[i], TAB_Y - 1, TAB[0], TAB[1] - 1), button(name, text, (TAB[0], TAB[1] - 1), 13))
    m["SettingsScreen-st--14-0"] = page(settings(0), rows + [tab(1, 864, "to-controls", "Controls"), b(861, big(71, 418), button("original", "Play the Original", WIDE, 15)), b(860, big(393, 418), DONE)])
    keys, cap = [], keycap()
    for i in range(KEYS):
        x, y = (76, 330)[i // COLUMN], KEY_Y + i % COLUMN * KEY_H
        keys += [t(900 + i, [x, y + 1, x + 124, y + 20]), b(930 + i, at(x + 126, y, *KEY), cap), t(960 + i, [x + 126, y + 1, x + 126 + KEY[0], y + 20], 1)]
    m["ControlsScreen-co--14-0"] = page(settings(1), keys + [tab(0, 863, "to-game", "Game"), b(862, big(71, 418), button("usual-keys", "Usual Keys", WIDE, 16)), b(860, big(393, 418), DONE)])
    for n, v in m.items():
        if "Screen" in n:
            v["text"] = WIDE_ONES[{"IntroScreen-Intro--14-0": "main", "GameCreditsScreen-gc--14-0": "meadow", "TrophyRoomScreen-tr--14-0": "wall"}.get(n, "table")]
    clean = lambda v: {k: clean(w) if isinstance(w, dict) else [clean(c) for c in w] if k == "children" else w for k, w in v.items() if w not in ("", [], 0) or k == "rect"}
    body = ",\n".join(f"  {json.dumps(n)}: {{\n    \"rect\": {json.dumps(p['rect'])}, \"text\": {json.dumps(p['text'])}, \"pictures\": {json.dumps(p['pictures'])},\n    \"children\": [\n" + ",\n".join("      " + json.dumps(clean(c)) for c in p["children"]) + "\n    ]\n  }" for n, p in m.items())
    (ASSETS / "menus.json").write_text("{\n" + body + "\n}\n", newline="\n")


letters()
cursor()
menus()
