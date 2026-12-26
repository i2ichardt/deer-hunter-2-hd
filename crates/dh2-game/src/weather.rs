//! Rain and snow: when they come, how hard they fall, and the thunder in the rain (0x44e300 to
//! 0x451940).

use crate::{Rand, fraction};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Rain = 1,
    Snow = 2,
}

/// What happened that somebody has to show, play or say.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    /// The first drops or flakes fall.
    Starts(Kind),
    /// Lightning strikes close by: the flash and the crack come at once.
    Strike,
    /// Thunder, from near or from far away.
    Thunder { near: bool },
    /// Lightning that is seen before its thunder is heard. The original has none of these: there
    /// it only thunders.
    Flash { near: bool },
    /// The hunter says something about the lightning.
    Remark,
}

/// Levels of strength, from 1.
pub const LEVELS: i32 = 5;
/// How many drops or flakes there are at the least and at the most, before the original's view
/// multiplies them. Only their ratio matters here.
const DROPS: std::ops::RangeInclusive<i32> = 16..=48;
const LEVEL_EVERY: i32 = 45_000;
/// So long before the end it falls softly.
const ENDING: i32 = 60_000;
const NEVER: i32 = i32::MAX;

#[derive(Debug, Clone, PartialEq)]
pub struct Weather {
    can: Vec<Kind>,
    /// What falls, or fell last.
    pub kind: Kind,
    /// Whether it is to fall: that begins when the light has faded.
    wet: bool,
    /// Until it is decided whether that changes.
    decide: i32,
    /// How bright the day is, from 1 down to 0.7, what it changes to, and by how much each
    /// millisecond.
    light: f64,
    goal: f64,
    pace: f64,
    level: i32,
    level_in: i32,
    drops: i32,
    drop_in: i32,
    /// Until something is due.
    storm: i32,
    strike: i32,
    remark: i32,
    thunder: i32,
    near: bool,
    flashed: bool,
    /// It changes every minute (a cheat code).
    quick: bool,
}

/// How long before its thunder lightning is seen, in milliseconds.
fn ahead(near: bool) -> i32 {
    if near { 700 } else { 3200 }
}

/// A random number from 0 to `n` - 1.
fn below(rand: &mut Rand, n: i32) -> i32 {
    crate::below(rand, n.max(1) as u32)
}

fn minutes(rand: &mut Rand, least: i32, choices: i32) -> i32 {
    (below(rand, choices) + least) * 60_000
}

impl Weather {
    /// Dry at first, as every hunt of the original begins.
    pub fn new(can: &[Kind], rand: &mut Rand) -> Weather {
        Weather {
            can: can.to_vec(),
            kind: can.first().copied().unwrap_or(Kind::Rain),
            wet: false,
            decide: minutes(rand, 5, 10),
            light: 1.0,
            goal: 1.0,
            pace: 0.0,
            level: 1,
            level_in: LEVEL_EVERY,
            drops: 0,
            drop_in: 0,
            storm: 0,
            strike: NEVER,
            remark: NEVER,
            thunder: NEVER,
            near: false,
            flashed: false,
            quick: false,
        }
    }

    /// One that has been going on for a while. The original has no such beginning.
    pub fn going_on(kind: Kind, level: i32, rand: &mut Rand) -> Weather {
        let mut w = Weather::new(&[kind], rand);
        w.level = level.clamp(1, LEVELS);
        (w.wet, w.drops) = (true, w.wanted());
        w.darken(rand);
        w.light = w.goal;
        w.storm = w.quiet();
        w
    }

    /// Lets it rain or snow in five seconds, for twenty minutes (0x44e850).
    pub fn begin(&mut self, kind: Kind, rand: &mut Rand) {
        if self.can.is_empty() {
            self.can = vec![kind];
        }
        if self.kind != kind {
            self.drops = 0;
        }
        (self.kind, self.wet, self.decide) = (kind, true, 1_200_000);
        (self.level, self.level_in) = (3, LEVEL_EVERY);
        self.darken(rand);
        self.pace = (self.goal - self.light) / 5000.0;
    }

    /// Lets it clear up (0x44eef0).
    pub fn stop(&mut self) {
        (self.wet, self.goal, self.pace) = (false, 1.0, 0.3 / 20_000.0);
    }

