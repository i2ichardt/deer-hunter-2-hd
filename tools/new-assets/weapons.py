"""The nine weapons and the hands that hold them: the models, the camouflage and the movements.

The weapons are built by weapons_models.py after the user's drawings, the hands by weapons_hands.py
from nothing but its own numbers."""

import json
import os
import pathlib
import subprocess

import weapons_cloth
import weapons_moves

HERE = pathlib.Path(__file__).resolve().parent
BLENDER = os.environ.get("BLENDER", r"C:\Program Files\Blender Foundation\Blender 5.2\blender.exe")


def make(folder):
    out = folder / "weapons"
    out.mkdir(parents=True, exist_ok=True)
    weapons_cloth.paint().save(out / "cloth.png")
    moves = {name: f() for name, f in weapons_moves.MOVES.items()}
    (out / "moves.json").write_text(weapons_moves.written(moves), encoding="utf8", newline="\n")
    subprocess.run([BLENDER, "-b", "--factory-startup", "--python-exit-code", "1", "--python", str(HERE / "weapons_blender.py"), "--", str(out)], check=True, stdout=subprocess.DEVNULL)
    return {}
