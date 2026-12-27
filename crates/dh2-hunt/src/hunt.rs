//! One hunt: walking, aiming, shooting, and what comes of it.

use crate::cheats::{Cheat, Cheats};
use crate::kit::{GPS, Kit};
use crate::range::Range;
use crate::rest::{Lies, Rest};
use crate::solid::{ROOM, Solids};
use crate::voice::{Aim, Sight, Voice};
use crate::weapon::{Did, Gun, KINDS, State, Wish};
use dh2_formats::forest;
use dh2_formats::saves::{Hunter, Trophy};
use dh2_game::deer::{Deer, Season, Time};
use dh2_game::wild::{Kind, Sign as Wildlife, Wild};
use dh2_game::shooting::Projectile;
use dh2_game::trace::{Forest, Line};
use dh2_game::vector::V;
use dh2_game::weather::{self, Weather};
use dh2_game::world::Event;
use dh2_game::{Rand, below};
use dh2_preview::deer::{Drawn, Herd, Model, Presence, Trunks};
use dh2_preview::render::{self, Camera, FOV, Mood};
use dh2_preview::holes::{self, Hole};
use dh2_preview::truck::{self, Pane};
use dh2_preview::scene::Scene;
use dh2_preview::tracks::{Kind as Foot, Print, Walker};
use dh2_preview::critters::Critters;
use dh2_sound::events::{CRITTERS, DEEP_WADE, LAMP, MILL, MIRROR, SPLASH, TIRE, WADE, WADES, WINDOW};
use dh2_preview::wild::{self, Leaving};
use dh2_preview::EYES;
use glam::{Vec2, Vec3};

/// World units in a foot, which is also one of the animals' units.
pub const FOOT: f32 = 8.0;
const CROUCHED: f32 = 12.5;
/// How much larger one who aims sees everything.
const AIMING: f32 = 1.35;
/// World units a second.
const WALK: f32 = 45.0;
const RUN: f32 = 180.0;
const SNEAK: f32 = 24.0;
/// Who stands higher than this over the ground is noticed less.
const HIGH: f32 = 15.0 * FOOT;
/// Nobody goes where the water is deeper, and from which depth on one wades.
const DEEP: f32 = 2.5 * forest::FOOT;
const SHALLOW: f32 = 0.25 * forest::FOOT;
/// Deeper than this a leg is pushed through the water instead of being put into it.
const KNEE: f32 = 1.2 * forest::FOOT;
/// How fast a jump begins, for a hop of a little more than a foot with all that gear on, and how
/// fast one falls, in world units.
const LEAP: f32 = 68.0;
const FALL: f32 = 32.2 * FOOT;
/// Seconds after landing until the next jump, in which the sights are still unsteady.
const SETTLE: f32 = 0.5;
/// What one click changes at the sights: an inch at 100 yards.
const CLICK: f32 = 1.0 / 3600.0;
const SIGHTS: &str = "Sights: ";
/// How far the round map reaches at first.
const PLOT: f32 = 600.0 * FOOT;
/// How near one has to be to a deer to tag it.
const REACH: f32 = 90.0;
/// Their pictures in the trophy room.
pub const FOX: u32 = 16;
pub const CROW: u32 = 17;
/// Seconds between two steps of what flies.
const TICK: f32 = 1.0 / 30.0;
/// A windmill creaks each time its wheel has turned so far.
const CREAK: f32 = 6.0;
/// So long one can hold one's breath, in seconds.
pub const BREATH: f32 = 6.0;
/// How much binoculars enlarge at the least and at the most, and how much one step adds (0x40d460).
pub const BINOCULARS: [f32; 3] = [3.0, 11.0, 2.0];
/// How near one has to look at what a deer left to find it.
const FOUND: f32 = 30.0 * FOOT;
/// More scrapes than this are forgotten, the oldest first.
const SCRAPES: usize = 60;
/// Tracks are fresh for so many seconds.
const FRESH: f32 = 420.0;
/// How far one can tell what something is, in feet: with bare eyes, and with binoculars.
const TOLD: [f32; 2] = [300.0, 750.0];
/// So near an animal has to be for a shot to have been meant for it, in feet.
const MEANT: f32 = 1000.0;
/// World units a second for each meter a second of the wind.
const METER: f32 = 3.28 * FOOT;
/// Seconds until rain has soaked everything, and until it is dry again.
const SOAKS: f32 = 60.0;
const DRIES: f32 = 240.0;
/// `ASLightningSplit`, `ASThunderClap` and `ASThunderRoll`.
const SPLIT: u32 = 58;
const CLAP: u32 = 64;
const ROLL: u32 = 65;
/// `OSBreathOut`: breathing after a run.
pub const PANT: u32 = 179;
/// Below that much strength of 100 one hears it (0x443700).
const TIRED: f32 = 70.0;
/// `VOCheater1`.
const CHEATER: u32 = 79;
/// How far from a deer the cheat codes put the hunter, and how far outside of the area.
const BESIDE: f32 = 18.0 * FOOT;
const OUTSIDE: f32 = 6000.0;
/// How fast a shot in a bad dream is, in feet a second.
const CRAWL: f64 = 5.0;
const HIT_DECOY: u32 = 185;
const HIT_TARGET: u32 = 186;
pub const HIT_TREE: u32 = 187;

pub fn season(n: u32) -> Season {
    [Season::Early, Season::Rut, Season::Late][n.min(2) as usize]
}

pub fn time(n: u32) -> Time {
    [Time::Morning, Time::Midday, Time::Evening][n.min(2) as usize]
}

/// The light of a place at a time of the day. The sun comes up in the east, and x points there.
pub fn light(m: &mut Mood, t: Time) {
    let warm = m.sun_color;
    // Deer have to be told from the woods behind them.
    m.fog *= 0.55;
    let grey = Vec3::splat((warm.x + warm.y + warm.z) / 3.0);
    match t {
        Time::Morning => m.sun = [335.0, m.sun[1].min(20.0)],
        Time::Midday => {
            m.sun = [275.0, 46.0];
            m.sun_color = warm.lerp(grey, 0.6) * 1.3;
            m.sky *= 1.08;
            m.horizon = m.horizon.lerp(Vec3::new(0.82, 0.94, 1.08), 0.7);
        }
        Time::Evening => {
            m.sun = [200.0, m.sun[1].min(13.0)];
            m.sun_color = warm * Vec3::new(1.1, 0.88, 0.68);
            m.horizon *= Vec3::new(1.12, 0.92, 0.78);
        }
    }
}

/// What the hunter does, however the keys are laid out.
#[derive(Debug, Clone, Copy, Default)]
pub struct Controls {
    /// Ahead and to the right, from -1 to 1.
    pub walk: Vec2,
    pub run: bool,
    pub crouch: bool,
    pub jump: bool,
    pub aim: bool,
    pub binoculars: bool,
    pub fire: bool,
    pub reload: bool,
    pub tag: bool,
    /// Says what is in view.
    pub tell: bool,
    /// Uses what is in this slot.
    pub take: Option<usize>,
}

struct Shot {
    flight: Projectile,
    /// Shots are numbered, because several pellets are one shot.
    number: u32,
    kind: holes::Shot,
    from: Vec3,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Struck {
    Ground,
    Water,
    Tree,
    Deer,
    Decoy,
    Target,
    /// The truck, a sign or a building.
    Thing,
}

/// Where something struck, for as long as it shows.
pub struct Mark {
    pub at: Vec3,
    pub what: Struck,
    pub age: f32,
}

/// Something the deer left behind.
pub struct Sign {
    pub at: Vec2,
    pub blood: bool,
    pub age: f32,
    /// Of the blood.
    pub size: f32,
}

/// Droppings or a scrape on the ground.
pub struct Left {
    pub at: Vec2,
    pub yaw: f32,
    pub what: Leaving,
    /// In seconds.
    pub age: f32,
    pub size: f32,
    /// Seconds until droppings shrink again.
    shrinks: f32,
    /// The hunter has seen it.
    pub found: bool,
}

/// Something to be heard, by its number in the game, and where it comes from.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Noise {
    pub sound: u32,
    pub at: Option<Vec3>,
    /// In hundredths of a decibel, at most 0.
    pub volume: i32,
}

