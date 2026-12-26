//! The hunter's calls and what the deer make of them, and what a trophy is worth.

use crate::deer::{Deer, Season, State};
use crate::vector::distance;
use crate::world::World;
use crate::{Rand, below, fraction};

/// What the hunter can call deer with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Caller {
    /// A buck's grunt (0x40e400).
    Buck,
    /// A doe's bleat, which the program calls a cow (0x40e710).
    Doe,
    /// The grunt of a buck in the rut (0x40ead0).
    Rut,
    /// Antlers rattled together (0x40c7d0). No deer looks up at them at once.
    Antlers,
}

/// What the hunter can smell of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scent {
    /// Of a doe in heat (0x445fa0).
    Doe,
    /// A buck's urine (0x4461d0).
    Buck,
    /// Hides the hunter's own (0x4463e0).
    Cover,
}

/// How often a call was used of late (0x430980).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Usage {
    /// When it was used last, in milliseconds.
    pub last: Option<i64>,
    pub count: i32,
    pub total: i32,
    /// Between two uses, in milliseconds.
    pub average: i32,
}

impl Usage {
    /// After ten seconds of silence the counting starts again, though with the old average.
    pub fn count(&mut self, now: i64) {
        let mut since = self.last.map_or(0, |l| (now - l) as i32);
        if since < 10_000 {
            self.count += 1;
        } else {
            since = 0;
            self.total = self.average;
            self.count = 1;
        }
        self.last = Some(now);
        self.total += since;
        self.average = self.total / self.count;
    }
}

impl World {
    /// The hunter calls, `now` being the time in milliseconds. Each kind of call has its own
    /// `usage`. Called too often in a row it only makes noise.
    pub fn call(&mut self, caller: Caller, usage: &mut Usage, now: i64) {
        usage.count(now);
        let season = self.season;
        let mut between = |lo: f64, hi: f64| lo + (hi - lo) * fraction(&mut self.rand);
        if caller == Caller::Antlers {
            let me = &mut self.sources[0];
            if usage.count > 4 && usage.average < 6000 {
                me.noise += between(0.05, 0.075);
                return;
            }
            match season {
                Season::Early => me.lure_bucks += between(0.04, 0.075),
                Season::Rut => me.lure_bucks += between(0.1, 0.15),
                Season::Late => {
                    me.lure_bucks += between(0.035, 0.05);
                    me.lure_does += between(0.15, 0.2);
                }
            }
            return;
        }
        let patience = match (caller, season) {
            (Caller::Rut, Season::Early) => 6,
            (Caller::Rut, _) => 30,
            _ => 4,
        };
        if usage.count > patience && usage.average < 6000 {
            self.sources[0].noise += between(0.0125, 0.05);
            return;
        }
        let (bucks, does) = match (caller, season) {
            (Caller::Antlers, _) => return,
            // Grunting more than four times does nothing, neither good nor bad.
            (Caller::Rut, _) if usage.count > 4 => return,
            (Caller::Buck, Season::Rut) => (0.125, 0.1),
            (Caller::Buck, _) => (0.1, 0.1),
            (Caller::Doe, Season::Early) => (between(0.04, 0.06), between(0.05, 0.075)),
            (Caller::Doe, Season::Rut) => (between(0.075, 0.125), between(0.04, 0.06)),
            (Caller::Doe, Season::Late) => (between(0.05, 0.075), between(0.05, 0.06)),
            (Caller::Rut, Season::Early) => (between(0.025, 0.05), between(0.025, 0.05)),
            (Caller::Rut, Season::Rut) => (between(0.075, 0.1), between(0.05, 0.125)),
            (Caller::Rut, Season::Late) => (between(0.05, 0.1), between(0.05, 0.1)),
        };
        self.sources[0].lure_bucks += bucks;
        self.sources[0].lure_does += does;
        for i in 0..self.deer.len() {
            if distance(self.deer[i].position, self.sources[0].position) < 1000.0 {
                self.answer(i, caller);
            }
        }
    }

