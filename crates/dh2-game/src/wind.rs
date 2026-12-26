//! The wind: which way it blows, how hard, and how that changes during a hunt.

use crate::vector::*;
use crate::{Rand, below, fraction};
use dh2_formats::animal::MPH;

/// The hardest wind, in meters a second: 30 miles an hour.
const MOST: f64 = 13.4;
/// The most along each axis, so that both together make [`MOST`] (0x44e390).
const EACH: f64 = 9.4738;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wind {
    /// Where it blows to, `[x, 0, z]`, as long as it is fast in meters a second.
    pub now: V,
    /// What it is changing to.
    pub goal: V,
    /// Since its last step.
    ms: i32,
}

fn any(rand: &mut Rand) -> f64 {
    -EACH + 2.0 * EACH * fraction(rand)
}

impl Wind {
    /// At the start of a hunt (0x44e560).
    pub fn new(rand: &mut Rand) -> Wind {
        let mut draw = || {
            let z = any(rand);
            [any(rand), 0.0, z]
        };
        Wind { now: draw(), goal: draw(), ms: 0 }
    }

    /// One that blows in one way for now, and toward `goal` from its next step on.
    pub fn blowing(now: V, goal: V) -> Wind {
        Wind { now, goal, ms: 0 }
    }

    /// Settles a little more toward its goal, as it does every second unless the goal changes.
    pub fn settled(mut self) -> Wind {
        self.settle(length(self.now), length(self.goal));
        self
    }

    /// Miles an hour, for showing it.
    pub fn mph(&self) -> f64 {
        length(self.now) / MPH
    }

    /// Lets time pass: it changes once a second (0x44f0e0).
    pub fn tick(&mut self, ms: i32, rand: &mut Rand) {
        self.ms += ms;
        if self.ms >= 1000 {
            // The original counts anew from the step that was late, too.
            self.ms = 0;
            self.step(rand);
        }
        if length(self.now) < 0.001 {
            self.now = turned([0.0, 0.0, 1.0], (below(rand, 360) as f64).to_radians());
        }
    }

    fn step(&mut self, rand: &mut Rand) {
        let (speed, goal) = (length(self.now), length(self.goal));
        // Every hundred seconds or so it is to blow elsewhere, and a little harder or softer.
        if below(rand, 200) < 2 {
            let x = any(rand);
            let way = add([x, 0.0, any(rand)], self.now);
            let speed = goal - 1.34 + 2.68 * fraction(rand);
            self.goal = scale(unit(way), speed);
            if length(self.goal) > MOST {
                self.goal = scale(unit(self.goal), MOST);
            }
        }
        self.settle(speed, goal);
    }

    /// Turns a little to where it is to blow, and halfway to how hard it was to.
    fn settle(&mut self, speed: f64, goal: f64) {
        let half = (goal - speed) * 0.5 + speed;
        let half = if half < 0.001 { 1.0 } else { half };
        self.now = scale(unit(add(self.now, scale(self.goal, 0.2))), half);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wind_stays_within_its_limits_and_turns_now_and_then() {
        let mut rand = Rand(5);
        let (mut turns, mut hardest) = (0, 0.0_f64);
        let mut w = Wind::new(&mut rand);
        for _ in 0..3600 * 20 {
            let goal = w.goal;
            for _ in 0..20 {
                w.tick(50, &mut rand);
            }
            turns += (w.goal != goal) as i32;
            hardest = hardest.max(w.mph());
            assert!(w.now[1] == 0.0 && w.mph() < 30.0);
        }
        assert!((600..850).contains(&turns), "{turns}");
        assert!(hardest > 25.0);
        // Left alone it comes to blow as it means to.
        let mut w = Wind::blowing([5.0, 0.0, 0.0], [0.0, 0.0, 9.0]);
        for _ in 0..60 {
            w.settle(length(w.now), 9.0);
        }
        assert!(distance(w.now, w.goal) < 0.01);
    }
}
