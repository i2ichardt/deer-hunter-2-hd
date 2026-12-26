"""How each weapon moves: raised, cocked, shot and loaded. Writes `weapons/moves.json`, which
crates/dh2-preview/src/held.rs reads.

x points to the right, y ahead and z up, in metres; turns are in degrees: the muzzle up, the top to
the right, the muzzle to the left. Times are in pictures of the original's sequence, whose number
and sounds the game keeps."""

import json
import math
import sys

NONE = [0.0] * 6
# Where the reaching hand holds something between its thumb and fingers, as the library has it.
PINCH = (0.098, 0.172, 0.002)


def at(t, x=0.0, y=0.0, z=0.0, up=0.0, roll=0.0, left=0.0):
    return [t, x, y, z, up, roll, left]


def part(t, x=0.0, y=0.0, z=0.0, up=0.0, roll=0.0, left=0.0, long=1.0):
    return [t, x, y, z, up, roll, left, long]


def pinch(t, to, up=0.0, roll=0.0, left=0.0, hand=1):
    """The fingers at a place. `hand` is -1 for the left one."""
    p = (PINCH[0] * hand, PINCH[1], PINCH[2])
    return [t, "pinch", [to[0] - p[0], to[1] - p[1], to[2] - p[2], up, roll, left], list(p)]


def grip(t, pose, x=0.0, y=0.0, z=0.0, up=0.0, roll=0.0, left=0.0, about=(0, 0, 0)):
    return [t, pose, [x, y, z, up, roll, left], list(about)]


def turn(p, up, roll, left):
    """A point turned like held.rs does it."""
    x, y, z = p
    a = math.radians(up)
    y, z = y * math.cos(a) - z * math.sin(a), y * math.sin(a) + z * math.cos(a)
    a = math.radians(roll)
    x, z = x * math.cos(a) + z * math.sin(a), -x * math.sin(a) + z * math.cos(a)
    a = math.radians(left)
    return x * math.cos(a) - y * math.sin(a), x * math.sin(a) + y * math.cos(a), z


def add(*all):
    return tuple(sum(v) for v in zip(*all))


def held(keys, off=(0, 0, 0), more=(0, 0, 0), first=()):
    """What the reaching hand carries: keys of a part that lies at 0 with its middle at `off`.
    `first`, which can be left out, are other places and turns for the first keys, where it sticks out of the hand."""
    out = []
    usual = (off, more)
    for i, (t, pose, d, p) in enumerate(keys):
        off, more = first[i] if i < len(first) else usual
        where = add(p, d[:3])
        a = [d[3] + more[0], d[4] + more[1], d[5] + more[2]]
        out.append([t, *add(where, turn(off, *a)), *a, 1.0])
    return out


def rounds(start, each, full, sounds, made=1, stay=()):
    """Loading takes `each` pictures from `start` on for every round that is missing, which is in the
    weapon in the `full`-th of them. Where that is one movement that is repeated, it has to end as it
    starts. `sounds` are numbers of the game's, and the pictures they come with."""
    return {"from": start, "each": each, "full": full, "made": made, "stay": list(stay), "sounds": [list(s) for s in sounds]}


def move(count, hold, right, left, gun=(), parts=None, show=None, one=None):
    m = {"count": count, "hold": [[t, h] for t, h in hold], "right": right, "left": left}
    if one:
        m["rounds"] = one
    if gun:
        m["gun"] = list(gun)
    if parts:
        m["parts"] = {k: list(v) for k, v in parts.items()}
    if show:
        m["show"] = {k: [list(s) for s in v] for k, v in show.items()}
    return m


HIDE = [(-2, -1)]
# Around these the hands turn a little while a long gun comes up: the middle of the palm of each
# pose, as weapons_hands.py puts it.
PALMS = {"grip": (0.03, -0.06, -0.04), "cup": (-0.01, 0.30, -0.04), "fore": (-0.02, 0.50, -0.05)}


def swing(t, key, up, roll, left=0.0):
    """A hand's key at another time, with its arm turned a little: the elbows come up and in
    behind the gun, and settle."""
    _, pose, d, _ = key
    return [t, pose, [d[0], d[1], d[2], d[3] + up, d[4] + roll, d[5] + left], list(PALMS[pose])]


def shouldered(n, right, left):
    """Both hands' keys for raising a long gun in `n` pictures, from their keys at rest. The gun
    itself is held out until late, so that the hand at the trigger stays in the picture."""
    return ([right, swing(n * 0.5, right, -2.0, -4.0), [n * 0.92, *right[1:]]],
        [left, swing(n * 0.45, left, 1.5, 4.0, 1.0), [n * 0.92, *left[1:]]])
MOVES = {}


def fly(t0, t1, start, turnover=(200, 60, 90)):
    """A case thrown out to the right."""
    out = []
    for k in range(7):
        f = k / 6
        out.append([t0 + (t1 - t0) * f, start[0] + 0.55 * f, start[1] - 0.10 * f, start[2] + 0.30 * f - 0.62 * f * f, *(a * f for a in turnover), 1.0])
    return out


# ---- .30-06

