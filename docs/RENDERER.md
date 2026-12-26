# The renderer

How the game draws the 3D world, and how `crates/dh2-render` does the same. The mod draws with
the Rust version. `crates/dh2-ddraw/src/scene.rs` puts it in place of `0x45e5d0` (slot `0x4b2154`
of the software renderer's table) and reads what to draw from the game's memory. `world.rs` next
to it chooses that, in place of `0x436b70` (slot `0x4a477c` of `SMap`'s table).

## What to draw

1. The squares of the map in view (`0x438580`, `squares.rs`): a kite from a little behind the
   hunter to a point far ahead.
2. Their ground (`0x438ea0`): two triangles for each square.
3. Their trees and bushes (`0x439330`): flat pictures, or two triangles each for Direct3D. For the
   flat pictures the original starts one square too late in its list, so it draws the plants of
   a leftover square and not those of the farthest one. The Rust version does the same.
4. Everything else on them (`0x439930`): animals, objects, and tracks and other marks.

## A frame

1. Camera (`0x4677c0`): position, three angles, field of view, viewport.
2. The sky goes in as the farthest surface. Ground triangles and solid models follow. Each
   triangle becomes one span per line of the screen, and each line keeps a sorted list of what
   is visible (`0x463b70`). Room for 70,000 spans; triangles that no longer fit are left out.
3. Flush (`0x468420`): depth, then texture, for each visible piece. Textures are exact every
   eighth pixel and even in between.
4. Cutout models and plant triangles, straight to the screen against the depth buffer.
5. Flat pictures that face the camera (`0x468740`): trees, animals, targets.

The depth buffer holds 65536 / distance in 16 bits. The picture has 8 bits for each pixel.

## Comparing

`DH2_RENDER=compare` draws every frame with both and writes the number of different pixels and
depths to `dh2_ddraw.log`. "Strays" are those of the pixels where a texture was read outside its
bounds (below). It also fills the lists above with both
and logs how many bytes differ. `DH2_RENDER=original` uses only the game's code.

Two differences are left, both on purpose:

- **The first frame** of a session. The game starts with texture wrapping on (`0x4ceac4` is
  0x30f) and turns it off at the end of that frame, so a few hundred pixels differ once.
- **Stray dots.** Rounding can lead a little in front of a texture. The original reads what is in
  memory there, which gives a wrong dot now and then, and **crashes the game** when that
  memory isn't there (at `0x4659c7`, also seen with only the
  original drawing). The Rust version uses the
  nearest row of the texture. In the test runs since this is marked, all 557 wrong dots were of this kind.

## Getting the same numbers

The original's x87 code works with 53 bits and rounds to 32 when it stores. To match it:

- Keep the order of additions. Another order can end on the next texel.
- A span's depth is stored with digits cut off, not rounded, because the processor is set that
  way for the x values (`0x463210`).
- The plane's first division uses the distance unrounded, the others rounded (`0x4642b0`).
- Clipping (`0x464740` to `0x465219`) rounds the cut position for some coordinates only.
- The test for upright edges in `0x4641b0` and `0x464240` looks at the wrong bit, so their
  special case never runs.