pub struct Hunt {
    pub cam: Camera,
    pub kit: Kit,
    pub range: Option<Range>,
    /// The decoy, when the kit says that it stands.
    pub decoy: Option<Drawn>,
    pub herd: Option<Herd>,
    pub drawn: Vec<Drawn>,
    /// The small animals of the new version, and how many shots they have heard.
    pub critters: Option<(Critters, u32)>,
    pub gun: Gun,
    forest: Forest,
    solids: Solids,
    trunks: Trunks,
    /// Where a weapon can be laid on something, how this one lies there, and which of them it is.
    rests: Vec<Rest>,
    pub lies: Option<Lies>,
    rested: Option<Rest>,
    /// Whether one knows by now that a weapon can be rested.
    knows_rests: bool,
    /// How high the feet are while they are on stairs or a platform over the ground.
    pub deck: Option<f32>,
    /// How far the hunter has leaned onto it, from 0 to 1.
    lean: f32,
    things: Vec<Thing>,
    shots: Vec<Shot>,
    /// Time for which nothing has flown yet.
    owing: f32,
    velocity: Vec2,
    /// How the shot threw the view, and how it moves with the hunter's breath.
    kick: Vec2,
    pub sway: Vec2,
    /// How far the sights are off to the right and up, out of the box and now, for those who
    /// want to sight their weapons in.
    pub sights: Option<[Vec2; 2]>,
    /// How far the round map reaches. The GPS can change it.
    pub plot: f32,
    /// The time of the day at the start, in seconds.
    pub began: f32,
    pub breath: f32,
    /// The sound of the hunter's steps.
    pub footstep: u32,
    /// How deep the water is that the hunter stands in.
    pub wading: f32,
    /// Which of the sounds of a step in the water was the last.
    waded: u32,
    /// Whether they know that it is too deep ahead.
    sank: bool,
    /// How much the scope enlarges now.
    pub zoom: f32,
    bob: f32,
    /// How high the feet are above the ground, how fast that grows, and the seconds since landing.
    air: f32,
    rise: f32,
    landed: f32,
    /// Seconds for which the weapon stays up after a click without aiming.
    ready_for: f32,
    pub seconds: f32,
    pub marks: Vec<Mark>,
    /// Holes and arrows that are new, for the new version. The renderer takes them.
    pub holes: Vec<Hole>,
    /// How much air is in the tires of the truck, and which of them lose it.
    pub tires: [f32; 4],
    leaks: [bool; 4],
    /// What broke of its windows and lamps since it was last drawn, and the first corner and
    /// the size of all that ever did.
    pub smashed: Vec<Pane>,
    gone: Vec<(usize, usize)>,
    /// Whether its windshield has a crack.
    cracked: bool,
    /// Whether one of its mirrors is broken.
    unlucky: bool,
    /// The arrows have been pulled out.
    pub pulled: bool,
    pub signs: Vec<Sign>,
    pub left: Vec<Left>,
    /// The most droppings there are: the oldest go first.
    droppings: usize,
    /// How much the binoculars enlarge now.
    pub glasses: f32,
    /// New footprints, for whoever draws the ground.
    pub prints: Vec<Print>,
    feet: Walker,
    hooves: Vec<Walker>,
    /// Texts, and how long they have been there.
    pub messages: Vec<(String, f32)>,
    pub noises: Vec<Noise>,
    pub smoke: Option<f32>,
    /// The view without a scope, up and down, in degrees.
    pub fov: f32,
    /// How far the view turns for each step of the mouse to the side, and down.
    pub turn: [f32; 2],
    pub crouched: bool,
    pub fired: u32,
    pub hits: u32,
    last_hit: u32,
    last_tree: u32,
    /// Which deer are down, or were hit.
    pub hit: Vec<usize>,
    pub tagged: Option<Trophy>,
    /// Where the hunter went, and the marks set, for the GPS.
    pub trail: Vec<Vec2>,
    pub places: Vec<(char, Vec2)>,
    /// Strength, up to 100. Running takes it, and standing gives it back soonest.
    pub strength: f32,
    /// Seconds until the next breath can be heard.
    pub pants: f32,
    /// How far the wheel of a windmill has turned since it creaked.
    creaked: f32,
    pub weather: Weather,
    /// Milliseconds that the weather hasn't got yet.
    weather_ms: f32,
    /// How wet everything is, from 0 to 1.
    wet: f32,
    /// Seconds since the last lightning, and how bright it was.
    flash: (f32, f32),
    pub voice: Voice,
    pub cheats: Cheats,
    /// How high the hunter flies.
    aloft: f32,
    /// What the last shot sees, and for how long yet.
    ride: Option<(Camera, f32)>,
    /// The last shot that struck an animal, a decoy or a target.
    struck: u32,
    rand: Rand,
}

fn animals(p: Vec3) -> V {
    [p.x / FOOT, p.z / FOOT, p.y / FOOT].map(f64::from)
}

fn world(p: V) -> Vec3 {
    Vec3::new(p[0] as f32, p[2] as f32, p[1] as f32) * FOOT
}

/// The field of view that enlarges so much.
fn enlarged(times: f32) -> f32 {
    narrowed(FOV, times)
}

fn narrowed(fov: f32, times: f32) -> f32 {
    ((fov / 2.0).to_radians().tan() / times).atan().to_degrees() * 2.0
}

impl Hunt {
    pub fn new(scene: &Scene, cam: Camera, herd: Option<Herd>, forest: Forest, weapon: u32, pack: [u32; 6], count: impl Fn(&str) -> usize, rounds: Option<dh2_preview::held::Rounds>, seed: u32) -> Hunt {
        let kind = &KINDS[(weapon as usize).min(KINDS.len() - 1)];
        let hooves = herd.iter().flat_map(|h| (0..h.len()).map(|i| Walker::new(h.place(i).0))).collect();
        let mut rand = Rand(seed);
        // 0x4193d0
        let droppings = (below(&mut rand, 11) + 5) as usize * herd.as_ref().map_or(0, Herd::len);
        Hunt {
            left: Vec::new(),
            droppings,
            glasses: BINOCULARS[0],
            prints: Vec::new(),
            feet: Walker::new(cam.eye.truncate()),
            hooves,
            cam,
            kit: Kit::new(pack),
            range: None,
            decoy: None,
            herd,
            drawn: Vec::new(),
            critters: None,
            gun: Gun::new(kind, count, rounds),
            forest,
            solids: Solids::new(scene),
            trunks: Trunks::new(dh2_preview::trunks(scene)),
            rests: Rest::all(scene),
            lies: None,
            rested: None,
            knows_rests: false,
            deck: None,
            lean: 0.0,
            things: things(scene),
            shots: Vec::new(),
            owing: 0.0,
            velocity: Vec2::ZERO,
            kick: Vec2::ZERO,
            sway: Vec2::ZERO,
            sights: None,
            plot: PLOT,
            began: 0.0,
            breath: BREATH,
            footstep: 0,
            wading: 0.0,
            waded: 0,
            sank: false,
            zoom: kind.scope.unwrap_or(1.0),
            bob: 0.0,
            air: 0.0,
            rise: 0.0,
            landed: SETTLE,
            ready_for: 0.0,
            seconds: 0.0,
            marks: Vec::new(),
            holes: Vec::new(),
            tires: [1.0; 4],
            leaks: [false; 4],
            smashed: Vec::new(),
            gone: Vec::new(),
            cracked: false,
            unlucky: false,
            pulled: false,
            signs: Vec::new(),
            messages: Vec::new(),
            noises: Vec::new(),
            smoke: None,
            fov: FOV,
            turn: [0.002; 2],
            crouched: false,
            fired: 0,
            hits: 0,
            last_hit: u32::MAX,
            last_tree: u32::MAX,
            hit: Vec::new(),
            tagged: None,
            trail: Vec::new(),
            places: Vec::new(),
            strength: 100.0,
            pants: 0.0,
            creaked: 0.0,
            weather: Weather::new(&[], &mut Rand(seed)),
            weather_ms: 0.0,
            wet: 0.0,
            flash: (f32::MAX, 0.0),
            voice: Voice::default(),
            struck: u32::MAX,
            cheats: Cheats::default(),
            aloft: 0.0,
            ride: None,
            rand,
        }
    }

    pub fn say(&mut self, text: impl Into<String>) {
        self.messages.push((text.into(), 0.0));
    }

    /// Turns the view. `by` is in pixels of the mouse, and a scope makes it finer.
    pub fn look(&mut self, by: Vec2) {
        let fine = (self.cam.fov / 2.0).to_radians().tan() / (self.fov / 2.0).to_radians().tan();
        self.cam.yaw = (self.cam.yaw - by.x * self.turn[0] * fine).rem_euclid(std::f32::consts::TAU);
        self.cam.pitch = (self.cam.pitch - by.y * self.turn[1] * fine).clamp(-1.4, 1.4);
        if let Some(r) = self.rested.filter(|_| self.lean > 0.99) {
            self.cam.yaw = (r.yaw + r.aside(self.cam.yaw).clamp(-r.turns, r.turns)).rem_euclid(std::f32::consts::TAU);
            self.cam.pitch = self.cam.pitch.clamp(r.tips[0], r.tips[1]);
        }
    }

    /// How many places to rest a weapon on are in reach.
    /// How far the nearest part of a building or another object is from a place.
    pub fn solid_near(&self, p: Vec2) -> f32 {
        self.solids.nearest(p)
    }

    pub fn rests_near(&self) -> usize {
        self.rests.iter().filter(|r| r.takes(self.cam.eye, r.yaw).is_some()).count()
    }

    /// Whether there is anything here to rest a weapon on.
    pub fn can_rest(&self) -> bool {
        !self.rests.is_empty()
    }

    /// How far the weapon lies on something, from 0 to 1.
    pub fn leaning(&self) -> f32 {
        self.lean * self.lean * (3.0 - 2.0 * self.lean)
    }

    /// Lays the weapon on something in front of the hunter who aims, and lifts it off.
    fn lean(&mut self, dt: f32, c: &Controls) {
        let still = c.aim && !c.binoculars && !c.crouch && c.walk.length() < 0.1 && self.air == 0.0 && self.aloft == 0.0 && self.kit.stand.is_none();
        let (at, yaw) = (self.cam.eye, self.cam.yaw);
        // What it lies on already, or what is most straight ahead.
        let all = self.rested.iter().chain(&self.rests).filter(|_| self.lies.is_some() && still).filter_map(|r| r.takes(at, yaw));
        let on = match self.rested.filter(|_| still).and_then(|r| r.takes(at, yaw)) {
            Some(r) => Some(r),
            None => all.min_by(|a, b| a.aside(yaw).abs().total_cmp(&b.aside(yaw).abs())),
        };
        if on.is_some() {
            self.rested = on;
            self.knows_rests = true;
        }
        let here = !self.knows_rests && self.range.is_none() && self.lies.is_some() && c.walk.length() < 0.1 && !c.crouch && self.air == 0.0;
        if here && self.rests.iter().any(|r| r.takes(at, yaw).is_some()) {
            self.knows_rests = true;
            self.say("Aim here to rest your weapon and hold it steady.");
        }
        self.lean = (self.lean + dt * if on.is_some() { 2.4 } else { -3.0 }).clamp(0.0, 1.0);
        let Some(r) = self.rested else { return };
        if self.lean == 0.0 {
            self.rested = None;
            return;
        }
        if on.is_some() {
            // Who looks too far aside for that is brought back softly.
            let soft = 1.0 - (-dt * 7.0).exp();
            let aside = r.aside(self.cam.yaw);
            self.cam.yaw = (self.cam.yaw + (aside.clamp(-r.turns, r.turns) - aside) * soft).rem_euclid(std::f32::consts::TAU);
            self.cam.pitch += (self.cam.pitch.clamp(r.tips[0], r.tips[1]) - self.cam.pitch) * soft;
        }
    }

    /// Turns the ring of the scope: from what the original's enlarges to three times that.
    pub fn turn_scope(&mut self, by: f32) {
        if let Some(least) = self.gun.kind.scope {
            self.zoom = (self.zoom * 1.25_f32.powf(by)).clamp(least, least * 3.0);
        }
    }

