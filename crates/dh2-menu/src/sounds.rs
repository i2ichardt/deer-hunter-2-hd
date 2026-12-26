//! Plays what the menus ask for.

use crate::assets::Any;
use crate::{CLICK, Event, HOVER};
use dh2_formats::{pack, saves::Settings};
use dh2_sound::{Sounds, speaker::Speaker};
use std::path::Path;
use std::sync::Arc;

/// The menus' sounds, ready to play into memory.
pub fn open(game: &Path) -> Any<Sounds> {
    let mut s = Sounds::new(Arc::new(pack::catalog(game)?), pack::sounds(game), false, 50);
    // These two come too late if they are only read when they are needed.
    s.load(HOVER)?;
    s.load(CLICK)?;
    Ok(s)
}

/// Opens the sound card, unless sound is switched off in the game's settings.
pub fn speaker(game: &Path) -> Any<Option<Speaker>> {
    let on = pack::is_new(game) || Settings::read(&std::fs::read(game.join("Dh2.cfg"))?)?.sound.on != 0;
    Ok(if on { Some(Speaker::open(open(game)?)?) } else { None })
}

/// Does what a sound event says. A sound that is still playing goes on (0x4690e0, 0x435610), and
/// a file that is missing is not heard, as in the game.
pub fn obey(s: &mut Sounds, e: &Event) {
    match e {
        Event::Sound(n) if s.load(*n).is_ok() => s.play(*n, false, false),
        Event::Silence(all) => all.iter().for_each(|n| s.unload(*n)),
        _ => (),
    }
}
