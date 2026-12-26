//! What the deer notice and what they do about it.

use crate::deer::{Deer, Herd, Season, State, Time};
use crate::gait::{self, Clips, Next};
use crate::spawn::{self, Licence, near_herd};
use crate::trace::{Ground, WADES};
use crate::vector::*;
use crate::wild::{self, Around, Kind, Sign, Wild};
use crate::wind::Wind;
use crate::{Rand, below, fraction};
use dh2_formats::animal::Species;
use std::f64::consts::FRAC_PI_2;

/// Something the deer can notice: the hunter, a decoy, a scent, a call. All 0 to 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Source {
    pub position: V,
    pub visibility: f64,
    pub scent: f64,
    pub noise: f64,
    /// How it draws any deer, bucks, and does.
    pub lure: f64,
    pub lure_bucks: f64,
    pub lure_does: f64,
    /// What visibility, scent, noise and the lures go back to. Crouching takes 0.1 off the
    /// first and the third.
    pub rest: [f64; 4],
    /// Milliseconds until the next step back, and from one to the next.
    pub settle_ms: i32,
    pub settle_every: i32,
}

impl Source {
    /// 0x4302c0
    pub fn new(position: V) -> Source {
        Source {
            position,
            visibility: 0.3,
            scent: 0.15,
            noise: 0.3,
            lure: 0.0,
            lure_bucks: 0.0,
            lure_does: 0.0,
            rest: [0.3, 0.15, 0.3, 0.0],
            settle_ms: 0,
            settle_every: 1000,
        }
    }

    /// 0x442100. The original's code says a second between steps, but the running game took
    /// one every half second.
    pub fn hunter(position: V) -> Source {
        Source { scent: 0.3, rest: [0.3, 0.3, 0.3, 0.0], settle_every: 500, ..Source::new(position) }
    }

    /// A decoy of a doe (0x418820).
    pub fn decoy(position: V, season: Season) -> Source {
        let (lure_bucks, lure_does) = if season == Season::Early { (0.6, 0.3) } else { (0.4, 0.2) };
        Source { visibility: 0.0, scent: 0.0, noise: 0.0, rest: [0.0; 4], lure_bucks, lure_does, ..Source::new(position) }
    }

    /// A bag that drips scent on a scrape (0x420f80).
    pub fn drip_bag(position: V, season: Season) -> Source {
        let lure = if season == Season::Early { 0.2 } else { 0.15 };
        Source { visibility: 0.0, scent: 0.0, noise: 0.0, rest: [0.0, 0.0, 0.0, lure], ..Source::new(position) }
    }

    /// After a noise or a movement everything goes back to what it was, step by step (0x4303c0).
    pub fn settle(&mut self, ms: i32) {
        self.settle_ms -= ms;
        if self.settle_ms > 0 {
            return;
        }
        self.settle_ms = self.settle_every;
        let [visibility, scent, noise, lure] = self.rest;
        for (now, rest, down, up, most) in [
            (&mut self.visibility, visibility, 0.95, 1.05, 1.0),
            (&mut self.scent, scent, 0.975, 1.0025, 1.0),
            (&mut self.noise, noise, 0.9, 1.1, 1.0),
            (&mut self.lure, lure, 0.995, 1.005, 0.95),
            (&mut self.lure_bucks, lure, 0.995, 1.005, 0.95),
            (&mut self.lure_does, lure, 0.995, 1.005, 0.95),
        ] {
            if *now > rest {
                *now *= down;
            } else if *now < rest - 0.01 {
                *now *= up;
            }
            *now = now.clamp(0.01, most);
        }
    }
}

/// The hunter's feet: every step is seen and heard (0x442b80).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stride {
    /// How far the leg has swung, in degrees. Half a turn is a step.
    pub swung: f64,
}

impl Default for Stride {
    /// The leg hangs straight down.
    fn default() -> Stride {
        Stride { swung: 90.0 }
    }
}

impl Stride {
    /// The hunter moves on for a moment, at a speed in animals' units a second. True when a
    /// foot came down. The steps are counted by the way that is covered, so standing still
    /// costs nothing, and running is noticed more and more.
    pub fn walk(&mut self, me: &mut Source, seconds: f64, speed: f64, crouched: bool, running: bool) -> bool {
        self.swung += seconds * speed * if crouched { 160.0 } else { 40.0 };
        if self.swung < 180.0 - 1e-6 {
            return false;
        }
        // The rest of the swing is lost, as in the original.
        self.swung = 0.0;
        let way = if crouched { -7 } else { -5 };
        let (heavy, wide) = if running { ((speed * 0.4) as i32, 5) } else { (0, 0) };
        me.noise += ((way + heavy).min(0) + 9) as f64 * 0.008;
        me.visibility += ((way + wide).min(0) + 9) as f64 * (0.04 / 7.0);
        true
    }
}

/// Sounds, by the original's numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum Call {
    /// 0xa2, a buck's grunt.
    Buck = 0xa2,
    /// 0xa3, as it falls.
    Fall = 0xa3,
    Feed = 0xa4,
    /// 0xa7
    Doe = 0xa7,
    Snort1 = 0xab,
    Snort2 = 0xac,
}

/// What happened in a tick that somebody else has to show or play.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Event {
    Call(usize, Call),
    /// It was hit: 0 lightly, 1 badly, 2 mortally.
    Cry(usize, u8),
    Blood(usize),
    Track(usize),
    Dropping(usize),
    Scrape(usize),
    Died(usize),
    /// From one of [`World::wild`].
    Wild(usize, Sign),
}

pub struct World {
    pub rand: Rand,
    pub deer: Vec<Deer>,
    pub herds: Vec<Herd>,
    /// Foxes, crows and Bigfoot, and the timing of the foxes' and crows' pictures.
    pub wild: Vec<Wild>,
    pub wild_clips: [Clips; 2],
    /// The first is the player.
    pub sources: Vec<Source>,
    /// Draw one with [`Wind::new`] for a hunt.
    pub wind: Wind,
    pub season: Season,
    pub time: Time,
    pub clips: Clips,
    /// Units a second.
    pub walk: f64,
    pub run: f64,
    /// How keen the species' senses are.
    pub senses: f64,
    /// Milliseconds between tracks at the least: fewer deer leave more (0x4193d0).
    pub track_every: i32,
    pub ground: Option<Ground>,
    pub events: Vec<Event>,
    pub cheats: Cheats,
    /// Whether what the original meant to do and got wrong works: the rut (see `rut.rs`) and the
    /// choice of a herd's next leader.
    pub lively: bool,
}