    /// Turns the wheel of the binoculars, one step of the original's for each of the mouse's.
    pub fn turn_glasses(&mut self, by: f32) {
        let [least, most, step] = BINOCULARS;
        self.glasses = (self.glasses + by * step).clamp(least, most);
    }

    /// Where a shot goes when one looks that way, by how the sights are set.
    pub fn aims(&self, way: Vec3) -> Vec3 {
        let off = self.sights.filter(|_| !self.cheats.has(Cheat::SightIn)).map_or(Vec2::ZERO, |s| s[1]);
        let side = way.cross(Vec3::Z).normalize_or(Vec3::X);
        (way + side * off.x + side.cross(way) * off.y).normalize()
    }

    /// Lets the round map reach further or less far.
    pub fn turn_plot(&mut self, by: f32) {
        self.plot = (self.plot * 1.25_f32.powf(-by)).clamp(PLOT * 0.4, PLOT * 3.0);
    }

    /// The hour and the minute.
    pub fn clock(&self) -> [u32; 2] {
        let t = (self.began + self.seconds) as u32 / 60;
        [t / 60 % 24, t % 60]
    }

    /// Sets the sights one click over, or back to how they came out of the box. Shots move that way.
    pub fn set_sights(&mut self, by: Option<Vec2>) {
        if let Some([new, now]) = &mut self.sights {
            *now = by.map_or(*new, |by| (*now + by * CLICK).clamp(Vec2::splat(-20.0 * CLICK), Vec2::splat(20.0 * CLICK)));
            self.messages.retain(|m| !m.0.starts_with(SIGHTS));
            let text = by.map_or("back to how they came out of the box".into(), |by| {
                let way = if by.x < 0.0 { "left" } else if by.x > 0.0 { "right" } else if by.y > 0.0 { "up" } else { "down" };
                format!("one click {way}. That is an inch at 100 yards")
            });
            self.say(format!("{SIGHTS}{text}."));
        }
    }

    /// What the hunter sees, which is also where a shot goes.
    pub fn view(&self) -> Camera {
        let by = self.sway + self.kick;
        let bob = (self.bob * 2.0).sin() * (self.velocity.length() / RUN).min(1.0) * 1.1;
        let mut eye = self.cam.eye + Vec3::Z * bob;
        if let (Some(r), Some(l)) = (self.rested, self.lies) {
            let wide = narrowed(self.fov, AIMING);
            // The scope looks over the bags: nobody sees then that the weapon would float.
            let over = self.gun.kind.scope.map_or(0.0, |s| ((wide - self.cam.fov) / (wide - enlarged(s))).clamp(0.0, 1.0));
            eye = eye.lerp(r.eye(l, self.cam.yaw, self.cam.pitch, wide) + Vec3::Z * over * 1.2, self.leaning());
        }
        Camera { eye, yaw: self.cam.yaw + by.x, pitch: (self.cam.pitch + by.y).clamp(-1.5, 1.5), ..self.cam }
    }

    /// What is shown: the same, but for one who flies along with the shot.
    pub fn shown(&self) -> Camera {
        self.ride.map_or_else(|| self.view(), |r| r.0)
    }

    pub fn rides(&self) -> bool {
        self.ride.is_some()
    }

    /// Does what a cheat code says. Returns whether there is such a code.
    pub fn cheat(&mut self, text: &str, scene: &Scene) -> bool {
        let Some((cheat, mut say)) = self.cheats.typed(text) else { return false };
        let on = self.cheats.has(cheat);
        let rains = self.weather.kind == weather::Kind::Rain && self.weather.amount() > 0.0;
        let mut heard = |sound| self.noises.push(Noise { sound, at: None, volume: 0 });
        match cheat {
            Cheat::Snow => self.weather.begin(weather::Kind::Snow, &mut self.rand),
            Cheat::Rain => self.weather.begin(weather::Kind::Rain, &mut self.rand),
            Cheat::WeatherStop => self.weather.stop(),
            Cheat::Blizzard => self.weather.hurry(on),
            Cheat::Light | Cheat::Thunder if !rains => say = "That needs rain. Try DH2RAIN first.",
            Cheat::Light => {
                heard(SPLIT);
                self.flash = (0.0, 1.3);
            }
            Cheat::Thunder => {
                heard(CLAP);
                self.flash = (0.0, 0.9);
            }
            Cheat::Shoot => match self.nearest() {
                Some((at, yaw)) => self.stand_by(scene, at, yaw + std::f32::consts::FRAC_PI_2),
                None => say = "There is no deer.",
            },
            Cheat::DeerZilla => {
                let by = if on { 4.0 } else { 0.25 };
                self.herd.iter_mut().flat_map(|h| &mut h.world.deer).for_each(|d| d.scale *= by);
            }
            Cheat::Wright if !on => {
                // Falls like after a jump.
                (self.air, self.rise) = (self.air + self.aloft, 0.0);
                self.aloft = 0.0;
            }
            Cheat::DeadEye => self.ride = None,
            _ => (),
        }
        if let Some(h) = &mut self.herd {
            h.world.cheats = dh2_game::world::Cheats { tame: self.cheats.has(Cheat::DooLittle), drawn: self.cheats.has(Cheat::Honey), gore: self.cheats.has(Cheat::Friday13) };
        }
        self.say(say);
        // `VOCheater1` to 5.
        self.noises.push(Noise { sound: CHEATER + below(&mut self.rand, 5) as u32, at: None, volume: 0 });
        true
    }

    /// The nearest deer that lives, and where it looks.
    fn nearest(&self) -> Option<(Vec2, f32)> {
        let h = self.herd.as_ref()?;
        let me = self.cam.eye.truncate();
        (0..h.len()).filter(|&i| h.world.deer[i].alive()).map(|i| h.place(i)).min_by(|a, b| a.0.distance(me).total_cmp(&b.0.distance(me)))
    }

    /// The deer that a cheat code shows on the map, and the names of the bucks.
    pub fn known(&self) -> Vec<(Vec2, String)> {
        let Some(h) = self.herd.as_ref().filter(|_| self.cheats.has(Cheat::Tracker)) else { return Vec::new() };
        let name = |d: &Deer| if d.male { format!("{} points", d.points) } else { String::new() };
        (0..h.len()).filter(|&i| h.world.deer[i].alive()).map(|i| (h.place(i).0, name(&h.world.deer[i]))).collect()
    }

    /// The marks on the GPS, if it is in the pack, the nearest first: how many degrees to the right
    /// of the middle of the view they are, and how many feet away.
    pub fn bearings(&self, view: &Camera) -> Vec<(char, f32, f32)> {
        let marks = self.places.iter().filter(|_| self.kit.has(GPS));
        let mut all: Vec<_> = marks.map(|(name, at)| {
            let d = *at - view.eye.truncate();
            let to = (view.yaw - d.y.atan2(d.x)).to_degrees();
            (*name, (to + 180.0).rem_euclid(360.0) - 180.0, d.length() / FOOT)
        }).collect();
        all.sort_by(|a, b| a.2.total_cmp(&b.2));
        all
    }

    /// How far the aim is off by breath and recoil, in degrees.
    pub fn off(&self) -> Vec2 {
        // Without a minus before a zero.
        ((self.sway + self.kick) * 1.0_f32.to_degrees() * 1000.0).round() / 1000.0 + 0.0
    }

    /// Puts the hunter near a deer, on the side that lies that way, and looking at it.
    fn stand_by(&mut self, scene: &Scene, deer: Vec2, side: f32) {
        let at = deer + Vec2::from_angle(side) * BESIDE;
        let high = self.cam.eye.z - scene.ground(self.cam.eye.x, self.cam.eye.y);
        self.cam.eye = at.extend(scene.ground(at.x, at.y) + high.min(EYES + self.air + self.aloft));
        self.deck = None;
        self.cam.pitch = -0.08;
        self.cam.yaw = (side + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU);
        self.velocity = Vec2::ZERO;
    }

    /// Whether the view is through the scope now.
    pub fn scoped(&self, c: &Controls) -> bool {
        self.gun.kind.scope.is_some() && self.gun.state == State::Ready && c.aim && !c.binoculars
    }

    /// How much of the view the scope shows, in degrees.
    pub fn scope_fov(&self) -> f32 {
        enlarged(self.zoom)
    }

    /// From one round of the walk to the next, for the weapon in the hands.
    pub fn stride(&self) -> (f32, f32) {
        (self.bob, (self.velocity.length() / WALK).min(1.8))
    }

    /// Lets time pass.
    /// The wheel of a windmill, which turns as fast as it is drawn.
    fn creak(&mut self, dt: f32, scene: &Scene) {
        let Some((_, at, _)) = scene.places.iter().find(|p| p.0.contains("Windmill")) else { return };
        self.creaked += (self.looks().wind.length() / 38.0).min(4.0) * dt;
        if self.creaked > CREAK {
            self.creaked -= CREAK;
            self.noises.push(Noise { sound: MILL, at: Some(at.extend(scene.ground(at.x, at.y) + 120.0)), volume: 0 });
        }
    }

