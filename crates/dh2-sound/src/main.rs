//! dh2-sound: tries the game's sounds without a sound card.

use dh2_formats::{map, pack};
use dh2_sound::{Listener, RATE, Sounds, events, wav};
use std::path::Path;
use std::sync::Arc;

type Any<T> = Result<T, Box<dyn std::error::Error>>;

const HELP: &str = "\
dh2-sound check GAME                      loads every sound
dh2-sound one GAME NAME OUT.wav           mixes one sound, e.g. DSMoo, to a file
dh2-sound woods GAME MI1 SECONDS OUT.wav  writes what a map sounds like with no animals about";

fn open(game: &Path) -> Any<Sounds> {
    Ok(Sounds::new(Arc::new(pack::catalog(game)?), pack::sounds(game), true, 50))
}

fn main() -> Any<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["check", game] => {
            let mut s = open(Path::new(game))?;
            let mut bad = 0;
            for e in events::all() {
                if let Err(what) = s.load(e) {
                    println!("{e}: {what}");
                    bad += 1;
                }
            }
            println!("{} sounds, {bad} can't be loaded", events::all().count());
        }
        ["one", game, name, out] => {
            let e = events::find(name).ok_or("there is no such sound")?;
            let mut s = open(Path::new(game))?;
            s.load(e)?;
            s.play(e, false, true);
            let mut all = Vec::new();
            while s.playing(e) {
                all.extend(s.render(RATE as usize / 10));
            }
            std::fs::write(out, wav::write_stereo(RATE, &all))?;
        }
        ["woods", game, name, seconds, out] => {
            let game = Path::new(game);
            let mut s = open(game)?;
            s.enter_map(&map::read(&std::fs::read(game.join(format!("{name}.gmx")))?)?, 0);
            let mut seed = 1u32;
            let mut roll = || {
                seed = seed.wrapping_mul(214013).wrapping_add(2531011);
                seed >> 16 & 0x7fff
            };
            let mut all = Vec::new();
            for tick in 1..=seconds.parse::<u32>()? * 20 {
                s.update(tick * 50, Listener::default(), &mut roll);
                all.extend(s.render(RATE as usize / 20));
            }
            std::fs::write(out, wav::write_stereo(RATE, &all))?;
        }
        _ => println!("{HELP}"),
    }
    Ok(())
}