/// What cheat codes change about the deer.
#[derive(Debug, Clone, Copy, Default)]
pub struct Cheats {
    /// They notice nothing.
    pub tame: bool,
    /// Everything that can draw them does.
    pub drawn: bool,
    /// They leave much more blood.
    pub gore: bool,
}

/// So long all the deer's tracks together are to last, in milliseconds.
const TRACK_LIFE: i32 = 300_000;
/// How many of them there can be. Worked out from the 600 ms between the tracks of 20 deer.
const TRACKS: i32 = 10_000;
const EDGE: std::ops::Range<f64> = 480.0..7712.0;

fn inside(p: V) -> bool {
    p[0] > EDGE.start && p[0] < EDGE.end && p[2] > EDGE.start && p[2] < EDGE.end
}

impl World {
    /// An empty one, early in the season in the morning, with no wind. The first source is the
    /// player.
    pub fn new(rand: Rand, sources: Vec<Source>, clips: Clips, species: &Species) -> World {
        World {
            rand,
            deer: Vec::new(),
            herds: Vec::new(),
            wild: Vec::new(),
            wild_clips: [Clips::fox([1; gait::COUNT]), Clips::crow([1; gait::COUNT], 1.0)],
            sources,
            wind: Wind::blowing([0.0; 3], [0.0; 3]),
            season: Season::Early,
            time: Time::Morning,
            clips,
            walk: species.walk,
            run: species.run,
            senses: species.senses,
            track_every: 0,
            ground: None,
            events: Vec::new(),
            cheats: Cheats::default(),
            lively: false,
        }
    }

    /// Fills the map with as many deer as its property `DH2-DeerDensity` asks for, and puts them
    /// in herds (0x40b260). Set the season and the player's place first.
    pub fn populate(&mut self, species: &Species, density: f64, licence: Licence) {
        self.populate_all(species, density, licence, &[], false);
    }

    /// The same with other animals: foxes and then crows, each with their species and the map's
    /// property `DH2-FoxDensity` or `DH2-CrowDensity`. In Washington there is a small chance
    /// of Bigfoot (0x40b4e0). Set [`World::wild_clips`] as well.
    pub fn populate_all(
        &mut self,
        species: &Species,
        density: f64,
        licence: Licence,
        others: &[(Kind, Species, f64)],
        washington: bool,
    ) {
        let player = self.player();
        self.deer = (0..spawn::count(species, density))
            .map(|_| spawn::deer(species, self.season, licence, player, &mut self.rand))
            .collect();
        // 0x4193d0, which also draws a number.
        self.rand.roll();
        self.track_every = TRACK_LIFE / (TRACKS / self.deer.len().max(1) as i32).max(1);
        self.track_every = self.track_every.min(5000);
        let mut around = Around {
            rand: &mut self.rand,
            player,
            ground: self.ground.as_ref(),
            clips: &self.clips,
        };
        self.wild.clear();
        for (kind, species, density) in others {
            for _ in 0..spawn::count(species, *density) {
                self.wild.push(wild::new(*kind, Some(species), &mut around));
            }
        }
        if washington && below(around.rand, 100) < 3 {
            self.wild.push(wild::new(Kind::BigFoot, None, &mut around));
        }
        self.herds = spawn::herds(&mut self.deer, self.season, &mut self.rand);
        if let Some(g) = &self.ground {
            for d in &mut self.deer {
                d.position = g.ashore(d.position, WADES);
                d.position[1] = g.height(d.position[0] * 8.0, d.position[2] * 8.0) / 8.0;
            }
        }
    }

    /// One step of the game, `ms` after the last one. `speed` is 1, or more while the player lets time pass quickly.
    pub fn tick(&mut self, ms: i32, speed: f64) {
        for s in &mut self.sources {
            s.settle(ms);
        }
        // Animals move for a tenth of a second at the most, but their times all go on.
        let seconds = (ms as f64 * 0.001).min(0.1);
        let ms = ms * speed as i32;
        for i in 0..self.deer.len() {
            self.tick_deer(i, ms, seconds, speed);
        }
        let mut wild = std::mem::take(&mut self.wild);
        for (i, w) in wild.iter_mut().enumerate() {
            let events = &mut self.events;
            let mut around = Around {
                rand: &mut self.rand,
                player: self.sources[0].position,
                ground: self.ground.as_ref(),
                clips: &self.wild_clips[(w.kind == Kind::Crow) as usize],
            };
            w.tick(ms, seconds, speed, &mut around, |s| events.push(Event::Wild(i, s)));
        }
        self.wild = wild;
        // Without a goal there is no wind at all.
        if self.wind.goal != [0.0; 3] {
            self.wind.tick(ms, &mut self.rand);
        }
    }

    /// 0x4195d0
    pub fn tick_deer(&mut self, i: usize, ms: i32, seconds: f64, speed: f64) {
        self.finish_cry(i, ms);
        self.animate(i, ms);
        let d = &self.deer[i];
        if d.lying {
            return;
        }
        if !d.alive() && d.clip == gait::FALL && d.picture == self.clips.0[gait::FALL].0 - 1 {
            self.deer[i].lying = true;
            return;
        }
        self.bleed(i, ms);
        match self.deer[i].state {
            State::Dead => return,
            State::Wounded => {
                self.deer[i].run_or_walk();
                self.aim_away(i);
            }
            _ => {
                self.sense(i, ms);
                self.look_for_lures(i, ms);
                self.look_for_deer(i, ms);
                self.think(i, ms);
            }
        }
        self.deer[i].breathe(seconds);
        self.walk(i, ms, seconds, speed);
    }

