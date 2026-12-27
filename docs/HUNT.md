# The playable hunt

`crates/dh2-hunt` joins the rebuilt pieces into one game: the original's menus (`dh2-menu`), its maps
with modern graphics (`dh2-preview`), its deer and shooting (`dh2-game`) and its sounds (`dh2-sound`).

    cargo build --release -p dh2-hunt --target x86_64-pc-windows-msvc

It contains nothing of the original. It reads the player's own installed copy of Deer Hunter II, and
never writes there. Started without arguments it looks for that folder beside itself, where it was the
last time and in the usual places, and otherwise asks. The deer's model comes from the folder `deer`
beside the program, or `DH2_DEER` (see `tools/deer-model`). Hunters and trophies are kept in
`Hunter.cfg` beside the program, copied from the original's the first time.

## What deer leave behind

- Droppings lie 1.5 feet behind a deer that forages, at its first meal and then every 3 to 10
  minutes. Every 1 to 10 minutes they shrink by a tenth or two, until they are gone. There are at most 5 to
  15 for each deer (0x41d940, 0x41fc50).
- A scrape is where a deer pawed the ground (0x41dc70). Ours stay for the hunt, the last 60 of them.
- `Hunt::left` has both. The original only shows them; here a line also says how old they are when
  the hunter first looks at them from within 30 feet, and the large map keeps them.
- The binoculars enlarge 3 to 11 times in steps of 2, as in the original (0x40d460), and keep
  their setting during the hunt.

Blood lies on the ground where a deer that was hit bled (0x41db00), so that it can be followed. It is
gone after seven minutes, as on the map. Its shape is made in `wild.rs`, without files.

## Controls

W A S D and the mouse. Shift runs, or holds the breath while aiming. C or Ctrl crouches, Space jumps (only in the new version; deer hear the landing). The right
button aims, the left one shoots, the wheel zooms the scope or the binoculars (as do = and -), R reloads. B: binoculars, 1 to 6: accessories, M: map, E: tag
a deer that is down, F11: full screen, F12: save a picture, Q: say what is in view, Esc: pause and end.

In the new version all but the mouse's movement, F11 and Esc can be changed under Settings,
Controls. `keys.rs` has the list; `Settings.txt` keeps it. A key that is taken is exchanged, so
that nothing is left without one. The arrow keys walk too unless they are given something else.
Messages write a key as `{tag}`, which `Keys::fill` replaces. The original version has no such page:
it uses the same keys, and F1 shows the list.

Game controllers work in both versions (`pads.rs` reads them, `Game::pad` and `Game::use_sticks` say
what they do). The left stick walks, faster the further it is pushed, and the right one looks. LS runs
until the stick is let go, or holds the breath while aiming. LT aims, RT shoots, X reloads, A jumps, B
crouches, Y: binoculars, RS: say what is in view, LB tags, View: map, Start: pause, RB and the arrows left and right:
accessories 2 to 4, the arrows up and down zoom. In the menus and on the map the left stick moves the
pointer, the arrows go from button to button, A clicks and B goes back. The names on the screen follow
what was used last, with a PlayStation controller's own names. The Controls page then changes the
buttons (`controller NAME = X` in `Settings.txt`); the sticks and Start stay. Tried with made-up input
only (`--controller`), not yet with a real controller.

## How it is made

- `main.rs`: the window. It only passes on input and shows what `game.rs` draws.
- `game.rs`: menus, loading, the hunt and its result, and all that is drawn over the scene.
- `hunt.rs`: walking, aiming, flying shots, tagging. `weapon.rs`: how a weapon is raised, fired, loaded.
- `kit.rs`: what one packs, used with 1 to 6. Strengths, seasons and overuse are the original's
  (`calls.rs` in `dh2-game`); a new hunter starts with binoculars and the grunt call.
- `range.rs`: the target range. The original's targets stand at 25 to 200 yards instead of close to
  the shack, without trees between, and shots are scored in words and points. One starts in the
  shelter behind a bench. In the original version one stays inside its shack (0x44a7f0), and Q lays
  the weapon on the window sill, which stops its wander as "Stabilize Weapon" does (0x432910).
- `rest.rs`: what a weapon can be rested on: the sandbags on the benches of the range, and the sills and
  rails named by `rests` in `assets/world.json` (x, y, z, turn, half the length, in the model). One who
  stands there and aims lays the weapon on the bags: the sight moves a tenth as much and the shot kicks
  less. Walking, crouching or lowering it lifts it off. `fore` in `weapons/moves.json` is where each
  weapon lies on them; the bows have none. Another place needs only a line in `PLACES`.
