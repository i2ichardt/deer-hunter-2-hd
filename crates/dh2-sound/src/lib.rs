//! The sound of Deer Hunter II, after SSound (0x4475d0 to 0x4490e0).
//!
//! [`Sounds`] is told what happens and what time it is, and fills memory with the result. Only
//! [`speaker`] plays that.

pub mod events;
pub mod mixer;
pub mod speaker;
pub mod wav;

use dh2_formats::catalog::{Catalog, Resource, Sound};
use dh2_formats::pack;
use mixer::{SILENT, Voice};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

type Any<T> = Result<T, Box<dyn std::error::Error>>;

/// Where the game mixes when it is set to good quality.
pub const RATE: u32 = 22050;
/// Past this nothing in the world is heard, whatever the catalog says, when sounds aren't placed.
const FAR: f32 = 10000.0;

struct Loaded {
    info: Sound,
    clip: Arc<wav::Clip>,
    voice: Voice,
}

/// A sound that comes from something in the world.
struct Attached {
    event: u32,
    /// Who makes it.
    owner: u32,
    at: [f32; 3],
    voice: Voice,
}

struct Ambient {
    event: u32,
    chance: u32,
    every_ms: u32,
    last: u32,
}

/// Where the player's ears are, and which way is to their right.
#[derive(Clone, Copy, Default)]
pub struct Listener {
    pub at: [f32; 3],
    pub right: [f32; 3],
}

pub struct Sounds {
    catalog: Arc<Catalog>,
    folder: PathBuf,
    /// The setting for sounds that come from where they are.
    placed: bool,
    update_every_ms: u32,
    last_update: u32,
    loaded: HashMap<u32, Loaded>,
    attached: Vec<Attached>,
    ambient: Vec<Ambient>,
    /// What everything is multiplied with at the end.
    pub gain: f32,
    /// From 0 to 1: how much walls keep the sounds of the woods and of animals out.
    pub shut: f32,
    muffled: Muffled,
}

/// How loud something is when sounds aren't placed (0x448af0): None leaves it as it was.
pub fn flat_volume(near: f32, distance: f32) -> Option<i32> {
    if distance < near {
        return Some(0);
    }
    if distance <= near || distance >= FAR {
        return None;
    }
    let near = if near == 0.0 { 1.0 } else { near };
    let slope = (-300.0 / near).trunc();
    Some(((distance * slope) as i32).max(-1000))
}

/// How loud something is when sounds are placed: what DirectSound does with its usual settings,
/// half as loud at twice the distance.
pub fn placed_volume(near: f32, far: f32, distance: f32) -> i32 {
    if distance > far {
        SILENT
    } else if distance <= near || distance <= 0.0 {
        0
    } else {
        ((near / distance).log10() * 2000.0).max(SILENT as f32) as i32
    }
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}

fn length(a: [f32; 3]) -> f32 {
    dot(a, a).sqrt()
}

/// Sounds from outside as they come through walls: quieter, and without most of what is high.
#[derive(Default)]
struct Muffled {
    /// How much they are, which follows the hunter through the door.
    now: f32,
    low: [f32; 2],
}

impl Muffled {
    fn pass(&mut self, outside: &[[f32; 2]], shut: f32, out: &mut [[f32; 2]]) {
        // About 700 Hz, and a third of a second from one to the other.
        const SOFT: f32 = 700.0 * std::f32::consts::TAU / RATE as f32;
        const STEP: f32 = 3.0 / RATE as f32;
        for (from, to) in outside.iter().zip(out) {
            self.now += (shut - self.now).clamp(-STEP, STEP);
            for k in 0..2 {
                self.low[k] += (from[k] - self.low[k]) * SOFT / (1.0 + SOFT);
                to[k] += from[k] * (1.0 - 0.75 * self.now) + self.low[k] * 0.4 * self.now;
            }
        }
    }
}