    /// Lets it change every minute, or not any more. Then every place has rain and snow (0x44e8f0).
    pub fn hurry(&mut self, quick: bool) {
        self.quick = quick;
        if quick {
            self.can = vec![Kind::Rain, Kind::Snow];
            self.decide = self.decide.min(5000);
        }
    }

    /// How much falls, from 0 to 1.
    pub fn amount(&self) -> f32 {
        self.drops as f32 / *DROPS.end() as f32
    }

    /// How far the day has darkened, from 0 to 1.
    pub fn gloom(&self) -> f32 {
        ((1.0 - self.light) / 0.3) as f32
    }

    /// The sound of the rain and its volume in hundredths of a decibel: heavy or light.
    pub fn sound(&self) -> Option<(bool, i32)> {
        (self.kind == Kind::Rain && self.drops > 0).then(|| (self.level > 3, (self.amount() * 2500.0) as i32 - 2500))
    }

    fn wanted(&self) -> i32 {
        let (least, most) = (*DROPS.start(), *DROPS.end());
        (most - least) * self.level / LEVELS + least
    }

    fn darken(&mut self, rand: &mut Rand) {
        self.goal = (0x46 + below(rand, 10)) as f64 / 100.0;
    }

    fn quiet(&self) -> i32 {
        30_000 - 2500 * self.level
    }

    /// Lets time pass.
    pub fn tick(&mut self, ms: i32, rand: &mut Rand) -> Vec<Event> {
        let mut events = Vec::new();
        if self.can.is_empty() {
            return events;
        }
        self.decide -= ms;
        if self.decide <= 0 {
            self.decide = if self.quick { 60_000 } else { minutes(rand, 5, 10) };
            if self.quick || below(rand, 2) == 0 {
                self.wet = !self.wet;
                if self.wet {
                    self.kind = self.can[below(rand, self.can.len() as i32) as usize];
                    (self.level, self.level_in) = (1, LEVEL_EVERY);
                    self.darken(rand);
                } else {
                    self.goal = 1.0;
                }
                let takes = if self.quick { 15_000 } else { minutes(rand, 2, 3) };
                self.pace = (self.goal - self.light) / takes as f64;
            }
        }
        if self.light != self.goal {
            let next = self.light + self.pace * ms as f64;
            let there = if self.pace > 0.0 { next >= self.goal } else { next <= self.goal };
            self.light = if there || self.pace == 0.0 { self.goal } else { next };
        }

        let falls = self.wet && self.light == self.goal;
        let was = self.drops;
        self.drop_in -= ms;
        while self.drop_in <= 0 {
            self.drop_in += if self.kind == Kind::Rain { 100 } else { 300 };
            let wanted = if falls { self.wanted() } else { 0 };
            self.drops += (wanted - self.drops).signum();
        }
        if falls && was == 0 && self.drops > 0 {
            events.push(Event::Starts(self.kind));
            self.storm = self.quiet();
        }
        if falls {
            self.level_in -= ms;
            if self.level_in <= 0 {
                self.level_in = LEVEL_EVERY;
                let by = if below(rand, 2) == 0 { 1 } else { -1 };
                self.level = (self.level + by).clamp(1, LEVELS);
            }
            if self.decide < ENDING {
                self.level = 1;
            }
        }
        if falls && self.kind == Kind::Rain && self.level > 2 {
            self.storms(ms, rand, &mut events);
        } else {
            (self.strike, self.thunder) = (NEVER, NEVER);
        }
        // What was seen can be talked about after the storm as well.
        if due(&mut self.remark, ms) {
            events.push(Event::Remark);
        }
        events
    }

    fn storms(&mut self, ms: i32, rand: &mut Rand, events: &mut Vec<Event>) {
        self.storm -= ms;
        if self.storm <= 0 {
            self.storm = self.quiet();
            if below(rand, 100) < self.level * 10 && self.strike == NEVER {
                self.strike = 3000 + below(rand, 10_000 - 1500 * self.level);
            }
        }
        if due(&mut self.strike, ms) {
            events.push(Event::Strike);
            // In the original the thunder cuts this off before it is heard, which can't be meant.
            if below(rand, 6) == 0 {
                self.remark = 2000 + (fraction(rand) * 1000.0) as i32;
            }
            self.next_thunder(rand);
        }
        if self.thunder != NEVER && !self.flashed && self.thunder - ms <= ahead(self.near) {
            self.flashed = true;
            events.push(Event::Flash { near: self.near });
        }
        if due(&mut self.thunder, ms) {
            events.push(Event::Thunder { near: self.near });
            self.next_thunder(rand);
        }
    }