    /// The hunter rubs on or sprays a scent. Used too often in a row it only smells of people.
    pub fn use_scent(&mut self, scent: Scent, usage: &mut Usage, now: i64) {
        usage.count(now);
        let season = self.season;
        let me = &mut self.sources[0];
        let short = match scent {
            Scent::Doe => usage.count > 4 && usage.average < 5000,
            Scent::Buck => usage.count > 4 && usage.average < 1000,
            Scent::Cover => usage.count >= 4 && usage.average < 6000,
        };
        match (scent, season) {
            (Scent::Cover, _) => {
                let more = 0.075 + 0.05 * fraction(&mut self.rand);
                me.scent += if short { more } else { -more };
            }
            _ if short => me.scent += 0.1,
            (Scent::Doe, _) => {
                me.lure_does += 0.05;
                me.lure_bucks += if season == Season::Rut { 0.15 } else { 0.1 };
            }
            (Scent::Buck, Season::Early) => me.lure_bucks += 0.1,
            (Scent::Buck, Season::Rut) => me.lure_bucks += 0.15,
            (Scent::Buck, Season::Late) => me.lure_does += 0.05,
        }
        me.scent = me.scent.max(0.01);
    }

    /// Whether a deer looks up at a call and answers it (0x41e2d0).
    fn answer(&mut self, i: usize, caller: Caller) {
        let d = &mut self.deer[i];
        if !matches!(d.state, State::SeekInterest | State::Forage | State::Alerted | State::Scrape) {
            return;
        }
        let rand = &mut self.rand;
        let answers = match (caller, self.season) {
            // 0x41e420
            (Caller::Doe, Season::Early) => rand.roll() & 3 != 0,
            (Caller::Doe, Season::Rut) => below(rand, 3) != 0,
            // One in ten, where everything else is the other way round.
            (Caller::Doe, Season::Late) => d.rutting && below(rand, 10) == 0,
            // 0x41e350
            (_, Season::Early) => below(rand, 20) != 0,
            (_, Season::Rut) => below(rand, 3) != 0,
            (_, Season::Late) if d.male => d.rutting && rand.roll() & 3 != 0,
            (_, Season::Late) => d.rutting && below(rand, 10) != 0,
        };
        if answers {
            d.sub = if caller == Caller::Doe { 4 } else { 3 };
            d.interest = Some(0);
            d.set(State::Alerted, (rand.roll() & 3) as i32 + 1);
        }
    }
}

