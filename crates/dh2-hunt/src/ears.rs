//! What the hunter hears.

use crate::hunt::{FOOT, Noise};
use dh2_formats::map::Map;
use dh2_formats::{pack, saves::Settings};
use dh2_preview::render::Camera;
use dh2_preview::scene::Any;
use dh2_sound::speaker::Speaker;
use dh2_sound::{Listener, Sounds, events};
use std::path::Path;
use std::sync::Arc;

pub enum Ears {
    Nothing,
    /// Mixed, but only for who asks: tests make no sound.
    Memory(Box<Sounds>),
    Card(Speaker),
}

/// The game's sounds. Animals are heard from where they are, whatever the old settings say.
pub fn sounds(game: &Path) -> Any<Sounds> {
    let mut s = Sounds::new(Arc::new(pack::catalog(game)?), pack::sounds(game), true, 50);
    // They come too late if they are only read when they are needed.
    for n in [dh2_menu::HOVER, dh2_menu::CLICK] {
        if let Err(e) = s.load(n) {
            eprintln!("Not heard: {e}");
        }
    }
    Ok(s)
}

/// Opens the sound card, unless sound is off in the game's settings. The game can be played
/// without sound, so nothing here is an error.
pub fn card(game: &Path) -> Ears {
    let off = std::fs::read(game.join("Dh2.cfg")).ok().and_then(|d| Settings::read(&d).ok()).is_some_and(|s| s.sound.on == 0);
    if off {
        return Ears::Nothing;
    }
    match sounds(game).and_then(|s| Ok(Speaker::open(s)?)) {
        Ok(s) => Ears::Card(s),
        Err(e) => {
            eprintln!("No sound: {e}");
            Ears::Nothing
        }
    }
}

impl Ears {
    fn with(&mut self, f: impl FnOnce(&mut Sounds)) {
        match self {
            Ears::Nothing => (),
            Ears::Memory(s) => f(s),
            Ears::Card(s) => f(&mut s.sounds()),
        }
    }

    /// What all sounds are multiplied with.
    pub fn set_gain(&mut self, gain: f32) {
        self.with(|s| s.gain = gain);
    }

    /// Plays a file that isn't one of the game's named sounds.
    pub fn once(&mut self, file: &Path) {
        self.with(|s| {
            if let Err(e) = s.once(file) {
                eprintln!("Not heard: {e}");
            }
        });
    }

    /// How far inside a building the hunter is, from 0 to 1.
    pub fn indoors(&mut self, much: f32) {
        self.with(|s| s.shut = much);
    }

    /// The woods of a map begin to sound.
    pub fn enter(&mut self, map: &Map, now: u32) {
        self.with(|s| s.enter_map(map, now));
    }

    /// Everything is quiet: the hunt is over or stands still.
    pub fn hush(&mut self) {
        self.with(|s| events::all().for_each(|e| s.stop(e)));
    }

    /// The woods go on after a pause.
    pub fn resume(&mut self, woods: Option<u32>) {
        self.with(|s| woods.into_iter().for_each(|e| s.play(e, true, false)));
    }

    /// The rain sounds different than before, or stops.
    pub fn rain(&mut self, was: Option<u32>, now: Option<(u32, i32)>) {
        if was.is_none() && now.is_none() {
            return;
        }
        self.with(|s| {
            if let Some(old) = was.filter(|w| now.is_none_or(|n| n.0 != *w)) {
                s.stop(old);
            }
            if let Some((sound, volume)) = now {
                if was != Some(sound) && s.load(sound).is_ok() {
                    s.play(sound, true, true);
                }
                s.set_volume(sound, volume);
            }
        });
    }

    /// How long a sound is that has been heard.
    pub fn seconds(&mut self, sound: u32) -> Option<f32> {
        let mut seconds = None;
        self.with(|s| seconds = s.seconds(sound));
        seconds
    }

    pub fn hear(&mut self, all: &[Noise], silenced: &[u32], restart: bool) {
        self.with(|s| {
            silenced.iter().for_each(|n| s.unload(*n));
            for (i, n) in all.iter().enumerate() {
                // A missing file is not heard, as in the game.
                if s.load(n.sound).is_err() {
                    continue;
                }
                match n.at {
                    Some(p) => s.attach(n.sound, i as u32, [p.x, p.z, p.y].map(|v| v / FOOT)),
                    None => {
                        s.set_volume(n.sound, n.volume);
                        s.play(n.sound, false, restart);
                    }
                }
            }
        });
    }

    pub fn step(&mut self, cam: &Camera, now: u32, mut roll: impl FnMut() -> u32) {
        let at = [cam.eye.x, cam.eye.z, cam.eye.y].map(|v| v / FOOT);
        let right = [cam.yaw.sin(), 0.0, -cam.yaw.cos()];
        self.with(|s| s.update(now, Listener { at, right }, &mut roll));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Opens the real sound card, but plays only silence.
    #[test]
    #[ignore = "needs a sound card and DH2_GAME"]
    fn the_sound_card_opens() {
        let game = std::env::var_os("DH2_GAME").expect("DH2_GAME");
        let ears = card(Path::new(&game));
        std::thread::sleep(std::time::Duration::from_millis(400));
        assert!(matches!(ears, Ears::Card(_)));
    }
}