    pub fn step(&mut self, dt: f32, c: &Controls, scene: &Scene, model: Option<&Model>) {
        self.seconds += dt;
        if let Some(slot) = c.take {
            self.take(slot, scene, model);
        }
        self.walk(dt, c, scene);
        self.creak(dt, scene);
        self.lean(dt, c);
        let at = Vec2::new(self.cam.eye.x, self.cam.eye.y);
        let (mut hidden, mut quiet) = self.kit.cover();
        if self.deck.is_some_and(|z| z - scene.ground(at.x, at.y) > HIGH) {
            // As up in a tree.
            (hidden, quiet) = (hidden + 0.1, quiet + 0.15);
        }
        if let (Some(h), Some(m)) = (&mut self.herd, model) {
            // Splashing is heard from farther away.
            let loud = 1.0 + 0.8 * (self.wading / DEEP).min(1.0);
            h.step(m, dt, at, Presence { speed: if self.air > 0.0 { 0.0 } else { self.velocity.length() * loud }, crouched: self.crouched, hidden, quiet });
            self.drawn = h.drawn(m, scene);
            self.drawn.extend(self.decoy.iter().filter(|_| self.kit.decoy.is_some()).cloned());
            self.drawn.extend(h.footprints(m, scene));
            self.prints.append(&mut h.prints);
            // The nearest are enough: farther ones are hidden by the grass.
            let mut near: Vec<(f32, &Left)> = self.left.iter().map(|l| (l.at.distance(at), l)).filter(|l| l.0 < 900.0).collect();
            near.sort_by(|a, b| a.0.total_cmp(&b.0));
            self.drawn.extend(near.iter().take(12).filter_map(|(_, l)| wild::leaving(m, scene, l.what, l.at, l.yaw, l.size)));
            let mut near: Vec<(f32, &Sign)> = self.signs.iter().filter(|s| s.blood).map(|s| (s.at.distance(at), s)).filter(|s| s.0 < 1200.0).collect();
            near.sort_by(|a, b| a.0.total_cmp(&b.0));
            // Each lies another way round.
            self.drawn.extend(near.iter().take(24).filter_map(|(_, s)| wild::leaving(m, scene, Leaving::Blood, s.at, s.at.x + s.at.y, s.size)));
        }
        if let Some(m) = model.filter(|_| self.range.is_none()) {
            let (all, heard) = self.critters.get_or_insert_with(|| (Critters::new(scene, m, self.rand.0), 0));
            if std::mem::replace(heard, self.fired) != self.fired {
                all.bang(scene, at);
            }
            all.step(scene, m, dt, at, self.cam.yaw, self.velocity.length(), self.crouched);
            self.drawn.extend(all.drawn(m));
            self.noises.extend(all.cries.drain(..).map(|(cry, at)| Noise { sound: CRITTERS + cry as u32, at: Some(at), volume: 0 }));
        }
        self.tread(at);
        // As coarse as the original's (0x428860).
        if self.kit.has(GPS) && self.trail.last().is_none_or(|l| l.distance(at) > 45.0) {
            self.trail.push(at);
        }
        self.notice();
        self.wither(dt);
        self.find(scene);
        self.sky(dt);
        if c.tell {
            self.tell(scene, c.binoculars);
        }
        self.handle(dt, c);
        self.ride = self.ride.take().map(|r| (r.0, r.1 - dt)).filter(|r| r.1 > 0.0);
        self.owing += dt;
        while self.owing >= TICK {
            self.owing -= TICK;
            self.fly(scene, model);
        }
        for (air, _) in self.tires.iter_mut().zip(self.leaks).filter(|(_, l)| *l) {
            // Fast at first, and slower as less is left.
            *air = (*air - dt * (0.08 + 0.45 * *air)).max(0.0);
        }
        self.marks.iter_mut().for_each(|m| m.age += dt);
        self.marks.retain(|m| m.age < 2.5);
        self.signs.iter_mut().for_each(|s| s.age += dt);
        self.signs.retain(|s| s.age < FRESH);
        self.messages.iter_mut().for_each(|m| m.1 += dt);
        self.messages.retain(|m| m.1 < 6.0);
        self.smoke = self.smoke.map(|s| s + dt).filter(|s| *s < 2.0);
        let (mut voice, mut rand) = (std::mem::take(&mut self.voice), Rand(self.rand.0));
        let line = voice.step(dt, &mut rand, || self.herd.is_some() && self.animals(MEANT).is_empty());
        (self.voice, self.rand) = (voice, rand);
        self.noises.extend(line.map(|sound| Noise { sound, at: None, volume: 0 }));
        if c.tag {
            self.tag();
        }
    }

    /// Marks a place on the GPS, or takes the mark away that is there. `near`: how near counts
    /// as there, in feet. Whether there is a GPS.
    pub fn mark(&mut self, at: Vec2, near: f32) -> bool {
        if !self.kit.has(GPS) {
            self.say("Marks need the GPS. Pack it in the lodge, under Accessories.");
            return false;
        }
        let there = self.places.iter().position(|p| p.1.distance(at) < near * FOOT);
        let free = ('A'..='Z').find(|c| self.places.iter().all(|p| p.0 != *c));
        match (there, free) {
            (Some(i), _) => {
                let (name, _) = self.places.remove(i);
                self.say(format!("Mark {name} is gone."));
            }
            (None, Some(name)) => {
                self.places.push((name, at));
                self.say(format!("Mark {name} is on the GPS."));
            }
            _ => self.say("There are 26 marks already. Take one away first."),
        }
        true
    }

    /// The weather of a place, from the properties of its map. `soon`: it may have begun already,
    /// so that more hunts have some.
    pub fn climate(&mut self, map: &dh2_formats::map::Map, soon: bool) {
        let allows = |n: &str| map.property(n).is_some_and(|v| v.trim().eq_ignore_ascii_case("y"));
        let all = [("DH2-MapAllowRain", weather::Kind::Rain), ("DH2-MapAllowSnow", weather::Kind::Snow)];
        let can: Vec<_> = all.into_iter().filter(|a| allows(a.0)).map(|a| a.1).collect();
        let now = soon && !can.is_empty() && below(&mut self.rand, 3) == 0;
        self.weather = if now {
            let level = 2 + below(&mut self.rand, 3);
            Weather::going_on(can[below(&mut self.rand, can.len() as u32) as usize], level, &mut self.rand)
        } else {
            Weather::new(&can, &mut self.rand)
        };
        self.wet = if now { 1.0 } else { 0.0 };
    }

    /// Lets the weather go on, with its thunder.
    fn sky(&mut self, dt: f32) {
        self.weather_ms += dt * 1000.0;
        let ms = self.weather_ms as i32;
        self.weather_ms -= ms as f32;
        self.flash.0 += dt;
        let rains = self.weather.kind == weather::Kind::Rain && self.weather.amount() > 0.0;
        self.wet = (self.wet + if rains { dt / SOAKS } else { -dt / DRIES }).clamp(0.0, 1.0);
        for e in self.weather.tick(ms, &mut self.rand) {
            let mut heard = |sound| self.noises.push(Noise { sound, at: None, volume: 0 });
            match e {
                weather::Event::Starts(k) => self.voice.weather(k == weather::Kind::Snow),
                weather::Event::Strike => {
                    heard(SPLIT);
                    self.flash = (0.0, 1.3);
                }
                weather::Event::Flash { near } => self.flash = (0.0, if near { 0.9 } else { 0.35 }),
                weather::Event::Thunder { near } => heard(if near { CLAP } else { ROLL }),
                weather::Event::Remark => self.voice.lightning(&mut self.rand),
            }
        }
    }

    /// What the weather looks like now.
    pub fn looks(&self) -> render::Weather {
        let much = |k| if self.weather.kind == k { self.weather.amount() } else { 0.0 };
        // Two strokes, one shortly after the other.
        let stroke = |t: f32| if t >= 0.0 { (-t * 8.0).exp() } else { 0.0 };
        let wind = self.herd.as_ref().map_or([0.0; 3], |h| h.world.wind.now);
        render::Weather {
            gloom: (self.weather.gloom() * 1.15).min(1.0),
            rain: much(weather::Kind::Rain),
            snow: much(weather::Kind::Snow),
            wet: self.wet,
            flash: self.flash.1 * (stroke(self.flash.0) + 0.7 * stroke(self.flash.0 - 0.18)),
            wind: Vec2::new(wind[0] as f32, wind[2] as f32) * METER,
        }
    }

    /// The deer and foxes within so many feet, and the middle of each.
    fn animals(&self, feet: f32) -> Vec<(Sight, Vec3)> {
        let Some(h) = &self.herd else { return Vec::new() };
        let what = |i: usize| match h.world.deer.get(i) {
            Some(d) if d.male => Some(Sight::Buck { alive: d.alive(), points: d.points as i32 }),
            Some(d) => Some(Sight::Doe { alive: d.alive() }),
            None => h.small(i).filter(|&w| h.world.wild[w].kind == Kind::Fox).map(|_| Sight::Fox),
        };
        let near = |d: &Drawn| d.at.truncate().distance(self.cam.eye.truncate()) < feet * FOOT;
        self.drawn.iter().enumerate().filter(|(_, d)| near(d)).filter_map(|(i, d)| Some((what(i)?, d.at + Vec3::Z * if i < h.len() { 14.0 } else { 5.0 }))).collect()
    }

    /// The middle of the nearest tree that a shot from here strikes.
    pub fn tree(&self, scene: &Scene) -> Option<Vec3> {
        let eye = self.cam.eye;
        let ways = (0..90).map(|i| Vec2::from_angle(i as f32 * 4_f32.to_radians()).extend(0.0) * 1600.0);
        let all = ways.filter_map(|way| {
            let to = eye + way;
            let line = Line { from: [eye.x, eye.z, eye.y].map(f64::from), to: [to.x, to.z, to.y].map(f64::from) };
            let (t, trunk) = self.forest.hit(&line)?;
            under_ground(scene, eye, eye + way * t as f32).is_none().then_some(Vec3::new(trunk.x as f32, trunk.z as f32, eye.z))
        });
        all.min_by(|a, b| a.distance(eye).total_cmp(&b.distance(eye)))
    }

    /// Whether a place is in front of the hunter and nothing hides it.
    fn sees(&self, scene: &Scene, at: Vec3, feet: f32) -> bool {
        let (eye, way) = (self.cam.eye, at - self.cam.eye);
        if way.length() > feet * FOOT || way.truncate().angle_to(Vec2::from_angle(self.cam.yaw)).abs() > 30_f32.to_radians() {
            return false;
        }
        // The ground right at the place doesn't count.
        let to = at + Vec3::Z * 2.0;
        let line = Line { from: [eye.x, eye.z, eye.y].map(f64::from), to: [to.x, to.z, to.y].map(f64::from) };
        under_ground(scene, eye, to).is_none() && self.forest.hit(&line).is_none()
    }

