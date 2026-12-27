"""Objects: what `objects_blender.py` makes, as the game's models, and the targets."""

import ast
import math
import os
import pathlib
import shutil
import struct
import subprocess
import tempfile

import numpy as np
from PIL import Image, ImageDraw

import fine

BLENDER = os.environ.get("BLENDER") or shutil.which("blender") or "C:/Program Files/Blender Foundation/Blender 5.2/blender.exe"
# Of the world's units in a foot. The ground has 8, but the game draws everything that stands on
# it smaller: the hunter's eyes are 22 high.
FOOT = 4.0


# How high the lower edge and the ridge of the roof are over the rooms one can go into.
ROOFS = {"Barn": (12.5, 26.8), "Cabin": (8.9, 14.5), "Farmhouse": (8.4, 15.6), "FireTower": (52.6, 55.4), "StoneShelter": (7.3, 12.5), "TrapperCabin": (7.2, 14.6), "MineEntrance": (8.3, 8.5), "FishingShack": (10.0, 17.3), "LineShack": (9.1, 13.7), "Bunkhouse": (10.2, 15.9)}


def openings():
    """Where the sun comes into the barn and the cabin, and their lamps, in feet: the same places as
    in `objects_blender.py`. For the walls at the lowest x, the highest x, the lowest y, the highest y."""
    tree = ast.parse((pathlib.Path(__file__).parent / "objects_blender.py").read_text(encoding="utf8"))
    of = {n.targets[0].id: ast.literal_eval(n.value) for n in tree.body if isinstance(n, ast.Assign) and getattr(n.targets[0], "id", "") in ("GAPS_FRONT", "GAPS_SIDE", "CABIN_FRONT", "CABIN_SIDE")}
    side = lambda s: [(y, 6.9, 1.3, 1.4) for y in (-13, 0, 13)] + [(-y * s, z, 0.045, h / 2) for y, z, h in of["GAPS_SIDE"]]
    front = lambda k, door: [door] + [(x, z, 0.045, h / 2) for x, z, h in of["GAPS_FRONT"][k]]
    cabin = lambda walls, s: [((a + b) / 2, (c + d) / 2, (b - a) / 2, (d - c) / 2) for w, a, b, c, d in walls if w == s]
    return {
        "Barn": {"holes": [side(-1), side(1), front(0, (-3.1, 6.0, 3.15, 5.4)), front(1, (-3.2, 4.7, 2.2, 3.9))], "lamps": [(0, 0, 9.3, 1.0), (-8.3, -10.7, 8.5, 1.0)]},
        "Cabin": {"holes": [cabin(of["CABIN_SIDE"], -1), cabin(of["CABIN_SIDE"], 1), cabin(of["CABIN_FRONT"], -1), cabin(of["CABIN_FRONT"], 1)], "lamps": [(0.6, 1.7, 4.24, 0.7), (-6, -2.6, 7.12, 0.6)]},
    }


# Those that are only a few on the whole map, see `places_blender.py`.
PLACES = ("FireTower", "Farmhouse", "FarmhouseInside", "RuinedCabin", "StoneShelter", "TrapperCabin", "TrapperCabinInside", "MineEntrance", "LogBridge", "FishingShack", "FishingShackWalls", "FishingShackInside", "FishingShackDeck", "FishingShackBoat", "Windmill", "WindmillHead", "WindmillWheel", "StoneTank", "LineShack", "LineShackInside", "CedarFence", "Bunkhouse", "BunkhouseRoof", "BunkhouseInside", "DonkeyEngine", "Trestle", "TrestleDeck")


def d2m(path, v, t, uv, close=None, kind=None):
    """`close`: where each corner is in the fine picture that `kind` names, see `fine.py`."""
    out = (b"D2MS" if close is None else b"D2MF") + struct.pack("<II", len(v), len(t)) + v.astype("<f4").tobytes()
    row = np.zeros(len(t), np.dtype([("v", "<u2", 3), ("x", "<u2"), ("uv", "<f4", 6)]))
    row["v"], row["uv"] = t, uv.reshape(-1, 6)
    if close is not None:
        row["x"] = kind
    path.write_bytes(out + row.tobytes() + (b"" if close is None else close.reshape(-1, 6).astype("<f4").tobytes()))


