# Modern graphics preview

`crates/dh2-preview` draws the game's own maps, trees and objects through the graphics card. It is
separate from the game: no shooting, sound or menus.

    cargo build --release -p dh2-preview --target x86_64-pc-windows-msvc
    dh2-preview orig/game MI2                    walk around
    dh2-preview orig/game MI2 --shot out.png     a picture without a window

Run it without arguments for the keys and options. The program lands in the target folder set in
`.cargo/config.toml`, under `x86_64-pc-windows-msvc/release`.

The same place without and with the new graphics (the `O` key switches; the left side only
resembles the original, PR 4 has the exact one):

![Before and after](images/preview-compare.jpg)

![Michigan, Georgia, Pennsylvania and Washington](images/preview.jpg)

- **Ground** (`smooth` in `scene.rs`): the 32-foot triangles are rounded off, so heights differ
  slightly from the game's. The ground pictures are turned and mixed to hide the repeat.
- **Trees** (`trees.rs`): every tree stands where the game plants it, with the outline and colours
  of its picture. Trunk, branches and leaves are made here: oval leaves in Georgia, maple in
  Michigan, needles with snow, and bare branches in Pennsylvania. Beyond 450 feet a tree is its
  flat picture, lit as if round.
- **Light** (`shader.wgsl`): sun shadows in three ranges, light through leaves, haze, clouds,
  light shafts, and grass around the camera. `Mood::of` in `render.rs` sets each state's weather.

- **Deer** (`deer.rs`): as many and where the game puts them, moving by the rules in `dh2-game`
  (PR 3). They look like the Deer Hunter 1 project's model, which isn't in the repository:
  [tools/deer-model](../tools/deer-model/README.md) makes the `deer` folder that goes beside the
  program. `G` goes to the next deer. Every footstep is seen and heard a little, as in the original.
  Fleeing deer gallop with their tails up and leap now and then.
- **Eye height** is 22 units. The game has 15, but draws deer and trucks larger than people.

Checked on an RTX 5060 with deer: all 13 maps draw, in 4 to 11 ms at 1920 x 1080, and the window ran
at 103 to 120 frames a second (35 to 39 while another 3D game was running). Walking, `G`, the
original look, the next map and saving a picture were tried with key messages; looking around with
the mouse was not.

Left to do: the practice targets on the range are flat pictures and are left out; trees change
visibly at 450 feet; only trunks stop you, not the truck or buildings; the truck and buildings
still have their 1998 shapes and pictures.
