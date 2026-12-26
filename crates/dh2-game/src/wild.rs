//! The other animals: foxes, crows, and now and then Bigfoot in Washington. They take no
//! notice of the hunter, and always keep in the part of the map around them.

use crate::gait::{self, Clips};
use crate::spawn;
use crate::trace::{Ground, PADDLES};
use crate::vector::*;
use crate::{Rand, below, fraction};
use dh2_formats::animal::{MPH, Species};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Fox,
    Crow,
    /// Never seen: he only howls and leaves a footprint now and then.
    BigFoot,
}

/// The original's numbers for foxes and crows. A fox runs around, a crow flies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Life {
    About = 1,
    /// Hit, and not lying yet.
    Struck = 2,
    Dead = 3,
}

/// What they let others hear or see.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sign {
    /// 0xaf
    Bark,
    /// 0xb0, over and over while a fox runs within 300 units of the hunter.
    Running,
    /// 0xae
    Caw,
    /// 0xb1, heard everywhere.
    Howl,
    /// Bigfoot's: the picture `Washington-W_OV_BigFoot--5-0` on the ground.
    Footprint,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Wild {
    pub kind: Kind,
    pub male: bool,
    pub weight: f64,
    pub size: f64,
    pub scale: f64,
    pub position: V,
    pub facing: V,
    pub target: V,
    pub life: Life,
    /// A fox's next chance to bark, how long a crow keeps to its way, Bigfoot's next howl.
    pub timer: i32,
    /// The crow's next caw, Bigfoot's next footprint.
    pub second: i32,
    /// How fast a crow climbs, in units each step of the game.
    pub climb: f64,
    pub clip: usize,
    pub picture: i32,
    pub picture_ms: i32,
    /// Units a second.
    pub speed: f64,
}

/// How low and how high above the ground crows fly.
const FLIGHT: [f64; 2] = [5.0, 15.0];

/// What the others go by.
pub(crate) struct Around<'a> {
    pub rand: &'a mut Rand,
    pub player: V,
    pub ground: Option<&'a Ground>,
    pub clips: &'a Clips,
}

impl Around<'_> {
    fn height(&self, p: V) -> f64 {
        self.ground.map_or(0.0, |g| g.height(p[0] * 8.0, p[2] * 8.0) / 8.0)
    }
}

impl Clips {
    /// For the foxes (0x422470).
    pub fn fox(pictures: [i32; gait::COUNT]) -> Clips {
        Clips(std::array::from_fn(|c| (pictures[c].max(1), if c == gait::FALL { 75 } else { 50 })))
    }
    /// For the crows (0x416710), which flap as fast as the game can draw them.
    pub fn crow(pictures: [i32; gait::COUNT], speed: f64) -> Clips {
        let flap = (0.1 / speed / pictures[gait::FLY].max(1) as f64 * 1000.0) as i32;
        Clips(std::array::from_fn(|c| (pictures[c].max(1), if c == gait::FLY { flap } else { 100 })))
    }
}

/// A new fox (0x421e50), crow (0x415d40) or Bigfoot (0x40ca70). His own animal file doesn't
/// exist: the original fills in his speed, and leaves the rest to what happens to be in memory.
pub(crate) fn new(kind: Kind, species: Option<&Species>, around: &mut Around) -> Wild {
    let any = species.copied().unwrap_or(Species { walk: 5.0 * MPH, ..Species::default() });
    let b = spawn::body(&any, around.player, around.rand);
    let mut w = Wild {
        kind,
        male: b.male,
        weight: b.weight,
        size: b.size,
        scale: 1.0,
        position: b.position,
        facing: b.facing,
        target: b.position,
        life: Life::About,
        timer: 0,
        second: 0,
        climb: 0.0,
        clip: gait::RUN,
        // The first step shows the first one.
        picture: -1,
        picture_ms: 0,
        speed: any.run,
    };
    match kind {
        Kind::Fox => {
            (w.scale, w.timer) = (3.0, 100_000);
            w.position[1] = around.height(w.position);
        }
        Kind::Crow => {
            (w.scale, w.clip, w.speed) = (b.size * 0.55 + 1.25, gait::FLY, any.other);
            let up = 5.0 + 10.0 * fraction(around.rand);
            w.position[1] = up + around.height(w.position);
            w.target = w.position;
        }
        Kind::BigFoot => {
            (w.clip, w.speed) = (gait::WALK, any.walk);
            w.position[1] = around.height(w.position);
            // A place near by, which he forgets at once.
            around.rand.roll();
        }
    }
    w
}