def convert(raw, folder, name, to=None):
    """`to`: another name in the game."""
    m = np.load(raw / f"{name}.npz")
    name = to or name
    v, t, uv = m["v"].copy(), m["t"], m["uv"].copy()
    if name == "BarnInside":
        # The top bales under the eaves stay below the roof.
        out = np.abs(v[:, 0]) > 12.5
        v[out, 2] = np.minimum(v[out, 2], 17.58 - 1.22 * (np.abs(v[out, 0]) - 12.5))
    assert len(v) < 65536, name
    uv[..., 1] = 1 - uv[..., 1]
    d2m(folder / f"objects/{name}.d2m", v, t, uv, *((m["fine"], m["kind"]) if "fine" in m else ()))
    inside = name.endswith("Inside") and name != "TruckInside"
    if inside:
        # How light it is there goes into the alpha channel, since the sun comes on top of it.
        # Eyes get used to the dark, so it is less so than it would be.
        light = np.maximum(m["shade"], 1e-4)
        much = (light * (0.3, 0.59, 0.11)).sum(2)
        c = np.clip(m["color"], 0, 1) * (light / much[..., None]) ** 0.36
        # Strong colours would look like toys there.
        c = c * 0.76 + 0.24 * (c * (0.3, 0.59, 0.11)).sum(2)[..., None]
        c = np.clip(c, 0, 1)
        m = {"color": c, "light": np.clip((0.04 + 1.3 * much ** 0.66 if name == "BarnInside" else 0.02 + 1.7 * much ** 0.85 if name == "CabinInside" else 0.42 + 0.9 * much ** 0.6 if name == "MineEntrance" else 0.15 + 1.15 * much ** 0.5), 0.03, 1)}
    else:
        c = np.clip(m["color"], 0, 1) * (0.3 + 0.7 * np.clip(m["shade"], 0, 1))
    n = len(c) // 2
    c = c.reshape(n, 2, n, 2, 3).mean((1, 3))
    # What shines is in the alpha channel: 255 is dull.
    dull = 255 - 110 * np.clip(m["gloss"], 0, 1).reshape(n, 2, n, 2).mean((1, 3)) if "gloss" in m else None
    if inside:
        dull = 255 * m["light"].reshape(n, 2, n, 2).mean((1, 3))
    # The game's shader brightens objects, because the original's were painted dark.
    c = (c / 1.35) ** (1 / 0.85)
    c = np.where(c < 0.0031308, c * 12.92, 1.055 * np.maximum(c, 1e-9) ** (1 / 2.4) - 0.055)
    c = c * 255
    if dull is not None:
        c = np.dstack([c, dull])
    Image.fromarray(c.round().astype("u1")).save(folder / f"objects/{name}.png", optimize=True)


# ---- Targets: 30 units wide and high. `range.rs` scores by places in the picture.

N, K = 512, 3


def board(paper):
    i = Image.new("RGBA", (N * K, N * K), (0, 0, 0, 0))
    d = ImageDraw.Draw(i)
    p = lambda *v: [x * N * K for x in v]
    for x in (0.12, 0.84):
        d.rectangle(p(x, 0.05, x + 0.04, 1.0), fill=(92, 70, 48, 255))
        d.rectangle(p(x + 0.028, 0.05, x + 0.04, 1.0), fill=(70, 52, 36, 255))
    d.rectangle(p(0.03, 0.09, 0.97, 0.91), fill=(122, 96, 66, 255))
    d.rectangle(p(0.05, 0.11, 0.95, 0.89), fill=paper)
    return i, d, p


def finish(i, folder, name):
    i = i.resize((N, N), Image.BOX)
    a = np.array(i, float)
    rng = np.random.default_rng(len(name))
    grain = np.array(Image.fromarray((rng.random((64, 64)) * 255).astype("u1")).resize((N, N), Image.BICUBIC)) / 255
    a[..., :3] *= (0.90 + 0.12 * grain)[..., None] * (0.98 + 0.04 * rng.random((N, N, 1)))
    Image.fromarray(np.clip(a, 0, 255).astype("u1")).save(folder / f"objects/{name}.png", optimize=True)


def ring(d, p, x, y, r, **k):
    d.ellipse(p(x - r, y - r, x + r, y + r), **k)


