# The making of Deer Hunter II HD

*How a game from 1998 that no longer started got new forests, new animals and nine new places to hunt, in two days
over Christmas 2026.*

![The menu's log cabin, with a fire burning in the fireplace](images/screens/menu-window.jpg)

This is the whole story, with the mistakes left in. Two parties made this mod: **i2ichardt**, who decided what it should
be, made the pictures in Google Gemini and judged the results, and **Claude**, an AI made by Anthropic, which wrote the
code, the 3D models, the maps and the tests in Claude Code. ElevenLabs made the voice and the sounds, and the deer came
from Meshy.

Every quote is real. The [complete prompts](PROMPTS.md) are on their own page.

| | |
|---|---|
| First message | December 24, 2026, 8:59 PM, New York time |
| First version that started | 25 minutes later |
| First hunt from the menu to a trophy | the next morning, about 9 AM |
| All seven states | December 26, 12:33 PM |
| Written along the way | about 36,000 lines of Rust and 20,000 of Python and shader code |

## 1. A disc that crashes

> Lets do a similar thing as we did with deer hunter 1, currently the game seems to crash on when starting or something

The first Deer Hunter had already been through this. Now its sequel, *The Hunt Continues*, was an image of a CD, and it
fell over on Windows 11 before showing a menu.

There were two crashes, one behind the other. The settings file on the disc is in an older format than the game on the
same disc expects, so the game misread it. With that repaired the menus came up, and the first hunt crashed: the game
looks for its maps in a folder called `Maps`, and on the disc they lie somewhere else.

At 9:24 PM version 1.0 ran in a window. It changed nothing about the game but made it start. The next message had set
the real goal already:

> plan is to rebuild in rust, and then update with modern graphics

## 2. Learning to read 1998

Nobody has documented how Deer Hunter II stores its world. To draw it anew, Claude first had to read its textures, 3D
models and maps, by taking the program apart and watching it run.

The proof was a head count. A new program placed every tree and bush of two maps from the files alone, and the list was
held against the memory of the running game. All **195,820** trees and bushes were in the right place.

![The same spot in the 1998 game, left, and drawn from the files by the first Rust code, right](images/making/01-first-trees.jpg)

Then came the drawing itself. The 3D view of the original was rebuilt in Rust and run beside the old one. In the first
long comparison, 412 of 414 frames were identical down to the dot. The search for the rest turned up a real bug of 1998:
now and then the original reads memory that isn't its own, which can crash a hunt.

That evening there was also a mystery:

> why do i hear the deer hunter 1 gun sound sometimes?

Claude had been test-playing on a hidden desktop, and the hidden game was firing its rifle through very real speakers.
From then on, all tests were silent. Nearly all: one more got out the next day.

## 3. The menus, dot by dot

The menus were rebuilt the same way, and compared with the original on 94 pictures: the lodge, the weapon rack, the
equipment, the trophy room, the credits, and every little question the game can ask.

![Menus of the original and of the rebuilt version side by side](images/making/02-menus-side-by-side.jpg)

The animals took longest to pin down. A deer in this game sees, hears and smells, walks between feeding and sleeping
places, and answers calls. Recordings of the original's deer, shots and scores were compared with the new code on all 12
maps, with all nine weapons, in all three seasons, until they matched.

It was worth doing before any new graphics. The deer you hunt today look nothing like 1998, but they *think* like 1998.

## 4. The floating deer

Christmas morning. The first maps stood in modern light, and the deer from the Deer Hunter 1 mod, once made in Meshy, was
put in.

![The first view of a map with modern light and shadows](images/making/03-first-new-light.jpg)

> the deer is messed up notw

> was floating, animations were strecthing model

It was right on both counts. The new deer had been hung on the movements of the old one like a coat on the
wrong hanger.

| Messed up | Fixed |
|---|---|
| ![The deer floats above the ground](images/making/04-deer-floating.jpg) | ![The deer stands on the ground](images/making/05-deer-fixed.jpg) |

The movements were moved over bone by bone, every foot was held to the ground, and a test now measures whether hooves
slide. Later the bucks got antlers with exactly as many points as they are scored for.

At 9 in the morning the hunt was playable from the menu to the trophy. The next message changed the project:

> were going to be replacing the assets with new ones, but it should let them use the original version if they want

Both halves counted. The mod holds a new version *and* plays the original with the player's own files. "Play the
Original" on the Settings page goes from one to the other.

## 5. A picture of where to go

At 11:07 came the picture that set the course, made in Gemini.

> i had gemini create this mockup of the modded version look we should go for

![Gemini's picture of a snowy forest with a rifle in hand, a round map and slots for equipment](images/making/g-winter-mockup.jpg)

It isn't a screenshot. No such game existed. But it settled hundreds of questions at once: the light, how dense the
forest is, how the rifle is held, where the little map goes. From here on, work meant getting closer to a picture.

And two minutes later:

> the snow in the new mod should be effected by footprints, and mud should as well, etc.

You leave tracks now, and so do the deer. Snowfall slowly fills them in. Nobody drew them for show: a fresh track means
that a deer went that way.

### How something is made here

None of the 3D models was painted by hand, and only the deer came out of a 3D generator. Claude wrote programs for Blender that build
things: a trunk, its branches, its twigs, a rifle bolt, a windmill. Change a number, run it again, and there is a new
one. All of these programs are in [tools/new-assets](../tools/new-assets).

For the weapons, Gemini delivered a drawing from all sides and a written brief:

![Drawing of the bolt-action rifle from four sides](images/making/g-rifle-sheet.jpg)

For leaves, bark and moss, Gemini delivered sheets of real-looking pieces, which were cut out and put on the models:

| Leaves | Bark, moss and stone |
|---|---|
| ![Sheet with leaves, ferns and grass](images/making/g-foliage-sheet.jpg) | ![Sheet with bark, moss, a log and a stone](images/making/g-bark-sheet.jpg) |

### The cabin

The menu is a log cabin, painted by a picture model from [this prompt](PROMPTS.md#4-pictures-of-the-menus).

> the original has the companys logo on the left side and panes to the right. should put a logo somewhere on the left
> like the original. is there a way to make the fireplace flames animated without degrading the beatiful art?

Whose logo? Claude took it for i2ichardt's own.

> i don't want to put my logo, i wanted to pay hommage to the original

So over the fireplace hangs a carved wooden sign, in tribute to Sunstorm Interactive, who made Deer Hunter II. The fire
moves. The painting under it wasn't touched.

![The fire moving in the main menu](images/making/menu-fire.gif)

### A voice in your ear

The guide who whispers tips has the same ElevenLabs voice as in the Deer Hunter 1 mod, and new words. With 101 sounds
from rifle shots to a far-off thunderstorm, that made 185 recordings for about 3,600 credits. Not one is from the original.

## 6. The judge

> the rifle needs held more like the mockup with the arm angles and such

Hands are hard, and whoever makes a thing is bad at judging it. Claude kept finding its own hands fine. As a trial, another
Claude model got the arms for 29 minutes. Its left hand was better and its right thumb was a lump, so for a while the
rifle was held by two artists. Then i2ichardt had the idea that shaped the rest of the project:

> It would need to be an independent judge or the quality/ closeness to the mockup, and ask the session for fixs.

The judge is a fresh Claude that knows nothing. It gets the target picture and two pictures from the game, not which one
is new or who made what, and gives points. One question made it much more useful:

> do you think having the judge provide marked up images as feedback along with text for provide a meaningful benefit?

"The left wrist bends too much" can be read in many ways. A circle on the wrist can't.

![The judge's marks on the right hand](images/making/08-judge-marks.jpg)

The rifle went from 46 points of 100 to 57 with written notes, and to 61 with marks ("your mockup" is Gemini's picture):

![The rifle before, in between and after, with the judge's points](images/making/07-judge-rounds.jpg)

But a better total can hide a worse part. In that last round the right hand on its own fell from 45 to 38, because it
looked like a mitten without fingers. So it was built again, with a thumb across the grip, a finger at the trigger and a cuff:

![The right hand after it was built anew](images/making/09-right-hand.jpg)

From then on the judge looked at everything, always without knowing which picture was new:

| Out of 10 | Before | After |
|---|---|---|
| Winter forest | 3 | 5.5 |
| Firs close up | 3.2 | 5 |
| Barn, cabin and tree stand | 3.5 | 6.1 |
| Rocks, logs, stumps, woodpile | 3.3 | 6.4 |

They aren't tens. A game that is drawn 60 times a second doesn't reach a painted picture, and it is more honest to write
that down.

![The winter forest before and after](images/making/10-winter-before-after.jpg)

![Barn, cabin and tree stand before and after](images/making/11-buildings.jpg)

## 7. "I can't tell much difference"

On Christmas evening Michigan's autumn was the weak spot: lumps for treetops, a carpet for a forest floor. Claude wrote
a prompt, i2ichardt gave it to Gemini together with this screenshot, and

![The screenshot of the game that went to Gemini](images/making/12-michigan-sent-to-gemini.jpg)

this came back:

![Gemini's first version, which looks a lot like the screenshot](images/making/g-michigan-first.jpg)

> I can't tell much difference from what you already made

A compliment, and useless as a target. The prompt was to blame. It had said "keep exactly the same viewpoint, the same
place and size of every large tree", and Gemini had obeyed. The second one began differently:

> Use this game screenshot **only as a rough guide** for the place and the camera height. [...] You may move, add and
> replace trees.

![Gemini's second version: a dense, deep forest](images/making/g-michigan.jpg)

> That's much better

One minute lay between those two messages. This is the most useful thing we learned about prompts: *a model that is told
to keep everything will.* Michigan was rebuilt towards the second picture that night, and Georgia after it.

![Michigan before and after, with the target](images/making/13-michigan-before-after.jpg)

![Georgia before and after](images/making/14-georgia-before-after.jpg)

Denser forests are slower to draw, so another round of work went into speed. The slowest spot that was measured went from 75
pictures a second to 120, with not a tree less.

## 8. Doors that open

> The barns and stuff you made look great, if would be neat if they were enterable.

The buildings had been scenery. That evening they got inside walls, stalls, hay, bunks, a stove, lamps and beams of
sunlight. You can rest at a window and shoot out of it, but not through the wall. Rain stays outside and sounds muffled.

![The red barn in Georgia](images/screens/georgia-barn.jpg)

Then, late on Christmas Day:

> I'm about to go to bed. What could you work on adding it improving overnight?

> Work on everything that needs done to bring the game to or past parity with the original. Maybe add some critter
> wildlife to the world. Squirrels climbing trees type of things that add life to the forest.

By morning there were squirrels that run up trees, and other small animals. And the list of what was still missing from
1998 was gone.

That list came from counting. The original has 2,280 functions of its own. About 180 were rebuilt to match exactly, some
1,520 were replaced on purpose, some 430 have no use on a modern PC, and about 150 were missing: weather, the hunter's
voice, droppings and scrapes, the zoom of the binoculars, cheat codes.

### Things found in a 28-year-old game

Taking it apart that closely turns up what its makers left behind:

- **A crow that never falls.** Shoot one in the original and it stays hanging in the air. Here it drops.
- **Bigfoot.** You never see him, but in Washington you may hear a howl or find a footprint that is far too large. That was in
  the original, and it stays.
- **A game inside the game.** The GPS holds the beginnings of a pocket-pet game that was never finished.
- **Deer that never got to be in love.** The original promises that bucks behave differently in the rut. A bug kept that
  from ever happening. Now it does.
- **31 cheat codes**, four of which do nothing.
- **A train nobody can find.** "There are no trains", i2ichardt was told after asking about a horn. True, the horn is just
  background sound, but in our version it blew every 34 seconds and not every 17 minutes. Two numbers had been read the wrong way round.

![Bigfoot's footprint in the snow](images/making/bigfoot.jpg)

## 9. Seven states

Pennsylvania and Washington got their own winter forests, and each a place to find: a stone shelter, a trapper's
cabin with a log bridge, an old mine.

![A stone shelter in Pennsylvania's snowy woods](images/screens/pennsylvania-shelter.jpg)

> Are there more forests we can do?

There were. Claude wrote the prompts, i2ichardt sent back pictures of a swamp, brush country and a rainforest, and by noon
all three could be walked through. Left is Gemini's picture, right is the game:

| The target | In the game |
|---|---|
| ![](images/making/g-louisiana.jpg) | ![Louisiana](images/screens/louisiana-water.jpg) |
| ![](images/making/g-texas-windmill.jpg) | ![Texas](images/screens/texas-windmill.jpg) |
| ![](images/making/g-oregon-camp.jpg) | ![Oregon](images/screens/oregon-trestle.jpg) |

- **Louisiana** has water that mirrors the cypresses. You can wade, and every step splashes. A shack on stilts has
  windows to shoot from.
- **Texas** has a windmill you can climb, with a rail to rest the rifle on.
- **Oregon** has a logging camp and a railroad trestle across the creek, in rain and fog.

> Just make sure it's in the correct location on the map

It is. All 21 areas are pinned at their real places.

![Choosing one of the areas on the map of the United States](images/screens/location.jpg)

## 10. The box

> Once all those are done package it for GitHub with screenshots and a guide explaining how we made the mod, prompts
> used to generate assets, etc documentary style.

Claude began to pack a game that needs nothing else, since the new version uses no file of the original. Two minutes later:

> It isn't it's own game, it is a mod you have to use the original game with like how we did with deer hunter 1. Have the
> release installer work the same way.

So that was taken back. The installer asks for your CD, a disc image or an installed copy, and without the original the
mod doesn't start. Before packing, a program compares each file in the download with the 2,710 files of the
original, piece by piece, to make sure that nothing of them slips in.

There was a last surprise. The mod had always been tested with Vulkan. Run with DirectX 12, the way a PC without
Vulkan would, it crashed at the first step into the forest. A part of Windows that translates graphics code got lost in an endless
loop over a single question that the grass asks: is there a stream here? It asked twice. Now it asks once, the pictures
are the same to the last dot, and the crash is gone.

## 11. The first complaint

Version 2.0 went public on December 26 at 2:04 PM. 23 minutes later i2ichardt had played it:

> tree texture is to repetitive. the walking in water sound sounds like a hammer hitting a table. The map is terrain all
> looks the same with no hills, gullies, etc.

All three were true, and no test had noticed. The tests knew that the bark was there, that the sound was played and that
nobody got stuck. They didn't know that it was dull.

The land was the worst of it. Louisiana rose only 11 feet from one end of the map to the other. Georgia and Michigan had
about half the hills of the original from 1998. Now there are ridges above the swamp, draws in Texas and steep
ravines in Oregon, and the older states are about as hilly as they were in 1998.

![The land and the bark before and after](images/making/18-land-and-bark.jpg)

> the game is still missing a splashscreen image, currently it is a white square

For that Claude wrote one more prompt, and 56 seconds later Gemini's picture was there: a buck at sunrise, and far
behind him, half hidden in the mist, a hunter. The game opens with it now.

![The picture at the start of the game](images/screens/splash.jpg)

And because a mod needs a secret:

> Can you make the tires on the truck deflate if you shoot them, and the
> glass in the headlights, taillights, and windows as a sort of easter egg

You can, and since the next request the mirrors too. The truck leans to the side of the flat tire, and it is whole
again at the next hunt.

![The truck after a bad day](images/screens/truck.jpg)

## What we would tell someone who tries this

1. **Rebuild first, repaint later.** Everything new stands on code that was compared with the original, picture by picture.
2. **Get a picture of the goal.** One mockup said more than pages of description.
3. **Don't let the maker be the judge.** Fresh eyes that don't know which is new, and marks on the picture.
4. **When a result is dull, look for the word that made it dull.** For us it was "exactly".
5. **Say what's wrong, plainly.** "was floating, animations were strecthing model" was all it took.
6. **Test like a stranger.** The worst crash was found by installing our own download.
7. **Then play it.** 23 minutes with the game found what hundreds of checks had not.

## What isn't perfect

- The mod has been run on one PC only, with an NVIDIA RTX 5060 and Windows 11. AMD and Intel graphics, laptops and
  Windows 10 are untested. So is a real CD in a real drive: the tests used images of the disc.
- Controller support was tested with simulated input, not with a controller in the hand.
- Without Vulkan, the first hunt takes most of a minute to load.
- The game stopped once at its first start, early on. It didn't happen again in 340 tries, and the cause is
  unknown. If it happens to you, the mod writes a crash report.

## Thanks

To Sunstorm Interactive, who made a hunting game in 1998 whose deer still fool people.

*This is an unofficial fan project. It isn't made, endorsed or supported by the makers or owners of Deer Hunter. The
pictures from the original game above are shown for comparison only.*
