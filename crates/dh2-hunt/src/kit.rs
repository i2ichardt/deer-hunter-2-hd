//! What the hunter packed, and what it does.

use crate::hunt::{FOOT, Hunt, Noise};
use dh2_game::calls::{Caller, Scent, Usage};
use dh2_game::world::Source;
use dh2_preview::deer::{Herd, Model};
use dh2_preview::scene::Scene;
use dh2_sound::events;
use glam::{Vec2, Vec3};

pub const BINOCULARS: u32 = 1;
const DRIPPER: u32 = 3;
pub const GPS: u32 = 4;
const DECOY: u32 = 5;
const STAND: u32 = 9;
const JACKET: u32 = 13;

/// By the numbers of the equipment screen, from 1 on: a name for the list, and what its key does.
pub const ITEMS: [(&str, &str); 13] = [
    ("Binoculars", "also B"),
    ("Rattling antlers", "draw bucks in the rut"),
    ("Scrape dripper", "hang it on a tree near by"),
    ("GPS", "the way back, and your marks"),
    ("Deer decoy", "put it down or take it back"),
    ("Grunt call", "calls all deer"),
    ("Doe bleat", "calls bucks"),
    ("Rutting grunt", "calls deer in the rut"),
    ("Tree stand", "climb a tree near by"),
    ("Doe scent", "draws bucks"),
    ("Buck scent", "draws bucks"),
    ("Cover scent", "hides your own smell"),
    ("Fleece jacket", "worn: harder to notice"),
];

/// How near a tree has to be, from its bark.
const NEAR: f32 = 6.0 * FOOT;
/// How much higher the eyes are on a stand (0x44bea0), in the measure of [`dh2_preview::EYES`].
const UP: f32 = 88.0;

#[derive(Default)]
pub struct Kit {
    pub slots: [u32; 6],
    uses: [Usage; 14],
    pub gps: bool,
    /// Where the decoy stands, where it looks, and which source it is. The dripper likewise.
    pub decoy: Option<(Vec2, f32)>,
    pub dripper: Option<Vec2>,
    sources: [Option<usize>; 2],
    pub stand: Option<Vec2>,
}

impl Kit {
    pub fn new(slots: [u32; 6]) -> Kit {
        Kit { slots, ..Default::default() }
    }

    pub fn has(&self, item: u32) -> bool {
        self.slots.contains(&item)
    }

    /// How much higher than usual the hunter is.
    pub fn up(&self) -> f32 {
        if self.stand.is_some() { UP } else { 0.0 }
    }

    /// How much less the hunter is seen and heard (0x434cf0, 0x44bea0).
    pub fn cover(&self) -> (f64, f64) {
        let jacket = if self.has(JACKET) { (0.1, 0.1) } else { (0.0, 0.0) };
        let stand = if self.stand.is_some() { (0.1, 0.15) } else { (0.0, 0.0) };
        (jacket.0 + stand.0, jacket.1 + stand.1)
    }
}

/// The nearest tree: a place in front of its trunk, seen from somewhere.
fn tree(scene: &Scene, from: Vec2) -> Option<Vec2> {
    let all = scene.plants.iter().filter(|p| p.1.size > 60.0 && !scene.soft_kinds[p.0]).map(|p| (Vec2::new(p.1.pos[0], p.1.pos[1]), p.1.size * 0.02 + 7.0));
    let (at, room) = all.min_by(|a, b| (a.0.distance(from) - a.1).total_cmp(&(b.0.distance(from) - b.1)))?;
    (at.distance(from) - room < NEAR).then(|| at + (from - at).normalize_or(Vec2::X) * (room + 1.0))
}

/// Puts something down that draws deer, in the place of what was there before.
fn put(herd: &mut Herd, slot: &mut Option<usize>, source: Source) {
    let all = &mut herd.world.sources;
    match *slot {
        Some(i) => all[i] = source,
        None => {
            *slot = Some(all.len());
            all.push(source);
        }
    }
}

fn animals(p: Vec2) -> dh2_game::vector::V {
    [(p.x / FOOT) as f64, 0.0, (p.y / FOOT) as f64]
}