# A buck from its side, in the size of the board: x to the right, where its head is.
BODY = [(.20, .38), (.27, .345), (.40, .36), (.52, .345), (.60, .335), (.655, .27), (.69, .215), (.70, .185), (.735, .175), (.76, .195), (.80, .225), (.845, .245), (.85, .27), (.80, .285), (.765, .29), (.745, .33), (.715, .41), (.685, .485), (.66, .545), (.56, .565), (.42, .56), (.32, .565), (.235, .555), (.20, .50), (.185, .44)]
LEGS = [[(.22, .48), (.33, .52), (.285, .63), (.30, .72), (.285, .84), (.25, .84), (.262, .73), (.235, .64)], [(.30, .52), (.38, .54), (.345, .64), (.36, .73), (.35, .84), (.318, .84), (.325, .73), (.30, .64)], [(.565, .52), (.625, .54), (.605, .66), (.607, .84), (.573, .84), (.572, .67)], [(.63, .50), (.685, .46), (.665, .64), (.668, .84), (.636, .84), (.632, .66)]]


def buck(d, p, coat, belly, dark):
    poly = lambda pts, c: d.polygon([tuple(p(*q)) for q in pts], fill=c)
    for i, l in enumerate(LEGS):
        poly(l, tuple(int(v * (0.72 if i in (1, 2) else 0.95)) for v in coat) + (255,))
        x0, x1 = l[4][0], l[3][0]
        d.rectangle(p(min(q[0] for q in l if q[1] > .8), .822, max(q[0] for q in l if q[1] > .8), .84), fill=(30, 26, 22, 255))
    poly(BODY, coat + (255,))
    poly([(.33, .55), (.44, .545), (.56, .55), (.55, .567), (.42, .565), (.33, .57)], belly + (255,))
    poly([(.70, .30), (.745, .30), (.72, .40), (.695, .45)], belly + (255,))
    poly([(.195, .385), (.165, .43), (.17, .49), (.195, .46)], belly + (255,))
    poly([(.70, .20), (.665, .165), (.655, .135), (.69, .155), (.72, .185)], tuple(int(v * 0.85) for v in coat) + (255,))
    ring(d, p, .752, .222, .009, fill=(20, 16, 12, 255))
    ring(d, p, .845, .253, .010, fill=(24, 20, 18, 255))
    for beam in ([(.725, .18), (.70, .13), (.715, .075), (.77, .05), (.83, .06)], [(.712, .10), (.70, .055)], [(.742, .06), (.738, .02)], [(.785, .052), (.79, .015)]):
        d.line([tuple(p(*q)) for q in beam], fill=dark + (255,), width=int(0.013 * N * K), joint="curve")


def targets(folder):
    ink = (26, 26, 28, 255)
    # Rings: the middle and the outer edge as `range.rs` has them.
    i, d, p = board((222, 214, 192, 255))
    x, y, out = 0.496, 0.477, 0.254
    for k in range(10, 0, -1):
        r = out * k / 10
        ring(d, p, x, y, r, fill=ink if k <= 5 else (222, 214, 192, 255), outline=(222, 214, 192, 255) if k <= 5 else ink, width=5)
    ring(d, p, x, y, out / 10, fill=(178, 40, 30, 255))
    for a, b in ((.10, .16), (.90, .16), (.10, .84), (.90, .84)):
        ring(d, p, a, b, .018, fill=(178, 40, 30, 255))
    finish(i, folder, "TargetRings")
    # Grid
    i, d, p = board((226, 222, 206, 255))
    x, y, s = 0.484, 0.473, 0.072
    for k in range(-5, 6):
        w = 8 if k == 0 else 3
        c = (150, 44, 36, 255) if k == 0 else (110, 132, 150, 255)
        d.line(p(x + k * s, y - 5 * s, x + k * s, y + 5 * s), fill=c, width=w)
        d.line(p(x - 5 * s, y + k * s, x + 5 * s, y + k * s), fill=c, width=w)
    d.polygon([tuple(p(x + a * s, y + b * s)) for a, b in ((0, -.5), (.5, 0), (0, .5), (-.5, 0))], fill=(178, 40, 30, 255))
    finish(i, folder, "TargetGrid")
    # A deer on paper, with its heart at 0.555, 0.465 (the shoulder of BODY is there)
    i, d, p = board((206, 206, 178, 255))
    d.rectangle(p(.05, .80, .95, .89), fill=(150, 156, 112, 255))
    buck(d, p, (138, 100, 66), (206, 190, 162), (84, 64, 46))
    ring(d, p, .555, .465, .055, outline=(196, 60, 44, 255), width=5)
    ring(d, p, .555, .465, .012, fill=(196, 60, 44, 255))
    finish(i, folder, "TargetDeer")
    # One of foam, cut out. `range.rs` knows roughly where its body is: a little more to the left.
    i = Image.new("RGBA", (N * K, N * K), (0, 0, 0, 0))
    d = ImageDraw.Draw(i)
    q = lambda *v: [(x - (0.075 if j % 2 == 0 else 0)) * N * K for j, x in enumerate(v)]
    d.rectangle(q(.20, .965, .72, 1.0), fill=(70, 62, 44, 255))
    for x in (.262, .588, .648):
        d.rectangle(q(x, .83, x + .02, .97), fill=(60, 56, 50, 255))
    buck(d, q, (150, 112, 74), (212, 196, 168), (96, 76, 56))
    ring(d, q, .555, .465, .055, outline=(120, 86, 56, 255), width=4)
    finish(i, folder, "TargetFoam")