def rifle3006():
    knob, bore = (0.041, 0.0883, -0.0165), 0.0245
    port = (0.004, 0.185, 0.0275)

    def bolt(t, lift, back):
        return part(t, y=-back, roll=-lift)

    def on_knob(t, lift, back, **k):
        x, y, z = turn((knob[0], 0, knob[2] - bore), 0, -lift, 0)
        return pinch(t, (x - 0.018, knob[1] - back - 0.010, z + bore + 0.002), up=k.get("up", -14), roll=k.get("roll", 18 - lift * 0.35), left=k.get("left", 14))

    R = lambda t: grip(t, "grip", y=0.004, z=-0.006)
    L = lambda t, **k: grip(t, "cup", y=0.02, z=0.007, **k)
    raise_ = move(5, [(0, 0), (4.6, 1)], *shouldered(5, R(0), L(0)), gun=[at(0), at(2.2, y=0.045, z=-0.006, up=2.5, roll=5), at(3.7, y=0.055, z=0.002, up=1.2, roll=2), at(4.8)], show={"shell": HIDE, "case": HIDE, "flash": HIDE})
    cycle = [bolt(6.6, 0, 0), bolt(8.2, 62, 0), bolt(10.4, 62, 0.088), bolt(13.4, 62, 0.088), bolt(16.2, 62, 0), bolt(17.8, 0, 0)]
    hand = [R(0), R(4), on_knob(6.6, 0, 0), on_knob(8.2, 62, 0), on_knob(10.4, 62, 0.088), on_knob(13.4, 62, 0.088), on_knob(16.2, 62, 0), on_knob(17.8, 0, 0), R(20.5)]
    fire = move(23, [(0, 1), (2.5, 1), (6.5, 0.45), (17.5, 0.45), (22.6, 1)], hand, [L(0)],
        gun=[at(0), at(0.35, y=-0.055, z=0.010, up=5.5, roll=-1.5), at(1.6, y=-0.020, z=0.004, up=2.2), at(3.5), at(7, up=3, roll=-9), at(8.2, up=3, roll=-13), at(10.6, y=-0.012, up=4.5, roll=-12), at(14, up=4, roll=-11), at(16.3, y=0.010, up=2, roll=-10), at(18, up=2, roll=-5), at(22)],
        parts={"bolt": cycle, "case": fly(10.2, 14.5, port)}, show={"case": [(10.2, 14.5)], "shell": HIDE, "flash": [(0, 0.9)]})
    # Loading: the bolt opens, rounds are pushed in from above, and it closes again.
    rack = (0.165, 0.02, -0.21)
    hand = [R(0), on_knob(2.6, 0, 0), on_knob(4, 62, 0), on_knob(5.4, 62, 0.088)]
    # The same for every round: from the pocket, into the magazine, and back.
    t = 7
    carry = [pinch(t, rack, up=-20, roll=10), pinch(t + 1.7, (0.020, 0.150, 0.075), up=-24, roll=30, left=16), pinch(t + 2.6, (0.012, 0.166, 0.045), up=-26, roll=34, left=16)]
    shells = held(carry, off=(0.0, -0.008, -0.004), more=(20, -24, -14), first=[((0.0, 0.006, 0.004), (20, -24, 40)), ((0.0, -0.002, 0.004), (22, -24, 12))])
    hand += carry + [pinch(t + 3.1, (0.030, 0.150, 0.070), up=-22, roll=30, left=16), pinch(t + 4, rack, up=-20, roll=10)]
    hand += [on_knob(12.6, 62, 0.088), on_knob(14, 62, 0), on_knob(15, 0, 0), R(16.8)]
    load = move(17, [(0, 1), (2.4, 0.30), (14.5, 0.30), (16.9, 1)], hand, [L(0)],
        gun=[at(0), at(3, x=-0.045, z=0.01, up=9, roll=-14, left=3), at(6, x=-0.055, z=0.015, up=11, roll=-20, left=4), at(12.4, x=-0.055, z=0.015, up=11, roll=-20, left=4), at(14.2, x=-0.045, up=8, roll=-14, left=3), at(16.9)],
        parts={"bolt": [bolt(2.6, 0, 0), bolt(4, 62, 0), bolt(5.4, 62, 0.088), bolt(12.6, 62, 0.088), bolt(14, 62, 0), bolt(15, 0, 0)], "shell": shells}, show={"shell": [(t, t + 2.8)], "case": HIDE, "flash": HIDE},
        one=rounds(t, 4, 2, [(22, 4), (24, t + 2), (22, 13)]))
    return dict(fov=62, carry=[0.170, 0.275, -0.128, 1.6, 0, 4.6], aim=[0, 0.098, -0.0764, 0, 0, 0], scope=[0.0223, 0.0764, 0.0199], mouth=[0, 0.845, bore], pivots={"bolt": [0, 0, bore]},
        moves={"rifle3006raise": raise_, "rifle3006fire": fire, "rifle3006load": load})


MOVES["rifle3006"] = rifle3006

# ---- The others. `px` places come from the drawings, like in weapons_models.py.

def grid(scale, x0, py, z0, way=1):
    """A place in a drawing as metres ahead of the grip, and up."""
    return lambda px, h: ((px - x0) * scale * way, z0 + (py - h) * scale)


CARRY = [0.170, 0.275, -0.128, 1.6, 0, 4.6]
# How a long gun is held while walking, after the user's picture of it: the places of its muzzle,
# scope and bolt there give this place, drawn with this much of the view.
REST = [0.154, 0.333, -0.128, 1.1, -6.4, 4.6]
REST_FOV = 50