- Places to find, in the new version only: a fire tower to climb (Longleaf Tract), an abandoned farmhouse
  (Cane Hollow), the ruin of a log cabin (Whitepine Lake Trail), a stone shelter (Hemlock Run), a trapper's cabin
  across a log bridge (Cedar Fork), the entrance of an old mine (Old Growth Pass) and a fishing shack on stilts over the water (Cypress
  Bend). The ranch stands on Windmill Pasture in Texas, and the logging camp on Camp Creek in Oregon. `tools/new-assets/places_blender.py`
  builds them and `SPOTS`, `cabin()` and `mine()` in `maps.py` say where they stand. `decks` in `world.json` are stairs and
  platforms to walk on; one can't walk or jump off their sides. What rises more than 2 feet in a foot is climbed like a ladder. Animals notice a hunter up there less.
- `solid.rs`: what one can't walk through: the outlines of the buildings' and other objects' triangles
  between the shins and the head, so that doorways and open sides are open.
  What nobody can get into, as the truck, has a rounded outline that one slides along.
- `overlay.rs`: pictures, text and scopes over the scene. `art.rs`: the original's pictures of weapons.
- `ears.rs`: sounds. `folder.rs`: finds the original game.

## What differs from the original on purpose

- The original moves the aim by chance and doesn't show it. Here the sight itself sways, less when
  crouched or with held breath, and the shot goes exactly where the sight is.
- A shot hits the deer's visible shape, not the picture of the original's deer.
- Scopes fill the screen and can be turned up to three times as far. Distant haze is thinner.
- The GPS shows the place, the heading, the way to the truck and to the nearest mark. G marks the place
  one is at, and a click on the big map marks any other. The map shows where the hunter went, too.
- Running tires, and one hears it below 70 of 100 (0x443700): after about 15 seconds. As in the original
  it slows nobody down.
- The button that printed the trophy room saves it as a picture beside the hunters instead.
- Weapons need no sighting in on the range, unless "New weapons" in the settings says so. Then each
  weapon but the longbow is off by 4 to 9 inches at 100 yards, for each hunter anew (`hunt::unsighted`). On
  the range the arrow keys, the number pad or the arrows of a controller move the shots an inch at a
  time, and Home starts over. `Hunter.cfg` keeps it in its own two lists.
- The GPS also tells the time of the day and the height, all on one page. While it is on, the wheel sets how
  far the round map of the new version reaches.
- A deer that is down is named, with its weight, before one tags it.
- The original version opens with its picture and sound for two seconds (0x403b40), the new one fades in.
- Deer don't walk through trunks, boulders, fences or logs (`Trunks` in `dh2-preview/src/deer.rs`). One that is wedged between
  them may do it after half a second.
- The page "How to Play" is new, since the controls are.
- In the new version the rut works (`rut.rs` in `dh2-game`): bucks look for does and follow them, a smaller buck
  gives way, and two of the same size paw and snort at each other until one runs. The original has
  the code, but a fault keeps it from ever happening. The original version keeps its faults.

## Foxes, crows and Bigfoot

Both versions show the same new models, from `assets/animals` (made by `tools/new-assets/animals.py`).
They live by the original's rules. A shot kills them but doesn't count. They can be tagged like a deer and hang in the trophy room, with a score of 0
(0x42e430). Unlike in the original, a crow
that is shot falls to the ground. Bigfoot is never seen, as in the original: he howls and leaves
footprints, and only sometimes, in Washington. `--wildlife FOLDER` tries a fox and a crow. Crows
fly up to 500 feet high, as in the original.

## Deer and water

In the swamps of the new version deer wade up to 2.2 feet deep (`WADES` in `trace.rs`) and follow the shore of deeper water until they
find a way around it (`around_water`). Foxes hardly wade. Nobody starts out in deep water (`ashore`).

The hunter wades up to 2.5 feet deep (`DEEP` in `hunt.rs`), slower and louder the deeper it is, and is told where it is too
deep. Steps splash, and so do shots that strike the water.

## Small animals

Only in the new version, and only to bring life to the woods (`critters.rs` in `dh2-preview`): squirrels,
chipmunks, rabbits, cardinals and jays. Nobody can shoot them, and the deer mind neither
them nor their sounds. The rules of the original know nothing of them.

- Each state has its own (`folk`): gray and fox squirrels, cottontails, cardinals and blue jays in Georgia and
  Michigan, there with chipmunks; no fox squirrels and no chipmunks in the snow of Pennsylvania; Douglas
  squirrels, white hares and Steller's jays in Washington; Louisiana has those of Georgia; in Texas there are mostly cottontails and cardinals; Oregon has squirrels and jays. All of them stay out of the water.
