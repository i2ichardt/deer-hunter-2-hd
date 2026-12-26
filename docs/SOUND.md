# Sound

`crates/dh2-sound` follows SSound (0x4475d0 to 0x4490e0). It mixes into memory, and
only `speaker.rs` opens a sound card; the menus use it with `--sound`. `dh2-sound one` and `dh2-sound woods` write WAV files to listen to.

- The game has 195 sounds with fixed numbers (`events.rs`). Two can't be heard: the file of
  `ASAnimal3` isn't in the installed game, and `ASDistantPlane` isn't in the catalog. There is no music.
- There is one of each sound. Playing it again while it plays does nothing, unless restarted.
- The woods: a map names up to ten sounds (`DH2-MapSound00`...) and one that always plays
  (`DH2-MapSoundLoop`). Each time a sound's pause is over, it plays with its own chance.
  In the catalog the pause comes before the chance (0x4481d0). The train's far horn, for example,
  has 42% every 432 seconds; no map has a railway.
- Animals: with 3D sound on, DirectSound makes them half as loud at twice the distance and they
  stop past `far`. With it off, they get quieter in a straight line down to -10 dB.

What is not certain: how DirectSound itself spread sounds left and right (here the far ear is up
to 10 dB quieter), none of it has been compared with what the original plays. The menus have been heard
on real speakers. Tests stay silent: they use a stand-in for `winmm.dll` or `render`.

## The new version

`assets/sounds.json` and `assets/sounds` have 193 sounds of our own under the original's names.
`tools/new-assets/sound-list.json` says what each was made from: descriptions for the sounds and
the spoken lines, all newly written, made with ElevenLabs. The clicks of the menus are computed.
`tools/new-assets/sounds.py` cuts them and makes them about as loud as the original's in their
place; that is all it takes from the original. `ASAnimal3` stays silent, as in the original.

The small animals have ten sounds more, from number 197 (`CRITTERS`), which the original doesn't know.
`tools/new-assets/critter_sounds.py` computes them from tones and noise.

Inside a building of the new version, the woods, the rain and the animals sound quieter and duller
(`Sounds::shut`). What the hunter does stays as it is.