/// Bigfoot's next goal (0x40ce30). The original means it to be 3000 units from the hunter, but
/// takes any place on the map.
fn far_off(around: &mut Around) -> V {
    let z = below(around.rand, 7233) + 480;
    let x = below(around.rand, 7233) + 480;
    [x as f64, 0.0, z as f64]
}

/// Anywhere within so far of the hunter, but on the map (0x408e00).
fn near_player(around: &mut Around, range: f64) -> V {
    for _ in 0..99 {
        let x = around.player[0] - range + 2.0 * range * fraction(around.rand);
        let z = around.player[2] - range + 2.0 * range * fraction(around.rand);
        if x > 480.0 && x < 7712.0 && z > 480.0 && z < 7712.0 {
            return [x, 0.0, z];
        }
    }
    // The hundredth try isn't looked at.
    around.rand.roll();
    around.rand.roll();
    far_off(around)
}

impl Wild {
    pub fn alive(&self) -> bool {
        self.life == Life::About
    }

    /// Any hit kills (0x4224c0, 0x416080).
    pub fn hit(&mut self) {
        if self.kind != Kind::BigFoot && self.life == Life::About {
            self.life = Life::Struck;
        }
    }

    pub(crate) fn tick(&mut self, ms: i32, seconds: f64, speed: f64, around: &mut Around, mut sign: impl FnMut(Sign)) {
        let near = speed == 1.0 && distance(self.position, around.player) <= 300.0;
        let mut sign = |s| {
            if near || matches!(s, Sign::Howl | Sign::Footprint) {
                sign(s);
            }
        };
        match self.kind {
            Kind::Fox => self.fox(ms, seconds, speed, around, &mut sign),
            Kind::Crow => self.crow(ms, seconds, speed, around, &mut sign),
            Kind::BigFoot => self.big_foot(ms, seconds, speed, around, &mut sign),
        }
    }

    /// 0x40a920
    fn animate(&mut self, ms: i32, around: &Around, sign: &mut impl FnMut(Sign)) {
        self.picture_ms -= ms;
        if self.picture_ms > 0 {
            return;
        }
        self.picture += 1;
        if self.picture >= around.clips.0[self.clip].0 {
            self.picture = 0;
            let fall = if self.kind == Kind::Fox { gait::FALL } else { gait::DROP };
            if self.life == Life::About {
                if self.kind == Kind::Fox {
                    sign(Sign::Running);
                }
            } else if self.clip == fall {
                self.picture = around.clips.0[fall].0 - 1;
            } else {
                self.clip = fall;
                if self.kind == Kind::Fox {
                    self.life = Life::Dead;
                }
            }
        }
        self.picture_ms = around.clips.time(self.clip, self.picture);
    }

    /// Turns, moves, and says whether it is there.
    fn go(&mut self, seconds: f64, speed: f64, pace: f64) -> bool {
        self.facing = turned_to(self.facing, self.position, self.target, speed);
        let hurt = if self.life == Life::About { 1.0 } else { 0.5 };
        let step = scale(unit(self.facing), seconds * speed * pace * hurt);
        self.position = add(self.position, step);
        distance(self.position, self.target) < length(step) * speed * 5.0
    }

