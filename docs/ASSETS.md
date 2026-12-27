# The two versions and the new assets

The game plays with either of two sets of files, never with a mix of both:

- **new**: the folder `assets` beside the program. It is known by its `pack.json`. Nothing in it
  comes from the original: no picture, sound or text, also not enlarged or repainted. The mod still asks for
  the player's own original before it starts, because it is a mod and not a game of its own.
- **original**: the folder of the player's own Deer Hunter II (`DH2.cat`, `Deer Hunter 2.exe`,
  `Graphics`, `Sound`). It is never shipped.

`dh2-formats/src/pack.rs` is the only place that knows the difference. Everything else asks it for
a catalog, a texture, a model or a list.

## Changing the version

The first start plays the new version. F2 in the main menu, or the button in the settings of the
new version, changes to the other one (`dh2-hunt/src/folder.rs`):

- The original is looked for beside the program, where `Game folder.txt` says, in the usual places
  and on a CD, whose files are copied once. If it isn't there, the player is asked for its folder.
- `Version.txt` keeps the choice for the next start. It is written once the other version has
  opened, so that one that can't be opened is not tried at every start.
- Both versions share the hunters. A hunter's area is cleared if the other version has no such area.

`DH2_OTHER=FOLDER dh2-hunt GAME --switch OUT` tests this without a window or sound: it hunts in one
version, changes, and does so three times.

## What is in `assets`

| Files | What |
| --- | --- |
| `*.gmx` | 12 hunting areas and the target range, in the original's format for maps |
| `world.json` | textures, models and animals by their names in the catalog |
| `ground`, `plants` | pictures of the grounds and of single plants |
| `plants.json`, `cards` | how each plant grows, and the boughs and leaves it is put together from (`grown.rs`) |
| `objects` | models (`.d2m`) with their skins. Alpha says how much a skin shines, from 255 (dull) down to 145 |
| `tracks` | the footprints, as heights (`tracks.rs`) |
| `animals` | fox, crow and Bigfoot's print, for both versions (`ANIMALS.md`), and the small animals of the new one (`HUNT.md`) |
| `weapons`, `hud`, `menus`, `sounds`, `texts.json` | see `HUNT.md`, `MENUS.md` and `SOUND.md` |

A model in `world.json` can have `parts`: other models at a place and an angle, such as the truck's
doors, hood, tailgate and wheels. `snow` says whether snow lies on that part in winter, and
`glass` that one can see through it.

A part with `inside` is what one sees inside a building (`BarnInside`, `CabinInside`). It is only drawn
from near by, no rain or snow falls there, and the alpha of its skin is the light that reaches it
through doors and windows, which Blender works out. `roof` gives the height of a building's eaves and
ridge in feet. From these models `rooms.rs` finds the floors one stands on and what the roof covers.
Deer and other animals walk around a building with an inside.

`light`, beside `parts`, tells the shader where light gets in and what burns: `holes` are the windows,
doors and cracks of the four walls (left, right, front, back; the middle and half the size, in feet) and
`lamps` the flames (place and strength). The sun shines through the holes onto the floor and lights the
dust in the air, on Medium in 9 steps and on High in 24; Low has the patches on the floor but no beams.
`openings()` in `objects.py` reads all of it from the walls that `objects_blender.py` cuts, so build
`Barn` or `Cabin` again, not only its inside, after you have moved a window.

## Thick woods

All areas have woods as dense as real ones (`thick()` in `maps.py`; `michigan()`, `georgia()`,
`pennsylvania()` and `washington()` say what grows there, `swamp()` makes Louisiana, `brush()` South Texas, and `oregon()` the rainforest):

- Everything there is cut out of the sheets in `tools/new-assets/sheets`: `sheets.py` puts leaves on twigs
  and needles on boughs, makes bark that repeats without a seam, and scatters leaves over the ground at
  their real size.