/// The score a deer gets in the trophy room (0x41dfd0), for one shot with a firearm or with a
/// bow. It is partly luck.
pub fn score(deer: &Deer, firearm: bool, rand: &mut Rand) -> f64 {
    let rare = deer.antlers == 15;
    let class = match deer.points {
        0 | 2 | 4 | 6 => Some(0),
        8 | 10 | 12 => Some(1),
        14 | 16 | 18 => Some(2),
        _ => None,
    };
    let (least, most, ranges) = match (firearm, rare) {
        (true, true) => (100, 220, [(120, 175), (150, 190), (150, 210)]),
        (true, false) => (100, 200, [(100, 150), (125, 175), (150, 200)]),
        (false, true) => (75, 200, [(75, 155), (100, 175), (125, 200)]),
        (false, false) => (75, 175, [(75, 125), (100, 150), (125, 175)]),
    };
    let points = class.map_or(0, |c: usize| {
        let (lo, hi) = ranges[c];
        below(rand, hi - lo + 1) + lo as i32
    });
    let score = points as f64 * (deer.size + 0.25) + (rand.roll() & 7) as f64 * 0.125;
    score.min(most as f64).max(least as f64)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gait::{self, Clips};
    use crate::world::Source;
    use dh2_formats::animal::Species;

    #[test]
    fn the_average_goes_over_uses_close_together() {
        let mut u = Usage::default();
        for now in [50_000, 52_000, 56_000] {
            u.count(now);
        }
        assert_eq!((u.count, u.total, u.average), (3, 6000, 2000));
        u.count(70_000);
        assert_eq!((u.count, u.total, u.average), (1, 2000, 2000));
    }

    fn herd(season: Season, state: State) -> World {
        let hunter = Source::hunter([4000.0, 0.0, 4000.0]);
        let clips = Clips::new([1; gait::COUNT], 15.0);
        let mut w = World::new(Rand(5), vec![hunter], clips, &Species::default());
        w.season = season;
        for i in 0..2000 {
            let z = if i < 1000 { 4500.0 } else { 5100.0 };
            w.deer.push(Deer { position: [4000.0, 0.0, z], state, male: i % 2 == 0, ..Deer::blank() });
        }
        w
    }

    /// How many of 1000 deer near by answer. None farther off may.
    fn answers(caller: Caller, season: Season, state: State) -> usize {
        let mut w = herd(season, state);
        w.call(caller, &mut Usage::default(), 0);
        let answered = |d: &&Deer| d.interest == Some(0) && d.state == State::Alerted;
        assert_eq!(w.deer[1000..].iter().filter(answered).count(), 0);
        w.deer[..1000].iter().filter(answered).count()
    }

    #[test]
    fn deer_near_by_answer_as_often_as_they_should() {
        let near = |n: usize, share: f64| assert!((n as f64 / 1000.0 - share).abs() < 0.05, "{n} for {share}");
        near(answers(Caller::Buck, Season::Early, State::Forage), 0.95);
        near(answers(Caller::Rut, Season::Rut, State::Scrape), 0.67);
        near(answers(Caller::Doe, Season::Early, State::Forage), 0.75);
        // None of these is rutting, and one that runs away doesn't listen.
        near(answers(Caller::Buck, Season::Late, State::Forage), 0.0);
        near(answers(Caller::Buck, Season::Early, State::Flee), 0.0);
    }

    #[test]
    fn calling_too_often_only_makes_noise() {
        let mut w = herd(Season::Early, State::Flee);
        let mut usage = Usage::default();
        let quiet = w.sources[0].noise;
        for i in 0..4 {
            w.call(Caller::Buck, &mut usage, i * 1000);
        }
        let lure = w.sources[0].lure_bucks;
        assert_eq!(w.sources[0].noise, quiet);
        w.call(Caller::Buck, &mut usage, 4000);
        assert_eq!(w.sources[0].lure_bucks, lure);
        assert!(w.sources[0].noise > quiet);
    }

    #[test]
    fn cover_scent_hides_until_it_is_too_much() {
        let mut w = herd(Season::Rut, State::Forage);
        let (mut usage, before) = (Usage::default(), w.sources[0].scent);
        for i in 0..3 {
            w.use_scent(Scent::Cover, &mut usage, i * 1000);
        }
        let hidden = w.sources[0].scent;
        assert!(hidden < before - 0.07);
        w.use_scent(Scent::Cover, &mut usage, 3000);
        assert!(w.sources[0].scent > hidden);
    }

    #[test]
    fn antlers_draw_bucks_in_the_rut() {
        let mut w = herd(Season::Rut, State::Forage);
        w.call(Caller::Antlers, &mut Usage::default(), 0);
        assert!((0.1..=0.15).contains(&w.sources[0].lure_bucks) && w.sources[0].lure_does == 0.0);
    }

    #[test]
    fn a_large_buck_scores_more() {
        let mut rand = Rand(1);
        let mut mean = |points, size, firearm| {
            let d = Deer { points, size, antlers: 5, ..Deer::blank() };
            let all: Vec<_> = (0..500).map(|_| score(&d, firearm, &mut rand)).collect();
            assert!(all.iter().all(|s| (75.0..=200.0).contains(s)));
            all.iter().sum::<f64>() / 500.0
        };
        let (small, large, bow) = (mean(4, 0.6, true), mean(18, 1.0, true), mean(18, 1.0, false));
        assert!(small < 115.0 && large > 185.0 && bow > 165.0 && bow < large, "{small} {large} {bow}");
    }
}