- About a dozen live around the hunter (`MANY`). New ones come out of sight or fly in, and those left
  behind are forgotten.
- Squirrels climb the first trunk of a tree, read from its wood (`stem`). They pick trees whose branches
  begin above 8 feet (`bare`), and keep to the side away from the hunter when they flee.
- They flee from a hunter who comes near, later from one who is slow or crouched, and from shots.
- They are heard from where they are (`Cry`): squirrels scold whoever chased them up a tree, chipmunks chip and
  jays scream when they flee, birds call now and then, and claws, wings and dry leaves are quiet noises.
  Each sound pauses after it was heard (`PAUSE`), so that there are about three calls a minute.
- `--maps FOLDER` lets them live for four minutes on every map. `dh2-preview --critters SECONDS,WHAT`
  looks at one of them, with `--walk COUNT,0,0,0.033` for a film.

A bullet that strikes a tree is heard, 0.3 dB quieter for each foot of distance (0x445400).

In the new version shots leave holes (`dh2-preview/src/holes.rs`). The struck part of the model is cut
out around the place, laid a little above it and drawn again with the hole in it, so that light, snow
and wind stay the same. What it is made of comes from its fine picture or its name: bare metal,
splinters, bark that broke off, chipped stone, cracked glass, cloth or rubber. Every pellet leaves its
own. Arrows stay in wood, targets and the ground, but not in metal, glass or stone. There are up to 200,
then the oldest go. In the preview `--strike COUNT,DEGREES,SIZE` shoots at what is ahead.

The hunter's own truck can be shot up (`dh2-preview/src/truck.rs`), which the original doesn't have. A tire
that is struck beside its rim loses its air within about four seconds, with a hiss, and the truck leans
that way. The shader flattens the tire on the ground and lowers the body, and shots and holes follow it
(`truck::drop`). Side windows, headlights, blinkers and taillights break at the first shot, the windshield
at the second. What breaks is found by which faces hang together with the one that was struck; jagged
pieces stay along its edge, and the rest flies off and lies on the ground. Shots then go through. The
glass of a side mirror breaks the same way; a shot at its housing, or a second one, knocks the whole
mirror off its arm (`Hole::fallen`), and it lies on the ground with its glass up. The truck is whole
again at the next hunt.

Surfaces close behind each other need exact depths. The world's own numbers are too large for that in
32 bits, so objects are drawn from their places as seen from the eye (`view_near`).

## Weather

`dh2-game/src/weather.rs` has the original's rules (0x44e300 to 0x451940). Eight of the twelve maps
allow rain or snow with `DH2-MapAllowRain` and `DH2-MapAllowSnow` in their properties. It comes and
goes in five steps, with lightning and thunder in heavy rain. In the new version one hunt in three on
those maps begins with weather already going on, which the original never did: otherwise few people
would see any. Rain makes the ground wet, with puddles, and falling snow fills footprints. The snowy
maps of the new version always have a few flakes in the air.

## The hunter's voice

`voice.rs` decides what the hunter says (0x443ed0 to 0x4444c0, 0x41de30, 0x44b360): what is in view when
Q is pressed, up to 300 feet away or 750 with binoculars, and something about weather, hits, misses,
targets and long waits. One line at a time. The new version uses our own recordings, the original
version its own. What is in view is written on the screen, too. Leaves and grass don't hide an animal
from the hunter, only the ground and trunks do.

## Cheat codes

Enter opens a line during a hunt (unless Enter is bound to something else), and Enter again sends it.
The hunt waits meanwhile. A voice answers, as in the original (0x424a90, 0x430000), and trophies and
hits of that hunt don't count: the trophy says "Cheated!". All 31 words of the original are there. Those
with a star last until they are typed again. The original has no line and reads
letters whenever they are typed; here they are keys for walking. `cheats.rs` has the words, `--cheats OUT` tries them.