- `plants.json` says how a plant is built (`grown.rs`): `open` trees with single limbs, `rings` for
  white pines, hemlocks, firs and cedars of every age (`hang` lets their boughs droop, and `snowy` names the
  same boughs with snow for winter), `tall` for longleaf pines with their tufts of needles (and, without a bare trunk,
  for young ones), `log` and `stump`. `wood` names the picture of the bark. `soft` ones stop neither
  bullets nor the hunter: saplings, fallen logs and stumps.
- Ferns, bushes, grass, seedlings and loose leaves near the hunter are placed by `vs_low` in `shader.wgsl`;
  in Georgia (`south()` there) these are palmetto, gallberry, wiregrass, needles and cones, and far away the
  ground itself takes on their colours.
  They stay lower than a deer's belly, so that deer can be seen.
- Oregon (`rainy()` in the shader) is green all year: moss on trunks, limbs and logs, sword ferns nearly everywhere, and logs
  with young hemlocks on them (`log()` in `grown.rs`). `river()` in `maps.py` makes the wide river of Alder Fork. The ground at
  the trestle and the bunkhouse is shaped in finer steps than a map has (`banks()` and `level()` in `scene.rs`).
- `thorn` is brush with many crooked stems below a flat crown: mesquites, blackbrush, guajillo and junipers. `pear`
  piles up the pads of prickly pears. In Texas (`brush()` in the shader) the run is a dry bed of gravel and slabs, and
  its stones are those of the other states without moss (`pale()` in `objects.py`).
- `cypress` trees have a wide, folded foot (`flare`) and flat layers of boughs, `sprawl` is the live oak, `palm` the
  palmetto and `knees` those of the cypresses. `drape` names the sheet of the moss that hangs from their limbs. `wet` says
  between which heights over the water, in feet, a plant stands: `forest::plant` leaves out the others.
- Three chunks in the `.gmx` files are ours. 7: four bytes that say how often the dice are rolled, then for each cell four
  more kinds of plants (kind, size, density). 8: the trails (`trails.rs`), as closed lines with half their width.
  9: how high still water stands, one f32 in the units of the heights.
  A road from edge to edge is closed around the outside. No trees grow on them.
- Pennsylvania and Washington have a run with a trail beside it: it is stored as a trail wider than `RUN` in
  `trails.rs`, and `fs_ground` draws its pebbles, water, foam and ice. The water lies in the ground's own height.
- In Pennsylvania the snow covers the oak leaves from the lowest up: the alpha of the `UnderSnow` picture says
  how high each leaf lies (`leaves_below`), so the leaves show most on the trails and in patches.
- `cabin()` and `mine()` in `maps.py` place the trapper's cabin with its bridge at Cedar Fork and the mine at Old
  Growth, whose hillside they shape.
- Still water is one level plane for a whole map (`Scene::water` says where it stands over the ground). `fs_water` draws it over the
  finished picture of everything else: it follows the reflection through that picture (`mirror`, 10 to 32 steps), darkens what
  is below like tea, and lays duckweed, needles and mist on it. `fs_far` finds out before how far everything is, and
  how much of each pixel is water, so that edges stay smooth. Maps without water skip all of it.
- `Land.carve()` in `maps.py` shapes the land of every state but Washington (Georgia, Michigan and Pennsylvania keep about two thirds of their older hills below it): it rises while rain wears it down, so
  that ridges, draws and gullies lead to the creek, the river or the swamp. `RELIEF` says how steep and how fine that is
  for each map. It has dice of its own: trails, buildings and the edges of the water stay where they are.
- Every patch of bark shows another part of its picture (`bark_parts()` in `shader.wgsl`), and thick wood has a coarser
  pattern (`coarse()` in `grown.rs`). Pieces of a limb go on from each other without a seam (`Joint`).
- `shack()` in `maps.py` shapes the bank and the bed below the fishing shack at Cypress Bend.
- `SPOTS` in `maps.py` keeps a level place beside a trail for a building, whose open front looks to the trail:
  the ruined cabin at Whitepine Lake, the fire tower at Longleaf Tract, the farmhouse at Cane Hollow and the
  stone shelter at Hemlock Run.
  `maps.py` prints where they are.