impl Hunt {
    /// Uses what is in a slot.
    pub fn take(&mut self, slot: usize, scene: &Scene, model: Option<&Model>) {
        let item = self.kit.slots[slot];
        let at = Vec2::new(self.cam.eye.x, self.cam.eye.y);
        let now = (self.seconds * 1000.0) as i64;
        let Some(usage) = self.kit.uses.get_mut(item as usize) else { return };
        let mut call = None;
        let mut scent = None;
        let sound = match item {
            2 => {
                call = Some(Caller::Antlers);
                "OSRattle"
            }
            6 => {
                call = Some(Caller::Buck);
                "OSBuckCall"
            }
            7 => {
                call = Some(Caller::Doe);
                "OSGruntCall"
            }
            8 => {
                call = Some(Caller::Rut);
                "OSRutCall"
            }
            10 => {
                scent = Some((Scent::Doe, "You rub on doe scent."));
                "OSRubScent"
            }
            11 => {
                scent = Some((Scent::Buck, "You sprinkle buck scent."));
                "OSSquirtScent"
            }
            12 => {
                scent = Some((Scent::Cover, "You spray cover scent on yourself."));
                "OSSquirtScent"
            }
            GPS => {
                self.kit.gps = !self.kit.gps;
                "OSGPSBeep"
            }
            DECOY => return self.move_decoy(at, scene, model),
            DRIPPER => return self.move_dripper(at, scene),
            STAND => return self.climb(at, scene),
            JACKET => return self.say("The jacket is on: deer notice you less."),
            _ => return,
        };
        if let Some(sound) = events::find(sound) {
            self.noises.push(Noise { sound, at: None, volume: 0 });
        }
        if let Some(world) = self.herd.as_mut().map(|h| &mut h.world) {
            if let Some(c) = call {
                world.call(c, usage, now);
            }
            if let Some((s, _)) = scent {
                world.use_scent(s, usage, now);
            }
        }
        // A new player can't know that this scares deer off.
        if (call.is_some() || scent.is_some()) && usage.count > 4 && usage.average < 5000 {
            self.say("Too much of it makes deer wary. Wait a while.");
        } else if let Some((_, text)) = scent {
            self.say(text);
        }
    }

    fn move_decoy(&mut self, at: Vec2, scene: &Scene, model: Option<&Model>) {
        let ahead = Vec2::from_angle(self.cam.yaw);
        let Some(h) = &mut self.herd else { return };
        if let Some((old, _)) = self.kit.decoy {
            if old.distance(at) > 10.0 * FOOT {
                return self.say(format!("The decoy stands {:.0} feet away. Go there to take it back.", old.distance(at) / FOOT));
            }
            self.kit.decoy = None;
            if let Some(i) = self.kit.sources[0] {
                // The deer remember sources by number, so it only stops drawing them.
                h.world.sources[i] = Source { lure_bucks: 0.0, lure_does: 0.0, ..Source::decoy(animals(old), h.world.season) };
            }
            return self.say("You take the decoy back.");
        }
        let to = dh2_preview::past_trunks(scene, at + ahead * 6.0 * FOOT);
        // It stands across the hunter's view.
        let yaw = self.cam.yaw + std::f32::consts::FRAC_PI_2;
        let season = h.world.season;
        put(h, &mut self.kit.sources[0], Source::decoy(animals(to), season));
        self.kit.decoy = Some((to, yaw));
        self.decoy = model.map(|m| Herd::decoy(m, scene, to, yaw));
        self.say("The decoy stands. Move off, hide and call.");
    }

    fn move_dripper(&mut self, at: Vec2, scene: &Scene) {
        let Some(h) = &mut self.herd else { return };
        if let Some(old) = self.kit.dripper {
            if old.distance(at) > 12.0 * FOOT {
                return self.say(format!("The dripper hangs {:.0} feet away.", old.distance(at) / FOOT));
            }
            self.kit.dripper = None;
            if let Some(i) = self.kit.sources[1] {
                h.world.sources[i].rest = [0.0; 4];
            }
            return self.say("You take the dripper down.");
        }
        let Some(to) = tree(scene, at) else { return self.say("Go up to a tree to hang the dripper on.") };
        let season = h.world.season;
        put(h, &mut self.kit.sources[1], Source::drip_bag(animals(to), season));
        self.kit.dripper = Some(to);
        self.say("The dripper hangs over a scrape. Bucks will come by to look, in time.");
    }

    fn climb(&mut self, at: Vec2, scene: &Scene) {
        if self.kit.stand.take().is_some() {
            return self.say("You climb down.");
        }
        let Some(to) = tree(scene, at) else { return self.say("Go up to a tree to climb it with the stand.") };
        self.kit.stand = Some(to);
        self.cam.eye = Vec3::new(to.x, to.y, self.cam.eye.z);
        self.say("You are up in the tree, where deer seldom look. The same key climbs down.");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_jacket_and_a_stand_hide_the_hunter() {
        let mut k = Kit::new([JACKET, 0, STAND, 0, 0, STAND]);
        assert_eq!((k.cover(), k.up()), ((0.1, 0.1), 0.0));
        k.stand = Some(Vec2::ZERO);
        assert_eq!((k.cover(), k.up()), ((0.2, 0.25), UP));
        assert!(Kit::new([0; 6]).cover() == (0.0, 0.0));
    }
}
