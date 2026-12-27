# Deer Hunter II HD

A mod for **Deer Hunter II: The Hunt Continues** (Sunstorm Interactive, 1998) that makes it run on Windows 10 and 11, with
new forests, animals, sounds and controls, and nine new places to hunt.

**You need your own copy of the original game**: the CD, an image of it, or an installed copy. None of the original's files
are in here.

![The log cabin of the main menu](docs/images/screens/menu.jpg)

| | |
|---|---|
| ![A buck in Michigan](docs/images/screens/michigan-buck.jpg) | ![A barn in Georgia](docs/images/screens/georgia-barn.jpg) |
| ![The hunter in Pennsylvania's woods](docs/images/screens/hunt-pennsylvania.jpg) | ![An old mine in Washington](docs/images/screens/washington-mine.jpg) |
| ![A cypress swamp in Louisiana](docs/images/screens/louisiana-water.jpg) | ![A windmill in Texas](docs/images/screens/texas-windmill.jpg) |
| ![A trestle bridge in Oregon](docs/images/screens/oregon-trestle.jpg) | ![Looking through the scope](docs/images/screens/scope.jpg) |

**[The making of](docs/MAKING-OF.md)** tells how it was made in two days with AI, mistakes included, and
**[the prompts](docs/PROMPTS.md)** has every prompt we still know. [More pictures](docs/SCREENSHOTS.md).

## Install

1. Download **DeerHunterIIHD.zip** from the [Releases](../../releases) page and unzip it (right-click it, "Extract All...").
2. Do one of these:
   - Put the Deer Hunter II CD in the drive and double-click **Install Deer Hunter II HD**.
   - Or drag your disc image (`.iso`, `.bin` or `.cue`) onto **Install Deer Hunter II HD**.
   - Or double-click it and pick the disc image, or `Deer Hunter 2.exe` where the game is installed.
3. Play with the **Deer Hunter II HD** icon on the desktop.

Windows may say "Windows protected your PC", because the mod isn't signed. Click "More info", then "Run anyway".

It needs about 900 MB of disk space and a graphics card with Vulkan or DirectX 12. The installer copies the game to
`Deer Hunter II HD` in your user folder and changes nothing on the CD or in an installed copy. To update, install the new
version the same way: hunters, trophies and settings are kept. To remove it, delete that folder and the icons.

## What's in it

- **21 hunting areas in seven states**: Michigan, Georgia, Pennsylvania, Washington, and new ones in Louisiana, Texas and
  Oregon. Barns, cabins, a mine and a windmill can be entered or climbed, and hunted from.
- **Land with a shape**: ridges above the bayous, draws in Texas, ravines in Oregon, and hills like those of 1998.
- **Deer that behave as in 1998.** They were compared with the original on all of its maps, with all its weapons and
  seasons. New are the looks, the antlers with as many points as they score, and small animals around them.
- **Tracks** of you and the deer in snow and mud, that fresh snow fills in. Rain, snow and thunder.
- **Nine weapons** with new models, reloading round by round, and bullet holes in trees and the truck.
- **Marks on the map** that the compass shows with their distance, if you packed the GPS.
- **Modern controls**: W A S D and mouse, keys you can change, or an Xbox controller.
- **The original too.** "Play the Original" on the Settings page plays the pictures, sounds and maps of 1998 from your copy.
- Cheat codes, a target range, a trophy room, and Bigfoot, if you listen.

All keys and codes are in [Read me.txt](tools/package/Read%20me.txt).

## What to expect

It has been tested on one PC, with an NVIDIA RTX 5060 and Windows 11. **AMD and Intel graphics, laptops, Windows 10, a
real CD drive and a controller in the hand haven't been tried.** If it is slow, choose a lower "Graphics quality" on
the Settings page. Without Vulkan the first hunt takes most of a minute to load. Only the 1998 US disc is
known to work; the installer warns you about others and lets you try. If something breaks, please open an issue and add
`Crash report.txt` from the game's folder, if there is one.

## For programmers

The mod is written in Rust and draws with [wgpu](https://wgpu.rs). You need Rust, the Visual Studio C++ build tools, and
Python with Pillow and NumPy for the scripts.

```
cargo build --release -p dh2-hunt --target x86_64-pc-windows-msvc
cargo test --release -p dh2-formats -p dh2-hunt --target x86_64-pc-windows-msvc
dh2-hunt                    in a folder with "assets", "deer" and "Original game"
```

The deer isn't in this repository. Take the folder `deer` from the download.

| | |
|---|---|
| [NOTES](docs/NOTES.md), [FORMATS](docs/FORMATS.md) | Why the original crashes, and its files |
| [RENDERER](docs/RENDERER.md), [ANIMALS](docs/ANIMALS.md), [SOUND](docs/SOUND.md), [MENUS](docs/MENUS.md) | How the original works |
| [HUNT](docs/HUNT.md), [PREVIEW](docs/PREVIEW.md), [ASSETS](docs/ASSETS.md) | How the mod works, and its new graphics and sounds |
| [RELEASE](docs/RELEASE.md) | How the download is made |

## Credits

A mod by i2ichardt, made with Claude. The original game was made by Sunstorm Interactive and published by WizardWorks.
See the similar mod for the first game, [deer-hunter-rs](https://github.com/i2ichardt/deer-hunter-rs).

Pictures, sounds, voice and models were made with generative AI: Google Gemini, ElevenLabs and
Claude. The deer is a "3D whitetail buck created with [Meshy](https://www.meshy.ai)", licensed under
[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) and changed. The sounds are a part of this mod and may not be taken out
and shared as sound files. Everything else that is used is in [Credits.txt](tools/package/Credits.txt).

This is an unofficial fan project. It isn't made, endorsed or supported by the makers or owners of Deer Hunter.
