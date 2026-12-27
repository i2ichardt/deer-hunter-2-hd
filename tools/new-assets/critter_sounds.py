"""The voices and noises of the small animals, computed from nothing but tones and noise:
python critter_sounds.py. Writes them into `assets/sounds` and their entries into
`assets/sounds.json`. `sounds.py` keeps those entries."""

import json
import pathlib
import wave

import numpy as np

A = pathlib.Path(__file__).resolve().parents[2] / "assets"
R = 22050
GROUP = "CritterSounds"


def bell(n, up=0.15, down=0.5):
    """Loudness that rises and falls over n samples; `up` and `down` are parts of them."""
    t = np.linspace(0, 1, n)
    return np.sin(np.clip(t / up, 0, 1) * np.pi / 2) ** 2 * np.sin(np.clip((1 - t) / down, 0, 1) * np.pi / 2) ** 2


def curve(points, n):
    """A line through points that are evenly spread, without corners."""
    c = np.interp(np.linspace(0, 1, n), np.linspace(0, 1, len(points)), points)
    k = max(n // 12, 1)
    return np.convolve(np.pad(c, k, mode="edge"), np.ones(2 * k + 1) / (2 * k + 1), "valid")


def whistle(f, seconds, second=0.06, **k):
    n = int(seconds * R)
    p = 2 * np.pi * np.cumsum(curve(f, n)) / R
    return (np.sin(p) + second * np.sin(2 * p)) * bell(n, **k)


def band(x, low, high):
    """What of x lies between two frequencies, with soft ends."""
    f = np.fft.rfftfreq(len(x), 1 / R)
    return np.fft.irfft(np.fft.rfft(x) * np.exp(-((low / np.maximum(f, 1)) ** 4)) * np.exp(-((f / high) ** 4)), len(x))


def voice(rng, f, seconds, middle, width, rough=0.3, flutter=0.02, **k):
    """A harsh voice: many overtones, the loudest around `middle`, with breath in it."""
    n = int(seconds * R)
    slow = np.convolve(rng.standard_normal(n + 60), np.ones(61) / 61**0.5, "valid")
    f0 = curve(f, n) * (1 + flutter * slow)
    p = 2 * np.pi * np.cumsum(f0) / R
    x = np.zeros(n)
    for h in range(1, int(R * 0.46 / max(f)) + 1):
        x += np.exp(-(((h * np.mean(f) - middle) / width) ** 2)) * np.sin(h * p + rng.uniform(0, 6.28))
    breath = band(rng.standard_normal(n), middle - width * 0.8, middle + width)
    return (x / x.std() * (1 - rough) + breath / breath.std() * rough) * bell(n, **k)


def lay(parts, seconds):
    x = np.zeros(int(seconds * R))
    for at, y, loud in parts:
        i = int(at * R)
        y = y[: max(len(x) - i, 0)]
        x[i : i + len(y)] += y * loud
    return x


def woods(x, rng, much=0.10):
    """The trees around throw a little of it back."""
    n = int(0.45 * R)
    back = band(rng.standard_normal(n), 300, 4500) * np.exp(-np.arange(n) / R / 0.09)
    back[: int(0.012 * R)] = 0
    wet = np.convolve(x, back / np.sqrt((back**2).sum()))
    return np.pad(x, (0, n - 1)) + wet * much


def scold(rng, rate, tail):
    """A gray squirrel that has seen somebody: kuk kuk kuk, and then a long quaa."""
    parts, t = [], 0.02
    for i in range(int(rng.integers(8, 12))):
        f = 820 * rng.uniform(0.94, 1.06)
        parts.append((t, voice(rng, [f * 1.15, f, f * 0.72], 0.055, 2300, 1300, 0.42, up=0.08, down=0.8), rng.uniform(0.7, 1.0)))
        t += rng.uniform(0.85, 1.2) / rate * (1 + 0.035 * i)
    for _ in range(tail):
        parts.append((t + 0.08, voice(rng, [880, 980, 900, 760], 0.42, 2700, 1300, 0.45, 0.035, up=0.12, down=0.6), 0.75))
        t += 0.62
    return woods(lay(parts, t + 0.3), rng)


def chirr(rng):
    """A Douglas squirrel: a fast, falling rattle."""
    parts, t = [], 0.02
    for i in range(24):
        f = 1500 - 14 * i
        parts.append((t, voice(rng, [f * 1.2, f, f * 0.8], 0.034, 3600, 1500, 0.35, up=0.1, down=0.8), min(1, 0.4 + i / 8) * (1 - i / 40)))
        t += rng.uniform(0.95, 1.05) / 17
    return woods(lay(parts, t + 0.2), rng)


def chips(rng):
    parts, t = [], 0.02
    for _ in range(6):
        parts.append((t, whistle([7600, 5600, 3600], 0.032, 0.1, up=0.1, down=0.7), rng.uniform(0.7, 1)))
        t += rng.uniform(0.24, 0.42)
    return woods(lay(parts, t), rng, 0.14)


def cardinal(rng):
    parts, t = [], 0.02
    for _ in range(3):
        parts.append((t, whistle([4300, 3700, 2700, 2150], 0.36, up=0.2, down=0.45), 0.9))
        t += 0.47
    for _ in range(int(rng.integers(5, 8))):
        parts.append((t, whistle([2050, 2500, 3300], 0.115, up=0.2, down=0.35), 0.8))
        t += 0.17
    return woods(lay(parts, t + 0.1), rng, 0.16)


def jay(rng, f, count, long, every, middle, rough):
    parts, t = [], 0.02
    for _ in range(count):
        g = f * rng.uniform(0.97, 1.03)
        parts.append((t, voice(rng, [g * 0.94, g * 1.05, g, g * 0.86], long, middle, 1250, rough, 0.012, up=0.15, down=0.4), rng.uniform(0.8, 1)))
        t += every * rng.uniform(0.92, 1.12)
    return woods(lay(parts, t + 0.1), rng, 0.14)


def wings(rng):
    parts, t = [], 0.01
    for i in range(13):
        n = int(0.05 * R)
        parts.append((t, band(rng.standard_normal(n), 250, 1500 + 60 * i) * bell(n, 0.35, 0.6), np.exp(-i / 6)))
        t += 0.055 * (1 + 0.03 * i) * rng.uniform(0.95, 1.05)
    return lay(parts, t + 0.1)


def grains(rng, seconds, count, low, high, long):
    """Many tiny taps: claws on bark, or dry leaves that small feet move."""
    parts = []
    for step in np.arange(0.01, seconds - 0.1, 0.085):
        for _ in range(count):
            n = int(rng.uniform(0.4, 1.4) * long * R)
            tap = band(rng.standard_normal(n + 64), low * rng.uniform(0.8, 1.2), high)[:n] * np.exp(-np.arange(n) / n * 4.5)
            parts.append((step + rng.uniform(0, 0.045), tap, rng.uniform(0.2, 1) ** 2))
    return lay(parts, seconds) * bell(int(seconds * R), 0.1, 0.35)


# In the order of `Cry` in critters.rs. How loud: next to full scale, over its loudest 0.3 s; how
# far one hears it, in feet of the map.
ALL = {
    "CSSquirrelScold": (lambda r: scold(r, 6.0, 2), 0.10, 150),
    "CSSquirrelBark": (lambda r: scold(r, 3.4, 0), 0.09, 150),
    "CSSquirrelChirr": (chirr, 0.09, 150),
    "CSChipmunkChips": (chips, 0.06, 120),
    "CSCardinalSong": (cardinal, 0.07, 220),
    "CSBlueJay": (lambda r: jay(r, 860, 3, 0.27, 0.42, 3000, 0.22), 0.09, 220),
    "CSStellersJay": (lambda r: jay(r, 610, 6, 0.10, 0.155, 2700, 0.45), 0.09, 220),
    "CSWings": (wings, 0.07, 90),
    "CSClaws": (lambda r: grains(r, 0.9, 5, 1700, 6500, 0.007), 0.035, 60),
    "CSLeaves": (lambda r: grains(r, 1.0, 7, 1100, 7500, 0.016), 0.040, 60),
}



def drops(rng, seconds, count, low, high, first=0.0, fade=3.0):
    """Bubbles and drops: each rings for a moment and gets higher."""
    parts = []
    for _ in range(count):
        at = first + (seconds - first - 0.05) * rng.random() ** 1.6
        f = low * (high / low) ** rng.random()
        n = int(rng.uniform(0.012, 0.045) * R)
        t = np.arange(n) / n
        ring = np.sin(2 * np.pi * np.cumsum(f * (1 + rng.uniform(0.1, 0.5) * t)) / R) * np.exp(-4 * t) * np.minimum(t * 25, 1)
        parts.append((at, ring, rng.uniform(0.3, 1.0) * np.exp(-fade * at / seconds)))
    return lay(parts, seconds)


def rough(rng, n, rate, depth=1.0):
    """Loudness that wanders at random, about `rate` times a second: water never sounds even."""
    k = max(int(n / R * rate) + 4, 4)
    x = np.interp(np.arange(n), np.linspace(0, n, k), rng.gamma(1.3, 1 / 1.3, k))
    return 1 - depth + depth * x


def bubbles(rng, seconds, count, low, high, at, width, rings, less):
    """Air that is pulled under: each bubble rings `rings` times, the longer the bigger it is, and
    gets higher as it comes up. Most of what one hears of water is this."""
    parts = []
    for _ in range(count):
        f = low * (high / low) ** rng.random()
        fade = rings / (np.pi * f)
        t = np.arange(int(min(6 * fade, 0.15) * R)) / R
        rise = 1 + rng.uniform(0, 0.5) * np.minimum(t / fade / 6, 1)
        ring = np.sin(2 * np.pi * np.cumsum(f * rise) / R) * np.exp(-t / fade) * np.minimum(t * f / 1.5, 1)
        begin = np.clip(at + width * (rng.gamma(2, 0.5) - 0.6), 0.005, seconds - 0.02)
        parts.append((begin, ring, rng.uniform(0.1, 1.0) ** 2 * (low / f) ** less))
    x = lay(parts, seconds)
    return x / np.abs(x).max() * 10**0.5


def swell(n, at, up, down):
    """Rises to its loudest at `at` seconds without a beginning one could hear, and dies away."""
    t = np.arange(n) / R - at
    return np.where(t < 0, np.exp(-((t / up) ** 2)), np.exp(-np.maximum(t, 0) / down))


def in_water(rng, seconds, at, noise, up, down, wander, foam, low, high, width, rings, less, first, late):
    """A step: noise that swells, foam, the bubbles it makes, and water that runs off."""
    n = int(seconds * R)
    at *= rng.uniform(0.9, 1.1)
    hiss = lambda a, b: (lambda x: x / x.std())(band(rng.standard_normal(n), a, b))
    x = noise[0] * hiss(*noise[1:]) * swell(n, at, up, down * rng.uniform(0.8, 1.2)) * rough(rng, n, *wander)
    x += foam[0] * hiss(2500, 8500) * swell(n, at + 0.06, 0.06, foam[1]) * rough(rng, n, *wander)
    x += first[1] * bubbles(rng, seconds, first[0], low, high, at, width, rings, less)
    x += late[1] * bubbles(rng, seconds, late[0], low * 2, high * 1.4, at + 0.35 * seconds, 0.2 * seconds, rings, less)
    x[-1500:] *= np.linspace(1, 0, 1500)
    return x


# The numbers were looked for with a program that recognizes sounds, until it heard water in a walk
# and in a run made of these steps, and nothing that strikes.
def wade(rng):
    """A foot in shallow water: a light splash as it goes in, and drops as it comes out."""
    return in_water(rng, 0.75, 0.114, (0.64, 670, 3240), 0.049, 0.058, (48, 0.45), (0.10, 0.19), 506, 5690, 0.086, 25, 0.73, (250, 2.6), (250, 0.71))


def slosh(rng):
    """A leg pushes through deep water: slow and low, with big bubbles."""
    return in_water(rng, 1.05, 0.218, (0.19, 206, 1190), 0.124, 0.156, (96, 0.62), (0.11, 0.09), 326, 2470, 0.135, 21, 0.82, (81, 0.70), (22, 1.13))


def splash(rng, seconds=1.2):
    """Something fast strikes the water, and it falls back."""
    n = int(seconds * R)
    t = np.arange(n) / R
    slap = band(rng.standard_normal(n), 250, 7000) * np.exp(-t / 0.045)
    deep = np.sin(2 * np.pi * np.cumsum(70 + 130 * np.exp(-t / 0.05)) / R) * np.exp(-t / 0.09) * np.minimum(t / 0.004, 1)
    spray = band(rng.standard_normal(n), 1500, 8000) * np.minimum(t / 0.08, 1) * np.exp(-t / 0.22)
    return slap / slap[: R // 20].std() + 1.3 * deep + 0.30 * spray / spray.std() + 1.2 * drops(rng, seconds, 70, 700, 3600, 0.10, 3.0)


def mill(rng, seconds=2.1):
    """An old wheel in the wind: dry bearings that catch and let go, and the rod that knocks."""
    n = int(seconds * R)
    t = np.arange(n) / R
    out = np.zeros(n)
    for at, long, f0, f1, loud in ((0.02, 0.85, 410, 560, 1.0), (1.12, 0.62, 520, 395, 0.7)):
        m = int(long * R)
        u = np.arange(m) / m
        # The bearing slips many times a second, faster in the middle.
        rate = 38 + 30 * np.sin(np.pi * u) + 6 * np.interp(u, np.linspace(0, 1, 14), rng.standard_normal(14))
        slip = np.diff(np.floor(np.cumsum(rate) / R), prepend=0) * (1 + 0.5 * rng.standard_normal(m))
        x = np.zeros(m)
        for k, (q, a) in enumerate(((1.0, 1.0), (2.31, 0.6), (3.72, 0.4), (5.9, 0.18))):
            tone = np.exp(-np.arange(int(0.05 * R)) / R / 0.011)
            f = (f0 + (f1 - f0) * u) * q
            x += a * np.convolve(slip, tone)[:m] * np.sin(2 * np.pi * np.cumsum(f) / R + k)
        i = int(at * R)
        out[i : i + m] += loud * (x / x.std() * bell(m, up=0.3, down=0.4))[: n - i]
    knock = np.zeros(n)
    for at, loud in ((0.93, 1.0), (1.86, 0.6)):
        i = int(at * R)
        s = t[: n - i]
        knock[i:] += loud * (np.sin(2 * np.pi * 172 * s) * np.exp(-s / 0.05) + 0.5 * np.sin(2 * np.pi * 431 * s) * np.exp(-s / 0.03) + 0.35 * np.sin(2 * np.pi * 1230 * s) * np.exp(-s / 0.016))
    return band(out, 250, 4200) + 2.6 * knock


# What the hunter does in the water. They come after the animals' in the game's list too.
ALL |= {"CSWade1": (wade, 0.055, 60), "CSWade2": (wade, 0.055, 60), "CSSplash": (splash, 0.10, 400), "CSMill": (mill, 0.045, 420)}
ALL |= {f"CSWade{i}": (wade, 0.055, 60) for i in (3, 4, 5)} | {f"CSDeep{i}": (slosh, 0.055, 60) for i in (1, 2, 3, 4, 5)}



def tire(rng, seconds=4.6):
    """A shot goes through a tire: a dull clap, and the air hisses out, ever slower and lower."""
    n = int(seconds * R)
    t = np.arange(n) / R
    clap = band(rng.standard_normal(n), 60, 900) * np.exp(-t / 0.035) + 1.5 * np.sin(2 * np.pi * np.cumsum(62 + 70 * np.exp(-t / 0.03)) / R) * np.exp(-t / 0.06)
    # Two winds, a bright one that dies first and a lower one.
    left = np.clip(1 - t / (seconds - 0.1), 0, 1)
    norm = lambda x: x / x.std()
    bright = norm(band(rng.standard_normal(n), 3400, 9500)) * left**2.2
    low = norm(band(rng.standard_normal(n), 1100, 3600)) * left**1.2 * (1 - left**3 * 0.6)
    slow = np.interp(t, np.linspace(0, seconds, 60), rng.uniform(0.85, 1.1, 60))
    # The rubber flutters as the last of it goes.
    flutter = 1 - 0.12 * (1 - left) * (0.5 + 0.5 * np.sin(2 * np.pi * np.cumsum(30 - 14 * (1 - left)) / R))
    air = (bright + 0.6 * low) * slow * flutter * np.clip(t / 0.02, 0, 1)
    return 1.4 * clap / np.abs(clap).max() + 0.45 * air


def pings(rng, n, count, start, wide, low, high, ring):
    """Small pieces of glass that strike something: each rings high, in a few tones that don't fit."""
    x = np.zeros(n)
    for _ in range(count):
        i = int((start + rng.exponential(wide)) * R)
        m = int(6 * ring * R)
        if i + m >= n:
            continue
        s = np.arange(m) / R
        f = np.exp(rng.uniform(np.log(low), np.log(high)))
        y = sum(a * np.sin(2 * np.pi * min(f * q, 10400) * s + rng.uniform(0, 6)) * np.exp(-s * q / ring) for q, a in ((1, 1), (1.58, 0.7), (2.41, 0.5)))
        x[i : i + m] += y * rng.uniform(0.15, 1) ** 2 * np.minimum(s / 0.0004, 1)
    return x


def shatter(rng, seconds, big, small, late, low, ring):
    n = int(seconds * R)
    t = np.arange(n) / R
    crack = band(rng.standard_normal(n), 900, 9500) * np.exp(-t / 0.012)
    burst = band(rng.standard_normal(n), 2600, 9800) * np.exp(-t / 0.085) * np.clip(t / 0.004, 0, 1)
    x = 1.5 * crack / np.abs(crack).max() + 0.9 * burst / np.abs(burst).max()
    x += 0.20 * pings(rng, n, big, 0.004, 0.07, low, 5200, ring) + 0.16 * pings(rng, n, small, 0.03, 0.16, 3600, 8600, ring * 0.6)
    # What falls comes down half a second later.
    return x + 0.22 * pings(rng, n, late, 0.42, 0.14, 3000, 8200, ring * 0.8)


def window(rng):
    return shatter(rng, 1.7, 40, 160, 70, 1500, 0.03)


def lamp(rng):
    return shatter(rng, 1.1, 12, 40, 16, 2300, 0.024)



def knocked(rng, seconds=1.5):
    """A mirror is torn off its arm, breaks, and strikes the ground."""
    n = int(seconds * R)
    t = np.arange(n) / R
    x = np.zeros(n)
    for at, loud, low in ((0.0, 1.0, 1.0), (0.58, 0.45, 0.62), (0.69, 0.16, 0.7)):
        i = int(at * R)
        s = t[: n - i]
        clank = sum(a * np.sin(2 * np.pi * f * low * s + rng.uniform(0, 6)) * np.exp(-s / d) for f, a, d in ((410, 0.7, 0.035), (923, 0.8, 0.045), (1710, 0.6, 0.03), (2790, 0.4, 0.022)))
        x[i:] += loud * (clank + 0.9 * band(rng.standard_normal(n), 300, 6000)[: n - i] * np.exp(-s / 0.012)) * np.minimum(s / 0.0004, 1)
    return x + 0.7 * shatter(rng, seconds, 14, 40, 18, 2100, 0.022)


# The hunter's own truck.
ALL |= {"CSTire": (tire, 0.10, 300), "CSWindow": (window, 0.10, 400), "CSLamp": (lamp, 0.08, 300), "CSMirror": (knocked, 0.09, 300)}


def make(folder=A):
    """Writes the files, and gives back their entries for sounds.json."""
    out = {}
    for i, (name, (f, loud, far)) in enumerate(ALL.items()):
        x = f(np.random.default_rng(70 + i))
        n = int(0.3 * R)
        c = np.concatenate([[0], np.cumsum(x * x)])
        x = np.tanh(x * loud / np.sqrt((c[n:] - c[:-n]).max() / n) / 0.9) * 0.9
        x[-200:] *= np.linspace(1, 0, 200)
        file = "cs-snd-" + "".join("-" + c.lower() if c.isupper() else c for c in name[2:]).strip("-") + ".wav"
        with wave.open(str(folder / "sounds" / file), "wb") as w:
            w.setparams((1, 2, R, 0, "NONE", ""))
            w.writeframes((x * 32767).round().astype("<i2").tobytes())
        out[f"{GROUP}-{name}--20-0"] = {"files": [file], "kind": 3, "near": 14.0, "far": float(far)}
    return out


if __name__ == "__main__":
    path = A / "sounds.json"
    sounds = json.loads(path.read_text()) | make()
    path.write_text("{\n" + ",\n".join(f"  {json.dumps(n)}: {json.dumps(v)}" for n, v in sorted(sounds.items())) + "\n}\n", newline="\n")
