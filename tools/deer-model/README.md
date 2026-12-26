# The preview's deer

`bake.py` turns the Deer Hunter 1 project's Meshy buck into the `deer` folder that `dh2-preview`
reads. It needs Blender 5.2 and that project's `tools/meshy-deer-coats` scripts and work folder
(its README says how to make `antlers.npz`, `normal_doe.png` and `skins`).

    blender -b --python tools/deer-model/bake.py -- BUCK.glb SCRIPTS WORK OUT/deer
    python tools/deer-model/pictures.py BUCK.glb WORK OUT/deer

`BUCK.glb` is the download with the clips named in `bake.py`
(`Meshy_AI_Majestic_Whitetail_Buck_NewAnimations.glb`).

`racks.py` makes the ten kinds: a doe, bucks with 4, 6, 8 and so on to 18 points, and the rare
18-pointer with drop tines that scores higher. The model's own rack has nine points. For fewer,
tines are drawn back into the beam; for more, the model's own tines are copied, turned and joined on.
The program also reads an older `deer.bin` with five kinds, but then points and antlers don't match.

Put the `deer` folder beside `dh2-preview.exe`. It isn't in the repository.

Deer model: 3D whitetail buck created with Meshy (https://www.meshy.ai), licensed under CC BY 4.0
(https://creativecommons.org/licenses/by/4.0/). Changed: other coats, antlers and movements.

Then `skin.py` gives the skin weights that don't fold or tear when the legs spread (a step across the
rump, a web between chest and forelegs), and makes the run's last picture meet its first:

    python tools/deer-model/skin.py OUT/deer/deer.bin NEW/deer.bin

`cargo run --release -p dh2-preview --example deer_movie -- GAME MAP OUT WHAT FEET [SECONDS]` films a
deer that walks, feeds, flees or is shot, and tells how far its hooves slide. How the movements change
over and where the feet stand is in `crates/dh2-preview/src/gait.rs`.