    // --- Senses ---

    /// How well the wind carries a scent from a source: 0 against it, 2 straight along (0x4099a0).
    pub fn scent_carried(&self, i: usize, source: usize) -> f64 {
        length(add(unit(self.wind.now), unit(sub(self.deer[i].position, self.sources[source].position))))
    }

    /// 0x419e70
    fn sense(&mut self, i: usize, ms: i32) {
        let d = &mut self.deer[i];
        d.sense_ms -= ms;
        let careful = d.sense_ms < 1;
        if careful {
            d.sense_ms = below(&mut self.rand, 501) + 500;
        }
        if self.cheats.tame {
            // What runs already calms down.
            if d.state == State::Flee {
                self.choose(i);
            }
            return;
        }
        if d.state == State::Flee {
            return;
        }
        for s in 0..self.sources.len() {
            let from = &self.sources[s];
            let far = distance(from.position, self.deer[i].position);
            if (far < 1000.0 && from.noise >= 0.8)
                || (far < 400.0 && from.visibility >= 0.8)
                || (far < self.scent_carried(i, s) * 500.0 && from.scent >= 0.8)
            {
                self.spook(i, false);
                return;
            }
            if careful && self.notice(i, s) {
                return;
            }
        }
    }

    /// Whether a deer notices a source it could miss (0x419c60).
    fn notice(&mut self, i: usize, s: usize) -> bool {
        let d = &self.deer[i];
        let from = self.sources[s];
        let far = distance(from.position, d.position);
        if d.state == State::Flee || far >= 1650.0 {
            return false;
        }
        let luck = fraction(&mut self.rand);
        let near = match far {
            ..=10.0 => 10.0,
            ..=15.0 => 5.0,
            ..=25.0 => 1.0,
            ..=50.0 => 0.9,
            ..=150.0 => 0.8,
            _ => 1.0 - (far + 350.0) * 0.0005,
        };
        let mut wary = if d.rutting { 0.8 } else { 1.0 };
        if !d.male || d.size < 0.65 {
            wary -= 0.1;
        }
        let keen = (d.size + 0.15) * self.senses * wary * near;
        let scent = self.scent_carried(i, s) * 0.5 * from.scent * keen;
        let sign = (from.visibility * keen).max(from.noise * keen).max(scent);
        if sign > 0.15 && luck <= sign {
            // One time in four it only stops and looks up first.
            let alert = self.rand.roll() & 3 == 0;
            self.spook(i, alert);
            return true;
        }
        false
    }

    /// 0x41bec0
    pub fn spook(&mut self, i: usize, only_alert: bool) {
        let d = &mut self.deer[i];
        if matches!(d.state, State::Flee | State::Wounded | State::Dead) || d.health <= 0.0 {
            return;
        }
        if let Some(s) = d.interest.take() {
            d.ignored.push(s);
        }
        if only_alert && d.state != State::Alerted {
            d.sub = 1;
            d.set(State::Alerted, 0);
            return;
        }
        self.aim_away(i);
        self.flee(i);
        if let Some(l) = self.leader(i)
            && l != i
            && !matches!(self.deer[l].state, State::Flee | State::Wounded)
        {
            self.spook(l, false);
        }
        self.alarm(i);
    }

    /// Every deer within 250 units runs along (0x41b340).
    fn alarm(&mut self, i: usize) {
        // The original keeps this list of deer the other way round.
        for o in (0..self.deer.len()).rev() {
            if o != i
                && !matches!(self.deer[o].state, State::Flee | State::Wounded | State::Dead)
                && distance(self.deer[o].position, self.deer[i].position) < 250.0
            {
                self.flee(o);
                // Meant for the other one, which so may run off the map's edge until it thinks again.
                self.aim_away(i);
            }
        }
    }

    /// Runs from the player (0x41d490).
    fn flee(&mut self, i: usize) {
        let away = unit(sub(self.deer[i].position, self.player()));
        let d = &mut self.deer[i];
        d.interest = None;
        d.target = add(d.position, scale(away, 250.0));
        d.run_or_walk();
        d.set(State::Flee, below(&mut self.rand, 6) + 5);
    }

    /// Heads 250 units from the player, or along with a fleeing leader, turning until that
    /// stays on the map (0x409400).
    fn aim_away(&mut self, i: usize) {
        let mut way = match self.leader(i) {
            Some(l) if l != i && self.deer[l].state == State::Flee => self.deer[l].facing,
            _ => sub(self.deer[i].position, self.player()),
        };
        for turn in 0..32 {
            if turn != 0 {
                way = turned(way, 22.5f64.to_radians());
            }
            way = scale(unit(way), 250.0);
            self.deer[i].target = add(self.deer[i].position, way);
            if inside(self.deer[i].target) && turn < 31 {
                return;
            }
        }
        self.anywhere(i);
    }

    /// 0x41a170
    fn look_for_lures(&mut self, i: usize, ms: i32) {
        let d = &mut self.deer[i];
        d.lure_ms -= ms;
        if d.lure_ms >= 1 {
            return;
        }
        d.lure_ms = below(&mut self.rand, 1001) + 1000;
        if matches!(d.state, State::Flee | State::SeekInterest | State::Alerted) {
            return;
        }
        d.interest = None;
        for s in 0..self.sources.len() {
            self.consider(i, s);
        }
        if let Some(s) = self.deer[i].interest {
            self.investigate(i, s);
        }
    }