impl Sounds {
    /// `folder` is the game's `Sound`. `update_every_ms` comes from the settings.
    pub fn new(catalog: Arc<Catalog>, folder: PathBuf, placed: bool, update_every_ms: u32) -> Sounds {
        Sounds {
            catalog,
            folder,
            placed,
            update_every_ms,
            last_update: 0,
            loaded: HashMap::new(),
            attached: Vec::new(),
            ambient: Vec::new(),
            gain: 1.0,
            shut: 0.0,
            muffled: Muffled::default(),
        }
    }

    fn info(&self, event: u32) -> Any<Sound> {
        let name = events::catalog_name(event).ok_or_else(|| format!("there is no sound {event}"))?;
        match self.catalog.find(&name).map(|i| &i.resource) {
            Some(Resource::Sound(s)) => Ok(s.clone()),
            _ => Err(format!("{name} isn't in the catalog").into()),
        }
    }

    /// Gets a sound ready (0x448700). Playing one that isn't does nothing, as in the game.
    pub fn load(&mut self, event: u32) -> Any<()> {
        if self.loaded.contains_key(&event) {
            return Ok(());
        }
        let info = self.info(event)?;
        let file = info.files.first().ok_or("a sound without a file")?;
        let data = pack::sound(&self.folder, file)?;
        let clip = Arc::new(wav::read(&data).map_err(|e| format!("{file}: {e}"))?);
        let voice = Voice::new(clip.clone());
        self.loaded.insert(event, Loaded { info, clip, voice });
        Ok(())
    }

    /// Plays a file that no event stands for: the one of the program's start.
    pub fn once(&mut self, path: &Path) -> Any<()> {
        let data = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let clip = Arc::new(wav::read(&data).map_err(|e| format!("{}: {e}", path.display()))?);
        let mut voice = Voice::new(clip.clone());
        voice.playing = true;
        let info = Sound { files: Vec::new(), chance: 0, every: 0, order: 0, kind: 1, near: 0.0, far: 0.0 };
        self.loaded.insert(u32::MAX, Loaded { info, clip, voice });
        Ok(())
    }

    pub fn unload(&mut self, event: u32) {
        self.loaded.remove(&event);
    }

    /// Plays a sound (0x448740). There is one of each: if it is still playing it goes on, or
    /// starts again with `restart`.
    pub fn play(&mut self, event: u32, looped: bool, restart: bool) {
        if let Some(l) = self.loaded.get_mut(&event) {
            if restart {
                l.voice.rewind();
            }
            l.voice.looped = looped;
            l.voice.playing = true;
        }
    }

    pub fn stop(&mut self, event: u32) {
        if let Some(l) = self.loaded.get_mut(&event) {
            l.voice.playing = false;
        }
    }

    pub fn playing(&self, event: u32) -> bool {
        self.loaded.get(&event).is_some_and(|l| l.voice.playing)
    }

    /// How long a sound is that is ready.
    pub fn seconds(&self, event: u32) -> Option<f32> {
        self.loaded.get(&event).map(|l| l.clip.samples.len() as f32 / l.clip.rate.max(1) as f32)
    }

    pub fn set_volume(&mut self, event: u32, volume: i32) {
        if let Some(l) = self.loaded.get_mut(&event) {
            l.voice.volume = volume;
        }
    }

    pub fn set_pan(&mut self, event: u32, pan: i32) {
        if let Some(l) = self.loaded.get_mut(&event) {
            l.voice.pan = pan;
        }
    }

    /// Something in the world makes a sound (0x448a20). It is heard from the next update on.
    pub fn attach(&mut self, event: u32, owner: u32, at: [f32; 3]) {
        if let Some(l) = self.loaded.get(&event) {
            let mut voice = Voice::new(l.clip.clone());
            voice.playing = true;
            voice.volume = SILENT;
            self.attached.push(Attached { event, owner, at, voice });
        }
    }

    /// Whoever makes sounds has moved.
    pub fn moved(&mut self, owner: u32, at: [f32; 3]) {
        self.attached.iter_mut().filter(|a| a.owner == owner).for_each(|a| a.at = at);
    }

