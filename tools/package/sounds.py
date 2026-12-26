"""Puts all sounds of the new assets into one file: python sounds.py ASSETS

It makes ASSETS/sounds.dat from ASSETS/sounds and removes that folder. `sound` in
crates/dh2-formats/src/pack.rs reads it. The terms of ElevenLabs don't allow to share the sounds as
loose files, only as a part of the game."""

import pathlib
import shutil
import struct
import sys

assets = pathlib.Path(sys.argv[1])
folder = assets / "sounds"
if not folder.exists() and (assets / "sounds.dat").exists():
    print("the sounds are in sounds.dat already")
    sys.exit()
files = [(f.relative_to(folder).as_posix().encode("ascii"), f.read_bytes()) for f in sorted(folder.rglob("*")) if f.is_file()]
at = 8 + sum(12 + len(name) for name, _ in files)
head, data = b"D2SP" + struct.pack("<I", len(files)), b"".join(b for _, b in files)
for name, b in files:
    head += struct.pack("<I", len(name)) + name + struct.pack("<II", at, len(b))
    at += len(b)
(assets / "sounds.dat").write_bytes(head + data)
shutil.rmtree(folder)
print(f"{len(files)} sounds in sounds.dat")