    /// Takes an interest in a source if it draws more than what the deer had in mind (0x41a220).
    fn consider(&mut self, i: usize, s: usize) {
        let d = &self.deer[i];
        let from = &self.sources[s];
        if d.interest == Some(s) {
            return;
        }
        let far = distance(from.position, d.position);
        let own = |s: &Source| if d.male { s.lure_bucks } else { s.lure_does };
        let mut by_general = self.cheats.drawn.then_some(true).filter(|_| from.lure.max(own(from)) > 0.0).map(|_| from.lure >= own(from));
        if by_general.is_none() && far < 2000.0 {
            if d.ignored.contains(&s) {
                return;
            }
            let needed = 0.15 + 0.85 * fraction(&mut self.rand);
            let near = if far > 100.0 { 1.0 - far * 0.0005 } else { 1.0 };
            let keen = (if d.rutting { 1.2 } else { 1.0 } + if d.male { 0.0 } else { 0.1 }) * near;
            if keen * from.lure > needed {
                by_general = Some(true);
            } else if keen * own(from) > needed {
                by_general = Some(false);
            }
        }
        if by_general.is_none() && far < 1000.0 {
            // Strong ones never fail.
            if from.lure > 0.8 {
                by_general = Some(true);
            } else if own(from) > 0.8 {
                by_general = Some(false);
            }
        }
        let Some(general) = by_general else { return };
        let strength = |s: &Source| if general { s.lure } else { own(s) };
        if d.interest.is_none_or(|old| strength(from) > strength(&self.sources[old])) {
            self.deer[i].interest = Some(s);
        }
    }

    /// 0x419ff0. The original means to look for the nearest buck and doe here, and from there
    /// start challenges and chases in the rut. But its search (0x41b1e0) begins with a distance
    /// of 999999 and takes a deer only if it is *farther*, so it never finds one, and all that
    /// is left is the random number.
    fn look_for_deer(&mut self, i: usize, ms: i32) {
        let d = &mut self.deer[i];
        d.deer_ms -= ms;
        if d.deer_ms < 1 {
            d.deer_ms = below(&mut self.rand, 1001) + 1000;
            if self.lively {
                self.meet(i);
            }
        }
    }

    // --- Decisions ---

    fn player(&self) -> V {
        self.sources[0].position
    }
    fn leader(&self, i: usize) -> Option<usize> {
        self.deer[i].herd.and_then(|h| self.herds[h].leader)
    }

    fn think(&mut self, i: usize, ms: i32) {
        self.deer[i].timer -= ms;
        let over = self.deer[i].timer < 1;
        match self.deer[i].state {
            State::Flee => {
                self.aim_away(i); // 0x41a770
                if over {
                    self.alarm(i);
                    if distance(self.deer[i].position, self.player()) < 150.0 {
                        self.flee(i);
                    } else {
                        self.choose(i);
                    }
                }
            }
            State::Forage => {
                self.drop(i, ms); // 0x41a800
                if over {
                    self.choose(i);
                }
            }
            State::SeekInterest if over => {
                // 0x41af60
                if let Some(s) = self.deer[i].interest.take() {
                    self.consider(i, s);
                    if self.deer[i].interest.is_some() {
                        self.investigate(i, s);
                        return;
                    }
                }
                self.choose(i);
            }
            State::Alerted if over => self.look_up(i),
            State::Scrape if over => self.scrape_on(i),
            State::ChallengeBuck | State::FleeFromBuck | State::PursueDoe if self.lively => self.rut(i, ms),
            // In the original nothing starts the rut's states or following, so they end at once.
            _ if over => self.choose(i),
            _ => {}
        }
    }

    /// 0x41ae10
    fn look_up(&mut self, i: usize) {
        match self.deer[i].sub {
            0 => {
                if !self.deer[i].calling && self.rand.roll() & 3 == 0 {
                    self.snort(i);
                }
                self.choose(i);
            }
            1 => {
                self.deer[i].sub = 2;
                self.spook(i, false);
            }
            2 => {
                self.deer[i].sub = 3;
                let s = below(&mut self.rand, 3) + 3;
                self.deer[i].set(State::SeekInterest, s);
            }
            _ => {
                if below(&mut self.rand, 3) == 0 {
                    self.call_out(i);
                }
                self.deer[i].sub = 2;
                // Meant as seconds, but set as milliseconds.
                self.deer[i].timer = below(&mut self.rand, 3) + 3;
            }
        }
    }

    /// 0x41a830
    fn scrape_on(&mut self, i: usize) {
        match self.deer[i].sub {
            0 => self.events.push(Event::Scrape(i)),
            1 => self.snort(i),
            2 if self.deer[i].home.is_some() => self.go_home(i),
            2 => self.wander(i),
            _ => {}
        }
        self.choose(i);
    }

    /// 0x41c2a0
    pub(crate) fn choose(&mut self, i: usize) {
        let d = &mut self.deer[i];
        let rand = &mut self.rand;
        d.interest = None;
        let home = d.home.is_some();
        if (d.male && d.rutting && below(rand, 3) == 0) || (home && below(rand, 5) != 0) {
            // 0x41c210
            let what = below(rand, 10);
            d.sub = [0, 0, 0, 0, 2, 2, 2, 2, 1, 1][what as usize];
            let s = if d.sub == 2 { below(rand, 6) + 5 } else { below(rand, 3) + 3 };
            d.set(State::Scrape, s);
            return;
        }
        // The middle of the day is for standing around, the rest also for walking.
        let midday = self.time == Time::Midday;
        let what = below(rand, if midday { 10 } else { 20 });
        let (nibble, graze, short) = if midday { (6, 3, 2) } else { (17, 14, 11) };
        if midday && what > 8 {
            d.sub = 2;
            d.set(State::Forage, (rand.roll() & 15) as i32 + 15);
            self.wander(i);
        } else if !midday && what <= 9 {
            if home {
                self.go_home(i);
                return;
            }
            d.sub = 2;
            let s = if what > 7 { below(rand, 61) + 60 } else { below(rand, 46) + 15 };
            d.set(State::Forage, s);
            self.wander(i);
        } else if d.sub != 2 && what >= nibble {
            d.sub = 5;
            d.set(State::Forage, below(rand, 26) + 5);
        } else if what >= graze {
            d.sub = 4;
            d.set(State::Forage, below(rand, 41) + 5);
        } else {
            d.sub = 0;
            let s = if what == short { below(rand, 5) } else { (rand.roll() & 7) as i32 };
            d.set(State::Alerted, s + 3);
        }
    }