- What is half see-through covers one to four of a pixel's samples (`covering` in `shader.wgsl`). Left to the
  graphics card, it was a grid of dots in every far tree.

## Making them

`python tools/new-assets/make.py [NAMES]` with numpy, scipy, Pillow and Blender. Without names it
makes most of the 3D world. `ONLY=Truck python make.py objects` makes a single object. The truck is
built by `truck_blender.py` after a sheet from the user, without emblems or lettering.

To use a model from elsewhere for the barn, the cabin or the tree stand, replace `objects/Barn.d2m`
and `objects/Barn.png` (and so on). It should stand on the same spot and be about as large; take its
`inside` part out of `world.json`, or make one that fits. The fine pictures of
wood, stone, tin and burlap (`fine.py`) are only for our own models.

`dh2-preview` looks at the result: `--shot OUT.png` with `--truck TURN,FAR` for the truck from close
up, `--thing Barn,TURN,FAR,HIGH` for a building, `--in X,Y,YAW,PITCH` for a view from inside it in its
own feet, `--prints N` for footprints, and `--walk` for a row of
pictures on the way, to look for anything that jumps.

## Speed

The time of a whole picture, processor and graphics card one after the other, at 1920 x 1080 on an
RTX 5060 and an i5-14400F. In brackets, the graphics card alone:

| View | High | Medium | Low |
| --- | --- | --- | --- |
| Old Growth, WA | 7.7 ms (7.1) | 4.7 ms (4.2) | 2.3 ms (1.8) |
| Stony Gap, PA, between firs | 8.3 ms (7.7) | 5.7 ms (5.1) | 2.7 ms (2.3) |
| Cedar Fork, WA, at the cabin | 7.1 ms (6.4) | 4.4 ms (3.8) | 2.2 ms (1.8) |
| Amber Ridge, MI, at the truck | 11.0 ms (8.4) | 6.9 ms (5.2) | 3.4 ms (2.2) |
| Whitepine Lake, MI, on a trail | 14.9 ms (12.0) | 9.5 ms (7.7) | 4.1 ms (3.1) |
| Longleaf, GA | 10.2 ms (8.6) | 6.4 ms (5.4) | 3.1 ms (2.4) |
| Atchafalaya, LA, beside the bayou | 13.0 ms (10.0) | 8.2 ms (6.2) | 3.6 ms (2.7) |
| Mesquite Flat, TX, at the truck | 13.2 ms (9.5) | 5.6 ms (4.3) | 2.7 ms (1.7) |
| Windmill Pasture, TX, at the truck | 10.4 ms (7.9) | 6.5 ms (5.1) | 3.1 ms (2.4) |
| Alder Fork, OR, at the truck | 15.0 ms (13.4) | 9.1 ms (8.1) | 3.9 ms (3.2) |
| Fern Hollow, OR, at the truck | 16.5 ms (15.3) | 10.3 ms (9.4) | 4.2 ms (3.6) |

`dh2-preview GAME MAP --shot` prints both, and what each part takes. Other programs that use the card
make them longer, so compare two builds in turns. Weaker graphics cards have not been measured.

- All cells and plants are on the card already, tile by tile. Only tiles nearer than `SOLID` are looked
  through plant by plant; the others are drawn whole, the nearest first.
- Objects out of sight, and those smaller than a pixel, are left out, also in each layer of shadows.
- Grass is drawn in blocks (`BLOCK`), and those out of sight are left out.
- A plant's pixel reads only the picture that shows there: reading pictures costs the most.
- On Low, the bumps of the ground come from the pixels beside (`PLAIN`), and shadows of trees become
  pictures sooner (`rounded`).
- Plants beyond `SOLID` are pictures that the game draws of the same plant when an area opens.
- Plants beyond `rounded` in `Level` cast the shadow of that picture.
- Near plants are drawn from front to back.
- Unless the player chose a quality, every area gets the best one that draws a picture within
  `FAST`. If even Low is too slow, the scene is drawn with fewer pixels, and all trees stay.
