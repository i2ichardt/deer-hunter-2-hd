# The game's data files

Read by `crates/dh2-formats`, which refuses any file that doesn't end exactly where its contents
do. All numbers are little-endian; `f32` is a 4-byte float.

`cargo run --release -p dh2-formats -- check orig/game` reads every file on the disc and looks
up every texture and 3D model in the catalog. Run it without arguments for the export commands.

## Textures: `Resources/*.mip`

Pictures one after another until the end of the file:

| | |
|---|---|
| u32 × 4 | width, height, number of sizes, bytes of pixels |
| 256 × 4 bytes | palette: blue, green, red, unused |
| pixels | one byte each: the full picture, then half size, and so on, **bottom row first** |

Pure magenta (255, 0, 255) is transparent.

## Models: `Resources/*.d2m`

`D2MS`, u32 corners, u32 triangles, then x, y, z (f32) for each corner, with z up, and 32 bytes
for each triangle: three u16 corner numbers, a u16 of unknown use that is the same throughout a
file, and three texture positions (two f32 each, from the top left of the picture).

Our own models can also be `D2MF`. There the u16 says what a triangle is made of (0 nothing, 1 wood,
2 boards, 3 shingles, 4 stone, 5 corrugated tin, 6 the end of a log, 7 bark, 8 burlap), and after the triangles come six
f32 for each: where its corners are in the fine picture of that material (`Fine-...` in
`world.json`, made by `tools/new-assets/fine.py`). The game lays it over the skin, so that things are
sharp from close by. A plain `D2MS` file, such as one made from a Meshy model, works just as well.

## Catalog: `DH2.cat`

Names everything. An MFC object archive of `SCatalogItem`s (`0x46d7a0`). An item has a group, a
name, a type and data that depends on the type. The rest of the game says
`Georgia-G_Tree_Med--5-0`: group, name, type, variation.

| Type | What | Data used so far |
|---|---|---|
| 1, 2 | picture, sound | none: the file goes by the item's name |
| 3 | sprite sheet | frames with their rectangle and hot spot |
| 4 | 3D mesh | the `.d2m` file |
| 5 | texture | the `.mip` file and the byte the picture starts at, plant size, outline |
| 9, 11, 14 | button, dialog, screen | rectangle, pictures, controls |
| 17 | font | picture |
| 19 | model | frames: a mesh and its skin, or flat pictures of an animal |
| 20 | sound effect | sound files, chance and pause, how far it carries |

## Maps: `*.gmx`

256 × 256 cells. A cell is 256 world units wide, and a foot is 8 units. `SMAP`, two version
bytes, u32 number of chunks, u32 position of the first. Each chunk is a type byte, a zero, a u32
length (which is a little off for chunks with text, and which the game ignores) and its data
(`0x436bf0`):

| Type | Data |
|---|---|
| 1 | u32 count, then properties: u16 name length, a byte, u16 value length, name, value |
| 2 | f32 height of each cell's first corner, in feet |
| 3 | 27 bytes for each cell, see below, then 65536 zeros |
| 4 | 65536 bytes that are left-over memory |
| 5 | u32 count, then objects: u16 name length, model name, x, y, angle, height, scale (f32), flags byte, 15 bytes not worked out |
| 6 | two lists of names (u32 count, then u16 length and text): ground textures, plants |

A cell is four times (u16 plant, u8 size, u8 density, u8 u, u8 v), a zero, and a u16 ground
texture. The u and v belong to the ground's four corners.

After loading, the game turns the rows and the objects upside down, multiplies heights by 8, and
raises the outer 10 rows into a wall of hills (`0x436015`).

### The forest isn't in the file

The game plants it each time (`0x43a2e0`). It seeds the C library's random numbers with the
property `DH2-MapRandom`, then goes through the cells. For each of a cell's kinds of plant it
rolls whether it grows (density out of 256), then x, y, whether it is mirrored, and a variation.
So a map always grows the same forest. The player's setting for the amount of plants (5 unless
changed) decides how many of the four kinds are tried.

A plant's picture is `width × size / 128` by `height × size / 128` units, where size is between
the texture's smallest and largest, times 8 and its scale.

## Animals: `*.adf`

A u32 version (1), then 19 whole numbers. `Whitetail Deer.adf`, `Fox.adf` and `Crow.adf`.

| Number | Meaning |
|---|---|
| 5, 6 | lightest and heaviest, in pounds |
| 7 | percentage that is male |
| 9 | how many live in ten square miles |
| 10 | how keen the senses are, in hundredths |
| 15, 16 | walking and running speed, in miles an hour |
| 17 | another speed, used only by the crow |
| 18 | turning, in hundredths. The game replaces it when the animal moves |

No use was found for the others (0 to 4, 8, 11 to 14).

## Saves: `Dh2.cfg` and `Hunter.cfg`

MFC archives, described in `saves.rs`. The rest of the controls in `Dh2.cfg` (mouse and joystick)
and a few numbers are kept as they are without knowing what they mean. Writing the game's own two
files back gives the same bytes.

## How this was checked

- Every `.mip`, `.d2m`, `.gmx` file and `DH2.cat` reads to its last byte. All 689 textures and 41
  3D models in the catalog lead to data.
- Two maps were read out of the running game's memory (`map FILE` in `testrun.py`). Mancelona's
  95,640 plants and Mullet Lake's 100,180 match `forest::plant` in every field, including the
  exact bits of their sizes. Mancelona's heights and ground corners match as well.
- An exported map looks the same as the game from the same place (the game is on the left; the
  right is Blender, with its own light and sky):

![The game and the exported map](images/map-proof.jpg)

Not worked out: the skipped fields marked in
the code, and the unknown fields above.