    /// Which sounds something is making now.
    pub fn heard_from(&self, owner: u32) -> Vec<u32> {
        self.attached.iter().filter(|a| a.owner == owner).map(|a| a.event).collect()
    }

    /// Loads the sounds of a map's woods, from its properties, and starts their clocks (0x448860).
    /// The installed game lacks the file of `ASAnimal3`: what can't be loaded isn't heard.
    pub fn enter_map(&mut self, map: &dh2_formats::map::Map, now: u32) {
        self.ambient.clear();
        for i in 0..10 {
            let Some(event) = map.property(&format!("DH2-MapSound{i:02}")).and_then(events::find) else { continue };
            if self.load(event).is_err() {
                continue;
            }
            let info = &self.loaded[&event].info;
            self.ambient.push(Ambient { event, chance: info.chance, every_ms: info.every * 800, last: now });
        }
        if let Some(event) = map.property("DH2-MapSoundLoop").and_then(events::find) {
            let _ = self.load(event);
            self.play(event, true, true);
        }
    }

    /// Goes on to the time `now`, in milliseconds. `roll` gives random numbers from 0.
    pub fn update(&mut self, now: u32, listener: Listener, mut roll: impl FnMut() -> u32) {
        let mut start = Vec::new();
        for a in &mut self.ambient {
            if now.wrapping_sub(a.last) > a.every_ms {
                a.last = now;
                if roll() % 100 < a.chance {
                    start.push(a.event);
                }
            }
        }
        start.into_iter().for_each(|e| self.play(e, false, false));

        if now.wrapping_sub(self.last_update) < self.update_every_ms {
            return;
        }
        self.last_update = now;
        let (loaded, placed) = (&self.loaded, self.placed);
        self.attached.retain_mut(|a| {
            let Some(info) = loaded.get(&a.event).map(|l| &l.info) else { return false };
            let way = [0, 1, 2].map(|i| a.at[i] - listener.at[i]);
            let distance = length(way);
            let far = if placed { info.far } else { FAR };
            if !a.voice.playing || distance > far {
                return false;
            }
            if placed {
                a.voice.volume = placed_volume(info.near, info.far, distance);
                // DirectSound's own rule isn't known: this makes the far ear up to 10 dB quieter.
                let side = if distance > 0.0 { dot(way, listener.right) / distance } else { 0.0 };
                a.voice.pan = (side * 1000.0) as i32;
            } else if let Some(v) = flat_volume(info.near, distance) {
                a.voice.volume = v;
            }
            true
        });
    }