    /// 0x41bfb0
    fn investigate(&mut self, i: usize, s: usize) {
        let d = &mut self.deer[i];
        d.interest = Some(s);
        let far = distance(self.sources[s].position, d.position);
        let rand = &mut self.rand;
        if far > d.size * 500.0 {
            self.approach(i, s);
            self.deer[i].sub = 2;
            let s = below(&mut self.rand, 11) + 10;
            self.deer[i].set(State::SeekInterest, s);
            return;
        }
        if far <= d.size * 50.0 + 10.0 && far <= 100.0 {
            let what = below(rand, 10);
            let seconds = below(rand, 11) + 5;
            match what {
                0 => {
                    d.ignored.push(s);
                    self.choose(i);
                    return;
                }
                1 => {
                    self.sidestep(i, s);
                    self.deer[i].sub = 1;
                }
                2 | 3 => d.sub = 3,
                4 | 5 => d.sub = 4,
                _ => return self.close_in(i, s),
            }
            self.deer[i].set(State::SeekInterest, seconds);
        } else if far <= 100.0 {
            match below(rand, 10) {
                0 => {
                    self.sidestep(i, s);
                    self.deer[i].sub = 1;
                    let s = below(&mut self.rand, 6) + 5;
                    self.deer[i].set(State::SeekInterest, s);
                }
                1 => {
                    d.sub = 3;
                    d.set(State::SeekInterest, (rand.roll() & 3) as i32 + 2);
                }
                2 => {
                    d.sub = 4;
                    d.set(State::SeekInterest, (rand.roll() & 7) as i32 + 3);
                }
                _ => self.close_in(i, s),
            }
        } else {
            self.close_in(i, s);
        }
    }

    fn close_in(&mut self, i: usize, s: usize) {
        self.approach_upwind(i, s);
        self.deer[i].sub = 0;
        let s = below(&mut self.rand, 6) + 5;
        self.deer[i].set(State::SeekInterest, s);
    }

    // --- Where to ---

    fn go_home(&mut self, i: usize) {
        let d = &mut self.deer[i];
        d.sub = 2;
        d.set(State::Forage, below(&mut self.rand, 46) + 15);
        self.aim_home(i);
    }

    /// Somewhere within 4000 units of its home (0x409060).
    fn aim_home(&mut self, i: usize) {
        let home = self.deer[i].home.unwrap_or(self.deer[i].position);
        for _ in 0..99 {
            let x = home[0] - 4000.0 + 8000.0 * fraction(&mut self.rand);
            let z = home[2] - 4000.0 + 8000.0 * fraction(&mut self.rand);
            self.deer[i].target = [x, 0.0, z];
            if inside(self.deer[i].target) {
                return;
            }
        }
        // The hundredth try isn't looked at.
        self.rand.roll();
        self.rand.roll();
        self.anywhere(i);
    }

    /// 0x408cd0. A deer in a herd first picks a place near its leader, and unless the herd has
    /// a lone buck the original then forgets it.
    fn anywhere(&mut self, i: usize) {
        if let Some(h) = self.deer[i].herd {
            let herd = &self.herds[h];
            if herd.leader.is_some_and(|l| l != i) {
                near_herd(herd, &self.deer, 3.0, &mut self.rand);
            }
            if herd.buck.is_some_and(|b| b != i) {
                self.deer[i].target = near_herd(herd, &self.deer, 50.0, &mut self.rand);
                return;
            }
        }
        let z = below(&mut self.rand, 7233) + 480;
        let x = below(&mut self.rand, 7233) + 480;
        self.deer[i].target = [x as f64, 0.0, z as f64];
    }

    /// How far to go next, by season, time and company (0x41afe0).
    fn wander(&mut self, i: usize) {
        let herd = self.deer[i].herd.is_some();
        let rand = &mut self.rand;
        let (mut lo, mut hi) = match (self.season, self.time, herd) {
            (Season::Early, Time::Morning, true) => (10, 20),
            (Season::Early, Time::Morning, false) if rand.roll() & 7 == 0 => (100, 500),
            (Season::Early, Time::Morning, false) => (10, 25),
            (Season::Early, Time::Midday, _) => (10, 100),
            (Season::Early, Time::Evening, true) => (5, 15),
            (Season::Early, Time::Evening, false) => (10, 25),
            (Season::Rut, Time::Morning, true) => (1, 15),
            (Season::Rut, Time::Morning, false) => (100, 500),
            (Season::Rut, Time::Midday, _) => (50, 100),
            (Season::Rut, Time::Evening, true) => (1, 15),
            (Season::Rut, Time::Evening, false) => (5, 25),
            (Season::Late, Time::Morning, false) if below(rand, 50) == 0 => (100, 500),
            (Season::Late, Time::Morning, false) => (10, 25),
            (Season::Late, Time::Evening, false) => (1, 10),
            (Season::Late, ..) => (1, 15),
        };
        if self.season == Season::Late {
            // Multiplied by itself as well, so late in the year a small deer goes far.
            let small = 1.0 - self.deer[i].size;
            hi *= (hi as f64 * small) as i32;
            lo *= (lo as f64 * small) as i32;
        }
        let far = if lo < hi { below(rand, (hi - lo + 1) as u32) + lo } else { 0 };
        self.aim_somewhere(i, far as f64);
    }

    /// 0x409090. In a herd the distance doesn't matter: the leader hardly moves, and the
    /// others keep close to it.
    fn aim_somewhere(&mut self, i: usize, far: f64) {
        if let Some(h) = self.deer[i].herd {
            let herd = &self.herds[h];
            let range = match herd.leader {
                Some(l) if l == i => 4.5,
                Some(_) => 3.0,
                None if herd.buck.is_some_and(|b| b != i) => 50.0,
                None => return,
            };
            self.deer[i].target = near_herd(herd, &self.deer, range, &mut self.rand);
            return;
        }
        for _ in 0..99 {
            // A whole number of radians, turned the other way round than elsewhere.
            let way = turned(self.deer[i].facing, -(self.rand.roll() as f64));
            self.deer[i].target = add(self.deer[i].position, scale(unit(way), far));
            if inside(self.deer[i].target) {
                return;
            }
        }
        self.rand.roll();
        self.anywhere(i);
    }