    /// 0x421ef0
    fn fox(&mut self, ms: i32, seconds: f64, speed: f64, around: &mut Around, sign: &mut impl FnMut(Sign)) {
        self.animate(ms, around, sign);
        if self.life == Life::About {
            self.timer -= ms;
            if self.timer < 1 {
                self.timer = below(around.rand, 12001) + 3000;
                if below(around.rand, 3) == 0 {
                    sign(Sign::Bark);
                }
            }
        }
        // One that was hit runs on at half its speed until its last step is over.
        if self.clip == gait::RUN {
            if let Some(g) = around.ground {
                self.position = g.ashore(self.position, PADDLES);
                self.target = g.around_water(self.position, self.facing, self.target, PADDLES);
            }
            if self.go(seconds, speed, self.speed) {
                self.target = near_player(around, 4000.0);
            }
            self.position[1] = around.height(self.position);
        }
    }

    /// 0x415e90
    fn crow(&mut self, ms: i32, seconds: f64, speed: f64, around: &mut Around, sign: &mut impl FnMut(Sign)) {
        self.animate(ms, around, sign);
        match self.life {
            Life::About => {
                // 0x4160e0
                self.timer -= ms;
                self.second -= ms;
                let ground = around.height(self.position);
                if self.position[1] < ground + FLIGHT[0] {
                    self.position[1] = ground + FLIGHT[0];
                    self.target[1] = ground + FLIGHT[1];
                }
                if self.timer < 1 {
                    // 0x416310
                    self.timer = (below(around.rand, 11) + 5) * 1000;
                    self.target = in_the_air(around);
                }
                if self.second < 1 {
                    sign(Sign::Caw);
                    self.second = (below(around.rand, 10) + 1) * 1000;
                }
            }
            Life::Struck => {
                // 0x4160a0
                self.timer -= ms;
                if self.timer < 1 {
                    self.timer = 100;
                    self.climb *= 1.05;
                }
            }
            Life::Dead => {}
        }
        // 0x415ef0
        if self.clip == gait::FLY {
            self.climb(seconds);
            let there = self.go(seconds, speed, self.speed);
            self.position[1] += self.climb;
            if there {
                self.target = in_the_air(around);
            }
        } else if self.position[1] <= around.height(self.position) + 0.1 {
            self.life = Life::Dead;
        } else {
            // It is meant to fall, but the original has up and down the wrong way round, and
            // still heads for where the crow was going: it stays in the air for good.
            let faster = self.climb + seconds * self.climb * 9.8;
            self.climb = if self.climb > 0.0 { faster } else { 1.0 }.min(20.0);
            self.climb(seconds);
            self.go(seconds, speed, self.climb);
            self.position[1] += self.climb;
        }
    }

    /// Up or down to the height of its goal (the last part of 0x408970).
    fn climb(&mut self, seconds: f64) {
        let left = self.target[1] - self.position[1];
        self.climb = if left.abs() <= 1.0 {
            0.0
        } else if left <= 0.0 {
            (self.climb - seconds).max(-5.0)
        } else {
            (self.climb + seconds).min(5.0)
        };
    }

    /// 0x40cb00
    fn big_foot(&mut self, ms: i32, seconds: f64, speed: f64, around: &mut Around, sign: &mut impl FnMut(Sign)) {
        self.timer -= ms;
        if self.timer <= 0 {
            self.target = far_off(around);
            self.timer = (below(around.rand, 11) + 10) * 1000;
            if distance(self.position, around.player) < 5000.0 && below(around.rand, 100) < 10 {
                sign(Sign::Howl);
            }
        }
        self.second -= ms;
        if self.second <= 0 {
            // 0x40ccb0
            if (1000.0..3000.0).contains(&distance(self.position, around.player)) {
                sign(Sign::Footprint);
            }
            self.second = below(around.rand, 15001) + 5000;
        }
        if distance(self.position, around.player) < 1000.0 {
            self.target = far_off(around);
        }
        if self.go(seconds, speed, self.speed) {
            self.target = far_off(around);
        }
        self.position[1] = around.height(self.position);
    }
}