    /// Everything in view that is worth a word.
    pub fn sights(&self, scene: &Scene, binoculars: bool) -> Vec<Sight> {
        let feet = TOLD[binoculars as usize];
        let on = |p: Vec2| p.extend(scene.ground(p.x, p.y));
        let signs = self.signs.iter().map(|s| (if s.blood { Sight::Blood } else { Sight::Tracks }, on(s.at)));
        let feet_of = self.herd.iter().flat_map(|h| h.bigfoot()).map(|p| (Sight::Bigfoot, on(p.at)));
        let left = self.left.iter().map(|l| (if l.what == Leaving::Dropping { Sight::Dropping } else { Sight::Scrape }, on(l.at)));
        self.animals(feet).into_iter().chain(signs).chain(left).chain(feet_of).filter(|s| self.sees(scene, s.1, feet)).map(|s| s.0).collect()
    }

    /// The hunter says what is in view.
    fn tell(&mut self, scene: &Scene, binoculars: bool) {
        if let Some(r) = self.range.as_mut().filter(|r| r.shut()) {
            r.steady = !r.steady;
            let text = if r.steady { "Your weapon lies on the window sill and stays still." } else { "Your weapon is in your hands again." };
            return self.say(text);
        }
        if self.voice.is_busy() || self.range.is_some() {
            return;
        }
        let all = self.sights(scene, binoculars);
        let text = self.voice.describe(&all, &mut self.rand).map_or("There is nothing to see here.", Sight::text);
        self.messages.retain(|m| m.0 != text);
        self.say(text);
    }

    /// Leaves footprints.
    fn tread(&mut self, at: Vec2) {
        if self.kit.stand.is_none() && self.air == 0.0 && self.deck.is_none() && self.wading < SHALLOW {
            let stride = if self.velocity.length() > WALK * 1.5 { 25.0 } else { 13.0 };
            self.prints.extend(self.feet.step(at, Foot::Boot, stride, 2.3));
        }
        let Some(h) = &self.herd else { return };
        for (i, w) in self.hooves.iter_mut().enumerate() {
            let to = h.place(i).0;
            // Hind hooves step where the front ones stood.
            self.prints.extend(w.step(to, Foot::Hoof, 7.5, 1.3));
        }
    }

    /// Where the deer came from before the hunt: their prints, and how old they are in seconds.
    pub fn old_trails(&mut self) -> Vec<(Print, f32)> {
        let Some(h) = &self.herd else { return Vec::new() };
        let mut all = Vec::new();
        for i in 0..h.len() {
            let (mut at, yaw) = h.place(i);
            let mut back = yaw + std::f32::consts::PI;
            let mut w = Walker::new(at);
            for k in 0..110 {
                back += (below(&mut self.rand, 200) as f32 - 99.5) / 500.0;
                at += Vec2::from_angle(back) * 7.6;
                // They walked the other way.
                all.extend(w.step(at, Foot::Hoof, 7.5, 1.3).map(|p| (Print { yaw: p.yaw + std::f32::consts::PI, left: !p.left, ..p }, 60.0 + k as f32 * 6.0)));
            }
        }
        all
    }

    fn walk(&mut self, dt: f32, c: &Controls, scene: &Scene) {
        self.crouched = c.crouch;
        let up = !matches!(self.gun.state, State::Down | State::Lower);
        let speed = match () {
            _ if c.crouch => SNEAK,
            _ if c.run && c.walk.x > 0.0 && !c.aim && !c.binoculars => RUN,
            _ if up || c.binoculars => WALK * 0.6,
            _ => WALK,
        };
        let ahead = Vec2::from_angle(self.cam.yaw);
        let wanted = (ahead * c.walk.x - ahead.perp() * c.walk.y).clamp_length_max(1.0) * speed;
        // Stairs are longer than they look from above.
        let steep = self.deck.zip(scene.decks.as_ref()).map_or(0.0, |(z, d)| d.steep(self.cam.eye.truncate().extend(z)));
        let wanted = wanted / (1.0 + steep * steep).sqrt();
        // A ladder takes longer than stairs.
        let wanted = if steep > 3.0 { wanted * 0.45 } else { wanted };
        let wanted = if self.kit.stand.is_some() { Vec2::ZERO } else { wanted };
        // So does the side of a mountain, up or down. What is less steep than 35 degrees is as it was.
        let wanted = if self.deck.is_none() && self.aloft == 0.0 && !self.cheats.has(Cheat::FreeSpace) && wanted != Vec2::ZERO {
            let (at, by) = (self.cam.eye.truncate(), wanted.normalize() * FOOT);
            let (a, b) = (at - by, at + by);
            let rise = (scene.ground(b.x, b.y) - scene.ground(a.x, a.y)).abs() / (2.0 * FOOT);
            wanted * (1.22 / (1.0 + rise * rise).sqrt()).min(1.0)
        } else {
            wanted
        };
        // The deeper the water, the slower.
        let wanted = wanted / (1.0 + 1.6 * self.wading / DEEP);
        let stand = self.cam.eye.z - scene.ground(self.cam.eye.x, self.cam.eye.y) - self.air - self.aloft;
        let high = self.cam.eye.z;
        let dip = self.jump(dt, c);
        // One neither starts nor stops at once, and not at all in the air.
        if self.air == 0.0 {
            self.velocity = self.velocity.lerp(wanted, 1.0 - (-dt * 9.0).exp());
        }
        if self.velocity.length() < 0.5 && wanted == Vec2::ZERO {
            self.velocity = Vec2::ZERO;
        }
        let before = Vec2::new(self.cam.eye.x, self.cam.eye.y);
        let haste = self.cheats.haste();
        let flies = self.cheats.has(Cheat::Wright);
        // Nobody is so high that the way ahead is gone.
        let level = if flies { self.cam.pitch.cos().max(0.1) } else { 1.0 };
        let edge = if self.cheats.has(Cheat::CaddyShack) { -OUTSIDE } else { 600.0 };
        let to = (before + self.velocity * dt * haste * level).clamp(Vec2::splat(edge), Vec2::splat(65200.0 - edge));
        let free = self.cheats.has(Cheat::FreeSpace) || self.aloft > 40.0 * FOOT;
        let feet = self.deck.unwrap_or_else(|| scene.floor(before.x, before.y)).max(scene.ground(before.x, before.y));
        let climbs = scene.decks.as_ref().filter(|_| !free && !flies && self.kit.stand.is_none());
        let climbs = climbs.and_then(|d| d.walk(before.extend(feet), to, scene.ground(to.x, to.y)));
        self.deck = climbs.map(|p| p.z);
        let to = if self.kit.stand.is_some() { before } else if free { to } else { self.solids.past(before, self.trunks.beside(to, 7.0), ROOM) };
        let to = climbs.map_or(to, Vec3::truncate);
        let to = if climbs.is_some() || free || flies {
            self.wading = 0.0;
            to
        } else {
            self.wade(scene, before, to)
        };
        let to = self.range.as_ref().filter(|_| !free).and_then(|r| r.inside(before + self.velocity * dt * haste)).unwrap_or(to);
        let to = match self.nearest().filter(|_| self.cheats.has(Cheat::Circle)) {
            Some((deer, _)) => deer - ahead * BESIDE,
            None => to,
        };
        let gain = match () {
            _ if self.velocity.length() < 1.0 => 6.0,
            _ if speed == RUN && self.cheats.has(Cheat::ShoeDeal) => 0.0,
            _ if speed == RUN => -2.0,
            _ => 2.0,
        };
        self.strength = (self.strength + gain * dt).clamp(0.0, 100.0);
        self.pants -= dt;
        if self.strength < TIRED && self.pants <= 0.0 {
            // Until somebody who has the sound knows better.
            self.pants = 6.0;
            self.noises.push(Noise { sound: PANT, at: None, volume: (self.strength / TIRED * -500.0) as i32 });
        }
        let steps = |bob: f32| (bob / std::f32::consts::PI) as u32;
        let bob = self.bob + if self.air + self.aloft > 0.0 { 0.0 } else { (self.velocity.length() * dt).min(before.distance(to)) * 0.075 };
        if steps(bob) != steps(self.bob) {
            let volume = match () {
                _ if c.crouch => -2200,
                _ if speed == RUN => -300,
                _ => -1100,
            };
            let sound = if self.wading > SHALLOW {
                // Any but the last one, so that no two steps in a row are alike.
                self.waded = (self.waded + 1 + (steps(bob).wrapping_mul(0x9E37_79B1) >> 16) % (WADES - 1)) % WADES;
                self.waded + if self.wading > KNEE { DEEP_WADE } else { WADE }
            } else {
                self.footstep
            };
            self.noises.push(Noise { sound, at: None, volume });
        }
        self.bob = bob;
        // Inside a building, or on its porch, one stands higher.
        let floor = self.deck.unwrap_or_else(|| scene.floor(to.x, to.y)) - scene.ground(to.x, to.y);
        let height = stand - dip + (if c.crouch { CROUCHED } else { self.range.as_ref().map_or(EYES, Range::eyes) } + self.kit.up() + floor - stand) * (1.0 - (-dt * 10.0).exp());
        let stands = scene.ground(to.x, to.y) + height;
        // Who crouches in the water keeps the head and the weapon over it.
        let stands = scene.water(to.x, to.y).map_or(stands, |w| stands.max(w + 5.0));
        if flies {
            let climb = self.velocity.dot(ahead) * self.cam.pitch.sin() * dt * haste;
            self.aloft = (high + climb - stands).clamp(0.0, 1000.0 * FOOT);
        }
        self.cam.eye = to.extend(stands + self.air + self.aloft);
    }

    /// Where one gets to through water, which one can't swim in.
    fn wade(&mut self, scene: &Scene, from: Vec2, to: Vec2) -> Vec2 {
        let depth = |p: Vec2| scene.water(p.x, p.y).map_or(0.0, |w| w - scene.ground(p.x, p.y));
        let here = depth(from);
        let lets = |p: Vec2| depth(p) <= DEEP.max(here);
        let step = to - from;
        let ways = [0.0f32, 0.4, -0.4, 0.8, -0.8, 1.2, -1.2].map(|t| from + Vec2::from_angle(t).rotate(step) * t.cos());
        let to = ways.into_iter().find(|p| lets(*p)).unwrap_or(from);
        if to == from && step.length() > 0.01 && !self.sank {
            self.sank = true;
            self.say("The water is too deep here.");
        }
        self.wading = depth(to);
        if self.wading < DEEP * 0.6 {
            self.sank = false;
        }
        to
    }