    /// The next `frames` pairs of left and right samples, at [`RATE`].
    pub fn render(&mut self, frames: usize) -> Vec<i16> {
        let mut mix = vec![[0.0; 2]; frames];
        if self.shut == 0.0 && self.muffled.now == 0.0 {
            let voices = self.loaded.values_mut().map(|l| &mut l.voice);
            for v in voices.chain(self.attached.iter_mut().map(|a| &mut a.voice)) {
                v.mix(&mut mix, RATE);
            }
        } else {
            let mut outside = vec![[0.0; 2]; frames];
            for (event, l) in &mut self.loaded {
                let woods = l.voice.looped || self.ambient.iter().any(|a| a.event == *event);
                l.voice.mix(if woods { &mut outside } else { &mut mix }, RATE);
            }
            self.attached.iter_mut().for_each(|a| a.voice.mix(&mut outside, RATE));
            self.muffled.pass(&outside, self.shut, &mut mix);
        }
        mix.iter_mut().flatten().for_each(|v| *v *= self.gain);
        mixer::finish(&mix)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dh2_formats::catalog;

    /// Sounds with one that lasts a second, without any files.
    fn sounds(event: u32, near: f32, far: f32, placed: bool) -> Sounds {
        let info = Sound { files: vec![], chance: 50, every: 2, order: 0, kind: 3, near, far };
        let clip = Arc::new(wav::Clip { rate: RATE, samples: vec![1000; RATE as usize] });
        // An empty catalog: two numbers, four texts and no items.
        let catalog = Arc::new(catalog::read(&[0; 14]).unwrap());
        let mut s = Sounds::new(catalog, PathBuf::new(), placed, 50);
        s.loaded.insert(event, Loaded { info, voice: Voice::new(clip.clone()), clip });
        s
    }

    #[test]
    fn names_and_numbers() {
        assert_eq!(events::catalog_name(3).unwrap(), "InterfaceSounds-Click--20-0");
        assert_eq!(events::catalog_name(83), None);
        assert_eq!(events::find("ASSkylark"), Some(76));
        assert_eq!(events::catalog_name(196).unwrap(), "OtherSounds-OSRutCall--20-0");
        assert_eq!(events::catalog_name(events::CRITTERS + 9).unwrap(), "CritterSounds-CSLeaves--20-0");
        assert_eq!(events::all().count(), 195 + 26);
    }

    #[test]
    fn a_sound_goes_on_unless_restarted() {
        let mut s = sounds(3, 0.0, 0.0, true);
        s.play(3, false, false);
        s.render(RATE as usize / 2);
        s.play(3, false, false);
        assert!(s.playing(3));
        s.render(RATE as usize / 2);
        assert!(!s.playing(3));
        s.play(3, false, false);
        s.render(RATE as usize / 2);
        s.play(3, false, true);
        s.render(RATE as usize / 2);
        assert!(s.playing(3));
    }

    #[test]
    fn things_far_away_fall_silent() {
        assert_eq!(flat_volume(15.0, 10.0), Some(0));
        assert_eq!(flat_volume(15.0, 20.0), Some(-400));
        assert_eq!(flat_volume(15.0, 500.0), Some(-1000));
        assert_eq!(flat_volume(400.0, 500.0), Some(0));
        assert_eq!(flat_volume(15.0, 10000.0), None);
        assert_eq!(placed_volume(15.0, 600.0, 30.0), -602);
        assert_eq!(placed_volume(15.0, 600.0, 601.0), SILENT);

        let mut s = sounds(167, 15.0, 600.0, true);
        s.attach(167, 1, [30.0, 0.0, 0.0]);
        let ears = Listener { at: [0.0; 3], right: [1.0, 0.0, 0.0] };
        s.update(50, ears, || 0);
        let out = s.render(1);
        assert!(out[1] == 500 && out[0] < 170, "{out:?}");
        s.moved(1, [700.0, 0.0, 0.0]);
        s.update(60, ears, || 0);
        assert_eq!(s.heard_from(1), [167]); // it isn't time to look yet
        s.update(100, ears, || 0);
        assert!(s.heard_from(1).is_empty());
    }

    #[test]
    fn walls_keep_some_of_it_out() {
        let loud = |looped: bool, shut: f32| {
            let mut s = sounds(38, 0.0, 0.0, true);
            // As high as it gets.
            let clip = Arc::new(wav::Clip { rate: RATE, samples: (0..RATE).map(|i| if i % 4 < 2 { 1000 } else { -1000 }).collect() });
            s.loaded.get_mut(&38).unwrap().voice = Voice::new(clip);
            s.shut = shut;
            s.play(38, looped, false);
            s.render(RATE as usize * 3 / 4).into_iter().rev().take(100).map(|v| v.unsigned_abs()).max().unwrap()
        };
        assert_eq!((loud(true, 0.0), loud(false, 1.0)), (1000, 1000));
        assert!((200..400).contains(&loud(true, 1.0)));
    }

    #[test]
    fn the_woods_speak_up_now_and_then() {
        let mut s = sounds(38, 0.0, 0.0, true);
        s.ambient.push(Ambient { event: 38, chance: 50, every_ms: 1600, last: 0 });
        s.update(1600, Listener::default(), || 0);
        assert!(!s.playing(38));
        s.update(1601, Listener::default(), || 50);
        assert!(!s.playing(38));
        s.update(3000, Listener::default(), || 0);
        assert!(!s.playing(38));
        s.update(3202, Listener::default(), || 149);
        assert!(s.playing(38));
    }
}