WHEELS = [(x, s * 0.80, 0.395, 0 if s > 0 else math.pi) for x in (1.65, -1.65) for s in (1, -1)]


# What the models say about themselves: where to climb, and what to lay a weapon on, in feet.
FEET = {
    "Barn": {"rests": [(s * 16.1, y, 5.6, 0.0 if s > 0 else math.pi, 0.8) for s in (-1, 1) for y in (-13, 0, 13)]},
    "Cabin": {"rests": [(x, s * 8.7, 3.72, s * math.pi / 2, 1.0) for s in (-1, 1) for x in (-7.2, 7.2)] + [(-12.2, -3.5, 3.72, math.pi, 1.0)]},
}


def blender(script, *what):
    run = subprocess.run([BLENDER, "-b", "--factory-startup", "--python", str(pathlib.Path(__file__).parent / script), "--", *what], capture_output=True, text=True)
    made = [l.split()[1:] for l in run.stdout.splitlines() if l.startswith("MADE")]
    for l in run.stdout.splitlines():
        if l.startswith(("WALK", "REST")):
            kind, name, what = l.split()
            FEET.setdefault(name, {})["decks" if kind == "WALK" else "rests"] = ast.literal_eval(what)
    if run.returncode or not made or "Traceback" in run.stderr + run.stdout:
        raise SystemExit(run.stdout[-3000:] + run.stderr[-3000:])
    print(made)
    return made


def truck(folder):
    """The truck's body, and its other parts, which can turn."""
    metre = FOOT / 0.3048
    textures, models, parts = {}, {}, []
    with tempfile.TemporaryDirectory() as raw:
        for name, *_ in blender("truck_blender.py", raw):
            own = "Truck" if name == "Body" else f"Truck{name}"
            convert(pathlib.Path(raw), folder, name, own)
            textures[f"Skin-{own}--5-0"] = {"file": f"objects/{own}.png"}
            models[f"Object-{own}--19-0"] = {"mesh": f"objects/{own}.d2m", "skin": f"Skin-{own}--5-0", "scale": round(metre, 4)}
            places = WHEELS if name == "Wheel" else [(*np.load(pathlib.Path(raw) / f"{name}.npz")["pivot"].tolist(), 0)]
            if name != "Body":
                parts += [{"model": f"Object-{own}--19-0", "at": [round(v * metre, 3) for v in at], "turn": round(turn, 4), "snow": name not in ("Wheel", "Trim", "Inside", "Glass", "Nose")} | ({"glass": True} if name == "Glass" else {}) for *at, turn in places]
    models["Object-Truck--19-0"]["parts"] = parts
    return textures, models


