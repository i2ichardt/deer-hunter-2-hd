"""Makes the folder `assets`: python make.py [ground cards plants maps objects smoke tracks weapons animals]

Needs numpy, scipy and Pillow, and Blender for cards, objects and animals. Nothing in here comes from the
original game. Without names it makes everything."""

import json
import pathlib
import sys

FOLDER = pathlib.Path(__file__).resolve().parents[2] / "assets"
ANIMALS = {
    # Weight, males in a hundred, how close they stay, senses, and speeds.
    "Whitetail Deer": {"weight": [90, 320], "males": 40, "crowding": 9, "senses": 0.8, "walk_mph": 2.2, "run_mph": 33.0, "turning": 0.8},
}
ANIMALS |= {
    "Fox": {"weight": [7, 14], "males": 50, "crowding": 2, "senses": 0.7, "walk_mph": 3.0, "run_mph": 16.0, "turning": 0.9},
    "Crow": {"weight": [1, 2], "males": 50, "crowding": 2, "senses": 0.7, "walk_mph": 1.0, "run_mph": 1.0, "fly_mph": 21.0, "turning": 0.9},
}
# How long each movement lasts, in tenths of a second, in the order of `gait.rs`.
FOX = [1, 8, 0, 0, 0, 0, 0, 0, 10, 0, 0, 0, 0, 0, 0]
CROW = [1, 0, 0, 8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 10]
CLIPS = [1, 8, 10, 0, 2, 1, 3, 3, 6, 0, 0, 2, 1, 1, 0]


def main():
    wanted = sys.argv[1:] or ["ground", "cards", "plants", "objects", "maps", "smoke", "tracks", "animals"]
    FOLDER.mkdir(parents=True, exist_ok=True)
    world = FOLDER / "world.json"
    all_ = json.loads(world.read_text()) if world.exists() else {"textures": {}, "models": {}, "animals": {}, "clips": {}}
    for name in wanted:
        made = __import__(name).make(FOLDER)
        if name in ("ground", "plants"):
            all_["textures"].update(made)
        if name == "plants":
            grown = __import__(name).grown()
            (FOLDER / "plants.json").write_text(json.dumps(grown, indent=1, sort_keys=True) + "\n")
        if name == "objects":
            all_["textures"].update(made[0])
            all_["models"].update(made[1])
        if name in ("smoke", "weapons"):
            path = FOLDER / "weapons.json"
            shown = json.loads(path.read_text()) if path.exists() else {}
            path.write_text(json.dumps(shown | made, indent=1, sort_keys=True) + "\n")
    all_["animals"] = ANIMALS
    all_["clips"] = {"DeerPics-Buck_Model_1--19-0": CLIPS, "doepics-Doe_Model_1--19-0": CLIPS, "foxpics-Fox_Model_1--19-0": FOX, "crowpics-Crow_Model_1--19-0": CROW}
    mark = FOLDER / "pack.json"
    if not mark.exists():
        mark.write_text("{}\n")
    world.write_text(json.dumps(all_, indent=1, sort_keys=True) + "\n")


main()