    /// Roughly towards something far off, 100 to 1000 units (0x41b450).
    fn approach(&mut self, i: usize, s: usize) {
        let angle = -0.31415926535 + fraction(&mut self.rand) * 0.6283185307;
        let mut way = turned(sub(self.sources[s].position, self.deer[i].position), angle);
        let far = length(way);
        if far > 1000.0 {
            way = scale(unit(way), 1000.0);
        } else if far < 100.0 {
            way = scale(unit(way), 100.0);
        }
        self.deer[i].target = add(self.deer[i].position, way);
    }

    /// Towards something, and from near by to where the wind blows from it (0x41b620).
    fn approach_upwind(&mut self, i: usize, s: usize) {
        let (to, from) = (self.sources[s].position, self.deer[i].position);
        let mut way = sub(to, from);
        if distance(to, from) < 300.0 {
            let downwind = scale(self.wind.now, 0.5);
            let angle = -1.0471975511666667 + fraction(&mut self.rand) * 2.0943951023333334;
            way = add(turned(downwind, angle), way);
        }
        if length(way) > 1000.0 {
            way = scale(unit(way), 1000.0);
        }
        self.deer[i].target = add(from, way);
    }

    /// 10 to 30 units to one side (0x41b840).
    fn sidestep(&mut self, i: usize, s: usize) {
        let side = if self.rand.roll() & 1 == 0 { FRAC_PI_2 } else { -FRAC_PI_2 };
        let angle = -0.6283185307 + fraction(&mut self.rand) * 1.2566370614 + side;
        let far = 10.0 + fraction(&mut self.rand) * 20.0;
        let way = turned(sub(self.sources[s].position, self.deer[i].position), angle);
        self.deer[i].target = add(self.deer[i].position, scale(unit(way), far));
    }

    // --- Moving ---

    /// 0x41a4e0
    fn walk(&mut self, i: usize, ms: i32, seconds: f64, speed: f64) {
        let d = &mut self.deer[i];
        if !matches!(d.clip, gait::RUN | gait::WALK | gait::TROT | gait::STEP) {
            d.step = [0.0; 3];
            return;
        }
        if let Some(g) = &self.ground {
            d.target = g.around_water(d.position, d.facing, d.target, WADES);
        }
        d.facing = turned_to(d.facing, d.position, d.target, speed);
        // 0x408720
        let pace = match d.clip {
            gait::RUN => self.run,
            gait::WALK => self.walk,
            gait::TROT => (self.run - self.walk) * 0.5 + self.walk,
            _ => self.walk * 0.5,
        };
        d.step = scale(unit(d.facing), seconds * speed * pace * d.health.max(0.5));
        d.position = add(d.position, d.step);
        if let Some(g) = &self.ground {
            d.position[1] = g.height(d.position[0] * 8.0, d.position[2] * 8.0) / 8.0;
        }
        // 0x419440
        d.track_distance -= length(d.step) * speed;
        d.track_ms -= ms;
        if d.track_ms < 1 && d.track_distance <= 0.0 {
            d.track_ms = self.track_every;
            d.track_distance = 1.0 + 0.5 * fraction(&mut self.rand);
            if d.state != State::Scrape {
                self.events.push(Event::Track(i));
            }
        }
        // 0x409670
        let d = &self.deer[i];
        if distance(d.position, d.target) < length(d.step) * speed * 5.0 {
            match (d.state, d.interest) {
                (State::Flee, _) => self.aim_away(i),
                (State::SeekInterest, Some(s)) => self.approach_upwind(i, s),
                (State::Forage | State::Alerted | State::LookAround | State::Wounded, _) => self.wander(i),
                _ => {}
            }
        }
    }

    /// Shows the next picture when it's time, and chooses the next movement after the last one.
    fn animate(&mut self, i: usize, ms: i32) {
        let d = &mut self.deer[i];
        if d.lying {
            return;
        }
        d.picture_ms -= ms;
        if d.picture_ms > 0 {
            return;
        }
        d.picture += if d.backwards { -1 } else { 1 };
        if d.picture < 0 || d.picture >= self.clips.0[d.shown].0 {
            let (state, sub, clip, back) = (d.state as u32, d.sub, d.clip, d.backwards);
            // 0x41e650
            let (to, back, last) = match gait::next(state, sub, clip) {
                Next::Play(n) => (n, false, false),
                Next::Back(n) => (n, true, false),
                Next::Return if back => (gait::STAND, false, false),
                Next::Return => (clip, true, true),
                Next::Hold => (clip, false, true),
            };
            if to != clip {
                self.change(i, to);
            }
            let d = &mut self.deer[i];
            (d.clip, d.shown, d.backwards) = (to, to, back);
            d.picture = if last { self.clips.0[to].0 - 1 } else { 0 };
        }
        let d = &mut self.deer[i];
        // 0x41e650 means a hurt deer's pictures to stay longer, but 0x40a920 then sets the time
        // again.
        d.picture_ms = self.clips.time(d.shown, d.picture);
    }

    /// The sounds a new movement brings (0x41bc50).
    fn change(&mut self, i: usize, to: usize) {
        let d = &self.deer[i];
        let sub = d.sub;
        match to {
            gait::FEED | 5 => self.events.push(Event::Call(i, Call::Feed)),
            6 if sub <= 2 && !d.calling && self.rand.roll().is_multiple_of([4, 2, 3][sub as usize]) => self.snort(i),
            6 if (3..=5).contains(&sub) && below(&mut self.rand, 3) == 0 => self.call_out(i),
            7 if !d.calling && below(&mut self.rand, 3) == 0 => self.call_out(i),
            gait::FALL => self.events.push(Event::Call(i, Call::Fall)),
            _ => {}
        }
    }

    fn snort(&mut self, i: usize) {
        let call = if self.rand.roll() & 1 == 0 { Call::Snort2 } else { Call::Snort1 };
        self.events.push(Event::Call(i, call));
    }
    fn call_out(&mut self, i: usize) {
        let call = if self.deer[i].male { Call::Buck } else { Call::Doe };
        self.events.push(Event::Call(i, call));
    }

