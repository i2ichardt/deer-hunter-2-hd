"""The hunter's gloves and sleeves, made from nothing but the numbers in here. weapons_blender.py
runs this file.

One open right hand is built around its bones, and then closes around the weapons itself: every
finger bends until it touches. Here x points right, y ahead and z up, in metres, like in the game.
The open hand lies palm down with its wrist at 0 and its fingers along +y, so its thumb is at -x."""

# Each finger from its knuckle: where that is, which way it lies, how long its three bones are, and
# how thick the glove is around them.
FINGERS = [
    ((-0.0335, 0.0930, 0.0000), (-0.17, 1.0, 0.0), (0.0450, 0.0275, 0.0195), (0.0136, 0.0127, 0.0119, 0.0106)),
    ((-0.0065, 0.0970, 0.0020), (-0.03, 1.0, 0.0), (0.0490, 0.0310, 0.0200), (0.0138, 0.0129, 0.0121, 0.0108)),
    ((0.0200, 0.0920, 0.0005), (0.10, 1.0, 0.0), (0.0455, 0.0290, 0.0200), (0.0133, 0.0125, 0.0117, 0.0104)),
    ((0.0445, 0.0820, -0.0040), (0.25, 1.0, 0.0), (0.0360, 0.0215, 0.0180), (0.0122, 0.0114, 0.0107, 0.0097)),
]
THUMB = ((-0.0240, 0.0230, -0.0120), (-0.72, 0.66, -0.20), (0.0470, 0.0340, 0.0240), (0.0220, 0.0166, 0.0136, 0.0112))
FOREARM = 0.82
GLOVE = 1.12


