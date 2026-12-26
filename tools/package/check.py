"""Checks a folder before others get it: python check.py FOLDER [ORIGINAL ...]

It fails if a file is the same as one in the folders of the original game (by default those in
DH2_ORIGINAL, separated by ;), if a long piece of an original file is in one, if a path of this
computer is in one, or if the program needs a DLL that Windows doesn't have."""

import os
import pathlib
import re
import struct
import sys

import numpy as np

folder, *originals = map(pathlib.Path, sys.argv[1:])
originals = originals or [pathlib.Path(p) for p in os.environ.get("DH2_ORIGINAL", "").split(";") if p]
# Part of every Windows 10 and 11.
WINDOWS = {"kernel32", "user32", "gdi32", "advapi32", "ole32", "oleaut32", "shell32", "shlwapi", "comctl32", "comdlg32", "ntdll", "bcrypt", "bcryptprimitives", "winmm", "dwmapi", "uxtheme", "imm32", "opengl32", "d3d12", "dxgi", "d3dcompiler_47", "dcomp", "version", "ws2_32", "userenv", "propsys", "combase", "cfgmgr32", "setupapi", "dbghelp", "rpcrt4", "crypt32"}
SIZE = 64
# What may be the same: names of settings that a map file has to have, and the tables of Microsoft's
# C library and the start of every Windows program.
KNOWN = (b"DH2-MapSound", b"@~\x80\xfc", b"@~\xa1\xfe", b"cannot be run in DOS mode")
bad = []


def dlls(b):
    """The DLLs a 64-bit program needs, from its import table and the delayed one."""
    pe = struct.unpack_from("<I", b, 60)[0]
    count, opt = struct.unpack_from("<H", b, pe + 6)[0], pe + 24
    sections = [struct.unpack_from("<IIII", b, opt + struct.unpack_from("<H", b, pe + 20)[0] + 40 * i + 8) for i in range(count)]
    at = lambda rva: next(rva - v + raw for size, v, n, raw in sections if v <= rva < v + max(size, n))
    for entry, step, name in ((1, 20, 12), (13, 32, 4)):
        rva = struct.unpack_from("<I", b, opt + 112 + 8 * entry)[0]
        while rva:
            n = struct.unpack_from("<I", b, at(rva) + name)[0]
            if not n:
                break
            yield b[at(n) : b.index(0, at(n))].decode().lower().removesuffix(".dll")
            rva += step


files = {f: f.read_bytes() for f in sorted(folder.rglob("*")) if f.is_file()}
home = pathlib.Path.home().name.encode()
for f, b in files.items():
    if re.search(rb"(?i)[\\/]users[\\/]+" + re.escape(home), b):
        bad.append(f"{f}: has a path of this computer")
    if f.suffix == ".exe":
        need = set(dlls(b))
        missing = sorted(d for d in need if d not in WINDOWS and not d.startswith("api-ms-win-core"))
        print("DLLs:", ", ".join(sorted(need)))
        if missing:
            bad.append(f"{f}: needs {', '.join(missing)}")

# Every piece of 64 bytes, on a grid, of the original's files, as a number each. Not of the parts of
# Windows on its CD: every program has some tables of Microsoft's. Pieces with little
# in them are everywhere and don't count.
FACTORS = np.random.default_rng(2).integers(1, 1 << 63, SIZE // 8, dtype="<u8") * 2 + 1
number = lambda words: (words * FACTORS).sum(1, dtype="<u8")
names, starts, numbers, places = [], [np.empty(0, "<u8")], [np.empty(0, "<u8")], [np.empty(0, "<i8")]
for o in originals:
    for f in o.rglob("*"):
        if f.is_file() and f.suffix.lower() not in (".txt", ".bat", ".ini", ".dll", ".ocx") and "directx" not in str(f).lower():
            b = f.read_bytes()
            words = np.frombuffer(b, "<u8", len(b) // SIZE * (SIZE // 8)).reshape(-1, SIZE // 8)
            words = words[(words[:, 0] != words[:, 1]) & (words[:, 0] != words[:, 2])]
            starts.append(words[:, 0].copy())
            numbers.append(number(words))
            places.append(np.full(len(words), len(names)))
            names.append(f)
starts, numbers, places = np.unique(np.concatenate(starts)), np.concatenate(numbers), np.concatenate(places)
order = np.argsort(numbers, kind="stable")
numbers, places = numbers[order], places[order]


def among(all_, x):
    """Where each of x would be in the sorted all_, and whether it is there."""
    at = np.minimum(np.searchsorted(all_, x), len(all_) - 1)
    return at, all_[at] == x


def counting(piece):
    """Whether it only counts up, like tables of letters do in every program."""
    return sum((b - a) % 256 == 1 for a, b in zip(piece, piece[1:])) > SIZE - 5


print(f"{len(files)} files, compared with {len(numbers)} pieces of {len(names)} files of the original")
if not originals:
    print("NOT compared with the original: set DH2_ORIGINAL to its folder")
if len(numbers):
    for f, b in files.items():
        same = []
        for o in range(min(8, len(b) - SIZE + 1)):
            words = np.frombuffer(b, "<u8", (len(b) - o) // 8, o)
            near = np.flatnonzero(among(starts, words[: len(words) - SIZE // 8 + 1])[1])
            at, there = among(numbers, number(words[near[:, None] + np.arange(SIZE // 8)]))
            same += [(int(i) * 8 + o, names[places[a]]) for i, a in zip(near[there], at[there])]
        same = sorted((i, n) for i, n in same if len(set(b[i : i + SIZE])) > 16 and not counting(b[i : i + SIZE]) and not any(k in b[i : i + SIZE] for k in KNOWN))
        if same:
            i, n = same[0]
            bad.append(f"{f}: has {len(same)} pieces of the original, one of {n} at {i}: {b[i:i + SIZE]!r}")
print("\n".join(bad) or "ok")
sys.exit(bool(bad))
