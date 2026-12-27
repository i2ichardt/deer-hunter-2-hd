# The menus

`crates/dh2-menu` is the menus in Rust, not hooked into the game yet. This is how the original's
work, read from its code. Which controls a screen has, where they are and their pictures are in
the catalog (types 11 and 14). Numbers below are the controls' ids.

`dh2-menu window GAME [HUNTERS] [--sound]` shows them in a window, silent without `--sound`, and
writes changes only to the file `HUNTERS`. `dh2-menu play GAME STEPS OUT.png` does clicks and saves
a picture, `dh2-menu listen GAME STEPS OUT.wav` what is heard. Use those for tests.

Compared with about 90 pictures of the original after the same clicks: every screen, all weapons,
equipment and locations, the four dialogs, trophies of a buck, a doe, a fox and a crow, and the
tooltips. The only difference left is in the colours of a few pictures, by 24 of 255 at most.

Not done: dragging over a hunter's name while typing it marks letters in the original, which does
nothing else.

## Drawing

- 640x480 in 256 colours; magenta is see-through. A button has three pictures: normal, pushed,
  and with the mouse over it.
- Text comes from `letters master.bmp`: cells of 15x15, 8 in a row, from the space on. A letter
  is as wide as its cell without the empty columns on the right (0x46efc0), a space 5. The cell's last
  row belongs to the letter below it and isn't drawn. Lines
  are 15 apart and break at spaces and after a `-` (0x46eb00). A space that doesn't fit starts the
  next line and counts there, but isn't drawn.
- The mouse pointer points with its pixel 3, 4.
- The button that opened a dialog stays lit while it is open. Only the new hunter's dialog listens
  to the keyboard. A name has up to 16 letters.
- A tooltip (0x46ab10) shows after half a second, 2 under the control and with its right edge 4
  past the control's, in RGB 222, 186, 128, with a black edge, and the text 2 in from the corner.
- Moving onto a button plays sound 6, pressing it sound 3.

## Screens

| Screen | What it does |
|---|---|
| Main menu | The picture is 1280 wide. After 10 seconds (in the new version at once), or a click or key, it scrolls to the right 3 pixels at a time; another click goes to the end. 1000 Choose Hunter, 1001 help, 1003 credits, 1004 quit |
| Choose Hunter | 2000 new, 2001 delete, 2002 trophies, 2003 back, 2004 lodge, 2005 next, 2006 previous. New ones go first in the list; two can't have the same name |
| Trophy room | 3000 delete, 3001 back, 3002 print, 3003 next, 3004 previous; 17 is the animal's picture. Texts of 29 letters or more get two lines and move the rest down by 20 (0x44c7f0) |
| Hunting lodge | 4000 range, 4001 weapon, 4002 location, 4003 equipment, 4004 main menu, 4005 hunt, or Choose Location if there is no map yet |
| Choose Location | Every `.gmx` without `RANGE` in its name. Pins are 12x12 at `DH2-MapX` + 35, `DH2-MapY` + 121. 6000 done, 6001 next, 6002 previous, 6003 to 6005 season, 6006 to 6008 time of day |
| Weapon | Starts with the hunter's own. 7000 done, 7001 previous, 7002 next, 7012 take this one |
| Equipment | 5000 add, 5001 remove, 5002 done, 5003 previous, 5004 next. The slots are 5008 to 5013, and clicking one empties it. It remembers the last thing looked at, starting with the binoculars. The decoy (5) takes 5011 and 5012, the tree stand (9) 5010 and 5013; what was there moves to a free slot (0x40f550, 0x40f8a0) |

Names and descriptions are in the program's own string table: weapons from 11000 and equipment
from 10000, ten apart, with the name, the description and the tooltip.

The hunters are saved on leaving Choose Hunter, a location, weapon or equipment screen, and the
trophy room.

A sound that is still playing isn't started again, and voices stop when their screen is left.
A voice speaks when a screen opens, picked at random: main menu 92 to 95, location 84 or 85,
equipment 140 or 141, weapon 142 or 143, trophy room 156 or 157, deleting a hunter 86 or 87,
deleting a trophy 88 or 89.

## The new version

`assets/menus.json` has the same screens with our own pictures, in `assets/menus`. They have
`menu_scale` (in `pack.json`) pixels across and down for each one of the menus' 640 x 480. What it
has and the original doesn't:

- Controls 90 and 91 say where a name and a description go; without them they go where the
  original puts them.
- The text of a screen is the picture that shows beside it in a wide window: 107 more to each
  side than the screen itself.
- Button 1002 of the main menu opens `SettingsScreen-st--14-0`: texts from 800, values from 830, and
  from 810 two arrows for each row; 860 done, 861 play the original. Each arrow is an
  `Event::Setting`, and the game fills `Menu::settings`. `crates/dh2-hunt/src/settings.rs` keeps them
  in `Settings.txt` beside the hunters. The pause page of a hunt opens the same screen.
- Its second tab (864, and 863 back) is `ControlsScreen-co--14-0`: actions from 900, buttons from 930
  with the keys over them from 960, and 862 for the usual keys. A button is an `Event::ChangeKey`;
  the game then waits for a key and fills `Menu::keys`. The help page shows the same keys.
- `main-fire.png` moves the fire on the main menu. It has four parts side by side: the wall without
  flames, the painted flames, how the stones catch the light, and where flames may be.
  `overlay.wgsl` (`fire`) bends the painted flames upwards; the picture itself stays as it is.
- The sign over the fireplace is a tribute to Sunstorm Interactive, who made the original.

`tools/new-assets/menus.py` makes the pictures, `menus.json`, the letters and the mouse pointer. Its
source pictures (the lodge, the table, the wall, the meadow, gear, weapons and trophies) were made
for this with Google Gemini through ElevenLabs. They are not in the repository because of their
size. The map is from Natural Earth (public domain). The letters are Bitter, Roboto Slab and Alfa
Slab One, all free to share (SIL Open Font License and Apache License). `texts.json` was written
anew. Nothing is copied, enlarged or painted over from the original.
