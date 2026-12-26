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


def wade(rng, seconds=0.62):
    """A leg goes into the water, and water runs off it."""
    n = int(seconds * R)
    t = np.arange(n) / R
    push = band(rng.standard_normal(n), 180, 1500) * np.minimum(t / 0.03, 1) * np.exp(-t / 0.10)
    flutter = np.convolve(rng.standard_normal(n + 400), np.ones(401) / 401**0.5, "valid")
    run = band(rng.standard_normal(n), 900, 4200) * bell(n, up=0.4, down=0.5) * np.clip(1 + 0.8 * flutter, 0, 3)
    return push / push.std() * 0.7 + run / run.std() * 0.22 + 2.2 * drops(rng, seconds, 34, 350, 1700, 0.04, 2.0)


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