    /// Jumps, flies and lands. Returns how far the knees give in at the landing, which deer hear
    /// from farther away than any step.
    fn jump(&mut self, dt: f32, c: &Controls) -> f32 {
        if self.air == 0.0 {
            self.landed += dt;
            if c.jump && self.aloft == 0.0 && self.landed > SETTLE && !c.crouch && !self.range.as_ref().is_some_and(Range::shut) && self.kit.stand.is_none() {
                self.noises.push(Noise { sound: self.footstep, at: None, volume: -900 });
                (self.rise, self.air) = (LEAP, LEAP * dt.max(0.001));
            }
            return 0.0;
        }
        self.air += self.rise * dt - FALL * dt * dt / 2.0;
        self.rise -= FALL * dt;
        if self.air > 0.0 {
            return 0.0;
        }
        (self.air, self.rise, self.landed) = (0.0, 0.0, 0.0);
        self.noises.push(Noise { sound: self.footstep, at: None, volume: 0 });
        if let Some(h) = &mut self.herd {
            let me = &mut h.world.sources[0];
            // A step at a run adds 0.072 at the most.
            me.noise += 0.18;
            me.visibility += 0.06;
        }
        4.0
    }

    /// How fast the hunter goes up or down in a jump.
    pub fn rising(&self) -> f32 {
        self.rise
    }

    /// How high the hunter's feet are.
    pub fn in_the_air(&self) -> f32 {
        self.air
    }

    /// What the deer did.
    fn notice(&mut self) {
        let Some(h) = &mut self.herd else { return };
        for e in std::mem::take(&mut h.events) {
            let at = |i: usize| h.place(i).0;
            match e {
                Event::Track(i) => self.signs.push(Sign { at: at(i), blood: false, age: 0.0, size: 0.0 }),
                Event::Blood(i) => {
                    // 0x41db00
                    let luck = (below(&mut self.rand, 1001) as f32 / 1000.0).powi(2);
                    let size = match (self.cheats.has(Cheat::Friday13), self.cheats.has(Cheat::DeerZilla)) {
                        (false, false) => 1.0 + 2.0 * luck,
                        (false, true) => 3.0 + 5.0 * luck,
                        (true, false) => 6.0,
                        (true, true) => 10.0,
                    };
                    self.signs.push(Sign { at: at(i), blood: true, age: 0.0, size });
                }
                // Droppings lie behind the deer, a scrape is under it (0x41d940, 0x41dc70).
                Event::Dropping(i) => {
                    let yaw = h.place(i).1;
                    let size = 1.0 + below(&mut self.rand, 1001) as f32 / 6000.0;
                    let shrinks = (below(&mut self.rand, 10) + 1) as f32 * 60.0;
                    self.left.push(Left { at: at(i) - Vec2::from_angle(yaw) * 1.5 * FOOT, yaw, what: Leaving::Dropping, age: 0.0, size, shrinks, found: false });
                }
                Event::Scrape(i) => self.left.push(Left { at: at(i), yaw: h.place(i).1, what: Leaving::Scrape, age: 0.0, size: 1.0, shrinks: 0.0, found: false }),
                Event::Call(i, call) => {
                    let p = world(h.world.deer[i].position);
                    self.noises.push(Noise { sound: call as u32, at: Some(p), volume: 0 });
                }
                Event::Wild(i, what) => {
                    let sound = match what {
                        Wildlife::Bark => 0xaf,
                        Wildlife::Running => 0xb0,
                        Wildlife::Caw => 0xae,
                        Wildlife::Howl => 0xb1,
                        Wildlife::Footprint => continue,
                    };
                    // The howl is heard everywhere.
                    let at = Some(world(h.world.wild[i].position)).filter(|_| what != Wildlife::Howl);
                    self.noises.push(Noise { sound, at, volume: 0 });
                }
                Event::Died(i) => {
                    let far = at(i).distance(Vec2::new(self.cam.eye.x, self.cam.eye.y)) / FOOT;
                    let what = name(&h.world.deer[i]);
                    if self.cheats.has(Cheat::Friday13) {
                        self.signs.push(Sign { at: at(i), blood: true, age: 0.0, size: if self.cheats.has(Cheat::DeerZilla) { 10.0 } else { 7.5 } });
                    }
                    self.messages.push((format!("The {what} is down, {far:.0} feet away. Walk up to it and press {{tag}}."), 0.0));
                }
                _ => (),
            }
        }
    }

    /// Droppings shrink with age until nothing is left of them (0x41fc50), so their size tells how
    /// long ago the deer was there.
    fn wither(&mut self, dt: f32) {
        for l in &mut self.left {
            l.age += dt;
            l.shrinks -= dt;
            if l.what == Leaving::Dropping && l.shrinks <= 0.0 {
                l.shrinks = (below(&mut self.rand, 10) + 1) as f32 * 60.0;
                l.size *= 0.75 + below(&mut self.rand, 201) as f32 / 1000.0;
            }
        }
        // The original's droppings begin at 0.6 to 0.7 of their model and end below 0.25.
        self.left.retain(|l| l.size > 0.25 / 0.6);
        for (what, most) in [(Leaving::Dropping, self.droppings), (Leaving::Scrape, SCRAPES)] {
            let mut over = self.left.iter().filter(|l| l.what == what).count().saturating_sub(most);
            self.left.retain(|l| {
                let goes = l.what == what && over > 0;
                over -= goes as usize;
                !goes
            });
        }
    }

    /// Tells what the hunter comes across and how old it is, and keeps it for the map.
    fn find(&mut self, scene: &Scene) {
        let (eye, ahead) = (self.cam.eye, self.cam.forward());
        let seen = |l: &Left| {
            let to = l.at.extend(scene.ground(l.at.x, l.at.y)) - eye;
            l.at.distance(eye.truncate()) < FOUND && to.normalize_or_zero().dot(ahead) > 0.85
        };
        let Some(l) = self.left.iter_mut().find(|l| !l.found && seen(l)) else { return };
        l.found = true;
        let when = match (l.age / 60.0).round() as u32 {
            0 => "less than a minute ago".into(),
            1 => "about a minute ago".into(),
            n => format!("about {n} minutes ago"),
        };
        let text = match l.what {
            Leaving::Dropping => format!("Deer droppings. A deer was here {when}."),
            Leaving::Scrape => format!("A scrape. A deer pawed the ground bare {when}."),
            Leaving::Blood => format!("Blood. A deer was here {when}."),
        };
        self.say(text);
    }

    /// The weapon, the view through it, and the hunter's breath.
    fn handle(&mut self, dt: f32, c: &Controls) {
        self.ready_for = (self.ready_for - dt).max(0.0);
        if c.fire && !c.aim && !c.binoculars {
            self.ready_for = 3.0;
        }
        let up = (c.aim || self.ready_for > 0.0) && !c.binoculars;
        let before = self.fired;
        for d in self.gun.step(dt * 1000.0, Wish { up, fire: c.fire, reload: c.reload }) {
            let me = self.herd.as_mut().map(|h| &mut h.world.sources[0]);
            match (d, me) {
                (Did::Sound(sound), _) => self.noises.push(Noise { sound, at: None, volume: 0 }),
                (Did::Raised, Some(me)) => self.gun.kind.weapon.raise(me),
                (Did::Lowered, Some(me)) => self.gun.kind.weapon.lower(me),
                (Did::Fired, me) => {
                    if let Some(me) = me {
                        self.gun.kind.weapon.sound(me);
                    }
                    self.fire();
                }
                _ => (),
            }
        }

        if self.cheats.has(Cheat::Bandolier) && self.fired > before {
            self.gun.loaded = (self.gun.loaded + 1).min(self.gun.kind.clip);
        }
        let steady = self.gun.state == State::Ready && up;
        let shaken = self.air > 0.0 || self.landed < SETTLE;
        let holds = steady && c.run && self.breath > 0.0 && !shaken;
        self.breath = (self.breath + if holds { -dt } else { dt * 0.7 }).clamp(0.0, BREATH);
        let most = match () {
            _ if self.cheats.has(Cheat::Swig) || self.range.as_ref().is_some_and(|r| r.steady) => 0.0,
            _ if shaken => 0.055,
            _ if self.lean == 1.0 => if holds { 0.0001 } else { 0.0004 },
            _ if holds => 0.0004,
            _ if self.velocity.length() > 5.0 => 0.010,
            _ if self.crouched => 0.0018,
            _ => 0.0038,
        };
        let t = self.seconds;
        let drift = Vec2::new((t * 0.83).sin() + 0.45 * (t * 2.17 + 1.0).sin(), (t * 1.31 + 2.0).sin() + 0.4 * (t * 2.9).sin());
        let sway = if steady { drift * most * 0.7 } else { Vec2::ZERO };
        self.sway = self.sway.lerp(sway, 1.0 - (-dt * 5.0).exp());
        self.kick *= (-dt * 5.0).exp();

        let fov = match () {
            _ if c.binoculars => enlarged(self.glasses),
            _ if self.scoped(c) => enlarged(self.zoom),
            _ if c.aim && self.gun.state != State::Load => narrowed(self.fov, AIMING),
            _ => self.fov,
        };
        // A scope is there at once; the eyes take a moment.
        let quick = if self.scoped(c) || c.binoculars { 22.0 } else { 9.0 };
        self.cam.fov += (fov - self.cam.fov) * (1.0 - (-dt * quick).exp());
    }