def rifle243():
    s = grid(0.000917, 334, 154, 0.0265)
    lever, hammer = s(505, 209), s(436, 168)
    port, gate = (0.017, *s(530, 152)), (0.030, *s(520, 176))

    def loop(t, open_):
        """The hand goes with the lever, its fingers in the loop."""
        return grip(t, "grip", y=0.004, z=-0.017, up=open_ * 0.72, about=(0, *lever))

    L = [grip(0, "cup", y=0.045, z=0.006)]
    H = lambda t, a: part(t, up=a)
    raise_ = move(3, [(0, 0), (2.8, 1)], *shouldered(3, grip(0, "grip", y=0.004, z=-0.017), L[0]), gun=[at(0), at(1.4, y=0.045, z=-0.006, up=2.5, roll=5), at(2.3, y=0.055, z=0.002, up=1.2, roll=2), at(3)], show={"shell": HIDE, "case": HIDE, "flash": HIDE})
    thumb = [loop(0, 0), grip(1.2, "grip", y=0.012, z=0.012, up=-8), grip(2.4, "grip", y=-0.004, z=0.010, up=-4), loop(4, 0)]
    cock = move(4, [(0, 1)], thumb, L, parts={"hammer": [H(0.9, 0), H(2.4, 34)]}, show={"shell": HIDE, "case": HIDE, "flash": HIDE})
    swing = [(0, 0), (6.5, 0), (9.6, 62), (11.6, 62), (14.6, 0)]
    fire = move(20, [(0, 1), (2.5, 1), (6, 0.5), (15, 0.5), (19.6, 1)], [loop(t, a) for t, a in swing], L,
        gun=[at(0), at(0.35, y=-0.05, z=0.010, up=5.5, roll=-1.5), at(1.6, y=-0.018, z=0.004, up=2.2), at(3.5), at(6.5, up=3, roll=-8), at(9.6, x=-0.02, z=0.02, up=8, roll=-15), at(11.6, x=-0.02, z=0.02, up=8, roll=-14), at(14.6, up=1, roll=-6), at(19)],
        parts={"lever": [part(t, up=a) for t, a in swing], "hammer": [H(0, 34), H(0.35, 0), H(8.2, 0), H(9.8, 38), H(12, 34)], "bolt": [part(6.8), part(9.4, y=-0.072), part(11.8, y=-0.072), part(14.4)], "case": fly(9.0, 13.5, port)},
        show={"case": [(9.0, 13.5)], "bolt": [(-1, 7.6), (13.4, 99)], "shell": HIDE, "flash": [(0, 0.9)]})
    rack = (0.150, 0.02, -0.21)
    t = 3
    carry = [pinch(t, rack, up=-20), pinch(t + 1.3, (gate[0] + 0.035, gate[1] - 0.050, gate[2] - 0.004), up=0, left=18), pinch(t + 2.0, (gate[0], gate[1] - 0.006, gate[2]), up=0, left=14)]
    load = move(9, [(0, 1), (2.2, 0.30), (6.9, 0.30), (8.9, 1)], [loop(0, 0), loop(1.6, 0)] + carry + [pinch(t + 3, rack, up=-20), loop(8.2, 0)], L,
        gun=[at(0), at(2.6, x=-0.05, z=0.02, up=12, roll=-26, left=4), at(6.5, x=-0.05, z=0.02, up=12, roll=-26, left=4), at(8.9)],
        parts={"shell": held(carry, off=(0, 0.002, 0), more=(0, 0, 0), first=[((0.0, 0.006, 0.0), (20, 0, 45)), ((0.0, 0.006, 0.0), (0, 0, 12))]), "hammer": [H(0, 34)]}, show={"shell": [(t, t + 2.1)], "case": HIDE, "flash": HIDE},
        one=rounds(t, 3, 2, [(28, t + 2)]))
    return dict(fov=62, carry=CARRY, aim=[0, 0.115, -0.0505, 0, 0, 0], mouth=[0, 0.752, 0.0265], pivots={"lever": [0, *lever], "hammer": [0, *hammer]},
        moves={"rifle243raise": raise_, "rifle243cock": cock, "rifle243fire": fire, "rifle243load": load})


def shotgun(name, count, s, bore, sight, port, gate, fore, fore_pose, fire, mouth, sound):
    """What both shotguns share: raising, and a shell for the tube, fed by the left hand."""
    R = [grip(0, "grip", y=0.004, z=-0.012)]
    L = lambda t, back=0.0: grip(t, fore_pose, y=fore[0] - back, z=fore[1])
    none = {"shell": HIDE, "case": HIDE, "flash": HIDE}
    n = count[0]
    raise_ = move(n, [(0, 0), (n - 0.3, 1)], *shouldered(n, R[0], L(0)), gun=[at(0), at(n * 0.45, y=0.045, z=-0.006, up=2.5, roll=5), at(n * 0.75, y=0.055, z=0.002, up=1.2, roll=2), at(n - 0.2)], show=none)
    rack = (-0.13, 0.04, -0.24)
    t = 3
    carry = [pinch(t, rack, up=10, hand=-1), pinch(t + 1.6, (-0.020, gate[0] - 0.065, gate[1] - 0.055), up=22, left=-18, hand=-1), pinch(t + 2.5, (-0.006, gate[0] - 0.030, gate[1] - 0.022), up=16, left=-10, hand=-1), pinch(t + 3.1, (-0.004, gate[0] - 0.010, gate[1] - 0.012), up=12, left=-8, hand=-1)]
    last = count[2]
    load = move(last, [(0, 1), (2.0, 0.35), (last - 2.6, 0.35), (last - 0.1, 1)], R, [L(0), L(0.6)] + carry + [pinch(t + 4, rack, up=10, hand=-1), L(t + 6)],
        gun=[at(0), at(2.4, x=-0.03, z=0.045, up=17, roll=24, left=-3), at(last - 2.8, x=-0.03, z=0.045, up=17, roll=24, left=-3), at(last - 0.1)],
        parts={"shell": held(carry, off=(0.0, 0.030, 0.0), more=(-8, 0, 6), first=[((-0.004, 0.020, 0.0), (4, 0, -25)), ((-0.002, 0.026, 0.0), (0, 0, -4))])}, show={"shell": [(t, t + 3.0)], "case": HIDE, "flash": HIDE}, one=rounds(t, 4, 2, [(sound, t + 2)]))
    return dict(fov=62, carry=CARRY, aim=[0, 0.115, -sight, 0, 0, 0], mouth=[0, mouth, bore], pivots={},
        moves={f"{name}raise": raise_, f"{name}fire": fire(R, L), f"{name}load": load})