    /// 0x41a6e0
    fn drop(&mut self, i: usize, ms: i32) {
        let d = &mut self.deer[i];
        d.dropping_ms -= ms;
        if d.dropping_ms < 1 {
            d.dropping_ms = (below(&mut self.rand, 6) + 3) * 60000;
            d.dropping_ms += below(&mut self.rand, 60001);
            self.events.push(Event::Dropping(i));
        }
    }

    // --- Being hit ---

    /// A bullet or arrow struck (0x41dec0). `vital`: in the heart and lungs.
    pub fn hit(&mut self, i: usize, vital: bool, energy: f64) {
        if !self.deer[i].alive() {
            return;
        }
        self.spook(i, false);
        let mut damage = (energy * 0.005).clamp(0.05, 0.75);
        let luck = |rand: &mut Rand, n| below(rand, n) + 1;
        let bad = if vital {
            if luck(&mut self.rand, 10) < 7 {
                damage = 1.0;
            }
            true
        } else {
            luck(&mut self.rand, 100) < 11
        };
        self.wound(i, damage, bad);
        self.deer[i].cry.get_or_insert((750, 0.0)).1 += damage;
    }

    /// 0x419aa0
    fn wound(&mut self, i: usize, damage: f64, bad: bool) {
        let d = &mut self.deer[i];
        d.health -= damage;
        d.weaken_ms = 0;
        if d.health < 0.75 || bad {
            d.bleeding = Some((below(&mut self.rand, 31) + 30) * 1000);
            d.set(State::Wounded, 0);
        } else {
            d.bleeding = Some((below(&mut self.rand, 6) + 5) * 1000);
            self.flee(i);
        }
        self.drop_blood(i);
        self.deer[i].drip_ms = 750;
    }

    /// 0x41db00
    fn drop_blood(&mut self, i: usize) {
        // Which of the two pictures it is, and its size.
        self.rand.roll();
        self.rand.roll();
        self.events.push(Event::Blood(i));
    }

    /// 0x4197c0
    fn bleed(&mut self, i: usize, ms: i32) {
        let player = self.player();
        let d = &mut self.deer[i];
        if d.state == State::Wounded {
            d.weaken_ms -= ms;
            if d.weaken_ms < 1 {
                d.weaken_ms = ((d.health * 1000.0) as i32).max(500);
                d.health *= 0.95;
                let near = distance(d.position, player);
                if d.clip == gait::RUN && near > 150.0 {
                    d.clip = gait::WALK;
                } else if d.clip == gait::WALK && near < 150.0 {
                    d.clip = gait::RUN;
                }
                self.aim_away(i);
            }
        }
        if self.deer[i].health <= 0.1 && self.deer[i].alive() {
            self.die(i);
        }
        let d = &mut self.deer[i];
        if let Some(left) = &mut d.bleeding {
            *left -= ms;
            if *left < 1 {
                d.bleeding = None;
                return;
            }
            d.drip_ms -= ms;
            if d.drip_ms < 0 {
                d.drip_ms = if self.cheats.gore { 500 } else { ((d.health * 2000.0) as i32).max(500) };
                if self.cheats.gore || below(&mut self.rand, 3) == 0 {
                    self.drop_blood(i);
                }
            }
        }
    }

    /// 0x419a00
    fn die(&mut self, i: usize) {
        let d = &mut self.deer[i];
        d.health = 0.0;
        d.set(State::Dead, 0);
        d.sub = 0;
        if let Some(h) = d.herd {
            if self.lively {
                self.herds[h].members.retain(|&m| m != i);
            }
            self.herds[h].leave(i, &mut self.deer);
        }
        self.events.push(Event::Died(i));
    }