| Code | What it does |
| --- | --- |
| `DH2SNOW` | It snows for a while, from now. |
| `DH2RAIN` | It rains for a while, from now. |
| `DH2LIGHT` | Lightning strikes. Needs rain. |
| `DH2THUNDER` | Thunder. Needs rain. |
| `DH2WEATHERSTOP` | The weather clears. |
| `DH2BLIZZARD` | \* Rain or snow comes and goes every minute. |
| `DH2SWIG` | \* Your aim doesn't sway. |
| `DH2SIGHTIN` | In the original it sets the sights right. Here they always are, so nothing happens. |
| `DH2SHOWSIGHTS` | \* Shows how far your aim is off. |
| `DH2FLASH` | \* You are ten times as fast. |
| `DH2SUPAFLASH` | \* You are fifty times as fast. |
| `DH2SHOEDEAL` | \* Running doesn't tire you. |
| `DH2WRIGHT` | \* You fly where you look. |
| `DH2SIDEWIND` | In the original you can walk through deer. Here you always can, so nothing happens. |
| `DH2FREESPACE` | \* Trees and walls let you through. |
| `DH2CADDYSHACK` | \* You can leave the area. |
| `DH2CIRCLE` | \* You stay beside the nearest deer and circle it by looking around. |
| `DH2SHOOT` | Puts you beside the nearest deer. |
| `DH2TRACKER` | \* All deer are on the maps. |
| `DH2SUPATRACKER` | \* All tracks, droppings and scrapes are on the maps. |
| `DH2GPSGAMEVDEER` | In the original one more page of the GPS, for a pet deer. It was never finished, so nothing happens here. |
| `DH2HONEY` | \* Every call and scent draws deer. |
| `DH2DOOLITTLE` | \* Deer aren't afraid of you. |
| `DH2BADDREAM` | \* Shots crawl. |
| `DH2MAGICBULLET` | \* Shots fly straight, without drop, wind or spread. |
| `DH2BANDOLIER` | \* Shots don't use up rounds. |
| `DH2DEADEYE` | \* The view flies along with your shot. |
| `DH2BULLETCAM` | The same. The original knows the word but has no use for it. |
| `DH2VECTORS` | Nothing. The original has no use for it either. |
| `DH2DEERZILLA` | \* Deer are four times as large. |
| `DH2FRIDAY13` | \* Deer bleed much more. |

## Not there yet

The two bows and the crossbow score as archery, as in the original (their weapon data has a 0 at `+0x40`,
set at 0x40d959, 0x40dcf9 and 0x415c19). Rain and snow don't change what deer notice there either (0x419c60).

`DH2GPSGAMEVDEER` is left out on purpose. In the original it adds a page to the GPS with nine words
(STATUS, WEIGHT, HAPPY, HUNGRY and so on) for a pocket pet (0x427590). The pet gets hungry and tired
every three seconds (0x449bd0), but the function that should draw it is empty (0x403060), no number is
ever shown, and nothing lets the player feed it.

## Testing

    dh2-hunt GAME --test FOLDER

plays by itself, without a window or sound: it clicks through the menus, walks, takes a buck, tags it,
checks the saved trophy, and fires and reloads every weapon. It saves pictures of each step in FOLDER and stops with
`FAIL` at the first thing that is wrong. `--maps` instead of `--test` hunts for a moment on each map. `--weather` goes through a storm and a snowfall. `DH2_WEATHER=rain`
or `snow` gives any of the other tests such weather, and `DH2_SEED` other chances. `--hunts` walks each map for `DH2_SECONDS`, from sign to sign, and tells what
went wrong: being stuck, deer in trees or walls, that slide or walk on the spot, slow pictures (`DH2_AREA` picks one map). `--controller` goes from the main menu to a hunt and back with a controller alone. `--pages` shows every
page as a new player sees it, and closes the program in a hunt. `--quiet` opens a window without sound that doesn't take the
keyboard, for tests that send it messages.

## For players

