"""Hunting areas: hills, fields, woods and tracks, written as `.gmx` files.

Everything is worked out as the game plays it, with x to the east and y to the north. The file
has its rows the other way up (see `Map::as_played`)."""

import os
import struct

import numpy as np
from scipy import sparse
from scipy.ndimage import distance_transform_edt, map_coordinates
from scipy.sparse import linalg
from scipy.spatial import cKDTree

SIZE = 256
CELL = 256.0  # world units, of which 8 are a foot
RAIL = 48 / CELL  # length of a piece of fence
X, Y = np.meshgrid(np.arange(SIZE), np.arange(SIZE))


def noise(rng, scale):
    """Smooth noise with blobs of so many cells, about -1 to 1."""
    n = SIZE * 2
    f = np.hypot(*np.meshgrid(np.fft.fftfreq(n), np.fft.fftfreq(n)))
    a = np.fft.ifft2(np.fft.fft2(rng.standard_normal((n, n))) * np.exp(-((f * scale) ** 2) * 2.2)).real
    return (a / a.std())[:SIZE, :SIZE] * 0.5


def smoothstep(a, b, v):
    t = np.clip((v - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def curve(rng, a, b, bend):
    """Points of a winding way, half a cell apart."""
    a, b = np.array(a, float), np.array(b, float)
    n = max(8, int(np.hypot(*(b - a)) * 2))
    t = np.linspace(0, 1, n)
    side = np.array([-(b - a)[1], (b - a)[0]]) / np.hypot(*(b - a))
    off = sum(rng.uniform(-1, 1) * np.sin(np.pi * k * t) / k for k in range(1, 6)) * bend
    return a + t[:, None] * (b - a) + off[:, None] * side


def distance(points):
    return cKDTree(points).query(np.dstack([X, Y]))[0]


class Land:
    def __init__(self, seed):
        self.rng = np.random.default_rng(seed)
        self.seed = seed
        self.objects = []
        self.trails, self.more = [], None
        self.clear = np.zeros((SIZE, SIZE))
        self.level = None

    def hills(self, high, steep, ridges):
        """`high` feet from the lowest to the highest, more or less."""
        r = self.rng
        wx, wy = noise(r, 60) * 14, noise(r, 60) * 14
        big = noise(r, 85) + 0.45 * noise(r, 40)
        ridge = 1 - 2 * np.abs(np.clip(noise(r, 62), -1, 1))
        h = big * (1 - ridges) + ridge * ridges
        i = np.clip(Y + wy, 0, 255).astype(int), np.clip(X + wx, 0, 255).astype(int)
        h = (h[i] + 0.16 * steep * noise(r, 18) + 0.05 * steep * noise(r, 9)) * high * 0.4
        for _ in range(3):
            h = blur(h)
        self.h = h

    def creek(self, a, b, deep):
        """A dry valley with a flat floor."""
        self.run = curve(self.rng, a, b, 34)
        d = distance(self.run)
        self.h -= deep * np.exp(-((d / 13) ** 2))
        self.valley = d

    def carve(self, low, base, steep, spacing, wide, uneven=0.6, rounds=90, bench=None):
        """Lets the land rise and rain wear it down at the same time, until ridges, draws and gullies lead all of the
        water to `low`, whose heights are `base`, in real feet. It has dice of its own, so that trails, woods and
        buildings stay where they are.
        `steep`: degrees of the steepest tenth of it. `spacing`: more of it rounds the hills and moves the gullies
        apart. `wide`: how many cells apart high and low country are, and `uneven`: how much they differ."""
        r = np.random.default_rng(self.seed + 9000)
        n = SIZE * SIZE
        rise = np.clip(1 + uneven * 1.6 * noise(r, wide) + 0.35 * uneven * noise(r, wide / 3), 0.15, None).ravel()
        # Harder and softer rock.
        hard = np.exp(0.7 * noise(r, wide / 2)).ravel()
        fixed = low.ravel()
        h = np.where(fixed, 0, 0.4 * r.random(n) + 0.6 * (noise(r, 9).ravel() + 2))
        i = np.arange(n).reshape(SIZE, SIZE)
        ways = [(y, x) for y in (-1, 0, 1) for x in (-1, 0, 1) if y or x]
        p = np.pad(i, 1, mode="constant", constant_values=-1)
        near = np.stack([p[1 + y : SIZE + 1 + y, 1 + x : SIZE + 1 + x].ravel() for y, x in ways], 1)
        far = np.array([np.hypot(y, x) for y, x in ways])
        one = sparse.identity(n, format="csc")
        for round_ in range(rounds):
            # No two years are alike, or the gullies would all run along the cells.
            h = h + np.where(fixed, 0, 0.5 * noise(r, 2.5).ravel() * (round_ < rounds - 12))
            # Every place gives its water to the lowest one beside it.
            drop = np.where(near < 0, -1e9, (h[:, None] - h[near]) / far)
            k = drop.argmax(1)
            to = near[np.arange(n), k]
            flows = (drop[np.arange(n), k] > 0) & ~fixed
            who = np.flatnonzero(flows)
            much = linalg.spsolve((one - sparse.csc_matrix((np.ones(len(who)), (to[who], who)), (n, n))).tocsc(), np.ones(n), permc_spec="COLAMD")
            f = np.zeros(n)
            f[who] = 0.55 * hard[who] * much[who] ** 0.5 / far[k[who]]
            m = sparse.diags(1 + f) - sparse.csc_matrix((f[who], (who, to[who])), (n, n))
            h = linalg.spsolve(m.tocsc(), h + np.where(fixed, 0, rise), permc_spec="COLAMD")
            for _ in range(spacing):
                h = np.where(fixed, h, 0.5 * h + 0.5 * blur(h.reshape(SIZE, SIZE)).ravel())
        h = h.reshape(SIZE, SIZE)
        # They wind.
        e = np.minimum(1, distance_transform_edt(~low) / 5)
        j = np.clip(np.stack([Y + e * 2.4 * noise(r, 7), X + e * 2.4 * noise(r, 7)]), 0, SIZE - 1)
        h = np.where(low, h, blur(map_coordinates(h, j, order=1)))
        if bench:
            # Harder layers, which stand out as steps here and there.
            step, share = bench
            q = h / step + 0.3 * noise(r, 20)
            h = h + share * step * smoothstep(-0.2, 0.5, noise(r, 16)) * (smoothstep(0.3, 1.0, q % 1) - q % 1)
        slope = np.hypot(*np.gradient(h / 64))[8:-8, 8:-8]
        h = h * np.tan(np.radians(steep)) / np.quantile(slope[~low[8:-8, 8:-8]], 0.9)
        # Nothing is much steeper than that: what is, slides down.
        most = 64 * np.tan(np.radians(steep * 1.35))
        for _ in range(80):
            p = np.pad(h, 1, mode="edge")
            for y, x in ways:
                h = np.minimum(h, p[1 + y : SIZE + 1 + y, 1 + x : SIZE + 1 + x] + most * np.hypot(y, x))
        return base + np.where(low, h, blur(h))

    def track(self, a, b, bend=10, rng=None):
        points = curve(rng or self.rng, a, b, bend)
        d = distance(points)
        soft = self.h.copy()
        for _ in range(14):
            soft = blur(soft)
        w = np.exp(-((d / 2.4) ** 2))
        self.h = self.h * (1 - w) + soft * w
        self.tracks = np.minimum(getattr(self, "tracks", 1e9), d)
        return points

    def trail(self, places, wide, bend=1.0, ring=True):
        """A winding trail through these places, half as wide as so many feet, and back to the first.
        Without `ring` it is a road from edge to edge, and is closed around the outside."""
        p = np.array(places, float)
        if ring:
            q = np.vstack([p[-1:], p, p[:2]])
            out = []
            for a, b, c, d in zip(q[:-3], q[1:-2], q[2:-1], q[3:]):
                t = np.linspace(0, 1, max(4, int(np.hypot(*(c - b)) * 3)), endpoint=False)[:, None]
                out.append(0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t**2 + (3 * b - a - 3 * c + d) * t**3))
            p = np.vstack(out)
        # It never runs straight.
        n = len(p)
        wild = np.fft.rfft(self.rng.standard_normal((n, 2)), axis=0)
        f = np.arange(len(wild))[:, None] / (n / 3)
        # Bends about 6 to 12 cells long.
        wild = np.fft.irfft(wild * np.exp(-(((f - 0.11) / 0.06) ** 2)), n, axis=0)
        fade = 1.0 if ring else np.minimum(1, np.minimum(np.arange(n), np.arange(n)[::-1]) / 30)[:, None]
        p = p + wild / wild.std() * 0.55 * bend * fade
        d = distance(p)
        soft = self.h.copy()
        for _ in range(4):
            soft = blur(soft)
        w = 0.8 * np.exp(-((d / 1.3) ** 2))
        self.h = self.h * (1 - w) + soft * w
        self.near = np.minimum(getattr(self, "near", 1e9), d)
        if not ring:
            p = np.vstack([p, [(270, p[-1][1]), (270, -14), (-14, -14), (-14, p[0][1])]])
        self.trails.append((wide * 8, p * CELL))
        return p

    def water(self, run):
        """Lets the ground fall along the water, and cuts a small valley with steep sides."""
        i = np.clip(np.round(run).astype(int), 0, SIZE - 1)
        h = self.h[i[:, 1], i[:, 0]]
        if h[: len(h) // 2].mean() < h[len(h) // 2 :].mean():
            h = -((np.maximum.accumulate(-h) + np.minimum.accumulate(-h[::-1])[::-1]) / 2)
        else:
            h = (np.maximum.accumulate(h[::-1])[::-1] + np.minimum.accumulate(h)) / 2
        h = np.convolve(np.pad(h, 12, mode="edge"), np.ones(25) / 25, "valid")
        d, k = cKDTree(run).query(np.dstack([X, Y]))
        w = np.exp(-((d / 5) ** 2))
        self.h = self.h * (1 - w) + h[k] * w + 9 * (1 - np.exp(-((d / 1.7) ** 2))) * np.exp(-((d / 9) ** 2))

    def flat(self, x, y, r):
        """A level place, for a building."""
        d = np.hypot(X - x, Y - y)
        w = 1 - smoothstep(r, r * 2.6, d)
        self.h = self.h * (1 - w) + self.h[int(y), int(x)] * w
        self.clear = np.maximum(self.clear, 1 - smoothstep(r, r * 1.7, d))

    def put(self, name, x, y, angle=0.0, scale=1.0, sink=0.0):
        # In steps, since the game stores each size of a thing once.
        scale = round(scale * 5) / 5
        self.objects.append((f"Object-{name}--19-0", x * CELL, y * CELL, angle, -sink, scale))


def blur(a):
    p = np.pad(a, 1, mode="edge")
    return (p[1:-1, 1:-1] * 2 + p[:-2, 1:-1] + p[2:, 1:-1] + p[1:-1, :-2] + p[1:-1, 2:]) / 6


def spline(f):
    return np.array([(1 - f) ** 3, 3 * f**3 - 6 * f**2 + 4, 3 * (1 - f) ** 3 - 6 * (1 - f) ** 2 + 4, f**3]) / 6


def shown(h, x, y):
    """The ground between the corners of the cells, as the new version draws it: see `spline` in map.rs."""
    i, j = int(x), int(y)
    at = np.ix_(np.clip(np.arange(j - 1, j + 3), 0, SIZE - 1), np.clip(np.arange(i - 1, i + 3), 0, SIZE - 1))
    return spline(y - j) @ h[at] @ spline(x - i)


STATES = {
    "OR": dict(high=420, steep=1.1, ridges=0.45, base=(44.9, 123.8, 700)),
    "TX": dict(base=(28.3, 98.9, 480)),
    "LA": dict(base=(30.0, 91.4, 6)),
    # Grounds: under broad leaves, under conifers, field, track. Then the trees of the
    # broad-leaved woods, of the conifers, and what grows under and beside them.
    "GA": dict(high=150, steep=1.0, ridges=0.15, base=(32.9, 83.6, 500)),
    "MI": dict(ground=["RedWoods", "OakWoods", "GoldField", "BrownTrack"], broad=["Maple_Sugar", "Maple_Red", "Birch", "Oak_Red"], needle=["Pine_White"], low=["Sumac_Bush", "Maple_Young"], high=230, steep=1.0, ridges=0.2, base=(44.7, 85.0, 900)),
    "PA": dict(ground=["Snow", "ThinSnow", "Snow", "SnowTrack"], broad=["Bare_Oak", "Bare_Beech", "Bare_Alder", "Bare_Birch"], needle=["Spruce_Hemlock"], low=["Bare_Bush", "Spruce_Young"], high=380, steep=1.1, ridges=0.4, base=(41.4, 77.6, 1700)),
    "WA": dict(ground=["Snow", "ThinSnow", "Snow", "SnowTrack"], broad=["Bare_Alder", "Spruce_Blue"], needle=["Fir_Douglas", "Cedar_Red"], low=["Bare_Bush", "Fir_Young"], high=900, steep=1.2, ridges=0.55, base=(47.6, 121.4, 2400)),
}
SOUNDS = {
    "OR": ["ASBird6", "ASBird5", "ASFlycatcher", "ASHawkScreech2", "ASOtherHunter"],
    "TX": ["ASBird5", "ASBird6", "ASCrickets", "ASInsect1", "ASHawkScreech1", "ASHawkScreech2", "ASSkylark", "ASOtherHunter"],
    "LA": ["ASBird5", "ASBird6", "ASCrickets", "ASInsect1", "ASFlycatcher", "ASHawkScreech2", "ASOtherHunter"],
    "GA": ["ASAnimal1", "ASBird5", "ASBird6", "ASCrickets", "ASHawkScreech1", "ASInsect1", "ASFlycatcher", "ASSkylark", "ASOtherHunter"],
    "MI": ["ASBird5", "ASBird6", "ASHawkScreech1", "ASHawkScreech2", "ASSkylark", "ASAnimal1", "ASOtherHunter"],
    "PA": ["ASBird5", "ASHawkScreech1", "ASHawkScreech2", "ASOtherHunter"],
    "WA": ["ASBird6", "ASHawkScreech1", "ASHawkScreech2", "ASOtherHunter"],
}

# File, state, name, seed, share of conifers, share of fields, buildings, pin on the map of the
# country (640 x 480), and what the player reads.
AREAS = [
    ("GA-Briar-Creek", "GA", "Briar Creek, GA", 101, 0.35, 0.30, ["Barn"], (243, 160), "Gentle hills of longleaf pine and turkey oak around an old barn, with wide patches of golden wiregrass between them. Deer are plentiful and you see far, so this is a good place for a first hunt. Watch the edges of the grass in the morning."),
    ("GA-Cane-Hollow", "GA", "Cane Hollow, GA", 102, 0.25, 0.18, ["TreeStand"], (238, 156), "Pines and rust-red oaks along a winding hollow full of palmetto. The deer use the bottom of the hollow to move without being seen. Wait above it, or climb into the stand and be patient. An old farmhouse stands empty beside one of the trails."),
    ("GA-Longleaf", "GA", "Longleaf Tract, GA", 103, 0.72, 0.22, ["Cabin"], (235, 167), "Tall pines on needles and pale sand. You can see a long way between the trunks, and so can the deer. Move slowly, crouch often, and take a rifle. The old fire tower beside the trail gives the best view of all."),
    ("MI-Amber-Ridge", "MI", "Amber Ridge, MI", 201, 0.18, 0.06, ["Cabin"], (217, 84), "Sugar maples at the height of their colours cover these long ridges. Fallen leaves hide the tracks, but the open tops of the ridges give a good view into the valleys on both sides."),
    ("MI-Old-Orchard", "MI", "Old Orchard Road, MI", 202, 0.18, 0.13, ["Barn"], (213, 74), "Farm land that is slowly turning back into woods. Golden fields are broken up by strips of maple and oak. Bow hunters can get close by staying inside the strips."),
    ("MI-Whitepine", "MI", "Whitepine Lake Trail, MI", 203, 0.40, 0.06, ["TreeStand"], (214, 64), "Dark stands of white pine between birches and red maples. The thick cover makes for short shots. Sounds matter here: listen, and answer with a call."),
    ("PA-Hemlock-Run", "PA", "Hemlock Run, PA", 301, 0.35, 0.20, ["Cabin"], (254, 101), "First snow on a quiet mountain valley. Tracks are easy to follow, and the bare hardwoods hide little. The hemlocks along the run are where the deer bed down. A stone shelter with a hearth stands beside the trail."),
    ("PA-Miller-Farm", "PA", "Miller Farm, PA", 302, 0.20, 0.36, ["Barn"], (258, 94), "Snowy fields and wood lots around an old farm. The deer cross the open ground early and late in the day. Long shots are common, so mind the wind."),
    ("PA-Stony-Gap", "PA", "Stony Gap, PA", 303, 0.28, 0.12, ["TreeStand"], (248, 96), "Steep, rocky slopes with a gap between two ridges. Everything that wants to get to the other side has to come through. A long walk, but worth it."),
    ("WA-Cedar-Fork", "WA", "Cedar Fork, WA", 401, 0.75, 0.16, ["Cabin"], (36, 43), "Giant firs and cedars under fresh snow, with small clearings between them. It is dim and quiet, and the deer are hard to see until they move. Follow the creek to a bridge of logs and a trapper's cabin."),
    ("WA-High-Meadow", "WA", "High Meadow, WA", 402, 0.62, 0.34, ["TreeStand"], (44, 37), "Wide white meadows below the peaks. The deer feed at their edges. There is little cover in the open, so plan your way before you leave the truck."),
    ("WA-Old-Growth", "WA", "Old Growth Pass, WA", 403, 0.86, 0.10, ["Barn"], (39, 31), "The highest and wildest of all areas, with steep climbs and very old forest. Some hunters say that there is something else up here besides deer. An old mine is hidden at the foot of a slope."),
]

AREAS += [
    ("LA-Atchafalaya", "LA", "Atchafalaya, LA", 501, 0.30, 0.45, [], (187, 181), "Dark, still water between bald cypresses in their rusty autumn colours. Low ridges and old logging trails keep your feet dry. Deer wade through the shallows but go around deep water, so watch the places where they cross."),
    ("LA-Cypress-Bend", "LA", "Cypress Bend, LA", 502, 0.36, 0.40, ["FishingShack"], (192, 187), "A wide bayou winds through old cypresses hung with moss. Follow the trail along its bank to a fishing shack that stands on stilts over the water. Mist lies on the bayou, and sound carries far across it."),
    ("LA-Oak-Ridge", "LA", "Oak Ridge, LA", 503, 0.58, 0.25, [], (184, 188), "The driest of the swamps. Live oaks with limbs as thick as trees shade the ridges, with palmettos below them and flooded woods on both sides. Deer come up here for the acorns."),
]

AREAS += [
    ("TX-Mesquite-Flat", "TX", "Mesquite Flat, TX", 601, 0.34, 0.42, [], (138, 202), "Low, open country with wide patches of golden grass between mesquites and prickly pear. You see far, and the deer know it. Keep low, use the thickets, and be ready for a long shot."),
    ("TX-Nueces-Draw", "TX", "Nueces Draw, TX", 602, 0.62, 0.20, [], (146, 202), "Thick, thorny brush along a dry creek. The deer walk its pale bed of stones to cross the thickets, because nothing else gets through them. Follow the draw, or wait where a trail crosses it."),
    ("TX-Windmill-Pasture", "TX", "Windmill Pasture, TX", 603, 0.42, 0.36, ["Windmill"], (142, 195), "A ranch that was given up long ago. Its windmill still stands beside the road, with a stone tank, a line shack and what is left of a fence of cedar posts. Climb up to the platform and look out over the brush."),
]

AREAS += [
    ("OR-Alder-Fork", "OR", "Alder Fork, OR", 701, 0.55, 0.14, [], (27, 58), "A wide, quiet river between wooded hills, with drift logs along its banks and mist over the water. The deer come down to drink early in the day. Keep to the trail along the bank, and look across."),
    ("OR-Camp-Creek", "OR", "Camp Creek, OR", 702, 0.70, 0.10, ["Bunkhouse"], (21, 53), "Loggers left this valley long ago. Their bunkhouse, a steam engine and a trestle over the creek still stand, and moss is taking them back. The rails give a good view up and down the water."),
    ("OR-Fern-Hollow", "OR", "Fern Hollow, OR", 703, 0.80, 0.08, [], (19, 61), "Spruces as thick as a house is wide, and ferns up to your waist. It is dim and wet, and every sound is soft. Walk slowly along the creek, because you will hear a deer here before you see it."),
]

# Where it can rain or snow, as on two of the original's three maps of each state.
WEATHER = {"OR-Alder-Fork", "OR-Camp-Creek", "OR-Fern-Hollow", "TX-Mesquite-Flat", "TX-Nueces-Draw", "LA-Atchafalaya", "LA-Cypress-Bend", "GA-Briar-Creek", "GA-Cane-Hollow", "MI-Amber-Ridge", "MI-Whitepine", "PA-Hemlock-Run", "PA-Stony-Gap", "WA-Cedar-Fork", "WA-Old-Growth"}


def properties_of(area):
    file, state, name, seed, _, _, _, pin, about = area
    s = STATES[state]
    lat, long_, alt = s["base"]
    properties = {
        "DH2-MapName": name, "DH2-MapDesc": about, "DH2-MapX": pin[0], "DH2-MapY": pin[1], "DH2-MapRandom": seed, "DH2-StateName": state,
        "DH2-BaseLat": lat, "DH2-BaseLong": long_, "DH2-BaseAlt": alt, "DH2-DeerDensity": "1.35", "DH2-CrowDensity": "0.70", "DH2-FoxDensity": "1.10", "DH2-MapSoundLoop": "ASWildlifeLoop",
    }
    properties |= {f"DH2-MapSound{i:02}": v for i, v in enumerate(SOUNDS[state])}
    if file in WEATHER:
        properties["DH2-MapAllowSnow" if state in ("PA", "WA") else "DH2-MapAllowRain"] = "Y"
    return properties


# A place beside a trail for a building that others make: which map, how far it is from the trail,
# and what comes there. `docs/ASSETS.md` says where they are.
SPOTS = {"PA-Hemlock-Run": "StoneShelter", "MI-Whitepine": "RuinedCabin", "GA-Longleaf": "FireTower", "GA-Cane-Hollow": "Farmhouse"}


def told(m, name, at, angle):
    m.put(name, *at, angle)
    print(f"{name} at x {at[0] * CELL:.0f}, y {at[1] * CELL:.0f} (world units), angle {np.degrees(angle):.1f}")


def cabin(m):
    """A trapper's cabin across the run, and a bridge of logs that leads to it from the trail."""
    beside, left = m.creekside
    # Where the trail and the water run straight.
    turn = [abs(left[k - 1][0] * left[k + 1][1] - left[k - 1][1] * left[k + 1][0]) for k in range(2, 12)]
    k = 2 + int(np.argmin(turn))
    l = left[k]
    middle = beside[k] - l * 0.38
    house = middle - l * 0.86
    # The run is as low as its banks here.
    m.flat(*(middle - l * 0.4), 1.5)
    m.clear[tuple(np.round([house[1] - 0.5, house[0] - 0.5]).astype(int))] = 1
    angle = np.arctan2(l[0], -l[1])
    told(m, "LogBridge", middle, angle)
    told(m, "TrapperCabin", house, angle)
    across = np.array([-l[1], l[0]])
    door = house + l * 0.36
    m.trail([beside[k] + l * 0.05, middle + l * 0.2, middle - l * 0.2, door, door + across * 0.16, middle - l * 0.2 + across * 0.03, middle + l * 0.2 + across * 0.03], 0.7, 0.0)
    m.spot = ("TrapperCabin", *(house * CELL), 0, 0, 0)


def mine(m, way, r):
    """A steep hillside beside the wide trail, with the timbers of an old mine at its foot."""
    best = []
    for i in range(30, len(way) - 30, 3):
        for q in range(4):
            back = np.array([(0, 1), (-1, 0), (0, -1), (1, 0)][q])
            along = np.array([back[1], -back[0]])
            p = way[i] + back * 1.4
            if not (24 < p[0] < 232 and 24 < p[1] < 232) or np.hypot(*(p - np.array(m.objects[0][1:3]) / CELL)) < 30:
                continue
            # In the middle of a cell across, and 70 units before a row of heights.
            c = np.where(along != 0, np.floor(p) + 0.5, np.round(p) - back * 70 / 256)
            h = lambda q: m.h[int(np.clip(q[1], 0, 255)), int(np.clip(q[0], 0, 255))]
            best.append((h(c + back * 6) + h(c + back * 3) - 2 * h(c) - 30 * abs(np.dot(way[i + 3] - way[i - 3], back)), tuple(c), q, i))
    _, c, q, i = max(best)
    c = np.array(c)
    back = np.array([(0, 1), (-1, 0), (0, -1), (1, 0)][q])
    along = np.array([back[1], -back[0]])
    k = (X - c[0]) * back[0] + (Y - c[1]) * back[1] - 70 / 256
    j = np.abs((X - c[0]) * along[0] + (Y - c[1]) * along[1])
    level = m.h[int(c[1]), int(c[0])]
    w = np.exp(-np.maximum(0, np.hypot(np.maximum(j - 1.6, 0), np.maximum(np.abs(k + 0.5) - 1.6, 0))) ** 2 / 4)
    h = m.h * (1 - w) + level * w
    hill = level + 42 * (1 - np.exp(-np.maximum(k, 0) / 1.05)) * np.exp(-((np.maximum(j - 1, 0) / 5) ** 2) - (k / 10) ** 2)
    m.h = np.where(k > 0.01, np.maximum(h, hill), h)
    for s in (-0.5, 0.5):
        for b in (-70 / 256, 0.6):
            q_ = c + along * s * 0.3 + back * b
            m.clear[int(q_[1]), int(q_[0])] = 1
    m.near = np.minimum(m.near, np.hypot(j, k + 1.2))
    angle = q * np.pi / 2
    told(m, "MineEntrance", c, angle)
    for s in (-1, 1):
        for t in range(5):
            at = c + along * s * r.uniform(0.36, 0.62) + back * r.uniform(-0.25, 0.45)
            m.put(r.choice(["Boulder", "Slab", "Slab"]), *at, r.uniform(0, 6.3), r.choice([0.6, 0.8, 1.0]), 1.0)


def thick(area):
    """Dense woods of trees of every age, with narrow trails, glades and fallen trunks."""
    file, state, name, seed, conifers, fields, buildings, pin, about = area
    s = STATES[state]
    t = THICK[state]
    m = Land(seed)
    r = m.rng
    # Of their own, so that the woods stay as they are with other stones.
    stones = np.random.default_rng(seed + 77)
    m.hills(s["high"], s["steep"], s["ridges"])
    m.creek((r.uniform(40, 216), -10), (r.uniform(40, 216), 266), s["high"] * 0.16)
    if file in RELIEF:
        if state == "OR":
            m.h = m.carve(*valley(m, 60), **RELIEF[file]) / 2
        else:
            # Into the large hills that are there already, whose ridges stay.
            low, _ = valley(m, 0)
            m.gentle = m.h
            m.h = 0.65 * m.h + m.carve(low, 0.0, **RELIEF[file]) / 2
            soft = m.h
            for _ in range(8):
                soft = blur(soft)
            k = np.exp(-((distance_transform_edt(~low) / 2.2) ** 2))
            m.h = m.h * (1 - k) + soft * k
    enter, leave = (-14, r.uniform(60, 196)), (270, r.uniform(60, 196))
    road = m.trail(curve(r, enter, leave, 26), 3.0, 0.6, ring=False)[:-4]
    middle = int(len(road) * r.uniform(0.4, 0.6))
    at, way = road[middle], road[middle + 2] - road[middle - 2]
    way /= np.hypot(*way)
    side = np.array([-way[1], way[0]])
    truck = at + side * 0.42
    turn = np.arctan2(side[1], side[0]) + r.uniform(-0.5, 0.5)
    house = np.clip(truck + 46 * np.array([np.cos(turn), np.sin(turn)]), 40, 215)
    # From the truck past the building and back; one on the other side of the road; and a wide one.
    out = (house - truck) / np.hypot(*(house - truck))
    across = np.array([-out[1], out[0]])
    m.trail([at, truck + out * 16 + across * 5, house - out * 0.2 + across * 1.3, house + out * 16 + across * 12, house + across * 34, truck + out * 22 + across * 36, truck + across * 24], 0.95)
    m.trail([at - way * 1.5, at - side * 14 - way * 8, at - side * 34 - way * 26, at - side * 52, at - side * 36 + way * 26, at - side * 15 + way * 12], 0.9)
    wide = 128 + 88 * np.array([(np.cos(a) * r.uniform(0.75, 1.1), np.sin(a) * r.uniform(0.75, 1.1)) for a in np.arange(9) * 6.283 / 9])
    wide_ = m.trail(wide, 0.85)
    if state in ("PA", "WA", "OR"):
        # Water in it: a trail that is as wide as no other. The shader draws it.
        run = m.trail(m.run, 5.0, 1.6, ring=False)[:-4]
        m.water(run)
        m.bed = run
        if file == "OR-Alder-Fork":
            river(m, run)
        inside = [i for i in range(8, len(run) - 8) if 10 < run[i][0] < 246 and 10 < run[i][1] < 246]
        steps_ = np.r_[0, np.cumsum(np.hypot(*np.diff(run, axis=0).T))]
        # In groups, some in the water and most of them at its edge.
        r_ = r
        r = stones
        for at_ in np.arange(steps_[inside[0]], steps_[inside[-1]], 0.42):
            if r.random() < 0.15:
                continue
            t_ = at_ + r.uniform(-0.12, 0.12)
            q0, q1 = (np.array([np.interp(t_ + e, steps_, run[:, k]) for k in (0, 1)]) for e in (-0.1, 0.1))
            n_ = np.array([-(q1 - q0)[1], (q1 - q0)[0]]) / 0.2
            x, y = (q0 + q1) / 2 + n_ * r.choice([-1, 1]) * abs(r.normal(0.085, 0.05))
            what = r.choice(["Slab", "Slab", "Slab", "Rock", "Boulder"] if state == "PA" else ["Slab", "Rock", "Rock", "Boulder", "Boulder"])
            m.put(what, x, y, np.arctan2(*(q1 - q0)[::-1]) + r.normal(0, 0.6), r.choice([0.6, 0.8, 1.0, 1.4]) * (0.5 if what == "Boulder" else 1.0), 1.0)
        r = r_
        # A trail that goes along the water, and comes back higher up.
        near = min(inside, key=lambda i: np.hypot(*(run[i] - at)))
        first = max(inside[0], min(near + (6 if len(run) - near > near else -106), inside[-1] - 100))
        along = run[first : first + 100 : 5]
        ahead = np.gradient(along, axis=0)
        ahead /= np.hypot(*ahead.T)[:, None]
        left = np.array([-ahead[:, 1], ahead[:, 0]]).T
        beside = along + left * {"PA": 0.33, "WA": 0.38, "OR": 1.75 if m.level is not None else 0.62}[state]
        back = along[::-4] + left[::-4] * r.uniform(9, 15, (len(along[::-4]), 1))
        m.trail(np.vstack([beside, back]), 0.8, 0.10)
        m.creekside = (beside, left)
        if "Bunkhouse" in buildings:
            m.waiting = (run, inside)
    m.flat(*truck, 0.9)
    m.put("Truck", *truck, np.arctan2(way[1], way[0]) + r.uniform(-0.08, 0.08))
    m.put("Sign", *(at - side * 0.35 + way * 0.6), 0.3)
    if "Bunkhouse" in buildings:
        camp(m, m.waiting)
        buildings = []
    for b in buildings:
        m.flat(*house, 1.2 if b == "TreeStand" else 2.0)
        face = np.arctan2(*(truck - house)[::-1]) + np.pi / 2
        m.put(b, *(house + out * 1.0), face)
        if b != "TreeStand":
            beside = np.array([np.cos(face), np.sin(face)])
            m.put("Woodpile" if b == "Cabin" else "Trough", *(house + out * -0.3 + beside * 0.72), face + 0.3)
            for k in range(14):
                m.put("Fence", *(house - out * 0.3 - beside * (0.7 + k * RAIL)), face)
    if file in SPOTS:
        # Off the first trail, 18 feet from its middle to the middle of the place, where that is
        # nearest to the middle of a cell. Only that cell has no trees, so the woods close around it.
        p = m.trails[-1 if state in ("PA", "WA") else 1][1] / CELL
        best = []
        for i in range(int(len(p) * 0.09), int(len(p) * (0.28 if state in ("PA", "WA") else 0.2))):
            ahead = p[i + 3] - p[i - 3]
            ahead /= np.hypot(*ahead)
            spot = p[i] + np.array([-ahead[1], ahead[0]]) * 18 / 32
            best.append((np.hypot(*(spot % 1 - 0.5)), i, spot, ahead))
        _, i, spot, ahead = min(best, key=lambda b: b[0])
        clear = m.clear.copy()
        m.flat(*spot, 1.6)
        m.clear = clear
        if state == "GA":
            # The pines stand back a little, so that one sees it from the trail.
            x, y = int(spot[0]), int(spot[1])
            m.clear[y - 1 : y + 2, x - 1 : x + 2] = np.maximum(m.clear[y - 1 : y + 2, x - 1 : x + 2], 0.35)
        m.clear[int(spot[1]), int(spot[0])] = 1
        if state == "PA":
            # A wall of field stones runs up to it from both sides.
            for s_ in (-1, 1):
                for k in range(12):
                    bend = 0.012 * max(0, k - 2) ** 1.6
                    q = spot + ahead * s_ * (15.2 + 9.6 * k) / 64 + np.array([-ahead[1], ahead[0]]) * (4 / 64 + bend)
                    m.put("StoneWall", *q, np.arctan2(ahead[1], ahead[0]) + s_ * 0.05 * min(k, 6) * (k > 2) + r.uniform(-0.05, 0.05) + (np.pi if r.random() < 0.5 else 0))
        # Its open front, -y, looks to the trail.
        m.put(SPOTS[file], *spot, np.arctan2(ahead[1], ahead[0]))
        far = np.array([spot[0] - truck[0], spot[1] - truck[1]]) * 32
        m.spot = (SPOTS[file], *np.round(spot * CELL), round(float(np.degrees(np.arctan2(ahead[1], ahead[0])))), *np.round(far))
        print(f"{file}: {m.spot[0]} at x {m.spot[1]:.0f}, y {m.spot[2]:.0f} (world units), the trail runs at {m.spot[3]} degrees, {m.spot[4]:.0f} feet east and {m.spot[5]:.0f} feet north of the truck")

    if file == "WA-Cedar-Fork":
        cabin(m)
    if file == "WA-Old-Growth":
        mine(m, wide_, stones)

    # Fields and woods stay where they were before the rain carved the land.
    slope = np.hypot(*np.gradient(getattr(m, "gentle", m.h)))
    open_ = noise(r, 26) - slope / (np.median(slope) + 1e-6) * 0.12 + 0.15 * noise(r, 7)
    if state in ("PA", "WA", "OR"):
        # The woods close over the run.
        open_ = open_ - 1.2 * np.exp(-((m.valley / 11) ** 2))
    field = smoothstep(-0.03, 0.05, open_ - np.quantile(open_, 1 - fields * (1 if state in ("GA", "MI") else 0.7 if state == "WA" else 0.4 if fields < 0.3 else 0.6)))
    # Glades, small and many, so that one sees a deer here and there from far.
    holes = noise(r, 5) + 0.35 * noise(r, 14)
    glade = smoothstep(0.0, 0.12, holes - np.quantile(holes, 0.87))
    kind = noise(r, 22) + 0.35 * noise(r, 5)
    pine = kind > np.quantile(kind, 1 - conifers)
    empty = m.clear
    wood = (1 - field) * (1 - empty) * (1 - 0.8 * glade)
    ground = np.where(pine, 1, 0)
    ground[(noise(r, 12) > 0.35) & (ground == 0)] = 1
    ground[field > 0.5] = 2
    plants = t["plants"]
    find = plants.index
    # Trees of a kind stand together, but never alone.
    stands = noise(r, 13)
    rank = np.argsort(np.argsort(stands.ravel())).reshape(stands.shape) / stands.size
    dice = lambda: r.random((SIZE, SIZE))
    any_ = lambda names, u: np.array([find(n) for n in names])[(u * len(names)).astype(int) % len(names)]
    age = lambda a, b: np.clip(a + (b - a) * dice() + 30 * noise(r, 8), 0, 255)
    m.density = wood
    slots, m.more = t["slots"](m, r, dict(pine=pine, rank=rank, edge=np.clip(1 - np.abs(field - 0.5) * 2, 0, 1) * (1 - empty), field=field, glade=glade, empty=empty, wood=wood, find=find, any=any_, age=age, dice=dice))
    if m.level is not None:
        m.h = m.h - m.water_at
    if state == "PA":
        # Walls of farms that the woods have taken back.
        for _ in range(9):
            i = r.integers(40, len(wide_) - 40)
            p_, way_ = wide_[i], wide_[i + 2] - wide_[i - 2]
            a = np.arctan2(way_[1], way_[0]) + r.uniform(-0.4, 0.4)
            q = p_ + np.array([-np.sin(a), np.cos(a)]) * r.choice([-1, 1]) * r.uniform(0.35, 0.6)
            for k in range(r.integers(6, 15)):
                if not (4 < q[0] < 252 and 4 < q[1] < 252) or m.near[int(q[1]), int(q[0])] < 0.05:
                    break
                m.put("StoneWall", *q, a + (np.pi if r.random() < 0.5 else 0))
                q = q + np.array([np.cos(a), np.sin(a)]) * 9.6 / 64
                a += r.uniform(-0.07, 0.07)
    if state == "PA":
        # Stones that ice has left, most of them where one sees them from a trail.
        r = stones
        for half, p_ in m.trails:
            if half > 34:
                continue
            p_ = p_ / CELL
            for i in range(0, len(p_) - 1):
                if r.random() > 0.20 or not (4 < p_[i][0] < 252 and 4 < p_[i][1] < 252):
                    continue
                w_ = p_[i + 1] - p_[i]
                w_ = w_ / max(np.hypot(*w_), 1e-6)
                x, y = p_[i] + w_ * r.uniform(0, 0.4) + np.array([-w_[1], w_[0]]) * r.choice([-1, 1]) * (0.17 + r.exponential(0.30))
                what = r.choice(["Slab", "Rock", "Boulder"], p=[0.55, 0.3, 0.15])
                if m.clear[int(y), int(x)] < 0.1:
                    m.put(what, x, y, r.uniform(0, 6.3), r.choice([0.6, 1.0, 1.4, 1.8]) * (0.5 if what == "Boulder" else 1.0), 1.5)
    for name_, count, scale in (("Rock", 40, (0.6, 1.7)), ("Boulder", 9, (0.8, 1.5))) if state != "PA" else (("Rock", 60, (0.6, 1.8)), ("Slab", 80, (0.7, 1.6)), ("Boulder", 20, (0.5, 1.2))):
        for _ in range(count):
            x, y = r.uniform(16, 240, 2)
            if empty[int(y), int(x)] < 0.1 and m.near[int(y), int(x)] > (0.9 if state != "PA" else 0.45):
                m.put(name_, x, y, r.uniform(0, 6.3), r.uniform(*scale), 1.5)
    return file, m, ground, t["ground"], plants, slots, properties_of(area)


def michigan(m, r, a):
    find, any_, age, dice, wood, pine, rank, field = (a[k] for k in ("find", "any", "age", "dice", "wood", "pine", "rank", "field"))
    broad = ["Maple_Gold", "Birch_White", "Oak_Rust", "Birch_White", "Maple_Scarlet"]
    mixed = lambda: any_(broad, np.clip(rank * 0.45 + dice() * 0.55, 0, 0.999))
    single = 0.10 * field * (1 - a["empty"])
    needles = np.full(rank.shape, find("Pine_East"))
    saplings = np.clip(noise(r, 6) + 0.35, 0, 1)
    full = lambda name: np.full(rank.shape, find(name))
    big = lambda share: np.where(dice() < np.where(pine, share, share * 0.36), needles, mixed())
    first = [
        (big(0.7), age(110, 255), wood * 0.80 + single * 0.5),
        (big(0.6), age(60, 255), wood * 0.75),
        (big(0.5), age(30, 230), wood * 0.70),
        (np.where(dice() < 0.72, full("Birch_Clump"), needles), age(30, 230), wood * 0.50),
    ]
    # And how often.
    more = [
        (big(0.45), age(30, 220), wood * 0.80, 5),
        (full("Pine_Sapling"), np.where(dice() < 0.93, age(0, 100), age(90, 255)), wood * (0.14 + 0.62 * saplings) + single, 5),
        (np.where(dice() < 0.22, full("Pine_Sapling"), np.where(dice() < 0.6, full("Maple_Sapling"), full("Maple_Pole"))), age(20, 255), wood * 0.75 + single, 5),
        (np.where(dice() < 0.7, full("Log_Fallen"), full("Stump_Cut")), age(0, 255), wood * 0.30, 3),
    ]
    return first, more


def georgia(m, r, a):
    """Open woods of longleaf pine on needles and sand: all ages, turkey oaks in groups, young pines
    where there is light. `share` of conifers says how few oaks there are."""
    find, age, dice, wood, pine, field = (a[k] for k in ("find", "age", "dice", "wood", "pine", "field"))
    full = lambda name: np.full(field.shape, find(name))
    single = field * (1 - a["empty"])
    # Oaks stand in groups below the pines.
    groups = smoothstep(-0.45, 0.10, noise(r, 3) + 0.5 * noise(r, 11))
    oaks = np.where(pine, 0.7, 1.0) * (0.25 + 0.75 * groups)
    young = smoothstep(-0.25, 0.5, noise(r, 4) + 0.5 * noise(r, 12))
    tall = lambda pole: np.where(dice() < pole, full("Pine_Longleaf_Pole"), full("Pine_Longleaf"))
    oak = lambda: np.where(dice() < 0.4, full("Oak_Turkey_Twin"), full("Oak_Turkey"))
    first = [
        (tall(0.1), age(90, 255), wood * 0.85 + single * 0.16),
        (tall(0.3), age(60, 255), wood * 0.70 + single * 0.08),
        (tall(0.5), age(30, 255), wood * 0.55),
        (oak(), age(70, 255), wood * 0.85 * oaks),
    ]
    more = [
        (tall(0.75), age(10, 230), wood * 0.42, 5),
        (full("Pine_Bottlebrush"), np.where(dice() < 0.75, age(0, 150), age(100, 255)), wood * (0.14 + 0.50 * young) + single * 0.30, 6),
        (np.where(dice() < 0.5, full("Oak_Scrub"), oak()), age(0, 220), wood * 0.40 * oaks + single * 0.04, 4),
        (np.where(dice() < 0.76, full("Branch_Fallen"), np.where(dice() < 0.75, full("Pine_Fallen"), full("Pine_Stump"))), age(0, 255), wood * 0.55, 4),
    ]
    return first, more


def pennsylvania(m, r, a):
    """Tall bare hardwoods, hemlocks along the run, and young beeches that keep their pale leaves."""
    find, any_, age, dice, wood, rank, field = (a[k] for k in ("find", "any", "age", "dice", "wood", "rank", "field"))
    full = lambda name: np.full(rank.shape, find(name))
    broad = ["Bare_Oak", "Bare_Beech", "Bare_Oak", "Bare_Birch", "Bare_Beech"]
    mixed = lambda: any_(broad, np.clip(rank * 0.5 + dice() * 0.5, 0, 0.999))
    single = 0.10 * field * (1 - a["empty"])
    # Dark groves in the valley, hardly any on the ridges.
    run = 1 - smoothstep(7, 15, m.valley + 5 * noise(r, 7))
    groves = smoothstep(0.62, 0.85, noise(r, 9) + 0.2 * noise(r, 3))
    dark = np.clip(0.03 + 0.42 * run + 0.45 * groves, 0, 0.7)
    big = lambda share: np.where(dice() < dark * share, full("Spruce_Hemlock"), mixed())
    young = np.clip(noise(r, 6) + 0.30, 0, 1) * (1 - 0.7 * run)
    first = [
        (big(0.9), age(90, 255), wood * 0.95 + single * 0.6),
        (big(1.0), age(70, 255), wood * 0.90),
        (big(0.8), age(30, 230), wood * 0.85),
        (np.where(dice() < 0.12, full("Oak_Holding"), np.where(dice() < 0.35, full("Beech_Holding"), full("Bare_Pole"))), age(30, 255), wood * 0.85),
    ]
    more = [
        (np.where(dice() < dark * 0.7, full("Spruce_Young"), np.where(dice() < 0.25, mixed(), full("Bare_Pole"))), age(0, 240), wood * 0.75, 4),
        (full("Beech_Young"), age(20, 255), wood * (0.12 + 0.60 * young) + single * 0.5, 4),
        (np.where(dice() < 0.62, full("Branch_Oak"), np.where(dice() < 0.8, full("Log_Fallen"), full("Stump_Cut"))), age(40, 255), wood * 0.40, 3),
        # Hardly any where they would hide the trail or the water.
        (full("Bush_Brown"), age(0, 255), (wood * (0.05 + 0.08 * run) + 0.22 * a["edge"] + single) * np.where((m.near < 1.3) | (m.valley < 2), 0.06, 1), 3),
    ]
    return first, more


def washington(m, r, a):
    """Firs and cedars that are hundreds of years old, others of every age below them, and huge trunks on the ground."""
    find, any_, age, dice, wood, rank, field = (a[k] for k in ("find", "any", "age", "dice", "wood", "rank", "field"))
    full = lambda name: np.full(rank.shape, find(name))
    single = 0.16 * field * (1 - a["empty"])
    wet = 1 - smoothstep(6, 13, m.valley + 5 * noise(r, 7))
    giant = lambda: np.where(dice() < 0.30 + 0.35 * wet, full("Cedar_Old"), full("Fir_Old"))
    green = lambda: any_(["Fir_Douglas", "Cedar_Red", "Fir_Douglas", "Spruce_Blue"], np.clip(rank * 0.4 + dice() * 0.6, 0, 0.999))
    alder = lambda share: dice() < share * wet
    first = [
        (np.where(field > 0.5, green(), giant()), age(60, 255), wood * 0.95 + single),
        (np.where(field > 0.5, green(), giant()), age(0, 200), wood * 0.85 + single),
        (np.where(alder(0.6), full("Bare_Alder"), np.where(dice() < 0.55 - 0.3 * wet, green(), giant())), age(10, 170), wood * 0.72),
        (np.where(alder(0.4), full("Bare_Alder"), full("Fir_Young")), age(0, 230), wood * 0.62 + single),
    ]
    more = [
        (np.where(dice() < 0.2, full("Cedar_Red"), full("Fir_Young")), age(0, 90), wood * 0.45, 3),
        (np.where(dice() < 0.8, full("Log_Giant"), full("Stump_Giant")), age(0, 255), wood * (0.30 + 0.25 * wet), 2),
        (full("Log_Fallen"), age(80, 255), wood * 0.35, 2),
        (full("Bare_Bush"), age(0, 220), wood * 0.05 + 0.25 * a["edge"] + 0.25 * wet * wood, 2),
    ]
    return first, more


# The shape of the land, see `Land.carve`. No two of these are alike.
RELIEF = {
    # First how high the banks of the bayou are, in feet.
    "LA-Atchafalaya": (3.5, dict(steep=7, spacing=3, wide=22)),
    "LA-Cypress-Bend": (6.0, dict(steep=10, spacing=4, wide=18, uneven=0.8)),
    "LA-Oak-Ridge": (4.0, dict(steep=13, spacing=6, wide=26, uneven=0.7)),
    # First how high the banks of the creek are, in half feet.
    "TX-Mesquite-Flat": (6, dict(steep=9, spacing=12, wide=40, uneven=0.5)),
    "TX-Nueces-Draw": (10, dict(steep=18, spacing=4, wide=30, uneven=0.6)),
    "TX-Windmill-Pasture": (7, dict(steep=14, spacing=7, wide=22, uneven=0.9, bench=(9, 0.5))),
    # About as steep as the original's maps of these states.
    "GA-Briar-Creek": dict(steep=10, spacing=9, wide=34, uneven=0.6),
    "GA-Cane-Hollow": dict(steep=11, spacing=5, wide=26, uneven=0.7),
    "GA-Longleaf": dict(steep=7, spacing=14, wide=44, uneven=0.5),
    "MI-Amber-Ridge": dict(steep=16, spacing=8, wide=30, uneven=0.8),
    "MI-Old-Orchard": dict(steep=12, spacing=12, wide=36, uneven=0.7),
    "MI-Whitepine": dict(steep=15, spacing=5, wide=24, uneven=0.8),
    "PA-Hemlock-Run": dict(steep=15, spacing=7, wide=34, uneven=0.7),
    "PA-Miller-Farm": dict(steep=11, spacing=12, wide=40, uneven=0.7),
    "PA-Stony-Gap": dict(steep=18, spacing=5, wide=30, uneven=0.9, bench=(9, 0.6)),
    "OR-Alder-Fork": dict(steep=24, spacing=8, wide=40, uneven=0.6, bench=(9, 0.6)),
    "OR-Camp-Creek": dict(steep=27, spacing=6, wide=30, uneven=0.7, bench=(8, 0.6)),
    "OR-Fern-Hollow": dict(steep=29, spacing=4, wide=24, uneven=0.8),
}


def valley(m, fall):
    """Where the water leaves a map, and how high that is: along its run, which falls by so many feet, and here and
    there over the edge."""
    d, k = cKDTree(m.run).query(np.dstack([X, Y]))
    r = np.random.default_rng(m.seed + 9200)
    border = np.minimum(np.minimum(X, 255 - X), np.minimum(Y, 255 - Y)) < 1
    low = (d < 0.8) | (border & (noise(r, 14) > 0.25))
    base = fall * (1 - k / len(m.run))
    for _ in range(60):
        base = blur(base)
    return low, base


def oregon(m, r, a):
    """The oldest spruces and hemlocks, crooked maples full of moss where it is wet, and logs with young trees on them."""
    find, any_, age, dice, wood, rank, field = (a[k] for k in ("find", "any", "age", "dice", "wood", "rank", "field"))
    full = lambda name: np.full(rank.shape, find(name))
    wet = 1 - smoothstep(3, 9, m.valley + 4 * noise(r, 7))
    groves = np.maximum(0.75 * wet, 0.7 * smoothstep(0.72, 0.85, rank))
    giant = lambda: np.where(dice() < 0.5, full("Spruce_Sitka"), full("Hemlock_Old"))
    maple = lambda share: dice() < share * groves
    edge = a["edge"]
    if m.level is not None:
        # Nothing but drift logs in the river.
        edge, field = (np.where(m.valley < 2.1, 0, v) for v in (edge, field))
        drift, wood = np.where(m.valley < 2.1, 0.12 * smoothstep(0.5, 1.2, m.valley), 0), np.where(m.valley < 2.1, 0, wood)
    else:
        drift = 0
    first = [
        (np.where(maple(0.65), full("Maple_Bigleaf"), giant()), age(60, 255), wood * 0.92),
        (np.where(maple(0.45), full("Maple_Bigleaf"), giant()), age(0, 220), wood * 0.66),
        (np.where(maple(0.7), full("Maple_Mossy"), full("Hemlock_Pole")), age(10, 255), wood * 0.72 + 0.2 * edge),
        (np.where(dice() < 0.25 + 0.45 * groves, full("Maple_Vine"), full("Hemlock_Young")), age(0, 255), wood * 0.60 + 0.35 * edge),
    ]
    more = [
        (np.where(dice() < 0.35 + 0.4 * groves, full("Maple_Vine"), np.where(dice() < 0.7, full("Hemlock_Young"), full("Hemlock_Pole"))), age(0, 200), wood * 0.50 + 0.3 * edge, 4),
        (full("Log_Nurse"), age(0, 255), wood * 0.36 + 0.12 * field * (1 - a["empty"]) + drift, 2),
        (full("Stump_Nurse"), age(0, 255), wood * 0.12 + 0.05 * field * (1 - a["empty"]), 3),
        (full("Log_Fallen"), age(0, 255), wood * 0.30 + drift, 2),
    ]
    return first, more


def river(m, run):
    """A wide, slow river in place of the run: its bed and its banks. All else lies higher than its water."""
    d = distance(run)
    i = np.clip(np.round(run).astype(int), 0, SIZE - 1)
    level = np.median(m.h[i[:, 1], i[:, 0]])
    wide = 1.05 + 0.35 * noise(m.rng, 14)
    # The valley floor is level, and the hills begin farther out.
    hill = np.abs(m.h - level) * 0.8 + 1.5
    out = smoothstep(1.5, 12, d)
    bank = 1.6 + 1.2 * noise(m.rng, 6)
    h = np.maximum(bank * (1 - out) + (hill + 1.0) * out, 0.9)
    k = 1 - smoothstep(wide * 0.75, wide * 0.75 + 0.75, d)
    bed = np.where(m.near < 1.2, -0.75, -3.0)
    # Trails cross it where it is shallow.
    m.h = level + h * (1 - k) + blur(bed) * k
    m.level, m.water_at, m.wide = 0.0, level, wide
    m.valley = d


def camp(m, best_of):
    """A trestle across the run, with the bunkhouse and the steam engine of the loggers on level ground beside it,
    as those agreed on who made them. In feet from the middle of the trestle, whose rails run along x."""
    run, inside = best_of
    truck = np.array(m.objects[0][1:3]) / CELL
    best = []
    for i in inside[14:-14]:
        w = run[i + 3] - run[i - 3]
        p, q = run[i + 4] - run[i], run[i] - run[i - 4]
        bend = abs(p[0] * q[1] - p[1] * q[0])
        far = np.hypot(*(run[i] - truck))
        if 20 < run[i][0] < 236 and 20 < run[i][1] < 236 and far > 9:
            # Where the water runs along the cells, so that the rails cross it square and the heights can follow.
            best.append((bend * 2 + 0.6 * min(abs(w[0]), abs(w[1])) / np.hypot(*w) + 0.01 * far, i, w / np.hypot(*w)))
    _, i, w = min(best, key=lambda b: b[0])
    # The bunkhouse's side is the one that the truck is on.
    u = np.array([w[1], -w[0]])
    if np.dot(u, truck - run[i]) < 0:
        u = -u
    v = np.array([-u[1], u[0]])
    c = run[i] - u * 2 / 64
    place = lambda x, y: c + (u * x + v * y) / 64
    level = m.h[int(c[1]), int(c[0])]
    # The run lies level here, and the yard is as high as the deck. The game shapes the steep banks between
    # them itself (`banks` in scene.rs), because they are smaller than a cell.
    want = []
    for x in range(-150, 191, 6):
        for y in range(-90, 91, 6):
            ax = abs(x)
            if ax <= 13:
                h, k = 0.0 + 0.0 * y, 3.0 if abs(y) < 40 else 1.0
            elif ax < 33:
                h, k = 8.2 * (ax - 13) / 20, 0.3
            elif ax < 48:
                h, k = 8.5, 0.6
            elif x > 0:
                h, k = 8.8, 2.5
            else:
                h, k = 8.8 + 0.03 * (ax - 48), 0.8
            want.append((*place(x, y), level + h / 2, k))
    i0, j0 = int(c[0]) - 5, int(c[1]) - 5
    size = 12
    rows, to = [], []
    for x, y, h, k in want:
        i_, j = int(x), int(y)
        if not (i0 + 1 <= i_ < i0 + size - 2 and j0 + 1 <= j < j0 + size - 2):
            continue
        row = np.zeros((size, size))
        row[j - 1 - j0 : j + 3 - j0, i_ - 1 - i0 : i_ + 3 - i0] = np.outer(spline(y - j), spline(x - i_))
        rows.append(row.ravel() * k)
        to.append(h * k)
    old = m.h[j0 : j0 + size, i0 : i0 + size].ravel()
    yy, xx = np.mgrid[j0 : j0 + size, i0 : i0 + size]
    out = np.hypot(xx - c[0], yy - c[1])
    keep = (0.10 + 3.0 * smoothstep(3.4, 5.0, out)).ravel()
    rows += list(np.diag(keep))
    to += list(old * keep)
    m.h[j0 : j0 + size, i0 : i0 + size] = np.linalg.lstsq(np.array(rows), np.array(to), rcond=None)[0].reshape(size, size)
    a = np.arctan2(u[1], u[0])
    # The bunkhouse has its door at -x, toward the trestle.
    for name, x, y, turn in (("Trestle", 0, 0, 0), ("Bunkhouse", 84, 34, 0), ("DonkeyEngine", 84, -4, -0.42)):
        m.put(name, *place(x, y), a + turn)
        print(name, "at", np.round(place(x, y) * CELL), "turned", round(np.degrees(a + turn), 1), "ground", round(float(shown(m.h, *place(x, y)) - shown(m.h, *c)) * 2, 2))
    print("ground along the rails", [(x, round(float(shown(m.h, *place(x, 0)) - shown(m.h, *c)) * 2, 1)) for x in (-60, -44, -38, -33, -20, -10, 10, 20, 33, 38, 44, 60)])
    for x in range(-52, 112, 10):
        for y in range(-22, 52, 10) if x > 40 else range(-10, 11, 10):
            q = place(x, y)
            m.clear[int(q[1]), int(q[0])] = 1
    # One can walk there from the trail beside the water, over the rails and back.
    m.camp = (c, a, u, v)
    m.spot = ("Trestle", *np.round(c * CELL), 0, *np.round((c - truck) * 32))
    beside, left = m.creekside
    side = 1 if np.dot(left[len(left) // 2], u) > 0 else -1
    k = int(np.argmin(np.hypot(*(beside - c).T)))
    near = beside[k]
    m.trail([near, place(side * 52, 1), place(side * 42, 0), place(-side * 42, 0), place(-side * 56, 6), place(-side * 42, 1), place(side * 42, 1), place(60, 14), place(66, 35), place(58, 6)], 0.75, 0.0)


def swamp(area):
    """Flooded woods of bald cypress with dry ridges between them, and a bayou. Heights are in real feet over the water here, which is twice as many as the file has."""
    file, state, name, seed, dry, open_, buildings, pin, about = area
    m = Land(seed)
    r = m.rng
    n = noise(r, 30) + 0.55 * noise(r, 12) + 0.22 * noise(r, 5)
    rank = np.argsort(np.argsort(n.ravel())).reshape(n.shape) / n.size
    # Ponds, flooded woods, wet ground and ridges. Shores are steeper than what is below and above them.
    w = 1 - dry
    m.h = np.interp(rank, [0, w * 0.08, w * 0.22, w * 0.86, w, w + dry * 0.12, w + dry * 0.5, 1], [-6.5, -4.2, -2.0, -0.9, 0.0, 1.5, 3.2, 8.0]) + 0.35 * noise(r, 2.5)
    bayou = curve(r, (r.uniform(70, 186), -14), (r.uniform(70, 186), 270), 46)
    # It winds.
    step = np.arange(len(bayou))
    way = np.gradient(bayou, axis=0)
    way /= np.hypot(*way.T)[:, None]
    left = np.stack([-way[:, 1], way[:, 0]], 1)
    bayou = bayou + left * (np.sin(step / 11 + r.uniform(0, 6)) * 3.4 + np.sin(step / 5.3) * 0.7)[:, None]
    d = distance(bayou)
    wide = 0.62 + 0.25 * noise(r, 20)
    bank = m.h + 1.2 * np.exp(-(((d - 2.8) / 1.2) ** 2))
    m.h = bank + (np.minimum(bank, -7.5) - bank) * np.exp(-((np.maximum(d - wide * 0.45, 0) / 0.9) ** 2))
    natural = m.h.copy()
    # The land above the water: ridges, which rain has cut gullies into on its way to the swamp.
    levee, relief = RELIEF[file]
    shore = distance_transform_edt(m.h > 1.0)
    own = np.random.default_rng(seed + 9100)
    raised = natural + smoothstep(0.0, 2.5, shore) * m.carve(shore < 1.5, 0.0, **relief)
    # The bayou has built its own banks, with gaps where it runs over into the woods.
    broken = smoothstep(-0.25, 0.10, noise(own, 11))
    raised = np.maximum(raised, natural + levee * broken * np.exp(-(((d - 2.6) / 1.1) ** 2)))

    enter, leave = (-14, r.uniform(80, 176)), (270, r.uniform(80, 176))
    road = m.trail(curve(r, enter, leave, 22), 2.6, 0.6, ring=False)[:-4]
    # The truck stands where the land is highest beside the road, not near its ends.
    inside = range(int(len(road) * 0.3), int(len(road) * 0.7))
    middle = max(inside, key=lambda i: natural[int(road[i][1]), int(road[i][0])] - 0.02 * abs(i - len(road) / 2) - (9 if d[int(road[i][1]), int(road[i][0])] < 7 else 0))
    at, way = road[middle], road[middle + 2] - road[middle - 2]
    way /= np.hypot(*way)
    side = np.array([-way[1], way[0]])
    truck = at + side * 0.42
    m.trail([at, at + side * 14 + way * 6, at + side * 30 + way * 20, at + side * 46 + way * 4, at + side * 34 - way * 22, at + side * 13 - way * 12], 0.85)
    m.trail([at - way * 1.5, at - side * 14 - way * 8, at - side * 34 - way * 26, at - side * 52, at - side * 36 + way * 26, at - side * 15 + way * 12], 0.85)
    m.trail(128 + 88 * np.array([(np.cos(a) * r.uniform(0.75, 1.1), np.sin(a) * r.uniform(0.75, 1.1)) for a in np.arange(9) * 6.283 / 9]), 0.8)
    # One that follows the bayou, on its bank, and comes back higher up.
    run = [i for i in range(len(bayou)) if 24 < bayou[i][0] < 232 and 24 < bayou[i][1] < 232]
    way_ = np.gradient(bayou, axis=0)
    way_ /= np.hypot(*way_.T)[:, None]
    left = np.stack([-way_[:, 1], way_[:, 0]], 1)
    near = min(run, key=lambda i: np.hypot(*(bayou[i] - at)))
    first = int(np.clip(near - 45, run[0], max(run[0], run[-1] - 92)))
    s_ = 1 if np.dot(left[near], at - bayou[near]) > 0 else -1
    along = np.arange(first, min(first + 90, run[-1]), 5)
    beside = bayou[along] + s_ * left[along] * 2.1
    back = bayou[along[::-4]] + s_ * left[along[::-4]] * r.uniform(10, 16, (len(along[::-4]), 1))
    m.trail(np.vstack([beside, back]), 0.8, 0.12)

    if "FishingShack" in buildings:
        # On the bank, where the bayou runs most nearly along the cells.
        best = []
        for i in along[3:-3]:
            if np.hypot(*(bayou[i] - truck)) < 9:
                continue
            for q in range(4):
                a = q * np.pi / 2
                u = np.array([np.cos(a), np.sin(a)])
                best.append((np.dot(u, -s_ * left[i]) - 0.02 * abs(i - near), i, a, u))
        _, i, a, u = max(best, key=lambda b: b[0])
        v = np.array([-u[1], u[0]])
        c = bayou[i] + s_ * left[i] * 1.3
        # What stands there reaches from 47 feet behind its middle to 24 before it, and to 37 feet in front: two cells by one.
        lies = np.array([-11.5, -8]) / 64
        c = np.floor(c) + 0.5 + (0.5 * u if True else 0) - u * lies[0] - v * lies[1]
        m.shack = (c, a, u, v)
        # The gangway's foot, 27 feet to the side and 12 to the front, and the way there from the bank.
        local = lambda x, y: c + (u * x + v * y) / 64
        foot = local(-28.5, -12.4)
        i0 = int(np.argmin(np.hypot(*(beside - foot).T)))
        m.trail([local(-70, -14), foot, local(-31, -11.6), local(-70, -10), beside[i0] + (0.1, 0.1), beside[i0] - (0.1, 0.1)], 0.8, 0.0)

        # The ground there stays as low as those who made the shack know it.
        far_ = smoothstep(3, 9, np.hypot(X - c[0], Y - c[1]))
        raised = natural * (1 - far_) + raised * far_
    natural = raised

    # Trails run on low banks that are nearly always dry, and through the bayou where it is shallow.
    trod = 1.55 + 1.0 * noise(r, 9)
    soft = natural.copy()
    for _ in range(4):
        soft = blur(soft)
    up = np.maximum(np.minimum(natural, soft) * 0.95, np.where(d < 1.6, -1.3, trod))
    k = np.exp(-((np.maximum(m.near - 0.35, 0) / 0.62) ** 2))
    m.h = natural * (1 - k) + np.where(natural > 3, up, np.maximum(up, natural)) * k
    m.h = np.where((d < 1.8) & (m.near < 1.2), np.maximum(m.h, -1.7), m.h)
    e = np.hypot(X - truck[0], Y - truck[1])
    k = 1 - smoothstep(1.2, 3.6, e)
    m.h = m.h * (1 - k) + max(2.6, natural[int(truck[1]), int(truck[0])]) * k
    m.clear = np.maximum(m.clear, 1 - smoothstep(0.9, 1.6, e))
    m.put("Truck", *truck, np.arctan2(way[1], way[0]) + r.uniform(-0.08, 0.08))
    m.put("Sign", *(at - side * 0.35 + way * 0.6), 0.3)
    if "FishingShack" in buildings:
        shack(m)

    H = m.h
    kind = noise(r, 9)
    ground = np.where(H < 0.15, 2, np.where(H + 1.3 * noise(r, 4) > 2.2, 0, 1))
    plants = THICK[state]["plants"]
    find = plants.index
    dice = lambda: r.random((SIZE, SIZE))
    full = lambda name: np.full(H.shape, find(name))
    age = lambda a, b: np.clip(a + (b - a) * dice() + 30 * noise(r, 8), 0, 255)
    wood = 1 - m.clear
    # Glades of open water and grass, more on some maps.
    holes = noise(r, 6) + 0.4 * noise(r, 14)
    glade = smoothstep(0.0, 0.15, holes - np.quantile(holes, 1 - 0.35 * open_))
    high = smoothstep(0.8, 2.2, H)
    deep = 1 - smoothstep(-4.4, -2.8, H)
    big = wood * (1 - 0.7 * glade) * (1 - 0.75 * deep)
    m.density = wood
    m.bayou = bayou
    m.valley = d
    oaks = smoothstep(-0.55, 0.15, noise(r, 4) + 0.4 * noise(r, 10))
    upland = lambda share: np.where(dice() < share, full("Oak_Live"), np.where(dice() < 0.6, full("Tupelo"), full("Cypress_Pole")))
    wetland = lambda share: np.where(dice() < share, full("Cypress_Bald"), np.where(dice() < 0.42, full("Tupelo"), full("Cypress_Pole")))
    mixed = lambda a, b: np.where(dice() < high, upland(a), wetland(b))
    slots = [
        (mixed(0.85, 0.95), age(110, 255), big * (0.95 - 0.35 * high * (1 - oaks))),
        (mixed(0.45, 0.80), age(50, 255), big * 0.88),
        (mixed(0.10, 0.55), age(20, 230), big * 0.85),
        (np.where(high > 0.5, full("Bay_Young"), full("Cypress_Bald")), age(0, 200), big * 0.70),
    ]
    m.more = [
        (mixed(0.05, 0.22), age(0, 240), big * 0.72, 5),
        (np.where(dice() < 0.62, full("Cypress_Knees"), np.where(dice() < 0.35, full("Cypress_Young"), full("Cypress_Knees"))), age(0, 255), wood * 0.80 * (1 - deep), 8),
        (np.where(dice() < 0.42, full("Palmetto"), np.where(dice() < 0.5, full("Bay_Young"), full("Tupelo_Young"))), age(0, 255), wood * (0.45 + 0.50 * high), 11),
        (np.where(dice() < 0.8, full("Log_Mossy"), full("Cypress_Young")), age(0, 255), wood * 0.55, 3),
    ]
    # What needs wet feet doesn't grow on the ridges, and the game leaves it out there. Others take some of its place, so the woods stay as thick as on flat land.
    limit = {"Cypress_Bald": 1.4, "Cypress_Knees": 0.9, "Cypress_Pole": 2.4, "Cypress_Young": 3.0, "Tupelo": 2.2}
    def dry_feet(kinds, tall):
        kinds = np.array(np.broadcast_to(kinds, H.shape))
        roll = own.random(H.shape)
        instead = np.where(roll < 0.25, find("Oak_Live"), np.where(roll < 0.65, find("Bay_Young"), find("Tupelo_Young"))) if tall else np.where(roll < 0.45, find("Palmetto"), np.where(roll < 0.75, find("Bay_Young"), find("Tupelo_Young")))
        for name, most in limit.items():
            kinds = np.where((kinds == find(name)) & (H > most - 0.1) & (own.random(H.shape) < (0.45 if tall else 0.15)), instead, kinds)
        return kinds
    slots = [(dry_feet(k, True), *rest) for k, *rest in slots]
    m.more = [(dry_feet(k, i == 0), *rest) for i, (k, *rest) in enumerate(m.more)]
    m.level = 0.0
    m.h = m.h / 2
    return file, m, ground, THICK[state]["ground"], plants, slots, properties_of(area)


def brush(area):
    """Brush country: thickets of mesquite and thorns, golden grass between them, groups of oaks, and a dry creek."""
    file, state, name, seed, dense, open_, buildings, pin, about = area
    m = Land(seed)
    r = m.rng
    m.hills(46, 0.8, 0.1)
    m.creek((r.uniform(60, 196), -14), (r.uniform(60, 196), 270), 9)
    bank, relief = RELIEF[file]
    m.h = m.carve(*valley(m, 25), **relief) / 2
    enter, leave = (-14, r.uniform(80, 176)), (270, r.uniform(80, 176))
    road = m.trail(curve(r, enter, leave, 20), 3.4, 0.5, ring=False)[:-4]
    d = np.hypot(*(road[:, None] - m.run[None]).transpose(2, 0, 1)).min(1)
    # The truck stands beside the road, away from the creek, with room for what else is there.
    inside = range(int(len(road) * 0.36), int(len(road) * 0.64))
    middle = max(inside, key=lambda i: min(d[i], 16) - 0.02 * abs(i - len(road) / 2))
    at, way = road[middle], road[middle + 2] - road[middle - 2]
    way /= np.hypot(*way)
    side = np.array([-way[1], way[0]])
    truck = at + side * 0.42
    m.trail([at, at + side * 14 + way * 6, at + side * 30 + way * 20, at + side * 46 + way * 4, at + side * 34 - way * 22, at + side * 13 - way * 12], 0.85)
    m.trail([at - way * 1.5, at - side * 14 - way * 8, at - side * 34 - way * 26, at - side * 52, at - side * 36 + way * 26, at - side * 15 + way * 12], 0.85)
    m.trail(128 + 88 * np.array([(np.cos(a) * r.uniform(0.75, 1.1), np.sin(a) * r.uniform(0.75, 1.1)) for a in np.arange(9) * 6.283 / 9]), 0.8)
    # The bed of the creek, which is stored like the runs of other states, but has no water.
    run = m.trail(m.run, 5.6, 2.0, ring=False)[:-4]
    i = np.clip(np.round(run).astype(int), 0, SIZE - 1)
    m.bed = run
    h = m.h[i[:, 1], i[:, 0]]
    h = np.convolve(np.pad(h, 12, mode="edge"), np.ones(25) / 25, "valid")
    d, k = cKDTree(run).query(np.dstack([X, Y]))
    w = np.exp(-((d / 4) ** 2))
    m.h = m.h * (1 - w) + h[k] * w + bank * (1 - np.exp(-((d / 0.85) ** 2))) * np.exp(-((d / 7) ** 2))
    m.valley = d
    # A trail beside it.
    inside = [i for i in range(8, len(run) - 8) if 14 < run[i][0] < 242 and 14 < run[i][1] < 242]
    near = min(inside, key=lambda i: np.hypot(*(run[i] - at)))
    first = max(inside[0], min(near - 50, inside[-1] - 100))
    along = run[first : first + 100 : 5]
    ahead = np.gradient(along, axis=0)
    ahead /= np.hypot(*ahead.T)[:, None]
    left = np.array([-ahead[:, 1], ahead[:, 0]]).T
    m.trail(np.vstack([along + left * 0.62, along[::-4] + left[::-4] * r.uniform(9, 15, (len(along[::-4]), 1))]), 0.8, 0.10)
    m.flat(*truck, 0.9)
    m.put("Truck", *truck, np.arctan2(way[1], way[0]) + r.uniform(-0.08, 0.08))
    m.put("Sign", *(at - side * 0.35 + way * 0.6), 0.3)
    yard = np.zeros((SIZE, SIZE))
    if "Windmill" in buildings:
        yard = ranch(m, road, middle)

    # What kind of place each is: grass, thicket, or in between.
    n = noise(r, 13) + 0.55 * noise(r, 5) + 0.25 * noise(r, 2)
    rank = lambda v: np.argsort(np.argsort(v.ravel())).reshape(v.shape) / v.size
    place = rank(n)
    grass = 1 - smoothstep(open_ - 0.10, open_ + 0.12, place)
    thicket = smoothstep(1 - dense - 0.12, 1 - dense + 0.12, place)
    creek_ = np.exp(-((m.valley / 2.2) ** 2))
    empty = np.maximum(m.clear, yard)
    wood = 1 - np.maximum(m.clear, 0.90 * yard)
    groves = smoothstep(0.80, 0.90, rank(noise(r, 6) + 0.6 * creek_))
    ground = np.where(grass > 0.5, 1, np.where(noise(r, 4) > 0.22, 2, 0))
    plants = THICK[state]["plants"]
    find = plants.index
    dice = lambda: r.random((SIZE, SIZE))
    full = lambda name: np.full((SIZE, SIZE), find(name))
    age = lambda a, b: np.clip(a + (b - a) * dice() + 30 * noise(r, 8), 0, 255)
    m.density = wood * (1 - 0.7 * grass)
    clumps = 0.35 + 0.65 * smoothstep(-0.3, 0.4, noise(r, 1.6))
    thorns = lambda: np.where(dice() < 0.5, full("Brush_Thorn"), np.where(dice() < 0.62, full("Brush_Guajillo"), full("Mesquite_Young")))
    slots = [
        (np.where(dice() < 0.8 * groves, full("Oak_Motte"), full("Mesquite")), age(60, 255), wood * (0.16 + 0.10 * (1 - grass) + 0.42 * thicket + 0.3 * groves)),
        (np.where(dice() < 0.35 * groves, full("Oak_Motte"), full("Mesquite")), age(0, 220), wood * (0.06 + 0.22 * (1 - grass) + 0.45 * thicket)),
        (np.where(dice() < 0.16, full("Juniper"), full("Mesquite_Young")), age(20, 255), wood * (0.10 + 0.30 * (1 - grass) + 0.40 * thicket)),
        (thorns(), age(30, 255), wood * (0.10 + 0.35 * (1 - grass) + 0.45 * thicket)),
    ]
    m.more = [
        (thorns(), age(0, 255), wood * clumps * (0.10 + 0.42 * (1 - grass) + 0.45 * thicket), 8),
        (full("Pear"), age(0, 255), wood * clumps * (0.14 + 0.24 * (1 - thicket) + 0.10 * (1 - grass)), 8),
        (np.where(dice() < 0.22, full("Juniper"), np.where(dice() < 0.5, full("Mesquite_Young"), full("Brush_Guajillo"))), age(0, 230), wood * (0.04 + 0.22 * (1 - grass) + 0.40 * thicket), 6),
        (full("Mesquite_Fallen"), age(0, 255), wood * 0.22, 2),
    ]
    # Stones in the bed and at its edges, more than elsewhere.
    steps_ = np.r_[0, np.cumsum(np.hypot(*np.diff(run, axis=0).T))]
    for at_ in np.arange(steps_[inside[0]], steps_[inside[-1]], 0.55):
        if r.random() < 0.3:
            continue
        q0, q1 = (np.array([np.interp(at_ + e, steps_, run[:, k]) for k in (0, 1)]) for e in (-0.1, 0.1))
        n_ = np.array([-(q1 - q0)[1], (q1 - q0)[0]]) / 0.2
        x, y = (q0 + q1) / 2 + n_ * r.normal(0, 0.16)
        what = r.choice(["SlabPale", "SlabPale", "RockPale", "BoulderPale"])
        m.put(what, x, y, np.arctan2(*(q1 - q0)[::-1]) + r.normal(0, 0.6), r.choice([0.6, 0.8, 1.0, 1.6]) * (0.4 if what == "BoulderPale" else 1.0), 1.0)
    for name_, count, scale in (("RockPale", 40, (0.5, 1.2)), ("SlabPale", 30, (0.6, 1.4))):
        for _ in range(count):
            x, y = r.uniform(16, 240, 2)
            if empty[int(y), int(x)] < 0.1 and m.near[int(y), int(x)] > 0.6:
                m.put(name_, x, y, r.uniform(0, 6.3), r.uniform(*scale), 1.0)
    return file, m, ground, THICK[state]["ground"], plants, slots, properties_of(area)


def ranch(m, road, middle):
    """A windmill, a tank, a line shack and a fence beside the road, on level ground, as those agreed on who made
    them. Gives back where the brush keeps away."""
    best = []
    for i in list(range(middle - 48, middle - 24)) + list(range(middle + 24, middle + 48)):
        way = road[i + 3] - road[i - 3]
        p, q = road[i + 3] - road[i], road[i] - road[i - 3]
        bend = abs(p[0] * q[1] - p[1] * q[0])
        best.append((bend + 0.05 * max(0, 7 - np.hypot(*(road[i] - m.run).T).min()), i, way / np.hypot(*way)))
    _, i, u = min(best, key=lambda b: b[0])
    v = np.array([-u[1], u[0]])
    # Feet from the windmill; the road runs 52 feet before it.
    c = road[i] + v * 52 / 64 - u * 20 / 64
    place = lambda x, y: c + (u * x + v * y) / 64
    middle_ = place(26, -12)
    clear = m.clear.copy()
    m.flat(*middle_, 1.35)
    m.clear = clear
    for x in range(-40, 90, 8):
        for y in range(-45, 45, 8):
            q = place(x, y)
            m.clear[int(q[1]), int(q[0])] = 1
    a = np.arctan2(u[1], u[0])
    for name, x, y in (("Windmill", 0, 0), ("StoneTank", 10.6, 0), ("LineShack", 51, 3), ("CedarFence", 2, -31), ("CedarFence", 43, -31)):
        m.put(name, *place(x, y), a)
        print(name, "at", np.round(place(x, y) * CELL), "turned", round(np.degrees(a), 1), "ground", round(float(shown(m.h, *place(x, y))) * 2, 2))
    m.ranch = (c, a, u, v)
    e = np.hypot(X - middle_[0], Y - middle_[1])
    return 1 - smoothstep(1.6, 3.6, e)


def shack(m):
    """The ground for a fishing shack on stilts, as those agreed on who made it: a dry foot for its gangway,
    and two to five feet of water below the rest."""
    c, a, u, v = m.shack
    want = []
    for x in range(-60, 61, 5):
        for y in range(-60, 31, 5):
            if x < -45:
                h, w = 2.2, 0.3
            elif x <= -26:
                h, w = 0.95, 6.0 if -20 <= y <= -5 else 1.5
            elif x < -14:
                h, w = 0.7 - 3.0 * (x + 26) / 12, 1.0
            else:
                h, w = -3.4 - 1.2 * max(0, -y - 10) / 40, 1.0
            want.append((*(c + (u * x + v * y) / 64), h, w))
    # The corners around it that come nearest to that, and stay near what they were.
    i0, j0 = int(c[0]) - 3, int(c[1]) - 3
    size = 8
    rows, to = [], []
    for x, y, h, w in want:
        i, j = int(x), int(y)
        row = np.zeros((size, size))
        row[j - 1 - j0 : j + 3 - j0, i - 1 - i0 : i + 3 - i0] = np.outer(spline(y - j), spline(x - i))
        rows.append(row.ravel() * w)
        to.append(h * w)
    old = m.h[j0 : j0 + size, i0 : i0 + size].ravel()
    rows += list(np.eye(size * size) * 0.12)
    to += list(np.clip(old, -6, 5) * 0.12)
    m.h[j0 : j0 + size, i0 : i0 + size] = np.linalg.lstsq(np.array(rows), np.array(to), rcond=None)[0].reshape(size, size)
    # Nothing grows close to it.
    for x in (-40, -12, 16):
        for y in (-30, -8, 14):
            q = c + (u * x + v * y) / 64
            m.clear[int(q[1]), int(q[0])] = 1
    local = lambda x, y: shown(m.h, *(c + (u * x + v * y) / 64))
    print("FishingShack at", np.round(c * CELL), "turned", round(np.degrees(a)), "ground at the gangway's foot", np.round([local(x, y) for x in (-33, -29.5, -26) for y in (-17, -12, -8)], 2), "below the house", np.round([local(x, y) for x in (-9, 0, 9) for y in (-13, 0, 7)], 1), "in front", np.round([local(0, y) for y in (-25, -35, -45)], 1))
    m.put("FishingShack", *c, a)


THICK = {
    "OR": dict(ground=["MapleMoss", "MossFloor", "SorrelGlade", "RedMud"], plants=["Spruce_Sitka", "Hemlock_Old", "Hemlock_Pole", "Hemlock_Young", "Maple_Bigleaf", "Maple_Mossy", "Maple_Vine", "Log_Nurse", "Stump_Nurse", "Log_Fallen"], slots=oregon),
    "TX": dict(ground=["BrushFloor", "GoldFloor", "CrustSoil", "SandTrack"], plants=["Mesquite", "Mesquite_Young", "Brush_Thorn", "Brush_Guajillo", "Oak_Motte", "Juniper", "Pear", "Mesquite_Fallen"]),
    "LA": dict(ground=["OakRidge", "CypressFloor", "SwampBed", "MudTrail"], plants=["Cypress_Bald", "Cypress_Pole", "Cypress_Young", "Tupelo", "Tupelo_Young", "Bay_Young", "Oak_Live", "Palmetto", "Cypress_Knees", "Log_Mossy"]),
    "PA": dict(ground=["Snow", "ThinSnow", "Snow", "SnowTrack", "UnderSnow"], plants=["Bare_Oak", "Bare_Beech", "Bare_Birch", "Bare_Pole", "Oak_Holding", "Beech_Young", "Beech_Holding", "Spruce_Hemlock", "Spruce_Young", "Bush_Brown", "Log_Fallen", "Branch_Oak", "Stump_Cut"], slots=pennsylvania),
    "WA": dict(ground=["Snow", "Snow", "Snow", "SnowTrack"], plants=["Fir_Old", "Cedar_Old", "Fir_Douglas", "Cedar_Red", "Spruce_Blue", "Fir_Young", "Bare_Alder", "Bare_Bush", "Log_Giant", "Stump_Giant", "Log_Fallen"], slots=washington),
    "GA": dict(ground=["TurkeyFloor", "NeedleFloor", "WireField", "SandTrail"], plants=["Pine_Longleaf", "Pine_Longleaf_Pole", "Pine_Bottlebrush", "Oak_Turkey", "Oak_Turkey_Twin", "Oak_Scrub", "Pine_Fallen", "Branch_Fallen", "Pine_Stump"], slots=georgia),
    "MI": dict(ground=["MapleLitter", "OakLitter", "OldField", "LeafTrail"], plants=["Maple_Gold", "Maple_Scarlet", "Oak_Rust", "Birch_White", "Birch_Clump", "Maple_Pole", "Pine_East", "Pine_Sapling", "Maple_Sapling", "Log_Fallen", "Stump_Cut"], slots=michigan),
}


def hunting(area):
    if area[1] == "LA":
        return swamp(area)
    if area[1] == "TX":
        return brush(area)
    if area[1] in THICK:
        return thick(area)
    file, state, name, seed, conifers, fields, buildings, pin, about = area
    s = STATES[state]
    m = Land(seed)
    r = m.rng
    m.hills(s["high"], s["steep"], s["ridges"])
    m.creek((r.uniform(40, 216), -10), (r.uniform(40, 216), 266), s["high"] * 0.16)
    # A road through the area, the truck beside it, and a track from there to the building.
    enter, leave = (-5, r.uniform(60, 196)), (261, r.uniform(60, 196))
    road = m.track(enter, leave, 26)
    at = road[int(len(road) * r.uniform(0.3, 0.7))]
    way = road[int(len(road) * 0.5) + 1] - road[int(len(road) * 0.5) - 1]
    truck = at + np.array([0.0, 1.6])
    turn = r.uniform(0, 6.283)
    house = truck + 46 * np.array([np.cos(turn), np.sin(turn)])
    house = np.clip(house, 40, 215)
    m.track(at, house, 6)
    m.flat(*truck, 1.6)
    m.put("Truck", *truck, np.arctan2(way[1], way[0]) + r.uniform(-0.15, 0.15))
    m.put("Sign", *(truck + [-0.2, -0.75]), 0.3)
    for b in buildings:
        m.flat(*house, 1.6 if b == "TreeStand" else 2.4)
        face = np.arctan2(*(truck - house)[::-1]) + np.pi / 2
        m.put(b, *(house + (house - truck) / np.hypot(*(house - truck)) * 1.3), face)
        if b != "TreeStand":
            side = np.array([np.cos(face), np.sin(face)])
            m.put("Woodpile" if b == "Cabin" else "Trough", *(house + side * 0.72), face + 0.3)
            for k in range(14):
                m.put("Fence", *(house - side * (0.7 + k * RAIL)), face)

    # Fields where it is flat, and along the valley.
    slope = np.hypot(*np.gradient(m.h))
    open_ = noise(r, 34) - slope / (np.median(slope) + 1e-6) * 0.16 - smoothstep(0, 20, m.valley) * 0.12 + 0.12 * noise(r, 9)
    field = smoothstep(-0.03, 0.05, open_ - np.quantile(open_, 1 - fields))
    kind = noise(r, 26) + 0.2 * noise(r, 7) + 0.25 * (m.h - m.h.mean()) / (m.h.std() + 1e-6) * (1 if state in ("PA", "WA") else 0)
    pine = kind > np.quantile(kind, 1 - conifers)
    empty = np.maximum(m.clear, np.where(m.tracks < (0.75 if state in ("PA", "WA") else 1.3), 1.0, 0.0))

    ground = np.where(pine, 1, 0)
    ground[field > 0.5] = 2
    ground[m.tracks < 0.62] = 3
    plants = s["broad"] + s["needle"] + s["low"]
    nb, nn = len(s["broad"]), len(s["needle"])
    stands = noise(r, 14)
    rank = np.argsort(np.argsort(stands.ravel())).reshape(stands.shape) / stands.size
    wood = (1 - field) * (1 - empty) * (0.82 + 0.25 * noise(r, 6))
    edge = np.clip(1 - np.abs(field - 0.5) * 2, 0, 1)
    main = (rank * nb).astype(int) % nb
    second = ((rank * nb * 3).astype(int) + 1) % nb
    cone = nb + (rank * nn).astype(int) % nn
    big = {"GA": 0.58, "MI": 0.58, "PA": 0.55, "WA": 0.64}[state]
    size = np.clip(120 + 70 * noise(r, 10) + 40 * noise(r, 1.5), 20, 255)
    slots = [
        (np.where(pine, cone, main), size, wood * big),
        (np.where(pine, np.where(rank > 0.75, main, cone), second), size * 0.75, wood * big * 0.7),
        (np.where(rank * 7 % 1 > (0.35 if state != "WA" else 0.25), nb + nn + 1, nb + nn), np.clip(130 + 90 * noise(r, 2), 0, 255), (0.30 * wood + 0.5 * edge + 0.03 * field) * (1 - empty)),
        # Only with more plants than usual.
        (np.full_like(main, nb + nn), size, wood * 0.15),
    ]
    if state in ("PA", "WA"):
        # Mixed woods of every age, which thin out into the fields and never end at a line.
        scatter = smoothstep(-0.35, 0.40, noise(r, 5) + 0.35 * noise(r, 1.5)) * field * (1 - empty)
        size = np.clip(95 + 105 * noise(r, 1.2) + 60 * noise(r, 9), 0, 255)
        bare = np.where((main == 2) & (rank * 31 % 1 < 0.7), 0, main) if state == "PA" else np.zeros_like(main)
        mixed = np.where(rank * 13 % 1 < 0.55, cone, bare)
        slots[0] = (np.where(field > 0.5, mixed, np.where(pine, cone, bare)), size, wood * 0.76 + scatter * 0.50)
        slots[1] = (np.where(pine, bare, cone), np.clip(80 + 110 * noise(r, 1.3), 0, 255), wood * 0.66 + scatter * 0.32)
        low = np.where(rank * 7 % 1 > 0.45, nb + nn + 1, nb + nn)
        slots[2] = (low, np.clip(130 + 100 * noise(r, 1.5), 0, 255), (0.55 * wood + 0.6 * edge * (1 - empty) + 0.30 * scatter + 0.05 * field * (1 - empty)))
    # A few single trees in the fields.
    lone = (r.random((SIZE, SIZE)) < 0.012) & (field > 0.9) & (empty == 0)
    slots[0] = (slots[0][0], np.where(lone, 230, slots[0][1]), np.where(lone, 1.0, slots[0][2]))

    for name_, count, scale in (("Rock", 26, (0.7, 2.2)), ("Boulder", 9, (0.8, 1.5)), ("Stump", 16, (0.8, 1.3)), ("Log", 16, (0.8, 1.3))):
        for _ in range(count * (2 if state in ("PA", "WA") and "o" == name_[1] else 1)):
            x, y = r.uniform(16, 240, 2)
            if empty[int(y), int(x)] < 0.1:
                m.put(name_, x, y, r.uniform(0, 6.3), r.uniform(*scale), 1.5)
    for p in (road[int(len(road) * 0.12)], road[int(len(road) * 0.88)]):
        m.put("Sign", *(p + [0, 1.1]), r.uniform(-0.4, 0.4))

    return file, m, ground, s["ground"], plants, slots, properties_of(area)


def shooting_range():
    m = Land(500)
    r = m.rng
    m.hills(50, 0.6, 0.1)
    # Level where one shoots, and a bank behind the targets.
    x, y = X - 128, Y - 128.5
    lane = (1 - smoothstep(9, 20, np.abs(x) - np.clip(y, 0, 22) * 0.25)) * (1 - smoothstep(24, 34, np.abs(y - 9)))
    m.h = m.h * (1 - lane) + 20 * lane + 26 * np.exp(-(((y - 27) / 4) ** 2)) * (1 - smoothstep(12, 22, np.abs(x)))
    m.track((127, 122), (110, -5), 8)
    m.put("RangeShack", 128, 127.2, 0.0)
    for i, (dx, dy) in enumerate([(-3, 6), (3, 6), (-5, 10), (5, 10), (-2, 15), (2, 15), (-4, 20), (4, 20)]):
        m.objects.append((f"Target Range-T_{['Target3', 'Target2', 'Target1', 'Decoy1'][i % 4]}--19-0", (128 + dx) * CELL, (128 + dy) * CELL, 0.0, 0.0, 1.0))
    m.put("Truck", 122.6, 126.4, 1.2)
    m.put("Sign", 125.4, 126.8, 0.0)
    for k in (-1, 1):
        for i in range(20):
            m.put("Fence", 128 + k * (0.6 + i * RAIL), 127.5, 0.0)
    m.valley = np.full((SIZE, SIZE), 99.0)
    wood = smoothstep(0.0, 0.25, noise(r, 16) + 0.1) * (1 - lane) * (m.tracks > 1.4) * (np.hypot(X - 124, Y - 126.5) > 5)
    rank = np.clip(noise(r, 12) + 0.5, 0, 0.999)
    ground = np.where(wood > 0.4, 0, 2)
    ground[m.tracks < 0.62] = 3
    ground[(np.abs(X - 128) < 1.6) & (np.abs(Y - 127.6) < 1.1)] = 3
    kinds = STATES["MI"]["broad"] + ["Pine_White", "Sumac_Bush", "Maple_Young"]
    size = np.clip(120 + 80 * noise(r, 8), 20, 255)
    slots = [((rank * 5).astype(int), size, wood * 0.45), ((rank * 15).astype(int) % 5, size * 0.8, wood * 0.3), (5 + (rank * 9).astype(int) % 2, size, wood * 0.15), (np.full((SIZE, SIZE), 5), size, wood * 0)]
    properties = {"DH2-MapName": "Target Range", "DH2-MapDesc": "Try out your weapons on targets from 25 to 200 yards away. Nothing can go wrong here, so take your time and learn how each of them shoots.", "DH2-MapX": 152, "DH2-MapY": 122, "DH2-MapRandom": 500, "DH2-StateName": "MI", "DH2-MapSoundLoop": "ASWildlifeLoop", "DH2-MapSound00": "ASBird5", "DH2-MapSound01": "ASBird6"}
    return "Range", m, ground, STATES["MI"]["ground"], kinds, slots, properties


def write(folder, made):
    file, m, ground, textures, plants, slots, properties = made
    text = lambda s: struct.pack("<H", len(s.encode("latin1"))) + s.encode("latin1")
    chunk = lambda kind, data: struct.pack("<BBI", kind, 0, len(data)) + data
    out = struct.pack("<I", len(properties))
    for k, v in properties.items():
        v = str(v).encode("latin1")
        out += struct.pack("<HBH", len(k), 0, len(v)) + k.encode() + v
    chunks = chunk(1, out)
    # Rows the other way up; steps of an eighth of a foot, which pack well.
    low = m.h.min() - 10
    h = np.round((m.h - low) * 8) / 8
    if m.level is not None:
        # In finer steps, which level ground needs. What stands in the water is as high as that, wherever its bed is.
        low = np.floor(low)
        h = np.round((m.h - low) * 32) / 32
        m.level -= low
        m.objects = [(n, x, y, a, (m.level - shown(h, x / CELL, y / CELL)) * 8 if "Shack" in n else up, s) for n, x, y, a, up, s in m.objects]
    chunks += chunk(2, h[::-1].astype("<f4").tobytes())
    cell = np.dtype([(f"{n}{i}", t) for i in range(4) for n, t in (("kind", "<i2"), ("size", "u1"), ("density", "u1"), ("u", "u1"), ("v", "u1"))] + [("count", "u1"), ("texture", "<i2")])
    c = np.zeros((SIZE, SIZE), cell)
    for i, (kind, size, density) in enumerate(slots):
        c[f"kind{i}"], c[f"size{i}"] = kind, np.round(np.clip(size, 0, 255) / 5) * 5
        c[f"density{i}"] = np.round(np.clip(density, 0, 1) * 63) * 4
        c[f"u{i}"], c[f"v{i}"] = (0, 1, 1, 0)[i], (0, 0, 1, 1)[i]
    c["texture"] = ground
    chunks += chunk(3, c[::-1].tobytes() + bytes(SIZE * SIZE))
    extra = b""
    if m.more:
        d = np.zeros((SIZE, SIZE, 4, 3), "u1")
        m.times = [x[3] for x in m.more]
        for i, (kind, size, density, _) in enumerate(m.more):
            d[:, :, i, 0], d[:, :, i, 1], d[:, :, i, 2] = kind, np.round(np.clip(size, 0, 255) / 5) * 5, np.round(np.clip(density, 0, 1) * 63) * 4
        extra += chunk(7, bytes(m.times) + d[::-1].tobytes())
    if m.trails:
        d = struct.pack("<I", len(m.trails))
        for half, p in m.trails:
            p = np.round(np.array([p[:, 0], 65536 - p[:, 1]]).T)
            d += struct.pack("<fI", half, len(p)) + p.astype("<f4").tobytes()
        extra += chunk(8, d)
    if m.level is not None:
        extra += chunk(9, struct.pack("<f", m.level))
    chunks += chunk(4, bytes(SIZE * SIZE))
    out = struct.pack("<I", len(m.objects))
    for name, x, y, angle, up, scale in m.objects:
        out += text(name) + struct.pack("<5fBIBIIH", x, 65536 - y, angle, up, scale, 0, 0, 0, 0, 0, 0)
    chunks += chunk(5, out)
    names = lambda all: struct.pack("<I", len(all)) + b"".join(map(text, all))
    chunks += chunk(6, names([f"Ground-{t}--5-0" for t in textures]) + names([f"Plant-{p}--5-0" for p in plants]))
    (folder / f"{file}.gmx").write_bytes(b"SMAP\x01\0" + struct.pack("<II", 6 + bool(m.more) + bool(m.trails) + (m.level is not None), 14) + chunks + extra)


def make(folder):
    for area in AREAS:
        if os.environ.get("ONLY") and area[1] not in os.environ["ONLY"].split():
            continue
        write(folder, hunting(area))
    write(folder, shooting_range())