def pump():
    s = grid(0.000577, 615, 253, 0.0295)
    port = (0.022, *s(1000, 256))

    def fire(R, L):
        slide = [(0, 0), (3.6, 0), (6.0, 0.090), (6.8, 0.090), (9.0, 0)]
        return move(12, [(0, 1)], R, [L(t, b) for t, b in slide],
            gun=[at(0), at(0.35, y=-0.07, z=0.014, up=8, roll=-2), at(1.7, y=-0.028, z=0.006, up=3.4), at(3.4, up=1), at(6.0, y=-0.018, z=-0.008, up=3, roll=-5), at(6.8, y=-0.014, z=-0.008, up=3, roll=-5), at(9, y=0.012, up=-0.5, roll=-1), at(11)],
            parts={"fore": [part(t, y=-b) for t, b in slide], "bolt": [part(t, y=-b) for t, b in slide], "case": fly(5.4, 9.5, port)},
            show={"bolt": [(-1, 4.4), (8.4, 99)], "case": [(5.4, 9.5)], "shell": HIDE, "flash": [(0, 0.9)]})

    return shotgun("12gshtpump", (5, 12, 10), s, 0.0295, 0.0610, port, s(1010, 349), (-0.012, 0.0155), "fore", fire, s(2214, 253)[0], 31)


def auto():
    s = grid(0.001127, 343, 150, 0.0300)
    port = (0.024, *s(530, 150))

    def fire(R, L):
        return move(5, [(0, 1)], R, [L(0)],
            gun=[at(0), at(0.35, y=-0.06, z=0.012, up=7, roll=-2), at(1.6, y=-0.022, z=0.005, up=2.6), at(3.4, up=0.5), at(4.8)],
            parts={"bolt": [part(0.1), part(0.7, y=-0.060), part(1.5)], "case": fly(0.5, 4.0, port)},
            show={"case": [(0.5, 4.0)], "shell": HIDE, "flash": [(0, 0.9)]})

    return shotgun("12gshtauto", (6, 5, 10), s, 0.0300, 0.0590, port, s(535, 200), (-0.115, 0.018), "fore", fire, s(1148, 150)[0], 33)


# ---- Bows

def cord(t, a, b):
    """A cord from `a` to `b`, both to the front or behind and at about the same x."""
    dy, dz = b[1] - a[1], b[2] - a[2]
    long = math.hypot(dy, dz)
    return part(t, *a, up=math.degrees(math.atan2(-dz, -dy)), long=long)


def bow(name, nock, low, up, reach, limbs, aim, carry, count, tips, extra=None, cant=10.0):
    """`nock`: where the string is held, at rest; `reach` how far it is drawn. `tips(k)` gives both
    ends of the string when it is drawn by `k` (0 to 1) and lying at a nock."""
    n, draw, fire_n = count
    x = nock[0]
    rest = (nock[1], nock[2])

    def place(k):
        return (x * 0.5, rest[0] - reach * k, rest[1])

    def strung(times):
        """Keys for everything that the string moves, from (time, drawn)."""
        out = {"string up": [], "string down": []}
        for t, k in times:
            a = place(k)
            top, bottom = tips(k, a)
            out["string up"].append(cord(t, a, top))
            out["string down"].append(cord(t, a, bottom))
            for g, key in limbs(t, k).items():
                out.setdefault(g, []).append(key)
            if extra:
                extra(out, t, k, a, top)
        return out

    def fine(a, b, k0, k1, ease=lambda f: f * f * (3 - 2 * f)):
        return [(a + (b - a) * i / 10, k0 + (k1 - k0) * ease(i / 10)) for i in range(11)]

    grab = lambda t, k, dy=0.0: pinch(t, (x + 0.010, rest[0] - reach * k - 0.010 + dy, rest[1] - 0.004), roll=0)
    L = [grip(0, "bow", y=0.0)]
    # The arrow comes out of the quiver at the hip, and its nock clicks onto the string.
    a = n * 0.42
    lie = lambda t, k: part(t, x, rest[0] - reach * k, rest[1])
    hip = (0.22, -0.34, -0.26)
    hand = [pinch(0, (0.26, -0.45, -0.42), up=-10), pinch(a * 0.45, hip, up=20, left=20), pinch(a * 1.25, (x + 0.05, rest[0] - 0.09, rest[1] - 0.045), up=6, left=8), grab(a * 1.75, 0), grab(n, 0)]
    carried = [part(a * 0.45, hip[0], hip[1], hip[2], up=20, left=20), part(a * 1.25, x + 0.045, rest[0] - 0.085, rest[1] - 0.040, up=6, left=8), lie(a * 1.75, 0), lie(n, 0)]
    raise_ = move(n, [(0, 0), (a * 1.6, 0.06), (n - 0.6, 1)], hand, L, gun=[at(0), at(a, x=-0.03, z=0.02, roll=8, up=-4), at(n - 1)],
        parts=strung([(0, 0)]) | {"arrow": carried}, show={"arrow": [(a * 0.45, 99)]})
    pull = fine(0, draw - 0.3, 0, 1)
    cock = move(draw, [(0, 1)], [grab(t, k) for t, k in pull], L, parts=strung(pull) | {"arrow": [lie(t, k) for t, k in pull]})
    # Let go: the string is there at once and trembles.
    snap = [(0, 1.0), (0.10, 0.55), (0.18, -0.03)] + [(0.18 + 0.12 * i, 0.03 * math.cos(math.pi * i + math.pi) * math.exp(-i * 0.35)) for i in range(1, 14)] + [(2.2, 0)]
    away = [lie(0, 1), lie(0.18, 0), part(0.9, x, rest[0] + 3.2, rest[1])]
    fire = move(fire_n, [(0, 1), (2.6, 1), (fire_n - 0.6, 0)], [grab(0, 1), pinch(0.6, (x + 0.07, rest[0] - reach - 0.035, rest[1] - 0.02), roll=8), pinch(3.5, (0.26, -0.45, -0.42), up=-10)], L,
        gun=[at(0), at(0.5, y=0.025, up=-1.5), at(2.2, y=0.010, up=-2.5), at(4.5)], parts=strung(snap) | {"arrow": away}, show={"arrow": [(-1, 0.8)]})
    return raise_, cock, fire