`tools/package.ps1` builds `dist\DeerHunterIIHD.zip` with the installer, and checks it (`tools/package/check.py`,
with `DH2_ORIGINAL` naming the original's folder). It is a 64-bit program, unlike what a plain
`cargo build` makes here: as a 32-bit one it can't draw with DirectX 12, which it does where Vulkan
is missing. `WGPU_BACKEND=dx12` tries that, and
should be tried after every change of a shader: Windows' own shader compiler can overflow its stack over code that
Vulkan takes easily. The first hunt then takes most of a minute to start, because that compiler is slow.

`folder.rs` looks for the original in the usual folders and on a CD. A CD has the maps in `Maps`, so
that its files are copied to `Original game` beside the program, laid out as an installed copy.

## Graphics quality

`Quality` in `crates/dh2-preview/src/render.rs` is Low, Medium or High; `Level` there says what each
means: the size the scene is drawn at, shadows, grass, how far plants have depth. The first hunt after
the start draws a few pictures at High and goes down until one takes less than 14 ms.
`Game::set_quality(Some(q))` picks a level instead, also during a hunt, and `None` goes back to that.
`Game::quality()` is the one in use. The settings page saves the choice.

Measured on 2026-12-25 with a GeForce RTX 5060 at 1920 x 1080 and nothing else using it: Low 2 to 3 ms
a picture, Medium 4 to 5, High 7 to 8. Weaker PCs haven't been tried. Times are only worth reading when
`nvidia-smi pmon -c 1` shows no other program at work. `WGPU_BACKEND=dx12` tries DirectX 12 instead of
Vulkan, and `dh2-preview GAME MAP --shot OUT.png --quality low` measures one map.

## The display of the new version

`hud.rs` draws it when the assets have a folder `hud` (pictures of the weapons and of what is in
the pack, made by `tools/new-assets/menus.py`). The original version keeps its plain texts. All
sizes are for a screen 1080 high and grow with it; the shapes are drawn by `overlay.wgsl`, so
that they are sharp at any size.

- The round map has north at the top and shows 600 feet to each side: what is in view, fresh
  tracks, blood, the decoy and the dripper, the truck (blue) and deer that are down (gold). The
  last two stay at the edge when they are farther away. The large map (M) is the same picture.
- The compass shows the heading and, once `World::wind` blows, its speed and an arrow for where it
  blows to, with up being straight ahead.
- A slot has a gold edge while its thing is in use. The second slot of the decoy and the stand is
  paler. There is no reserve of ammunition in the game, so the second number is what the weapon holds.

`Settings.txt` beside the hunters keeps what is chosen on the settings page (`settings.rs`),
graphics quality included. `DH2_PICTURES=3440x1440` makes `--test` save its pictures in that size.

## The weapon in the hand

With the new assets the nine weapons are models that are drawn in the scene and lit like it; the
original version keeps its own pictures. `tools/new-assets/make.py weapons` makes `assets/weapons`
in Blender: a `.bin` for each weapon, `cloth.png` (camouflage) and `moves.json` (movements).
`weapons_side.py` pictures them from the side.

- `dh2-preview/src/held.rs` reads them and `render.rs` draws them, with shadows of their own.
- `dh2-hunt/src/held.rs` moves the weapon with the hunter's steps, breath and turning.
- Times in `moves.json` are picture numbers of the original's sequences, so that `weapon.rs` keeps
  its timing and sounds.
- `weapons_hands.py` makes the gloves and sleeves from its own numbers: one open hand that bends its
  fingers until they touch the weapon.
- `rest` and `rest_fov` are how a weapon is held while walking, `aim` how it is at the eye, and `carry` the
  low place where it is cocked and loaded.
- `rounds` in a loading movement: which of its pictures are gone through once for each round that is missing.
  The count goes up and the sound plays with each. The original version fills the weapon at once.
- `scope`: height, place and size of the eyepiece. One sees through it, enlarged, while the weapon comes up,
  until the scope fills the screen.
- `--speed` measures each quality with and without a weapon (`DH2_SPEED=WxH`, `DH2_AREA`); `DH2_CARD=software`
  draws without a graphics card.
- `--range FOLDER` walks through the shelter of the range and rests every weapon on the sandbags.
- `--rooms FOLDER` walks through a barn and a cabin in the rain, and shoots out of a window and at a wall.
- `--places FOLDER` climbs the tower, walks through the farmhouse and the ruin, and rests the weapon there.
- `--holes FOLDER` shoots at the truck with its tires, windows and lamps, a tree, the barn and a boulder, and sticks an arrow into a trunk.
- `--weapons FOLDER` pictures every moment of every weapon. `DH2_WEAPON` (0 to 8) picks one.

## Damaged and missing files

Whatever is wrong with a file, the game says so in a sentence (`pack::file` and `pack::bytes` make
it, with the file's name and folder) and goes on if it can. The whole path and the exact reason go
into `Problems.txt` beside the program.

- A map that can't be read is left out of the list.
- Without the deer's files there are no deer, and the main menu says why.
- If the original's files are too damaged to start with, the new version starts instead.
- The hunters are written into a new file, which then takes the place of the old one; the old one
  stays as `Hunter.cfg.old`. A damaged `Hunter.cfg` is kept as `Hunter.cfg.damaged`, and the one
  before it is used (`keep.rs`).
- A mistake in the program itself ends it with a message, and `Crash report.txt` says where.

To try it, on copies only:

    OUT/May be damaged.txt      an empty file, without which nothing is damaged
    OUT/game                    a copy of the assets, or of the original game
    OUT/Hunter first.cfg        optional: saved hunters to start each try with
    dh2-hunt OUT/game --damage OUT

It removes, empties, cuts and changes files one at a time, goes through all menus, a hunt and the
range after each, and prints `ok`, `STOP` (refused in words) or `CRASH`. The start of `damage.rs`
tells how to choose files and faster ways.