def pale(folder):
    """The same stones as pale limestone without moss, for dry country."""
    textures, models = {}, {}
    for name in ("Rock", "Boulder", "Slab"):
        a = np.asarray(Image.open(folder / f"objects/{name}.png").convert("RGB")).astype(float) / 255
        moss = np.clip((a[..., 1:2] - a[..., 2:3]) / np.maximum(a[..., 1:2], 0.02) * 2.2 - 0.35, 0, 1)
        grey = a.mean(2, keepdims=True) * (1 + 0.55 * moss)
        out = np.clip(grey * np.array([1.62, 1.45, 1.24]), 0, 0.80)
        Image.fromarray((out * 255).astype(np.uint8)).save(folder / f"objects/{name}Pale.png")
        textures[f"Skin-{name}Pale--5-0"] = {"file": f"objects/{name}Pale.png"}
        models[f"Object-{name}Pale--19-0"] = {"mesh": f"objects/{name}.d2m", "skin": f"Skin-{name}Pale--5-0", "scale": FOOT}
    return textures, models


def make(folder):
    if os.environ.get("ONLY") == "Pale":
        return pale(folder)
    only = os.environ.get("ONLY", "").split()
    (folder / "objects").mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory() as raw:
        rest = [n for n in only if n != "Truck" and n not in PLACES]
        made = blender("objects_blender.py", raw, *rest) if rest or not only else []
        rest = [n for n in only if n in PLACES]
        made += blender("places_blender.py", raw, *rest) if rest or not only else []
        for name, *_ in made:
            convert(pathlib.Path(raw), folder, name)
    targets(folder)
    textures, models = truck(folder) if "Truck" in only or not only else ({}, {})
    textures |= fine.make(folder)
    for name, *_ in made:
        textures[f"Skin-{name}--5-0"] = {"file": f"objects/{name}.png"}
        models[f"Object-{name}--19-0"] = {"mesh": f"objects/{name}.d2m", "skin": f"Skin-{name}--5-0", "scale": FOOT}
        own = models[f"Object-{name}--19-0"]
        if "decks" in FEET.get(name, {}):
            own["decks"] = [[[round(v * FOOT, 3) for v in p] for p in q] for q in FEET[name]["decks"]]
        if "rests" in FEET.get(name, {}):
            own["rests"] = [[round(v * (1 if k == 3 else FOOT), 4) for k, v in enumerate(q)] for q in FEET[name]["rests"]]
        if name in ROOFS:
            own["roof"] = [v * FOOT for v in ROOFS[name]]
        if name == "MineEntrance":
            own["tunnel"] = [v * FOOT for v in (-4.6, -6.4, 4.6, 15.0)]
        if name == "RangeShack":
            # On the benches
            own["parts"] = [{"model": "Object-RangeAmmo--19-0", "at": [x * FOOT, 2.42 * FOOT, 3.05 * FOOT], "snow": False} for x in (-10.5, 10.5)]
        if name in ("Barn", "Cabin"):
            light = openings()[name]
            own["light"] = {"holes": [[[round(v * FOOT, 3) for v in h] for h in wall] for wall in light["holes"]], "lamps": [[round(v * FOOT, 3) for v in l[:3]] + [l[3]] for l in light["lamps"]]}
        if name in ROOFS and name not in ("FireTower", "StoneShelter", "MineEntrance"):
            own |= {"parts": [{"model": f"Object-{name}Inside--19-0", "at": [0.0, 0.0, 0.0], "inside": True}]}
        if name == "Windmill":
            # What the wind turns, around the middle of the shaft
            own["parts"] = [{"model": f"Object-Windmill{part}--19-0", "at": [0.0, 0.0, 30.6 * FOOT], "snow": False, "wind": wind} for part, wind in (("Head", 1), ("Wheel", 2))]
        if name == "Bunkhouse":
            own["parts"].append({"model": "Object-BunkhouseRoof--19-0", "at": [0.0, 0.0, 0.0]})
        if name == "Trestle":
            own["parts"] = [{"model": "Object-TrestleDeck--19-0", "at": [0.0, 0.0, 0.0]}]
        if name == "FishingShack":
            own["parts"] += [{"model": f"Object-{name}{part}--19-0", "at": [0.0, 0.0, 0.0], "snow": False} for part in ("Walls", "Deck", "Boat")]
    for name, skin in (("Target1", "TargetDeer"), ("Target2", "TargetGrid"), ("Target3", "TargetRings"), ("Decoy1", "TargetFoam")):
        textures[f"Skin-{skin}--5-0"] = {"file": f"objects/{skin}.png"}
        models[f"Target Range-T_{name}--19-0"] = {"skin": f"Skin-{skin}--5-0"}
    if not only:
        more = pale(folder)
        textures, models = textures | more[0], models | more[1]
    return textures, models