    /// 0x419530
    fn finish_cry(&mut self, i: usize, ms: i32) {
        let d = &mut self.deer[i];
        if let Some((left, damage)) = &mut d.cry {
            *left -= ms;
            if *left < 0 {
                let how = if *damage >= 0.9 || d.state == State::Dead { 2 } else { (*damage >= 0.5) as u8 };
                d.cry = None;
                self.events.push(Event::Cry(i, how));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SPECIES: Species = Species {
        weight: [80, 375],
        males: 50,
        crowding: 100,
        senses: 0.9,
        walk: 0.89,
        run: 15.65,
        other: 0.0,
        unknown: [0; 10],
        turning: 0.1,
    };
    const PLAYER: V = [4000.0, 0.0, 4000.0];
    const TICK: i32 = 33;

    fn empty(seed: u32) -> World {
        let pictures = [1, 7, 9, 0, 2, 1, 3, 3, 5, 0, 0, 2, 1, 1, 0];
        World::new(Rand(seed), vec![Source::hunter(PLAYER)], Clips::new(pictures, SPECIES.run), &SPECIES)
    }

    #[test]
    fn alarmed_deer_run_from_the_player_and_not_after_their_leader() {
        let mut w = empty(3);
        for x in [4000.0, 4100.0, 4200.0] {
            w.deer.push(Deer { position: [x, 0.0, 4500.0], ..Deer::blank() });
        }
        w.herds.push(Herd { capacity: 3, ..Default::default() });
        for i in 0..3 {
            w.herds[0].members.push(i);
            w.deer[i].herd = Some(0);
        }
        w.herds[0].leader = Some(0);
        w.spook(0, false);
        for d in &w.deer {
            assert_eq!(d.state, State::Flee);
            let away = scale(unit(sub(d.position, PLAYER)), 250.0);
            assert!(length(sub(d.target, add(d.position, away))) < 1e-9);
        }
    }

    /// A world with one deer so far north of the player.
    fn one(seed: u32, far: f64) -> World {
        let mut w = empty(seed);
        let both = Licence { bucks: true, does: true };
        let mut d = spawn::deer(&SPECIES, Season::Early, both, PLAYER, &mut w.rand);
        d.position = [PLAYER[0], 0.0, PLAYER[2] + far];
        w.deer.push(d);
        w
    }

    fn run(w: &mut World, seconds: f64) {
        for _ in 0..(seconds * 1000.0) as i32 / TICK {
            w.tick(TICK, 1.0);
        }
    }

    #[test]
    fn a_shot_near_by_makes_a_deer_run_away() {
        for seed in 0..50 {
            let mut w = one(seed, 200.0);
            w.sources[0].noise = 1.0;
            w.tick(TICK, 1.0);
            assert_eq!(w.deer[0].state, State::Flee);
            run(&mut w, 12.0);
            assert!(distance(w.deer[0].position, PLAYER) > 230.0, "seed {seed}");
        }
    }

    #[test]
    fn a_deer_far_off_hears_nothing() {
        for seed in 0..50 {
            let mut w = one(seed, 1700.0);
            for _ in 0..100 {
                w.sources[0].noise = 1.0;
                w.tick(TICK, 1.0);
                assert_ne!(w.deer[0].state, State::Flee);
            }
        }
    }

    /// How visible and loud the hunter is after half a minute on the move.
    fn after(speed: f64, crouched: bool, running: bool) -> (f64, f64) {
        let (mut me, mut stride) = (Source::hunter(PLAYER), Stride::default());
        if crouched {
            (me.rest[0], me.rest[2]) = (0.2, 0.2);
        }
        for _ in 0..30 * 60 {
            stride.walk(&mut me, 1.0 / 60.0, speed, crouched, running);
            me.settle(17);
        }
        (me.visibility, me.noise)
    }

    #[test]
    fn who_runs_is_noticed_and_who_creeps_is_not() {
        let (seen, heard) = after(5.0, false, false);
        assert!((0.27..0.4).contains(&seen) && (0.27..0.37).contains(&heard), "{seen} {heard}");
        let (seen, heard) = after(12.5, false, true);
        assert!(seen > 0.8 && heard > 0.6, "{seen} {heard}");
        let (seen, heard) = after(2.5, true, false);
        assert!(seen < 0.31 && heard < 0.26, "{seen} {heard}");
    }

    #[test]
    fn noise_dies_down_to_the_usual() {
        // As recorded from the running game after a shot: 1, 0.9, 0.81...
        let mut s = Source::hunter(PLAYER);
        s.noise = 1.59;
        let mut seen = Vec::new();
        for _ in 0..4 {
            s.settle(500);
            seen.push((s.noise * 1000.0).round() as i32);
        }
        assert_eq!(seen, [1000, 900, 810, 729]);
        (0..100).for_each(|_| s.settle(500));
        assert!((s.noise - 0.3).abs() < 0.04);
    }

    #[test]
    fn a_wounded_deer_weakens_and_falls() {
        // The running game's deer lived 8.6 seconds after a hit that left it a quarter of its
        // health, and lost a twentieth every half second.
        let mut w = one(3, 13.0);
        w.wound(0, 0.75, false);
        assert_eq!(w.deer[0].state, State::Wounded);
        let mut lived = 0;
        while w.deer[0].alive() {
            w.tick(TICK, 1.0);
            lived += TICK;
        }
        assert!((8000..9500).contains(&lived), "{lived}");
        run(&mut w, 3.0);
        assert!(w.deer[0].lying && w.deer[0].clip == gait::FALL && w.deer[0].picture == 4);
        assert!(w.events.contains(&Event::Died(0)));
        let place = w.deer[0].position;
        run(&mut w, 10.0);
        assert_eq!(w.deer[0].position, place);
    }

    #[test]
    fn six_hits_in_ten_to_the_heart_kill_at_once() {
        let killed = (0..2000u32)
            .filter(|&n| {
                let mut w = one(n.wrapping_mul(7919), 100.0);
                w.hit(0, true, 100.0);
                w.deer[0].health <= 0.0
            })
            .count();
        assert!((1100..1300).contains(&killed), "{killed}");
    }

    #[test]
    fn a_herd_runs_together_and_loses_its_dead() {
        let mut w = empty(5);
        for i in 0..3 {
            let mut d = spawn::deer(&SPECIES, Season::Early, Licence { bucks: false, does: true }, PLAYER, &mut w.rand);
            d.position = [4000.0 + i as f64 * 5.0, 0.0, 4300.0];
            w.deer.push(d);
        }
        w.herds.push(Herd { capacity: 5, ..Default::default() });
        for i in 0..3 {
            w.herds[0].join(i, 0, &mut w.deer);
        }
        w.spook(1, false);
        assert!(w.deer.iter().all(|d| d.state == State::Flee));
        w.hit(2, false, 1e9);
        w.deer[2].health = 0.05;
        w.tick(TICK, 1.0);
        assert!(!w.deer[2].alive());
        assert_eq!((w.herds[0].members.clone(), w.deer[2].herd), (vec![0, 1], None));
    }

    /// Hours of every season and time of day, with a hunter who now and then shoots.
    #[test]
    fn deer_live_long_and_stay_on_the_map() {
        for (n, season) in [Season::Early, Season::Rut, Season::Late].into_iter().enumerate() {
            for time in [Time::Morning, Time::Midday, Time::Evening] {
                let mut w = empty(77 + n as u32);
                (w.season, w.time, w.wind) = (season, time, Wind::blowing([3.0, 0.0, 1.0], [3.0, 0.0, 1.0]));
                w.populate(&SPECIES, 0.1, Licence { bucks: true, does: true });
                assert_eq!(w.deer.len(), 25);
                let mut moved = 0.0;
                for t in 0..20_000 {
                    if t % 2000 == 0 {
                        w.sources[0].noise = 1.0;
                        w.sources[0].position = w.deer[t / 2000].position;
                    }
                    w.tick(TICK, 1.0);
                    w.events.clear();
                    for d in &w.deer {
                        moved += length(d.step);
                        // A fleeing one can run a little past the edge before it turns.
                        assert!(d.position.iter().all(|v| v.is_finite()));
                        assert!([d.position[0], d.position[2]].iter().all(|v| (0.0..8192.0).contains(v)), "{d:?}");
                        assert!(d.alive() && (length(d.facing) - 1.0).abs() < 1e-6);
                        assert!((0..w.clips.0[d.clip].0).contains(&d.picture));
                    }
                }
                assert!(moved > 1000.0, "{season:?} {time:?} {moved}");
            }
        }
    }
}
