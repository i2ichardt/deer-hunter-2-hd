//! What the hunter says, and when (0x443ed0 to 0x4444c0, 0x41de30, 0x44b360).
//!
//! The lines are recordings with numbers of their own; both versions of the game have each.

use dh2_game::{Rand, below};
use std::ops::RangeInclusive;

type Lines = RangeInclusive<u32>;

const RAIN: u32 = 154;
const SNOW: u32 = 155;
const LIGHTNING: Lines = 134..=135;
const KILLED: Lines = 147..=148;
const WOUNDED: Lines = 152..=153;
const FOX_SHOT: u32 = 144;
const MISSED: Lines = 149..=151;
const FOR_FUN: Lines = 145..=146;
const WAITING: Lines = 159..=160;
const AGAIN: u32 = 158;
/// All of them.
pub const ALL: Lines = 90..=160;

/// Seconds between two looks at whether there is anything to wait for.
const PATIENCE: f32 = 300.0;

/// Something the hunter can point out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sight {
    Fox,
    Doe { alive: bool },
    Buck { alive: bool, points: i32 },
    Bigfoot,
    Blood,
    Dropping,
    Scrape,
    Tracks,
}

impl Sight {
    pub fn is_animal(self) -> bool {
        matches!(self, Sight::Fox | Sight::Doe { .. } | Sight::Buck { .. })
    }

    fn lines(self) -> Lines {
        match self {
            Sight::Fox => 119..=120,
            Sight::Doe { alive: true } => 118..=118,
            Sight::Doe { alive: false } => 91..=91,
            Sight::Buck { alive: false, .. } => 90..=90,
            Sight::Buck { points, .. } => match points {
                ..6 => 139..=139,
                6..10 => 136..=138,
                10..15 => 131..=133,
                _ => 121..=123,
            },
            Sight::Bigfoot => 115..=115,
            Sight::Blood => 116..=117,
            Sight::Dropping => 126..=126,
            Sight::Tracks => 129..=129,
            Sight::Scrape => 130..=130,
        }
    }

    /// For those who can't hear it, or play without sound.
    pub fn text(self) -> &'static str {
        match self {
            Sight::Fox => "A fox.",
            Sight::Doe { alive: true } => "A doe.",
            Sight::Doe { alive: false } => "A doe. She is dead.",
            Sight::Buck { alive: false, .. } => "A buck. He is dead.",
            Sight::Buck { points, .. } => match points {
                ..6 => "A very young buck.",
                6..10 => "A small buck.",
                10..15 => "A large buck.",
                _ => "A huge buck.",
            },
            Sight::Bigfoot => "A footprint. No deer has made that, and nobody with shoes.",
            Sight::Blood => "Blood. A deer that was hit came by here.",
            Sight::Dropping => "Droppings. A deer has fed here.",
            Sight::Scrape => "A scrape. A deer pawed the ground here.",
            Sight::Tracks => "Tracks. A deer came by here.",
        }
    }
}

/// Where a shot at a target went.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Aim {
    Good,
    High,
    Low,
    Left,
    Right,
    Hit,
    Missed,
    /// Not even close.
    Lost,
}

/// One line at a time: whoever speaks isn't interrupted.
#[derive(Debug, Default)]
pub struct Voice {
    now: f32,
    /// Until then something is being said.
    until: f32,
    next: Vec<(f32, u32)>,
    waited: f32,
}

fn one_of(lines: Lines, rand: &mut Rand) -> u32 {
    lines.start() + below(rand, lines.end() - lines.start() + 1) as u32
}

impl Voice {
    pub fn is_busy(&self) -> bool {
        self.now < self.until || !self.next.is_empty()
    }

    /// Says something after so many seconds, unless something else is being said or is to be.
    fn say(&mut self, line: u32, after: f32) {
        if !self.is_busy() {
            self.next.push((self.now + after, line));
        }
    }