    fn fire(&mut self) {
        let v = self.view();
        let (from, way) = (v.eye, v.forward());
        let w = &self.gun.kind.weapon;
        // The original moves the sight by chance and doesn't show it. Here the view moves with
        // the hunter's breath instead, and the shot goes where the sight is.
        let way = self.aims(way);
        let way = [way.x, way.z, way.y].map(f64::from);
        let kind = match w.name {
            _ if !self.gun.kind.firearm => holes::Shot::Arrow,
            // A slug, and round balls.
            _ if w.projectiles == 1 && w.mass < 20.0 => holes::Shot::Bullet(0.15),
            "Flintlock" | ".44 Magnum" => holes::Shot::Bullet(0.115),
            _ => holes::Shot::Bullet(0.09),
        };
        let mut all = w.fire(animals(from), way, way, [0.0; 2], &mut self.rand);
        for p in &mut all {
            let speed = if self.cheats.has(Cheat::BadDream) { CRAWL } else { p.top_speed };
            if self.cheats.has(Cheat::MagicBullet) {
                p.velocity = way;
            }
            let long = p.velocity.iter().map(|v| v * v).sum::<f64>().sqrt();
            p.velocity = p.velocity.map(|v| v / long * speed);
        }
        self.shots.extend(all.into_iter().map(|flight| Shot { flight, number: self.fired, kind, from }));
        self.fired += 1;
        let r = w.recoil as f32;
        let side = below(&mut self.rand, 201) as f32 / 100.0 - 1.0;
        // On the bags it jumps less.
        let r = r * (1.0 - 0.4 * self.leaning());
        self.kick += Vec2::new(side * r * 0.0012, r * 0.0036);
        self.cam.pitch = (self.cam.pitch + r * 0.0006).min(1.4);
        if self.gun.kind.firearm {
            self.smoke = Some(0.0);
        }
    }

    fn fly(&mut self, scene: &Scene, model: Option<&Model>) {
        let wind = self.herd.as_ref().map_or([0.0; 3], |h| h.world.wind.now);
        let mut over = Vec::new();
        for mut s in std::mem::take(&mut self.shots) {
            let (way, slow) = (s.flight.velocity, self.cheats.has(Cheat::BadDream));
            let from = world(s.flight.fly(TICK as f64, wind));
            if slow || self.cheats.has(Cheat::MagicBullet) {
                // Neither gravity nor the air has a hold on it.
                s.flight.velocity = way;
                s.flight.position = std::array::from_fn(|i| animals(from)[i] + way[i] * TICK as f64);
            }
            let to = world(s.flight.position);
            let mut first: Option<(f32, Struck, Option<(usize, bool)>)> = under_ground(scene, from, to).map(|t| {
                let p = from.lerp(to, t);
                (t, if scene.water(p.x, p.y).is_some() { Struck::Water } else { Struck::Ground }, None)
            });
            let line = Line { from: [from.x, from.z, from.y].map(f64::from), to: [to.x, to.z, to.y].map(f64::from) };
            if let Some((t, _)) = self.forest.hit(&line)
                && first.is_none_or(|f| (t as f32) < f.0)
            {
                first = Some((t as f32, Struck::Tree, None));
            }
            if let Some(t) = self.things.iter().filter_map(|b| self.struck_thing(scene, b, from, to)).min_by(f32::total_cmp)
                && first.is_none_or(|f| t < f.0)
            {
                first = Some((t, Struck::Thing, None));
            }
            if let Some((t, i, vital)) = model.and_then(|m| Herd::struck(m, &self.drawn, from, to))
                && first.is_none_or(|f| t < f.0)
            {
                first = Some((t, Struck::Deer, Some((i, vital))));
            }
            if let Some((t, i)) = self.range.as_ref().and_then(|r| r.struck(from, to))
                && first.is_none_or(|f| t < f.0)
                && let Some(r) = &mut self.range
            {
                let at = from.lerp(to, t);
                let (text, aim) = r.hit(i, at);
                self.messages.push((text, 0.0));
                self.struck = s.number;
                self.voice.target(aim, &mut self.rand);
                self.marks.push(Mark { at, what: Struck::Target, age: 0.0 });
                self.hole(scene, at, to - from, Struck::Target, s.kind);
                self.noises.push(Noise { sound: HIT_TARGET, at: None, volume: 0 });
                continue;
            }
            let Some((t, what, deer)) = first else {
                self.follow(to, to - from, 0.2);
                if [to.x, to.y].iter().all(|v| (0.0..65536.0).contains(v)) && s.from.distance(to) < 9000.0 * FOOT {
                    self.shots.push(s);
                } else {
                    over.push(s.number);
                }
                continue;
            };
            let at = from.lerp(to, t);
            self.marks.push(Mark { at, what, age: 0.0 });
            self.hole(scene, at, to - from, what, s.kind);
            // One who flies along sees it strike from a little before.
            self.follow(at - (to - from).normalize_or_zero() * 10.0 * FOOT, to - from, 1.3);
            // Of a load of pellets one hears only the first.
            if what == Struck::Tree && self.last_tree != s.number {
                self.last_tree = s.number;
                let feet = at.distance(self.view().eye) / FOOT;
                // 0x445400
                self.noises.push(Noise { sound: HIT_TREE, at: None, volume: (feet as i32 * -30).max(-10000) });
            }
            if what == Struck::Water && self.last_tree != s.number {
                self.last_tree = s.number;
                self.noises.push(Noise { sound: SPLASH, at: Some(at), volume: 0 });
            }
            let Some(((i, vital), h)) = deer.zip(self.herd.as_mut()) else {
                over.push(s.number);
                continue;
            };
            self.struck = s.number;
            if let Some(w) = h.small(i) {
                let w = &mut h.world.wild[w];
                if w.alive() {
                    w.hit();
                    let what = if w.kind == Kind::Fox { "fox" } else { "crow" };
                    if w.kind == Kind::Fox {
                        self.voice.hit_fox();
                    }
                    self.say(format!("You hit a {what}, {:.0} feet away. It doesn't count.", at.distance(s.from) / FOOT));
                }
                continue;
            }
            if i >= h.len() {
                if let Some(m) = self.marks.last_mut() {
                    m.what = Struck::Decoy;
                }
                self.noises.push(Noise { sound: HIT_DECOY, at: None, volume: 0 });
                self.say("That was your decoy.");
                continue;
            }
            if !h.world.deer[i].alive() {
                continue;
            }
            h.world.hit(i, vital, s.flight.energy());
            if !self.hit.contains(&i) {
                self.hit.push(i);
            }
            if self.last_hit != s.number {
                self.last_hit = s.number;
                self.hits += 1;
                self.voice.hit_deer(vital || !h.world.deer[i].alive(), &mut self.rand);
                let text = format!("Hit{}, {:.0} feet away", if vital { " in the heart or lungs" } else { "" }, at.distance(s.from) / FOOT);
                self.say(text);
            }
        }
        // A shot is over with the last of its pellets.
        over.dedup();
        for n in over {
            if n != self.struck && self.shots.iter().all(|s| s.number != n) {
                self.struck = n;
                self.missed(scene);
            }
        }
    }

    /// Where a line goes into something, which may be a truck that has come down on flat tires.
    fn struck_thing(&self, scene: &Scene, b: &Thing, from: Vec3, to: Vec3) -> Option<f32> {
        let near = b.at.truncate();
        let down = truck::drop(scene, self.tires, near);
        if down == 0.0 {
            return b.hit(from, to);
        }
        let way = (to - from).truncate();
        let on = |t: f32| Vec3::Z * truck::drop(scene, self.tires, (from + (to - from) * t).truncate());
        // Where the line passes the middle, and then where it strikes.
        let t = ((near - from.truncate()).dot(way) / way.length_squared().max(1e-6)).clamp(0.0, 1.0);
        let t = b.hit(from + on(t), to + on(t))?;
        Some(b.hit(from + on(t), to + on(t)).unwrap_or(t))
    }

    /// The hunter's own truck was struck. Whether the hole there is still one.
    fn harm(&mut self, scene: &Scene, (object, corner): (usize, usize), at: Vec3, way: Vec3, seed: f32) -> bool {
        if let Some(k) = truck::wheel(scene, object) {
            let i = &scene.objects[object].1;
            let up = at.z + truck::drop(scene, self.tires, at.truncate()) - i.pos[2];
            let far = at.truncate().distance(Vec2::new(i.pos[0], i.pos[1]));
            if Vec2::new(far, up).length() > truck::RIM && !std::mem::replace(&mut self.leaks[k], true) {
                self.noises.push(Noise { sound: TIRE, at: Some(at), volume: 0 });
                self.say(match self.leaks.iter().filter(|l| **l).count() {
                    1 => "That was a tire of your own truck.",
                    2 => "Two flat tires, and only one spare.",
                    3 => "Three flat tires. Why stop now?",
                    _ => "Four flat tires. It's a long walk home.",
                });
            }
            return true;
        }
        let Some(pane) = truck::pane(scene, object, corner) else { return true };
        let first = (pane.corners[0].0, pane.corners.len());
        if self.gone.contains(&first) {
            return false;
        }
        if pane.kind == truck::Kind::Windshield && !std::mem::replace(&mut self.cracked, true) {
            self.noises.push(Noise { sound: LAMP, at: Some(at), volume: -600 });
            self.say("That was your own windshield.");
            return true;
        }
        let sound = match pane.kind {
            _ if pane.kind.is_window() => WINDOW,
            truck::Kind::Housing => MIRROR,
            _ => LAMP,
        };
        self.noises.push(Noise { sound, at: Some(at), volume: 0 });
        if matches!(pane.kind, truck::Kind::Mirror | truck::Kind::Housing) && !std::mem::replace(&mut self.unlucky, true) {
            self.say("Your own mirror. That's seven years of bad luck.");
        } else if self.gone.is_empty() && !self.cracked {
            self.say("That was your own truck.");
        }
        self.gone.push(first);
        // The next shots go through.
        if let Some(t) = self.things.iter_mut().find(|t| t.object == object) {
            let start = scene.objects[object].0.start as usize;
            pane.corners.chunks_exact(3).for_each(|c| t.faces[(c[0].0 - start) / 3] = [Vec3::ZERO; 3]);
        }
        self.holes.retain(|h| !pane.has(h));
        if pane.kind == truck::Kind::Housing {
            // Its glass breaks now, if it hasn't yet.
            if let Some(g) = pane.glass(scene).filter(|g| !self.gone.contains(&(g.corners[0].0, g.corners.len()))) {
                self.holes.push(Hole::burst(scene, &g, way, seed));
            }
            self.holes.push(Hole::fallen(scene, &pane, way, seed));
        } else {
            self.holes.push(Hole::burst(scene, &pane, way, seed));
        }
        self.smashed.push(pane);
        false
    }