    fn next_thunder(&mut self, rand: &mut Rand) {
        self.near = below(rand, 5) == 0;
        self.thunder = self.quiet() + below(rand, self.quiet());
        self.flashed = false;
    }
}

/// Counts down to something that happens once.
fn due(left: &mut i32, ms: i32) -> bool {
    if *left == NEVER {
        return false;
    }
    *left -= ms;
    let now = *left <= 0;
    if now {
        *left = NEVER;
    }
    now
}

#[cfg(test)]
mod tests {
    use super::*;

    const STEP: i32 = 50;

    #[test]
    fn nothing_falls_where_it_never_does() {
        let mut rand = Rand(3);
        let mut w = Weather::new(&[], &mut rand);
        for _ in 0..100 {
            assert!(w.tick(60_000, &mut rand).is_empty());
        }
        assert_eq!((w.amount(), w.gloom(), w.sound()), (0.0, 0.0, None));
    }

    #[test]
    fn it_darkens_before_it_rains() {
        for seed in 0..12 {
            let mut rand = Rand(seed);
            let mut w = Weather::new(&[Kind::Rain], &mut rand);
            let mut dark = None;
            let start = (0..4 * 3_600_000 / STEP).find(|t| {
                let events = w.tick(STEP, &mut rand);
                if w.gloom() > 0.0 && dark.is_none() {
                    dark = Some(*t);
                }
                events.contains(&Event::Starts(Kind::Rain))
            });
            let (start, dark) = (start.expect("it rains") * STEP, dark.unwrap() * STEP);
            assert!(dark >= 5 * 60_000 - STEP, "{dark}");
            assert!((110_000..250_000).contains(&(start - dark)), "{} {start}", start - dark);
            assert!((0.69..1.01).contains(&w.gloom()));
        }
    }

    #[test]
    fn rain_comes_and_goes_and_thunders_when_it_is_hard() {
        let mut rand = Rand(11);
        let mut w = Weather::new(&[Kind::Rain], &mut rand);
        let (mut wet, mut starts, mut thunder, mut flashes, mut strikes, mut remarks) = (0, 0, 0, 0, 0, 0);
        let mut levels = [0; LEVELS as usize + 1];
        let steps = 100 * 3_600_000 / STEP;
        for _ in 0..steps {
            for e in w.tick(STEP, &mut rand) {
                match e {
                    Event::Starts(k) => {
                        assert_eq!(k, Kind::Rain);
                        starts += 1;
                    }
                    Event::Thunder { .. } => thunder += 1,
                    Event::Flash { .. } => flashes += 1,
                    Event::Strike => strikes += 1,
                    Event::Remark => remarks += 1,
                }
                assert!(matches!(e, Event::Starts(_) | Event::Remark) || w.level > 2);
            }
            if w.amount() > 0.0 {
                wet += 1;
                levels[w.level as usize] += 1;
            }
            assert!((0.0..=1.0).contains(&w.amount()) && (-2500..=0).contains(&w.sound().map_or(0, |s| s.1)));
        }
        let part = wet as f64 / steps as f64;
        assert!((0.25..0.5).contains(&part), "{part}");
        assert!((100..240).contains(&starts), "{starts}");
        assert!(strikes > 50 && remarks > 5 && thunder > 200 && flashes >= thunder, "{strikes} {remarks} {thunder} {flashes}");
        assert!(levels[1..].iter().all(|n| *n > 0), "{levels:?}");
    }

    #[test]
    fn it_can_have_begun_before() {
        let mut rand = Rand(1);
        let mut w = Weather::going_on(Kind::Snow, 5, &mut rand);
        assert!(w.amount() == 1.0 && w.gloom() > 0.6 && w.sound().is_none());
        assert!(w.tick(STEP, &mut rand).is_empty());
        assert_eq!(Weather::going_on(Kind::Rain, 5, &mut rand).sound(), Some((true, 0)));
    }
}
