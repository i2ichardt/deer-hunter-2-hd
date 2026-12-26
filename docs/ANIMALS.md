# Animals and shooting

`crates/dh2-game` holds the original's game logic in Rust: the animals, the weapons, and what a
bullet runs into. It isn't connected to the game yet, which still runs its own code.

| File | What it does |
|---|---|
| `spawn.rs` | how many deer a map gets, where, how heavy, their antlers, their herds |
| `deer.rs`, `gait.rs` | a deer's state, and the order in which its movements follow each other |
| `world.rs` | what deer notice, decide and do in each step of the game; wounds and death |
| `calls.rs` | the calls, the antlers and the scents, how deer answer, and a trophy's score |
| `wild.rs` | foxes, crows, and Bigfoot |
| `shooting.rs` | the nine weapons and the flight of what they shoot |
| `wind.rs` | how hard the wind blows, where to, and how it changes |
| `trace.rs`, `pictures.rs`, `range.rs` | what a shot hits: ground, trunks, or an animal's picture |

Lengths are in eighths of a map unit, so a map is 8192 wide.

## What was compared with the running game

`testrun.py` records the deer out of the running game's memory (`deer MS FILE`), and
`cargo run -p dh2-game --example compare` checks a recording. Six were made in Mancelona
(`MI3.gmx`), all with the .44 Magnum.

- **Deer at the start**: from the same random seed, all 20 are the same in place, direction,
  weight, size, points, antlers and home.
- **Height of the ground**: the same to 13 decimals in five recordings. In the sixth it is up
  to 0.03 off. That hasn't been explained, but a deer was being moved by the test at the time.
- **Movements**: of 9,597 changes from one movement to another, all are ones the Rust version
  makes.
- **Turning**: 2,210 turns all fit a whole number of the Rust version's steps.
- **The side a deer is drawn from**: the same in 99.6 % of looks.
- **Wounds**: a hit that leaves a quarter of a deer's health makes it run at half speed and fall
  after 8.6 seconds, as here. This was compared by hand; `compare` doesn't check it.
- **Shots**: 24 recorded shots were repeated here 1,000 times each, because a shot strays at
  random. The 20 that missed always miss. The 4 that hit do so in 73, 97, 96 and 100 % of
  the tries.
- **Foxes and crows**: two more recordings, the second with some of them struck down through the
  game's memory. There are 6 foxes and 5 crows, as here. Started from the same place, they take
  the same way to within 0.05 (foxes) and 0.5 (crows). A crow's height is within 0.02 in half of
  the looks and within 1.2 in 95 %: it climbs by the steps of the game, which weren't recorded.

### The original's own functions, step by step

With `DH2_PROBE=FILE` the proxy notes what the original's functions were given and what they made
of it, with the state of the random numbers before and after. `cargo run -p dh2-game --example
probe FILE GAME_FOLDER MAP` repeats each call in Rust with the same random numbers. The hunts are
silent runs of `testrun.py`; its commands `probe start`, `score`, `calls` and `hits` make the
game's own thread call what seldom runs by itself.

Hunts were recorded on all 12 maps, with all nine weapons and in all three seasons. Everything
the example compared came out the same:

| What | How many |
|---|---|
| All animals at the start of a hunt, on each of the 12 maps | 12 |
| Whole steps of a buck, of a doe | 16,047 and 26,563 |
| Steps of a fox, a crow, Bigfoot | 237,556, 240,433 and 6,331 |
| Hits on a buck, on a doe | 507 and 1,080 |
| Shots: direction, and random numbers used | 95 |
| Steps of a bullet, pellet or arrow | 283 |
| Calls, antlers and scents | 63,000 |
| Trophy scores | 8,000 |

In those hunts the hunter fired, turned and called, but stood still. In ten more, on nine maps, the hunter
also walked, ran and crouched (`down` and `up` in `testrun.py` hold a key):

| What | How many |
|---|---|
| Whole steps of a buck, of a doe | 38,158 and 55,970 |
| Footsteps, and how much more each one is heard and seen | 882 walking, 21 running, 68 crouched |
| Deer with 960 lines drawn through each (`probe traces`): bucks, does | 1,220 and 2,599 |
| Height of these deer | 3,819 |

A line that only grazes the edge of a picture, by a hundredth of a unit, counts as the same: the
original's numbers are shorter. What isn't covered: the height of foxes, which the original sets
after the step that is compared. A deer that picks a new goal in the second between two notes can
seem to smell the wind differently; its steps are the same.

`probe` gives the hunt a doe licence and always brings Bigfoot to Washington. That changes the
herds there, so set `DH2_PROBE_LUCK=1` as well to compare the start of a hunt in Washington.

Tests cover the rest: long simulated hunts in every season and time of day, and shots with every
weapon using the game's own files (set `DH2_GAME` to the game's folder, otherwise those tests do
nothing).

## Kept from the original, though odd

`World::lively` puts the first two right, for the new version of the game.

- The search for the nearest buck or doe (`0x41b1e0`) never finds one. So bucks never follow
  does or fight in the rut, although the code for it is there.
- When a herd's leader dies, the choice of the next one is faulty (`Herd` in `deer.rs`
  says how).
- The time a deer stays alert is set in thousandths of a second where seconds were meant.
- A crow that is shot doesn't fall. The original mixes up and down there, and leaves the crow
  hanging in the air where it was; so does the Rust version.
- A deer that alarms others makes them run straight from the hunter, even those whose leader is
  fleeing. The original then corrects its own way instead of theirs, so they can head off the map.
- The ninth picture of a walking deer is shown for one step only: there is room for the times
  of eight.
- Of a shot's stray, only the parts along east-west and up-down are used, never north-south.
  So shots scatter less to the side when the hunter looks east or west.
- A shotgun's pellets all also stray by the same small amount along the way the hunter looks.
- A deer raising its head shows only the first picture of that movement.
- The wind is in meters a second, at most 13.4 (30 miles an hour). It changes every second, and
  every hundred seconds or so it is given a new goal. It carries the hunter's scent to the deer.
- Wind moves a bullet or arrow by next to nothing (thousandths of a unit), and gravity starts
  upwards.
- Animals move for a tenth of a second at the most in one step, however long the step was.
- A wounded deer's pictures were meant to change more slowly, but don't.
- Bigfoot can't be seen or shot. In states starting with W there is a 3 % chance of him. He
  howls, and leaves a footprint now and then.
- In the late season only one rutting deer in ten answers the doe call, probably meant to be
  nine in ten.
- A deer is a flat picture facing the player, and stands with its feet a little below the ground.
  Some pictures, such as all the dying ones, count as heart and lungs everywhere.

## Guesses

- How a bullet is found to have hit the ground is my own method.
- Moving a weapon alarms deer half as much in one case. I took that to be lowering it.