def unit(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def about(axis, degrees):
    """A turn around an axis."""
    x, y, z = unit(axis)
    a = math.radians(degrees)
    k = np.array([[0, -z, y], [z, 0, -x], [-y, x, 0]])
    return np.eye(3) + math.sin(a) * k + (1 - math.cos(a)) * k @ k


class Bone:
    def __init__(self, name, a, b, ra, rb, parent=None, axis=(1, 0, 0)):
        self.name, self.a, self.b, self.ra, self.rb = name, np.array(a, float), np.array(b, float), ra, rb
        self.parent, self.axis = parent, unit(axis)


def skeleton():
    bones = [Bone("palm", (0, 0, 0), (0, 0.09, 0), 0.02, 0.02)]
    for f, (at, way, longs, radii) in enumerate(FINGERS + [THUMB]):
        way, a, parent = unit(way), np.array(at), 0
        # A positive turn bends towards the palm; the thumb bends across it.
        axis = -np.cross(way, (0, 0, 1)) if f < 4 else np.cross(way, (0.62, 0.50, -0.60))
        for k in range(3):
            b = a + way * longs[k]
            bones.append(Bone(f"{f}{k}", a, b, radii[k], radii[k + 1], parent, axis))
            a, parent = b, len(bones) - 1
    return bones


BONES = skeleton()


def cone(p, a, b, ra, rb):
    """How far points are from a bone with flesh around it."""
    ab = b - a
    t = np.clip((p - a) @ ab / (ab @ ab), 0, 1)
    return np.linalg.norm(p - a - t[..., None] * ab, axis=-1) - (ra + (rb - ra) * t)


def melt(a, b, k):
    h = np.clip(0.5 + 0.5 * (b - a) / k, 0, 1)
    return b + (a - b) * h - k * h * (1 - h)


def flesh(p):
    """The open glove: below 0 inside."""
    d = np.full(p.shape[:-1], 1.0)
    wrist = [(-0.0160, 0.000, 0.000), (-0.0060, 0.000, 0.002), (0.0060, 0.000, 0.002), (0.0160, 0.000, 0.000)]
    for (at, *_, r), w in zip(FINGERS, wrist):
        d = melt(d, cone(p, np.array(w), np.array(at), 0.0215, r[0] + 0.0030), 0.010)
    # The balls of the thumb and of the little finger, and the cuff.
    d = melt(d, cone(p, np.array((-0.018, 0.018, -0.010)), np.array((-0.030, 0.050, -0.013)), 0.0205, 0.0165), 0.012)
    d = melt(d, cone(p, np.array((0.018, 0.018, -0.008)), np.array((0.030, 0.062, -0.010)), 0.0180, 0.0140), 0.012)
    # Thick cloth between the thumb and the first finger.
    d = melt(d, cone(p, np.array((-0.034, 0.040, -0.012)), np.array((-0.046, 0.074, -0.014)), 0.0180, 0.0110), 0.014)
    q = p * np.array([1.0, 1.0, 1.28])
    d = melt(d, cone(q, np.array((0, -0.090, 0)), np.array((0, 0.004, 0)), 0.0330, 0.0330), 0.012)
    fingers = np.full(p.shape[:-1], 1.0)
    for f in range(5):
        one = np.full(p.shape[:-1], 1.0)
        for b in BONES[1 + 3 * f : 4 + 3 * f]:
            one = melt(one, cone(p, b.a, b.b, b.ra, b.rb), 0.003)
            # Leather gathers over the joints.
            along = (p - b.a) @ unit(b.b - b.a)
            one += 0.00055 * np.sin(along * 1500.0) * np.exp(-((along / 0.0085) ** 2)) * (np.linalg.norm(p - b.a, axis=-1) < 0.03)
        # A seam runs down both sides.
        way = unit(BONES[1 + 3 * f].b - BONES[1 + 3 * f].a)
        side = np.cross(way, BONES[1 + 3 * f].axis)
        out = np.abs((p - BONES[1 + 3 * f].a) @ side)
        one += 0.0006 * np.exp(-((out / 0.0011) ** 2)) * (one < 0.004)
        fingers = np.minimum(fingers, one)
    d = melt(d, fingers, 0.0065)
    # A strap around the wrist, with an edge on both sides.
    strap = np.exp(-(((p[..., 1] + 0.002) / 0.0110) ** 8))
    d -= 0.0016 * strap
    # Three stitched lines down the back.
    for x0, x1 in ((-0.013, -0.018), (0.003, 0.0055), (0.018, 0.028)):
        t = (p[..., 1] - 0.022) / 0.058
        x = x0 + (x1 - x0) * t
        d += 0.0010 * np.exp(-(((p[..., 0] - x) / 0.0012) ** 2)) * (p[..., 2] > 0) * np.clip(np.minimum(t, 1 - t) * 8, 0, 1)
    return d


def skin(step=0.00238):
    """Points and four-cornered faces where `flesh` is 0."""
    lo, hi = np.array((-0.115, -0.066, -0.055)), np.array((0.080, 0.212, 0.040))
    n = np.ceil((hi - lo) / step).astype(int)
    grid = lo + np.stack(np.meshgrid(*(np.arange(k) for k in n), indexing="ij"), -1) * step
    d = flesh(grid)
    # One point in every cell that the surface goes through, in the middle of its crossings.
    total, count = np.zeros((*(n - 1), 3)), np.zeros(n - 1)
    corner = [(i, j, k) for i in (0, 1) for j in (0, 1) for k in (0, 1)]
    cut = lambda c, a: a[c[0] : c[0] + n[0] - 1, c[1] : c[1] + n[1] - 1, c[2] : c[2] + n[2] - 1]
    for a in corner:
        for b in corner:
            if sum(b) - sum(a) == 1 and all(y >= x for x, y in zip(a, b)):
                da, db = cut(a, d), cut(b, d)
                x = (da < 0) != (db < 0)
                t = np.where(x, da / np.where(x, da - db, 1), 0)
                total += np.where(x[..., None], cut(a, grid) + t[..., None] * (cut(b, grid) - cut(a, grid)), 0)
                count += x
    has = count > 0
    number = np.full(has.shape, -1)
    number[has] = np.arange(has.sum())
    points_ = total[has] / count[has][:, None]
    faces = []
    for axis in range(3):
        u, v = (axis + 1) % 3, (axis + 2) % 3
        inside = d < 0
        a = np.argwhere(np.take(inside, range(n[axis] - 1), axis) != np.take(inside, range(1, n[axis]), axis))
        a = a[(a[:, u] > 0) & (a[:, v] > 0) & (a[:, u] < n[u] - 1) & (a[:, v] < n[v] - 1)]
        eu, ev = np.eye(3, dtype=int)[u], np.eye(3, dtype=int)[v]
        q = np.stack([number[tuple((a - m).T)] for m in (eu + ev, ev, 0 * eu, eu)], 1)
        out = inside[tuple(a.T)]
        faces.append(np.where(out[:, None], q, q[:, ::-1]))
    faces = np.concatenate(faces)
    return points_, faces[(faces >= 0).all(1)]


# How many of the sleeve's rings are its cuff.
CUFF = 7


def tab(i, a):
    """The strap that closes the cuff, on the side of the thumb."""
    return 2 <= i <= 5 and 3.25 < a < 4.65


def sleeve(round_=56, along=112):
    """A jacket's sleeve from its cuff over the glove back to beyond the elbow, with folds."""
    rows = []
    for i in range(-5, along):
        s = max(i, 0) / (along - 1)
        y = -0.016 - s * FOREARM
        wide = 0.0385 + 0.0085 * min(s * 6.6, 1) + 0.0330 * s
        if i < 0:
            # Its edge turns in.
            y, wide = -0.016 + 0.0025 * math.sin(math.pi * -i / 5) - 0.012 * max(0, -i - 2), wide - 0.0011 * -i
        row = []
        for j in range(round_):
            a = 2 * math.pi * j / round_
            loose = min(max(s * 12 - 0.62, 0), 1)
            fold = 0.0026 * math.sin(a * 2 + s * 60 + 1.3 * math.sin(a + s * 12)) * math.sin(s * 28 + a * 1.0 + 0.6)
            fold += 0.0017 * abs(math.sin(s * 83 + 1.6 * math.sin(a * 1.0 + 0.8) + 0.8 * math.sin(a * 3 + s * 30))) ** 0.7
            fold += 0.0016 * math.sin(a * 5 + s * 116 + 2 * math.sin(s * 37))
            r = wide + loose * fold
            # The cuff: a flat band with a hem and a tab.
            if 0 <= i <= CUFF:
                r += 0.0048 - 0.0014 * (i in (1, CUFF - 1))
                r += 0.0030 * tab(i, a)
            elif CUFF < i < CUFF + 5:
                # Behind it the sleeve is gathered.
                r += -0.0060 * (i == CUFF + 1) + 0.0050 * math.sin(math.pi * (i - CUFF) / 5) * (0.75 + 0.25 * math.sin(a * 13))
            row.append((r * math.cos(a) * 1.04, y, r * math.sin(a) * 0.90 - 0.001))
        rows.append(row)
    p = np.array(rows)
    n = p.shape[0]
    q = [(i * round_ + j, i * round_ + (j + 1) % round_, (i + 1) * round_ + (j + 1) % round_, (i + 1) * round_ + j) for i in range(n - 1) for j in range(round_)]
    return p.reshape(-1, 3), np.array(q)


def weights(p, faces):
    """How much every bone moves each point; the last one is the forearm."""
    w = np.zeros((len(p), len(BONES) + 1))
    far = np.stack([cone(p, b.a, b.b, b.ra, b.rb) for b in BONES], 1)
    far[:, 0] = np.where(p[:, 1] < 0.075, -0.004, 0.012)
    # The ball of the thumb goes with it.
    far[:, 13] -= 0.007
    w[np.arange(len(p)), far.argmin(1)] = 1
    w[p[:, 1] < -0.004] = np.eye(len(BONES) + 1)[-1]
    edges = np.concatenate([faces[:, [k, (k + 1) % 4]] for k in range(4)])
    for _ in range(16):
        total, count = w.copy(), np.ones(len(p))
        for a, b in ((0, 1), (1, 0)):
            np.add.at(total, edges[:, a], w[edges[:, b]])
            np.add.at(count, edges[:, a], 1)
        w = total / count[:, None]
    return w


def bent(angles, wrist):
    """Where each bone is after bending: a turn and a move for each, and the forearm's.
    `angles[f]` has three bends of a finger, and how far it is spread to the side."""
    at = [(np.eye(3), np.zeros(3))]
    for i, b in enumerate(BONES[1:]):
        f, k = divmod(i, 3)
        r = about(b.axis, angles[f][k])
        if k == 0:
            r = about((0, 0, 1) if f < 4 else unit((0.50, 0.25, 0.83)), angles[f][3]) @ r
            if f == 4:
                r = about((0.0, 1.0, 0.0), angles[f][4]) @ r
        pr, pt = at[b.parent]
        at.append((pr @ r, pr @ (b.a - r @ b.a) + pt))
    return [*at, (wrist, np.zeros(3))]


def posed(p, w, at):
    out = np.zeros_like(p)
    for k, (r, t) in enumerate(at):
        out += w[:, [k]] * (p @ r.T + t)
    return out


def standing(ahead, facing):
    """How a hand is turned whose fingers go `ahead` and whose palm looks towards `facing`."""
    y = unit(ahead)
    z = -(np.asarray(facing, float) - y * np.dot(facing, y))
    z = unit(z)
    return np.stack([np.cross(y, z), y, z], 1)


def between_ways(a, b):
    """The smallest turn from one direction to another."""
    a, b = unit(a), unit(b)
    c = np.cross(a, b)
    if np.linalg.norm(c) < 1e-6:
        return np.eye(3)
    return about(c, math.degrees(math.atan2(np.linalg.norm(c), a @ b)))


class Thing:
    """A weapon to be held: how far a point is from its surface. `off` moves it, `mirror` turns it
    into its mirror image, for a left hand that is made as a right one."""

    def __init__(self, name, off, mirror):
        b = bmesh.new()
        w = WEAPONS[name]()
        for g, parts in w.items():
            if g not in w.loose:
                for o in parts:
                    b.from_mesh(o.data)
        self.tree, self.off, self.side = BVHTree.FromBMesh(b), np.array(off), -1 if mirror else 1

    def far(self, p):
        q = p - self.off * np.array([self.side, 1, 1])
        q = Vector((-q[0] * self.side, -q[1], q[2]))
        near, n, _, d = self.tree.find_nearest(q)
        # Within a part, or nearly on it.
        return -d if (q - near).dot(n) < 0 and d < 0.02 else d


def closes(thing, r, t, angles, most):
    """Bends each finger until it touches: first at the knuckle, then further out."""

    def gap(f, k):
        """The least space between the thing and the bones of a finger from the k-th on."""
        at = bent(angles, np.eye(3))
        least = 1.0
        for m in range(k, 3):
            b = BONES[1 + 3 * f + m]
            br, bt = at[1 + 3 * f + m]
            for s in (0.15, 0.5, 0.9):
                p = r @ (br @ (b.a + (b.b - b.a) * s) + bt) + t
                least = min(least, thing.far(p) - (b.ra + (b.rb - b.ra) * s))
        return least

    for f in range(5):
        # All three joints go on together, and those that are stopped wait.
        free = True
        while free:
            free = False
            for k, step in enumerate((2.0, 2.4, 1.6)):
                if angles[f][k] + step <= most[f][k]:
                    before = gap(f, k)
                    angles[f][k] += step
                    # One that starts inside may come out again.
                    if gap(f, k) > min(-0.0012, before):
                        free = True
                    else:
                        angles[f][k] -= step
    return angles


def leans(thing, r, t, angles, how):
    """Lays the thumb flat along the thing: nearly straight, and turned at its base until its outer two
    bones touch. `how` has the direction it is to go, and how far each angle may be from the start:
    the base, the two joints, to the side, and the roll."""
    toward, most = unit(how[0]), how[1]
    start = list(angles[4])
    inner = [(BONES[13 + m].a + (BONES[13 + m].b - BONES[13 + m].a) * s, BONES[13 + m].ra + (BONES[13 + m].rb - BONES[13 + m].ra) * s) for m in range(3) for s in (0.15, 0.5, 0.85)]

    def look(x):
        angles[4] = list(x)
        at = bent(angles, np.eye(3))
        g = np.array([thing.far(r @ (at[13 + n // 3][0] @ p + at[13 + n // 3][1]) + t) - ra for n, (p, ra) in enumerate(inner)])
        ways = [r @ at[13 + m][0] @ unit(BONES[13 + m].b - BONES[13 + m].a) for m in range(3)]
        # It touches with its outer two bones, sinks in nowhere, and goes the right way.
        cost = np.abs(g[3:] + 0.0022).sum() + 0.3 * np.maximum(g[:3], 0).sum() + 6 * np.maximum(-0.0045 - g, 0).sum()
        cost += 0.120 * sum(1 - w @ toward for w in ways[1:]) + 0.00003 * np.abs(np.array(x) - start).sum()
        return cost, g, ways

    best = (look(start)[0], start)
    chance = np.random.default_rng(5)
    low, high = (np.array(start) + np.array([m[k] for m in most]) for k in (0, 1))
    for n in range(9000):
        x = low + chance.random(5) * (high - low) if n < 3000 else np.clip(best[1] + chance.normal(size=5) * (high - low) * 0.12 * 0.9994 ** (n - 3000), low, high)
        cost = look(x)[0]
        if cost < best[0]:
            best = (cost, x)
    angles[4] = [float(v) for v in best[1]]
    cost, g, ways = look(best[1])
    print("## thumb", round(cost, 4), "gaps", np.round(g * 1000, 1), "goes", [np.round(w, 2).tolist() for w in ways], "angles", np.round(angles[4]))
    return angles


# Which weapon a pose is made for, where it is meant to be moved to there, whether the left hand
# does it, where the middle of the palm comes from, which way the fingers and the palm look, where
# the elbow is, and how the fingers start and how far they bend at most.
OPEN = lambda spread=0: [[0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [-10, 0, 0, spread, 0]]
CLOSED = [(85, 100, 70)] * 4 + [(45, 55, 60)]
# The thumb lies along the wood.
ALONG = [(85, 100, 70)] * 4 + [(16, 30, 26)]
# Ahead and up, or one sees it from its end, with joints that bend by no more than they do in a hand that rests.
FLAT = ((-0.10, 0.76, 0.64), ((-35, 35), (0, 4), (0, 2), (-35, 35), (-25, 10)))
POSES = {
    "grip": dict(weapon="rifle3006", off=(0, 0.004, -0.006), left=False, palm=(-0.010, -0.028, -0.094), ahead=(-0.42, 0.85, -0.30), facing=(-0.82, 0.0, -0.57), elbow=(0.80, -0.48, -0.39), start=[[4, 10, 6, 3]] + [[0, 0, 0, 0]] * 3 + [[10, 0, 0, 4, 10]], most=[(22, 34, 20)] + [(85, 100, 60)] * 3 + [(20, 20, 10)], heel=0.056, cuff=0.085),
    "pistol": dict(weapon="magnum", off=(0, -0.010, -0.012), left=False, palm=(0.0, -0.006, -0.022), ahead=(-0.16, 0.95, -0.26), facing=(-1.0, -0.1, 0.0), elbow=(0.48, -0.80, -0.36), start=[[6, 4, 2, 2]] + [[0, 0, 0, 0]] * 3 + [[-8, 0, 0, 0, 20]], most=[(45, 45, 20)] + [(85, 100, 70)] * 3 + [(45, 55, 60)]),
    "cup": dict(weapon="rifle3006", off=(0, 0.02, 0.007), left=True, palm=(-0.036, 0.285, -0.003), ahead=(-0.72, 0.68, 0.12), facing=(-0.45, 0.0, 0.90), elbow=(0.62, -0.72, -0.36), start=[[12, 20, 14, 0]] + [[0, 0, 0, 0]] * 3 + [[-6, 0, 0, 0, 0]], most=[(85, 100, 70)] * 4 + [(-6, 0, 0)], lean=FLAT, web=0.026, inner=0.013, wide=0.026),
    "fore": dict(weapon="pump", off=(0, -0.012, 0.0155), left=True, palm=(-0.024, 0.500, 0.0), ahead=(-0.84, 0.54, 0.08), facing=(-0.35, 0.0, 0.94), elbow=(0.52, -0.80, -0.36), start=[[0, 0, 0, 0]] * 4 + [[-6, 0, 0, 0, 0]], most=[(85, 100, 70)] * 4 + [(-6, 0, 0)], lean=FLAT, web=0.024, inner=0.050, wide=0.031),
    "bow": dict(weapon="recurve", off=(0, 0, 0), left=True, palm=(0.0, 0.012, -0.096), ahead=(-0.30, 0.95, 0.05), facing=(-0.95, 0.10, 0.0), elbow=(0.24, -0.93, -0.27), start=[[0, 0, 0, 0]] * 4 + [[-8, 0, 0, 0, 20]], most=CLOSED),
}
ORDER = ["grip", "pistol", "pinch", "cup", "fore", "bow"]
# Where the fingers meet in the pose that holds small things, like PINCH in weapons_moves.py.
PINCHED = np.array((0.098, 0.172, 0.002))
MIDDLE = np.array((0.002, 0.066, 0.0))


def pinching():
    """Thumb and first finger together, the others loosely bent."""
    angles = [[42, 48, 22, 2], [48, 52, 26, 0], [52, 56, 30, 0], [54, 56, 30, 0], [0, 0, 0, 0, 0]]
    tip = lambda at, f: at[3 + 3 * f][0] @ (BONES[3 + 3 * f].a + (BONES[3 + 3 * f].b - BONES[3 + 3 * f].a) * 0.75) + at[3 + 3 * f][1]
    best = None
    for a in range(-20, 41, 5):
        for b in range(0, 46, 9):
            for s in range(-40, 41, 8):
                for r in range(-20, 71, 10):
                    angles[4] = [a, b, b * 0.8, s, r]
                    at = bent(angles, np.eye(3))
                    x = abs(np.linalg.norm(tip(at, 0) - tip(at, 4)) - 0.0218) + 0.00002 * (abs(a) + b + abs(s) + abs(r))
                    if best is None or x < best[0]:
                        best = (x, list(angles[4]), (tip(at, 0) + tip(at, 4)) / 2)
    angles[4] = best[1]
    return angles, best[2]


def made_hands():
    p, f = skin()
    q, g = sleeve()
    w, v = weights(p, f), np.zeros((len(q), len(BONES) + 1))
    back = np.clip((q[:, 1] + 0.075) / 0.055, 0, 1)
    v[:, 0], v[:, -1] = back * back * (3 - 2 * back) * 0.8, 1 - back * back * (3 - 2 * back) * 0.8
    # Winter gloves are bigger than a hand.
    p, q = p * GLOVE, q * GLOVE
    for b in BONES:
        b.a, b.b, b.ra, b.rb = b.a * GLOVE, b.b * GLOVE, b.ra * GLOVE, b.rb * GLOVE
    everything, w = np.concatenate([p, q]), np.concatenate([w, v])
    quads = np.concatenate([f, g + len(p)])
    tris = np.concatenate([quads[:, [0, 1, 2]], quads[:, [0, 2, 3]]])
    stuffs = np.array([STUFF.index("glove")] * len(p) + [STUFF.index("sleeve")] * len(q))
    # All faces look outwards.
    for part in (slice(0, len(p)), slice(len(p), None)):
        inside = np.isin(tris[:, 0], np.arange(len(everything))[part])
        t = everything[tris[inside]]
        if (np.cross(t[:, 1] - t[:, 0], t[:, 2] - t[:, 0]) * (t.mean(1) - everything[part].mean(0))).sum() < 0:
            tris[inside] = tris[inside][:, ::-1]
    shapes, places = {}, {}
    for name in ORDER:
        if name == "pinch":
            angles, meet = pinching()
            r = standing((-0.30, 0.95, 0.06), (-0.42, -0.10, -0.90))
            t = PINCHED - r @ meet
            elbow, flip = (0.20, -0.95, -0.24), np.eye(3)
        else:
            s = POSES[name]
            thing = Thing(s["weapon"], [-x for x in s["off"]], s["left"])
            r = standing(s["ahead"], s["facing"])
            way, t = unit(s["facing"]), None
            # The palm comes nearer until it lies on.
            for k in range(200):
                t = np.array(s["palm"]) - way * (0.10 - k * 0.0006) - r @ (MIDDLE * GLOVE)
                spots = [np.array((x, y, -0.004)) for x in (-0.020, 0.0, 0.022) for y in (0.035, 0.060, 0.085)]
                if min(thing.far(r @ m + t) for m in spots) < 0.0165:
                    break
            angles = closes(thing, r, t, [list(a) for a in s["start"]], s["most"])
            if "lean" in s:
                angles = leans(thing, r, t, angles, s["lean"])
            elbow, flip = s["elbow"], np.diag([-1.0, 1.0, 1.0]) if s["left"] else np.eye(3)
        print("##", name, "at", np.round(t, 3), [[round(x) for x in a] for a in angles])
        # From along -y, where the open hand has its forearm.
        wrist = between_ways((0, -1, 0), r.T @ unit(elbow))
        # The sleeve may reach further over the glove.
        dressed = everything.copy()
        dressed[len(p):, 1] += POSES.get(name, {}).get("cuff", 0.0)
        # The heel of the hand spreads around what it holds.
        heel = POSES.get(name, {}).get("heel", 0.0) * np.exp(-(((dressed[:, 1] + 0.012) / 0.042) ** 2)) * np.clip(0.5 - dressed[:, 2] / 0.02, 0, 1)
        heel[len(p):] = 0
        dressed[:, 2] -= heel
        dressed[:, 0] -= heel * 0.4
        shapes[name] = posed(dressed, w, bent(angles, wrist))
        web = POSES.get(name, {}).get("web", 0.0)
        if web:
            # The leather between the thumb and the first finger is pushed against what they hold, and a little into it: some stocks are thinner.
            near = np.exp(-((np.linalg.norm((everything - np.array((-0.046, 0.066, -0.012)) * GLOVE) * np.array((1, 1, 0.7)), axis=1) / s["wide"]) ** 2))
            near[len(p):] = 0
            for i in np.flatnonzero(near > 0.02):
                gap = thing.far(r @ shapes[name][i] + t)
                shapes[name][i] += r.T @ way * near[i] * min(max(gap + 0.009, 0), web) * min(max((s["inner"] - gap) / 0.010, 0), 1)
        m = np.eye(4)
        m[:3, :3], m[:3, 3] = flip @ r, flip @ t
        places[name] = m
    return everything, tris, stuffs, shapes, places


def normals_of(p, tris):
    a = np.cross(p[tris[:, 1]] - p[tris[:, 0]], p[tris[:, 2]] - p[tris[:, 0]])
    n = np.zeros_like(p)
    for k in range(3):
        np.add.at(n, tris[:, k], a)
    return n / np.maximum(np.linalg.norm(n, axis=1, keepdims=True), 1e-12)


def hands():
    rest, tris, stuffs, shapes, places = made_hands()
    kind = np.dtype([("p", "<f4", 3), ("n", "i1", 4), ("uv", "<u2", 2), ("rest", "<i2", 3), ("what", "<i2")])
    data = []
    for name in ORDER:
        p = shapes[name]
        n = normals_of(p, tris)
        tree = BVHTree.FromPolygons(p.tolist(), tris.tolist())
        c = np.zeros(len(p), kind)
        c["p"], c["rest"], c["what"] = p, np.round(rest * 32767), stuffs
        c["n"][:, :3] = np.round(n * 127)
        c["n"][:, 3] = [round(127 * open_sky(tree, Vector(a), Vector(b))) for a, b in zip(p, n)]
        data += [text(name), places[name].T.astype("<f4").tobytes(), c.tobytes()]
    head = [b"HAND", struct.pack("<IIII", 1, len(ORDER), len(rest), tris.size), tris.astype("<u4").tobytes()]
    (OUT / "hands.bin").write_bytes(b"".join(head + data))
    print("## hands", len(rest), "corners", len(tris), "triangles")