    /// What a shot leaves behind in the new version.
    fn hole(&mut self, scene: &Scene, at: Vec3, way: Vec3, what: Struck, shot: holes::Shot) {
        if scene.growth.is_none() {
            return;
        }
        let seed = below(&mut self.rand, 1000) as f32 / 1000.0;
        let mut new = match what {
            Struck::Tree | Struck::Thing => Hole::new(scene, at + Vec3::Z * truck::drop(scene, self.tires, at.truncate()), way, shot, seed),
            Struck::Ground if shot == holes::Shot::Arrow => vec![Hole::arrow(at, way, 3.0, seed)],
            Struck::Target if shot == holes::Shot::Arrow => vec![Hole::arrow(at, way, 2.5, seed)],
            _ => return,
        };
        if let Some(o) = new.first().and_then(|h| h.object).filter(|_| what == Struck::Thing)
            && !self.harm(scene, o, at, way, seed)
        {
            new.clear();
        }
        self.holes.extend(new);
    }

    /// The view goes along with a shot, if a cheat code says so.
    fn follow(&mut self, eye: Vec3, way: Vec3, seconds: f32) {
        if self.cheats.has(Cheat::DeadEye) {
            let flat = way.truncate().length();
            self.ride = Some((Camera { eye, yaw: way.y.atan2(way.x), pitch: way.z.atan2(flat).clamp(-1.4, 1.4), fov: self.fov, ..self.cam }, seconds));
        }
    }

    /// The last shot struck nothing worth it.
    fn missed(&mut self, scene: &Scene) {
        if let Some(r) = &self.range {
            let v = self.view();
            let aim = if r.near(v.eye, v.forward()) { Aim::Missed } else { Aim::Lost };
            return self.voice.target(aim, &mut self.rand);
        }
        let seen = self.animals(MEANT).iter().any(|a| self.sees(scene, a.1, MEANT));
        self.voice.missed(seen, &mut self.rand);
    }

    /// The nearest deer that is down and in reach.
    pub fn in_reach(&self) -> Option<usize> {
        let h = self.herd.as_ref()?;
        let at = Vec2::new(self.cam.eye.x, self.cam.eye.y);
        (0..h.len()).filter(|&i| h.world.deer[i].lying).map(|i| (i, h.place(i).0.distance(at))).filter(|d| d.1 < REACH).min_by(|a, b| a.1.total_cmp(&b.1)).map(|d| d.0)
    }

    /// The nearest fox or crow that is down and in reach, when no deer is. They can be trophies,
    /// too (0x42e430).
    fn small_in_reach(&self) -> Option<&Wild> {
        let h = self.herd.as_ref().filter(|_| self.in_reach().is_none())?;
        let far = |w: usize| Some(h.small_lies(w)?.distance(self.cam.eye.truncate())).filter(|&d| d < REACH / 2.0);
        let all = h.world.wild.iter().enumerate().filter(|(_, w)| matches!(w.kind, Kind::Fox | Kind::Crow));
        Some(all.filter_map(|(i, w)| Some((far(i)?, w))).min_by(|a, b| a.0.total_cmp(&b.0))?.1)
    }

    /// What can be tagged here, with its weight in pounds.
    pub fn takes(&self) -> Option<(String, f64)> {
        if let Some(w) = self.small_in_reach() {
            return Some((if w.kind == Kind::Fox { "fox" } else { "crow" }.into(), w.weight));
        }
        let d = &self.herd.as_ref()?.world.deer[self.in_reach()?];
        Some((name(d), d.weight))
    }

    fn tag(&mut self) {
        if let Some(r) = &mut self.range {
            r.fresh();
            self.pulled = true;
            self.voice.again();
            return self.say("Fresh targets are up.");
        }
        let time = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |t| t.as_secs() as u32);
        let blank = Trophy { location: String::new(), weapon: String::new(), picture: 0, unknown: 0, time, score: if self.cheats.used { -1 } else { 0 }, points: 0, firearm: self.gun.kind.firearm as u32 };
        if let Some(w) = self.small_in_reach() {
            self.tagged = Some(Trophy { picture: if w.kind == Kind::Fox { FOX } else { CROW }, ..blank });
            return;
        }
        let (Some(i), Some(h)) = (self.in_reach(), &self.herd) else { return };
        let d = &h.world.deer[i];
        self.tagged = Some(Trophy {
            picture: d.antlers as u32,
            score: if self.cheats.used { -1 } else { dh2_game::calls::score(d, self.gun.kind.firearm, &mut self.rand) as i32 },
            points: d.points as u32,
            ..blank
        });
    }

    /// Adds the hunt to what the hunter has done (0x42e430).
    pub fn finish(&self, h: &mut Hunter, weapon: &str) {
        h.hunts += 1;
        h.hours += self.seconds as f64 / 3600.0;
        h.shots += self.fired;
        // Hits of a cheater don't count.
        h.deer_hits += if self.cheats.used { 0 } else { self.hits };
        if let Some(t) = &self.tagged {
            h.trophies.push(Trophy { location: h.map_name.clone(), weapon: weapon.into(), ..t.clone() });
        }
    }
}

/// With "a" or "an": eight and eighteen are said with a vowel.
pub fn one(points: u32) -> String {
    format!("{} {points} point buck", if matches!(points, 8 | 18) { "an" } else { "a" })
}

/// How far the sights of a weapon are off that nobody has sighted in yet, always the same for a
/// hunter: 4 to 9 inches at 100 yards, to the side and up or down.
pub fn unsighted(hunter: &str, weapon: usize) -> Vec2 {
    let mut rand = Rand(hunter.bytes().fold(weapon as u32 + 7, |n, b| n.wrapping_mul(31).wrapping_add(b as u32)));
    let mut one = || (below(&mut rand, 6) + 4) as f32 * if below(&mut rand, 2) == 0 { CLICK } else { -CLICK };
    Vec2::new(one(), one())
}

pub fn name(d: &Deer) -> String {
    if d.male { format!("{} point buck", d.points) } else { "doe".into() }
}

/// Where a line goes under the ground, as a part of its length.
fn under_ground(s: &Scene, from: Vec3, to: Vec3) -> Option<f32> {
    let steps = (from.distance(to) / 6.0).ceil().max(1.0);
    let above = |t: f32| {
        let p = from.lerp(to, t);
        p.z - s.water(p.x, p.y).unwrap_or_else(|| s.ground(p.x, p.y))
    };
    let mut last = (0.0, above(0.0));
    for i in 1..=steps as u32 {
        let t = i as f32 / steps;
        let now = above(t);
        if now < 0.0 {
            return Some(last.0 + (t - last.0) * (last.1 / (last.1 - now)).clamp(0.0, 1.0));
        }
        last = (t, now);
    }
    None
}

/// What stops a bullet: the faces of an object, from its own middle and turned like it.
struct Thing {
    at: Vec3,
    angle: f32,
    /// No corner is farther from the middle.
    reach: f32,
    faces: Vec<[Vec3; 3]>,
    /// Its number in the scene.
    object: usize,
}

fn things(s: &Scene) -> Vec<Thing> {
    let solid = |n: &usize| !s.objects[*n].1.turns() && !s.flats.iter().any(|f| f.1 == *n);
    let of = |n: usize| {
        let (range, i) = &s.objects[n];
        let corners: Vec<Vec3> = s.vertices[range.start as usize..range.end as usize].iter().map(|v| Vec3::new(v.pos[0], v.pos[1], v.pos[2]) * i.size).collect();
        let reach = corners.iter().map(|p| p.length()).fold(0.0, f32::max);
        Thing { at: i.pos.into(), angle: i.angle, reach, object: n, faces: corners.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect() }
    };
    (0..s.objects.len()).filter(solid).map(of).collect()
}

impl Thing {
    /// Where a line first goes into it, as a part of its length.
    fn hit(&self, from: Vec3, to: Vec3) -> Option<f32> {
        let way = to - from;
        let near = ((self.at - from).dot(way) / way.length_squared().max(1e-6)).clamp(0.0, 1.0);
        if from.lerp(to, near).distance(self.at) > self.reach {
            return None;
        }
        let turn = glam::Quat::from_rotation_z(-self.angle);
        let (from, way) = (turn * (from - self.at), turn * way);
        let through = |[a, b, c]: &[Vec3; 3]| {
            let (ab, ac) = (*b - *a, *c - *a);
            let p = way.cross(ac);
            let size = ab.dot(p);
            if size.abs() < 1e-9 {
                return None;
            }
            let q = (from - *a).cross(ab);
            let (u, v, t) = ((from - *a).dot(p) / size, way.dot(q) / size, ac.dot(q) / size);
            (u >= 0.0 && v >= 0.0 && u + v <= 1.0 && (0.0..=1.0).contains(&t)).then_some(t)
        };
        self.faces.iter().filter_map(through).min_by(f32::total_cmp)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wall_stops_a_bullet() {
        // A wall across x, 40 wide and 20 high, turned by a quarter so that it lies across y.
        let c = [Vec3::new(0.0, -20.0, 0.0), Vec3::new(0.0, 20.0, 0.0), Vec3::new(0.0, 20.0, 20.0), Vec3::new(0.0, -20.0, 20.0)];
        let wall = Thing { at: Vec3::new(100.0, 100.0, 5.0), angle: std::f32::consts::FRAC_PI_2, reach: 30.0, object: 0, faces: vec![[c[0], c[1], c[2]], [c[0], c[2], c[3]]] };
        let (from, to) = (Vec3::new(105.0, 0.0, 12.0), Vec3::new(105.0, 200.0, 12.0));
        assert!((wall.hit(from, to).unwrap() - 0.5).abs() < 1e-4);
        assert!((wall.hit(to, from).unwrap() - 0.5).abs() < 1e-4);
        let up = Vec3::Z * 20.0;
        assert_eq!(wall.hit(from + up, to + up), None);
        assert_eq!(wall.hit(from, from.lerp(to, 0.4)), None);
        assert_eq!(wall.hit(from + Vec3::X * 20.0, to + Vec3::X * 20.0), None);
    }

    #[test]
    fn a_scope_enlarges_as_much_as_it_says() {
        let half = |f: f32| (f / 2.0).to_radians().tan();
        assert!((half(FOV) / half(enlarged(3.0)) - 3.0).abs() < 1e-4);
    }
}