def recurve():
    s = grid(0.00225, 150, 376, -0.036, -1)
    roots = {"upper": s(160, 292), "lower": s(160, 470)}
    ends = {"upper": s(262, 64), "lower": s(262, 692)}
    bend = {"upper": 15.0, "lower": -15.0}

    def tip(which, k):
        (ry, rz), (y, z) = roots[which], ends[which]
        v = turn((0, y - ry, z - rz), bend[which] * k, 0, 0)
        return (0.0, ry + v[1], rz + v[2])

    limbs = lambda t, k: {g: part(t, up=bend[g] * k) for g in bend}
    r, c, f = bow("BowRecurve", (-0.0085, -0.2565, -0.032), None, None, 0.40, limbs, None, None, (14, 3, 8), lambda k, a: (tip("upper", k), tip("lower", k)))
    return dict(fov=62, carry=[0.10, 0.56, -0.20, -6, 16, 8], aim=[0.035, 0.60, -0.035, 0, 9, 0], mouth=[-0.0085, 0.45, -0.032], pivots={g: [0, *p] for g, p in roots.items()},
        moves={"BowRecurveRaise": r, "BowRecurveDraw": c, "BowRecurveFire": f})


def compound():
    s = grid(0.000738, 380, 725, -0.032, -1)
    roots = {"upper": s(250, 318), "lower": s(250, 1142)}
    axles = {"upper": s(586, 181), "lower": s(586, 1279)}
    wheels = {"upper": s(577, 189), "lower": s(577, 1271)}
    bend = {"upper": 4.0, "lower": -4.0}

    def shift(which, k):
        (ry, rz), (y, z) = roots[which], axles[which]
        v = turn((0, y - ry, z - rz), bend[which] * k, 0, 0)
        return ry + v[1] - y, rz + v[2] - z

    def tangent(which, k, a):
        """Where the string leaves the cam."""
        dy, dz = shift(which, k)
        c = (wheels[which][0] + dy - a[1], wheels[which][1] + dz - a[2])
        r, far = 0.0590, math.hypot(*c)
        sign = -1 if which == "lower" else 1
        turn_ = math.asin(r / far) * sign
        ahead = math.atan2(c[1], c[0]) + turn_
        long = math.sqrt(far * far - r * r)
        return (0.0, a[1] + long * math.cos(ahead), a[2] + long * math.sin(ahead))

    def limbs(t, k):
        out = {}
        for g, sign in (("upper", 1), ("lower", -1)):
            dy, dz = shift(g, k)
            out[g] = part(t, up=bend[g] * k)
            out[f"cam {g}"] = part(t, y=dy, z=dz, up=sign * 165 * k)
        return out

    def peep(out, t, k, a, top):
        f = 0.40
        p = [a[i] + (top[i] - a[i]) * f for i in range(3)]
        out.setdefault("peep", []).append(part(t, *p, up=-math.degrees(math.atan2(top[1] - a[1], top[2] - a[2])) * 0.6))

    r, c, f = bow("BowCompound", (-0.0085, -0.2037, -0.032), None, None, 0.52, limbs, None, None, (12, 3, 10), lambda k, a: (tangent("upper", k, a), tangent("lower", k, a)), peep)
    pivots = {g: [0, *p] for g, p in roots.items()} | {f"cam {g}": [0, *p] for g, p in axles.items()}
    return dict(fov=62, carry=[0.10, 0.56, -0.16, -6, 14, 8], aim=[0.0085, 0.570, -0.0480, 0, 0, 0], mouth=[-0.0085, 0.45, -0.032], pivots=pivots,
        moves={"BowCompoundRaise": r, "BowCompoundDraw": c, "BowCompoundFire": f})


