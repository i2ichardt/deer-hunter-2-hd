"""Reads what `deer MS FILE` in testrun.py saved: the original's deer, 20 times a second.
Usage: deer.py FILE            what each deer is, and what it did
Offsets are those of SDeer (vtable 0x4a2a3c); see docs/ANIMALS.md."""
import math, struct, sys

INTS = dict(state=0x228, sub=0x22c, male=0x264, points=0x278, clip=0x2d8, timer=0x980, view=0x2e8)
NUMS = dict(x=0x10, h=0x18, z=0x20, fx=0x70, fh=0x78, fz=0x80, size=0x270, weight=0x268, health=0x2e0, stamina=0x938, tx=0x918,
            tz=0x928, turn=0x2c0, speed=0x2d0, walk=0x2a8, run=0x2b0, fast=0x258)

def records(path):
    data = open(path, "rb").read()
    for o in range(0, len(data) - 8 - 12 - 0x9e0 + 1, 8 + 12 + 0x9e0):
        t, who = struct.unpack_from("<fI", data, o)
        d = {"t": t, "who": who, "raw": data[o + 20:o + 20 + 0x9e0]}
        _, pictures, forwards, _, movement, picture = struct.unpack_from("<hhBbhh", data[o + 8:o + 20] + b"\0" * 4)
        d.update(pictures=pictures, forwards=forwards, picture=struct.unpack_from("<h", data, o + 16)[0])
        d.update({k: struct.unpack_from("<i", d["raw"], a)[0] for k, a in INTS.items()})
        d.update({k: struct.unpack_from("<d", d["raw"], a)[0] for k, a in NUMS.items()})
        yield d

def by_deer(path):
    all = {}
    for r in records(path): all.setdefault(r["who"], []).append(r)
    return all

if __name__ == "__main__":
    for who, rs in by_deer(sys.argv[1]).items():
        a = rs[0]
        seen = []
        for r in rs:
            s = (r["state"], r["sub"], r["clip"])
            if not seen or seen[-1][1] != s: seen.append((round(r["t"], 1), s))
        print(f"{who:#x} male={a['male']} points={a['points']} size={a['size']:.3f} health={a['health']:.2f} "
              f"walk={a['walk']:.2f} run={a['run']:.2f} fast={a['fast']:.2f} at {a['x']:.0f},{a['h']:.1f},{a['z']:.0f} "
              f"moved {math.dist((a['x'], a['z']), (rs[-1]['x'], rs[-1]['z'])):.1f}\n   ", *seen[:14])