    /// How long the line is that just began.
    pub fn lasts(&mut self, seconds: f32) {
        self.until = self.now + seconds;
    }

    /// The lines that begin now. `alone` tells whether no animal is anywhere near.
    pub fn step(&mut self, dt: f32, rand: &mut Rand, alone: impl FnOnce() -> bool) -> Option<u32> {
        self.now += dt;
        self.waited += dt;
        if self.waited > PATIENCE {
            self.waited = 0.0;
            if below(rand, 3) == 0 && alone() {
                self.say(one_of(WAITING, rand), 0.0);
            }
        }
        let i = self.next.iter().position(|n| n.0 <= self.now)?;
        let (_, line) = self.next.remove(i);
        // Until somebody who has the recording knows better.
        self.lasts(3.0);
        Some(line)
    }

    /// Points something out. Says nothing about nothing.
    pub fn describe(&mut self, all: &[Sight], rand: &mut Rand) -> Option<Sight> {
        if self.is_busy() {
            return None;
        }
        // Of several animals each one takes the place of the last with an even chance.
        let mut chosen = None;
        for s in all.iter().filter(|s| s.is_animal()) {
            if chosen.is_none() || below(rand, 2) == 0 {
                chosen = Some(*s);
            }
        }
        let first = |w: Sight| all.contains(&w).then_some(w);
        let sign = chosen.is_none();
        let s = chosen.or_else(|| first(Sight::Bigfoot)).or_else(|| [Sight::Blood, Sight::Scrape, Sight::Dropping, Sight::Tracks].into_iter().find_map(first))?;
        // Any sign can be spoken of in general, too.
        let line = if sign && s != Sight::Bigfoot && below(rand, 3) == 0 { [124, 125, 127][below(rand, 3) as usize] } else { one_of(s.lines(), rand) };
        self.say(line, 0.0);
        Some(s)
    }

    pub fn weather(&mut self, snow: bool) {
        self.say(if snow { SNOW } else { RAIN }, 0.5);
    }

    pub fn lightning(&mut self, rand: &mut Rand) {
        self.say(one_of(LIGHTNING, rand), 0.0);
    }

    pub fn hit_deer(&mut self, killed: bool, rand: &mut Rand) {
        self.say(one_of(if killed { KILLED } else { WOUNDED }, rand), 1.5);
    }

    pub fn hit_fox(&mut self) {
        self.say(FOX_SHOT, 1.0);
    }

    /// A shot hit nothing. `seen`: an animal was there to be hit.
    pub fn missed(&mut self, seen: bool, rand: &mut Rand) {
        if below(rand, 2) == 0 {
            self.say(one_of(if seen { MISSED } else { FOR_FUN }, rand), 0.6);
        }
    }

    pub fn target(&mut self, a: Aim, rand: &mut Rand) {
        let lines = match a {
            Aim::Good => 102..=104,
            Aim::High => 101..=101,
            Aim::Left => 105..=105,
            Aim::Low => 106..=106,
            Aim::Right => 107..=107,
            Aim::Hit => 97..=100,
            Aim::Missed => 108..=110,
            Aim::Lost => 111..=113,
        };
        self.say(one_of(lines, rand), 0.3);
    }