def crossbow():
    s = grid(0.001544, 444, 183, 0.0255, -1)
    wheel, root, r = (0.222, 0.3525), (0.055, 0.485), 0.0355
    rest, latch, z = 0.3165, 0.030, 0.0275

    def string(t, k):
        """The string drawn back by `k`, 0 to 1, with the limbs bent for it."""
        nock = (0.0, rest + (latch - rest) * k)
        a = -12.7 * k
        v = turn((wheel[0] - root[0], wheel[1] - root[1], 0), 0, 0, a)
        c = (root[0] + v[0], root[1] + v[1] - nock[1])
        far = math.hypot(*c)
        long = math.sqrt(max(far * far - r * r, 1e-6))
        ahead = math.atan2(c[1], c[0]) - math.asin(r / far)
        e = (long * math.cos(ahead), long * math.sin(ahead))
        b = math.degrees(math.atan2(e[0], -e[1]))
        dip = math.degrees(math.asin((z - 0.0160) / long)) * 0.5
        return {"string right": part(t, nock[0], nock[1], z, up=dip, left=b, long=long), "string left": part(t, nock[0], nock[1], z, up=dip, left=-b, long=long), "right": part(t, left=a), "left": part(t, left=-a)}

    def strung(times):
        out = {}
        for t, k in times:
            for g, key in string(t, k).items():
                out.setdefault(g, []).append(key)
        return out

    R = lambda t: grip(t, "pistol", y=-0.006, z=-0.052)
    L = [grip(0, "cup", y=-0.135, z=-0.046)]
    lie = lambda t, dy=0.0: part(t, 0, latch + 0.004 + dy, z + 0.0012)
    draw = [(2.8, 0)] + [(2.8 + 6.0 * i / 12, (i / 12) ** 1.2) for i in range(1, 13)]
    pull = lambda t, k: pinch(t, (0.020, rest + (latch - rest) * k - 0.006, z + 0.012), up=16, left=10)
    bolt = lambda t, x, y, h, **k: pinch(t, (x, y, h), **k)
    ahead = 0.14
    hand = [R(0), pull(2.6, 0)] + [pull(t, k) for t, k in draw] + [pinch(9.7, (0.17, -0.02, -0.20), up=-15), bolt(10.6, 0.05, latch + ahead - 0.05, z + 0.07, up=14, left=12), bolt(11.4, 0.010, latch + ahead, z + 0.010, up=14, left=10), R(13.4)]
    carried = [part(9.7, 0.17, -0.02 - ahead, -0.20, up=-5), part(10.6, 0.045, latch - 0.05, z + 0.065, up=-4, left=5), lie(11.4), lie(14)]
    raise_ = move(14, [(0, 0), (1.5, 0.05), (11.6, 0.10), (13.8, 1)], hand, L, gun=[at(0), at(2.4, x=-0.09, y=0.06, z=-0.10, up=2, roll=-6, left=5), at(11, x=-0.09, y=0.06, z=-0.10, up=2, roll=-6, left=5), at(13.6)],
        parts=strung(draw) | {"arrow": carried}, show={"arrow": [(9.7, 99)]})
    snap = [(0, 1), (0.10, 0.5), (0.2, -0.02), (0.35, 0.02), (0.5, -0.01), (0.8, 0)]
    fire = move(9, [(0, 1), (3, 1), (8.6, 0)], [R(0)], L, gun=[at(0), at(0.4, y=-0.02, z=0.004, up=2.2), at(1.6, y=-0.006, up=0.6), at(3)],
        parts=strung(snap) | {"arrow": [lie(0), lie(0.2, 0.28), part(0.9, 0, 3.5, z)]}, show={"arrow": [(-1, 0.8)]})
    return dict(fov=62, carry=[0.150, 0.250, -0.150, 1.6, 0, 4.6], aim=[0, 0.150, -0.0919, 0, 0, 0], scope=[-0.0787, 0.0919, 0.0164], mouth=[0, 0.5, z], pivots={"right": [*root, 0], "left": [-root[0], root[1], 0]},
        moves={"CrossBowRaise": raise_, "CrossBowFire": fire})


# ---- Flintlock