fn in_the_air(around: &mut Around) -> V {
    let mut to = near_player(around, 8000.0);
    to[1] = around.height(to) + FLIGHT[0] + (FLIGHT[1] - FLIGHT[0]) * fraction(around.rand);
    to
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spawn::Licence;
    use crate::world::{Event, Source, World};

    const PLAYER: V = [4000.0, 0.0, 4000.0];

    fn world(seed: u32, washington: bool) -> World {
        let clips = Clips::new([1; gait::COUNT], 15.0);
        let mut w = World::new(Rand(seed), vec![Source::hunter(PLAYER)], clips, &Species::default());
        let mut pictures = [0; gait::COUNT];
        (pictures[gait::RUN], pictures[gait::FALL], pictures[gait::FLY], pictures[gait::DROP]) = (9, 9, 8, 9);
        w.wild_clips = [Clips::fox(pictures), Clips::crow(pictures, 8.94)];
        let fox = Species { weight: [5, 10], males: 45, run: 6.71, ..Species::default() };
        let crow = Species { weight: [1, 3], other: 8.94, ..Species::default() };
        let none = Licence { bucks: false, does: false };
        w.populate_all(&fox, 0.0, none, &[(Kind::Fox, fox, 0.0), (Kind::Crow, crow, 0.0)], washington);
        let mut around = Around { rand: &mut w.rand, player: PLAYER, ground: None, clips: &w.clips };
        w.wild = [(Kind::Fox, Some(&fox)), (Kind::Crow, Some(&crow)), (Kind::BigFoot, None)]
            .map(|(k, s)| new(k, s, &mut around))
            .to_vec();
        w
    }

    #[test]
    fn they_keep_moving_and_stay_on_the_map() {
        let mut w = world(3, false);
        let mut signs = std::collections::BTreeSet::new();
        for i in 0..60 * 3600 {
            let before: Vec<_> = w.wild.iter().map(|a| a.position).collect();
            w.events.clear();
            w.tick(16 + (i % 3 != 0) as i32, 1.0);
            for (a, b) in w.wild.iter().zip(before) {
                assert!(a.alive() && a.position != b);
                assert!([a.position[0], a.position[2]].iter().all(|v| (300.0..7900.0).contains(v)), "{a:?}");
            }
            assert!((4.0..=25.0).contains(&w.wild[1].position[1]), "{:?}", w.wild[1]);
            signs.extend(w.events.iter().filter_map(|e| match e {
                Event::Wild(i, s) => Some((*i, *s as i32)),
                _ => None,
            }));
        }
        assert!(signs.contains(&(2, Sign::Footprint as i32)) && signs.contains(&(2, Sign::Howl as i32)), "{signs:?}");
    }

    #[test]
    fn a_fox_falls_and_a_crow_hangs_in_the_air() {
        let mut w = world(4, false);
        (0..600).for_each(|_| w.tick(16, 1.0));
        w.wild.iter_mut().for_each(Wild::hit);
        (0..1200).for_each(|_| w.tick(16, 1.0));
        let there: Vec<_> = w.wild.iter().map(|a| (a.position, a.picture)).collect();
        assert_eq!((w.wild[0].life, w.wild[0].clip, w.wild[0].picture), (Life::Dead, gait::FALL, 8));
        assert_eq!((w.wild[1].life, w.wild[1].clip, w.wild[1].picture), (Life::Struck, gait::DROP, 8));
        assert!(w.wild[1].position[1] > 5.0);
        assert!(w.wild[2].alive());
        (0..100).for_each(|_| w.tick(16, 1.0));
        assert_eq!(there[..2], w.wild[..2].iter().map(|a| (a.position, a.picture)).collect::<Vec<_>>());
    }
}