    pub fn again(&mut self) {
        self.say(AGAIN, 0.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dh2_sound::events::find;

    fn spoken(all: &[Sight]) -> std::collections::BTreeSet<u32> {
        let mut rand = Rand(4);
        let one = |_| {
            let mut v = Voice::default();
            v.describe(all, &mut rand)?;
            v.step(0.01, &mut rand, || false)
        };
        (0..200).filter_map(one).collect()
    }

    #[test]
    fn the_numbers_are_the_right_lines() {
        let is = |lines: Lines, first: &str, last: &str| assert_eq!((Some(*lines.start()), Some(*lines.end())), (find(first), find(last)));
        is(RAIN..=SNOW, "VOStartsRaining", "VOStartsSnowing");
        is(LIGHTNING, "VOSeeLightning1", "VOSeeLightning2");
        is(KILLED, "VOShotKilled1", "VOShotKilled2");
        is(WOUNDED, "VOShotWounded1", "VOShotWounded2");
        is(MISSED, "VOShotMissed1", "VOShotMissed3");
        is(FOR_FUN, "VOShotFun1", "VOShotFun2");
        is(WAITING, "VOWaiting1", "VOWaiting2");
        is(FOX_SHOT..=AGAIN, "VOShotFox", "VOTryAgain");
        is(Sight::Fox.lines(), "VOSeeFox1", "VoSeeFox2");
        is(Sight::Bigfoot.lines(), "VOSeeBigfoot", "VOSeeBigfoot");
        is(Sight::Blood.lines(), "VOSeeBloodTrail1", "VOSeeBloodTrail2");
        is(Sight::Dropping.lines(), "VOSeeIndicator3", "VOSeeIndicator3");
        is(Sight::Tracks.lines(), "VOSeeIndicator6", "VOSeeIndicator6");
        is(Sight::Scrape.lines(), "VOSeeIndicator7", "VOSeeIndicator7");
        let buck = |alive, points| Sight::Buck { alive, points }.lines();
        is(buck(true, 20), "VOSeeHugeBuck1", "VOSeeHugeBuck3");
        is(buck(true, 10), "VOSeeLargeBuck1", "VOSeeLargeBuck3");
        is(buck(true, 9), "VOSeeSmallBuck1", "VOSeeSmallBuck3");
        is(buck(true, 2), "VOSeeSmallBuck4", "VOSeeSmallBuck4");
        is(buck(false, 2), "VOFoundDeadBuck", "VOFoundDeadBuck");
        is(Sight::Doe { alive: false }.lines(), "VOFoundDeadDoe", "VOFoundDeadDoe");
        is(Sight::Doe { alive: true }.lines(), "VOSeeDoe", "VOSeeDoe");
    }

    #[test]
    fn animals_come_before_signs() {
        let doe = Sight::Doe { alive: true };
        assert_eq!(spoken(&[Sight::Tracks, doe, Sight::Blood]), [118].into());
        assert_eq!(spoken(&[Sight::Fox, doe]), [118, 119, 120].into());
        assert_eq!(spoken(&[Sight::Tracks]), [124, 125, 127, 129].into());
        assert_eq!(spoken(&[Sight::Tracks, Sight::Dropping]), [124, 125, 126, 127].into());
        assert_eq!(spoken(&[Sight::Dropping, Sight::Scrape]), [124, 125, 127, 130].into());
        assert_eq!(spoken(&[Sight::Blood, Sight::Bigfoot]), [115].into());
        assert!(spoken(&[]).is_empty());
    }

    #[test]
    fn nobody_is_interrupted() {
        let mut rand = Rand(9);
        let mut v = Voice::default();
        v.hit_deer(true, &mut rand);
        v.weather(true);
        assert_eq!(v.step(1.0, &mut rand, || true), None);
        assert!(v.step(0.6, &mut rand, || true).is_some_and(|l| KILLED.contains(&l)));
        v.lasts(2.0);
        assert_eq!(v.describe(&[Sight::Fox], &mut rand), None);
        assert_eq!(v.step(2.1, &mut rand, || true), None);
        assert_eq!(v.describe(&[Sight::Fox], &mut rand), Some(Sight::Fox));
    }

    #[test]
    fn waiting_gets_long() {
        let mut rand = Rand(2);
        let mut v = Voice::default();
        let mut hours = |alone: bool| (0..36_000).filter_map(|_| v.step(1.0, &mut rand, || alone)).inspect(|l| assert!(WAITING.contains(l))).count();
        assert_eq!(hours(false), 0);
        assert!((20..60).contains(&hours(true)));
    }
}