def flintlock():
    s = grid(0.001292, 300, 151, 0.0265)
    x = 0.0325
    cock_at, hinge = (x, *s(390, 171)), (x, *s(453, 156))
    mouth, bore = s(1154, 151)[0], 0.0265
    down = (0.0, 0.204, -0.0161)
    R = lambda t: grip(t, "grip", x=0.004, y=0.004, z=-0.018)
    # The thumb stays below the sights.
    L = lambda t, y=0.0: grip(t, "cup", y=0.02 + y, z=0.010, up=-6, about=PALMS["cup"])
    C = lambda t, a: part(t, up=a)
    none = {"horn": HIDE, "ball": HIDE, "flash": HIDE, "spark": HIDE}
    lie = {"rod": [part(0, *down)]}
    raise_ = move(4, [(0, 0), (3.7, 1)], *shouldered(4, R(0), L(0)), gun=[at(0), at(1.8, y=0.045, z=-0.006, up=2.5, roll=5), at(3.0, y=0.055, z=0.002, up=1.2, roll=2), at(4)], parts=dict(lie), show=none)
    # The hand stays beside the hammer, below the line over the sights.
    thumb = [R(0), grip(1.3, "grip", x=0.036, y=0.030, z=-0.004, roll=14), grip(2.7, "grip", x=0.034, y=0.004, z=-0.010, roll=14), R(4)]
    cock = move(4, [(0, 1)], thumb, [L(0)], gun=[at(0), at(1.4, roll=-5), at(3.6)], parts=lie | {"cock": [C(1.0, 0), C(2.7, 42)]}, show=none)
    fire = move(4, [(0, 1)], [R(0)], [L(0)],
        gun=[at(0), at(0.45, y=-0.05, z=0.012, up=6, roll=-1.5), at(1.8, y=-0.018, z=0.004, up=2.4), at(3.8)],
        parts=lie | {"cock": [C(0, 42), C(0.18, -9)], "frizzen": [C(0.08, 0), C(0.22, -62)]}, show={"horn": HIDE, "ball": HIDE, "flash": [(0.15, 1.1)], "spark": [(0.0, 0.7)]})
    # Loading: the butt goes to the ground, and powder, ball and ramrod go in at the mouth.
    stand = dict(x=-0.215, y=-0.115, z=-0.845, up=62, roll=-8, left=-3)
    m = (0.0, mouth, bore)
    pour = [pinch(3.6, (0.16, mouth - 0.36, -0.10), up=-10), pinch(5.6, (0.055, mouth - 0.01, bore + 0.055), up=-14, left=12), pinch(8.6, (0.050, mouth - 0.005, bore + 0.050), up=-24, left=12), pinch(9.6, (0.16, mouth - 0.34, -0.10), up=-10)]
    shot = [pinch(10.4, (0.16, mouth - 0.36, -0.12), up=-10), pinch(11.7, (0.020, mouth + 0.022, bore + 0.030), up=-22, left=12), pinch(12.6, (0.008, mouth + 0.004, bore + 0.008), up=-14, left=10), pinch(13.6, (0.05, mouth - 0.10, bore + 0.03), up=-8)]
    # The rod's far end is held near its tip while it is drawn out, turned, and pushed in.
    long = 0.896
    end = down[1] + long
    grab = lambda t, dx, y, h, **k: pinch(t, (dx + 0.012, y, h + 0.006), **k)
    hand = [R(0), R(1.4)] + pour + shot + [grab(14.6, 0, end - 0.03, down[2], up=-6), grab(16.4, 0.01, end + 0.42, down[2] - 0.01, up=-6), grab(17.6, 0.03, mouth + 0.40, 0.03, up=-4), grab(18.8, 0, mouth + 0.36, bore, up=-4), grab(20.6, 0, mouth + 0.06, bore, up=-4), grab(21.4, 0, mouth + 0.22, bore, up=-4), grab(22.3, 0, mouth + 0.05, bore, up=-4), grab(23.6, 0.0, mouth + 0.42, bore, up=-4), grab(24.6, 0.0, mouth + 0.42, down[2], up=-4), grab(26.0, 0, end - 0.03, down[2], up=-6), R(28.2)]
    slip = lambda t, dx, tip, h: part(t, dx, tip - long, h)
    rod = [part(14.6, *down), slip(16.4, 0.0, end + 0.45, down[2]), slip(17.6, 0.02, mouth + long + 0.02, 0.02), slip(18.8, 0, mouth + long - 0.03, bore), slip(20.6, 0, mouth + 0.10, bore), slip(21.4, 0, mouth + 0.25, bore), slip(22.3, 0, mouth + 0.09, bore), slip(23.6, 0.0, mouth + long - 0.03, bore), slip(24.6, 0.0, mouth + long, down[2]), part(26.0, *down)]
    load = move(29, [(0, 1), (2, 0.2), (3, 0), (26, 0), (28.6, 0)], hand, [L(0), L(1.0), L(3.2, 0.33), L(25.6, 0.33), L(28, 0)],
        gun=[at(0), at(1.2, up=6), at(3.4, **stand), at(26, **stand), at(28.4)],
        parts={"rod": rod, "horn": held(pour, off=(-0.03, 0.02, -0.02), more=(-112, 0, 160)), "ball": held(shot, off=(0, 0.006, -0.002), more=(0, 0, 0)), "frizzen": [C(0, -62), C(26, -62), C(27.6, 0)], "cock": [C(0, -9), C(26, -9), C(27.4, 0)]},
        show={"horn": [(3.6, 9.6)], "ball": [(10.4, 12.7)], "flash": HIDE, "spark": HIDE})
    return dict(fov=62, carry=CARRY, aim=[0, 0.150, -0.0474, 0, 0, 0], mouth=[0, mouth, bore], pivots={"cock": list(cock_at), "frizzen": list(hinge)},
        moves={"MuzRaise": raise_, "MuzCock": cock, "MuzFire": fire, "MuzLoad": load})


# ---- .44 Magnum

def magnum():
    s = grid(0.00043, 896, 96, 0.055, -1)
    axis = s(755, 130)
    hammer = s(866, 116)
    turning = ["cylinder"] + [f"round {k}" for k in range(1, 7)]
    out = (-0.040, 0.0, -0.022)
    R = lambda t, **k: grip(t, "pistol", y=-0.010, z=-0.012, **k)
    L = lambda t: grip(t, "bow", x=-0.014, y=0.034, z=0.046)
    none = {"shell": HIDE, "flash": HIDE}
    turned = lambda keys: {p: [part(t, *o, roll=a) for t, a, o in keys] for p in turning}
    zero = (0, 0, 0)
    raise_ = move(5, [(0, 0), (4.6, 1)], [R(0)], [L(0)], gun=[at(0), at(2.2, z=-0.02, up=4, roll=5), at(4.8)], show=none)
    cock = move(5, [(0, 1)], [R(0), R(1.4, up=-5), R(3.4, up=2), R(5)], [L(0)], gun=[at(0), at(1.6, up=1.5), at(3.2, up=-1.0), at(4.8)],
        parts={"hammer": [part(1.2), part(3.2, up=36)]} | turned([(1.2, 0, zero), (3.2, 60, zero)]), show=none)
    fire = move(6, [(0, 1)], [R(0)], [L(0)], gun=[at(0), at(0.4, y=-0.05, z=0.035, up=17, roll=-2), at(1.6, y=-0.022, z=0.016, up=8), at(3.4, up=1.5), at(5.4)],
        parts={"hammer": [part(0, up=36), part(0.2)]} | turned([(0, 60, zero)]), show={"shell": HIDE, "flash": [(0.1, 0.9)]})
    # Loading: the cylinder swings out, the cases drop, and six rounds go in, one by one.
    swing = [(2.0, 0, zero), (3.6, 0, out)] + [(7.4 + 4 * k, 60 * k, out) for k in range(6)] + [(8.6 + 4 * k, 60 * (k + 1), out) for k in range(6)]
    swing = sorted(swing) + [(31.0, 360, out), (32.6, 360, zero)]
    # Each round goes in at the upper left, where one sees it.
    a = math.radians(-60)
    r = 0.0146
    hole = (out[0] + r * math.sin(a), axis[0] - 0.030, axis[1] + out[2] + r * math.cos(a))
    rack = (-0.13, 0.02, -0.20)
    hand, shells, shown, rounds_in, stay = [L(0), L(1.0), pinch(2.6, (-0.045, axis[0] - 0.02, axis[1] + 0.010), hand=-1), pinch(3.8, (-0.080, axis[0] - 0.03, axis[1]), hand=-1), pinch(4.8, (-0.09, axis[0] - 0.02, axis[1] + 0.01), hand=-1)], [], [], {}, []
    for k in range(6):
        t = 5.6 + 4 * k
        carry = [pinch(t, rack, up=10, hand=-1), pinch(t + 1.1, (hole[0] - 0.012, hole[1] - 0.050, hole[2]), left=-14, hand=-1), pinch(t + 1.9, (hole[0] - 0.004, hole[1] - 0.012, hole[2]), left=-10, hand=-1)]
        hand += carry
        shells += held(carry, off=(0.004, 0.004, 0), more=(0, 0, 12 if k < 0 else 10))
        shown.append((t, t + 1.8))
        # The cylinder has turned by k sixths when this one goes in.
        which = (-1 - k) % 6
        stay.append(f"round {which + 1}")
        rounds_in[f"round {which + 1}"] = [(-1, 4.6), (t + 1.8, 99)]
    hand += [pinch(31.0, (-0.075, axis[0] - 0.02, axis[1]), hand=-1), pinch(32.6, (-0.035, axis[0] - 0.02, axis[1] + 0.005), hand=-1), L(35.5)]
    tilt = dict(x=0.03, y=-0.075, z=0.055, up=14, roll=-14, left=-6)
    load = move(39, [(0, 1), (2.6, 0.45), (33, 0.45), (38, 1)], [R(0)], hand,
        gun=[at(0), at(3.4, **tilt), at(4.2, **(tilt | {"up": 38})), at(5.0, **(tilt | {"up": 36})), at(6.2, **tilt), at(32, **tilt), at(37.5)],
        parts={"shell": shells, "crane": [part(2.0), part(3.6, *out), part(31.0, *out), part(32.6)]} | turned(swing), show={"shell": shown, "flash": HIDE} | rounds_in,
        one=rounds(6, 4, 1, [(19, 7 + 4 * k) for k in range(6)], 6, stay))
    pivots = {p: [0, 0, axis[1]] for p in turning} | {"hammer": [0, *hammer]}
    return dict(fov=62, carry=[0.150, 0.390, -0.170, 3, 0, 5], aim=[0, 0.330, -0.1035, 0, 0, 0], scope=[0.0040, 0.1035, 0.0141], mouth=[0, s(284, 96)[0], 0.055], pivots=pivots,
        moves={"44Raise": raise_, "44Cock": cock, "44Fire": fire, "44Load": load})


MOVES |= {f.__name__: f for f in (rifle243, pump, auto, recurve, compound, crossbow, flintlock, magnum)}


# Where each lies on sandbags: how far ahead and up its lower side is there, before the left hand.
FORE = dict(rifle3006=[0.46, -0.016], rifle243=[0.46, -0.010], pump=[0.52, -0.035], auto=[0.50, -0.031], crossbow=[0.56, -0.040], flintlock=[0.50, -0.024], magnum=[0.12, -0.030])


def written(all_):
    for name, w in all_.items():
        if name in FORE:
            w["fore"] = FORE[name]
        long = w["carry"] == CARRY
        w.setdefault("rest", REST if long else w["carry"])
        w.setdefault("rest_fov", REST_FOV if long else w["fov"])
        for name, m in w["moves"].items():
            if name.endswith("raise"):
                m["rises"] = True
    rounded = json.loads(json.dumps(all_), parse_float=lambda s: round(float(s), 4))
    return json.dumps(rounded, separators=(",", ":")).replace('"moves":{', '\n"moves":{\n').replace(']},"', ']},\n"')


if __name__ == "__main__":
    with open(sys.argv[1], "w", newline="\n") as f:
        f.write(written({name: make() for name, make in MOVES.items()}))
