//! The rut: bucks follow does, a smaller buck gives way to a larger one, and two of the same size
//! face each other until one has enough. The original's manual promises this and its program has
//! the code, but nothing ever starts it (see `World::look_for_deer`). This isn't a copy: it uses
//! the original's states, and its movements for them, at distances and for times of our own.
//! It only happens with [`World::lively`].

use crate::deer::{Deer, State};
use crate::{below, fraction};
use crate::vector::{add, distance, scale, sub, unit};
use crate::world::{Call, Event, World};

/// In feet: how far a buck follows a doe, from where on another buck matters, and how near two of
/// them come to each other.
const FOLLOWS: f64 = 300.0;
const MINDS: f64 = 140.0;
const FACES: f64 = 13.0;
/// Bucks whose sizes differ by less than this are a match for each other.
const EVEN: f64 = 0.12;

/// Whether it has nothing more urgent to do.
fn free(d: &Deer) -> bool {
    matches!(d.state, State::Forage | State::Alerted | State::LookAround | State::Scrape | State::PursueDoe)
}

impl World {
    fn nearest(&self, i: usize, male: bool) -> Option<(usize, f64)> {
        let me = &self.deer[i];
        let other = |&(k, d): &(usize, &Deer)| k != i && d.male == male && d.alive() && !matches!(d.state, State::Flee | State::Wounded | State::FleeFromBuck) && (d.herd.is_none() || d.herd != me.herd);
        let all = self.deer.iter().enumerate().filter(other).map(|(k, d)| (k, distance(d.position, me.position)));
        all.min_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// Looks who else is there. The next look is in `deer_ms`.
    pub(crate) fn meet(&mut self, i: usize) {
        let me = &self.deer[i];
        if !me.male || !free(me) {
            return;
        }
        let (rutting, size) = (me.rutting, me.size);
        if let Some((k, _)) = self.nearest(i, true).filter(|b| b.1 < MINDS) {
            let him = &self.deer[k];
            if him.rutting && him.size > size + EVEN {
                return self.give_way(i, k);
            }
            if rutting && him.rutting && (him.size - size).abs() <= EVEN && free(him) {
                let seconds = 45;
                for (a, b) in [(i, k), (k, i)] {
                    let d = &mut self.deer[a];
                    (d.other, d.interest, d.sub) = (Some(b), None, 1);
                    d.set(State::ChallengeBuck, seconds);
                }
                return;
            }
        }
        if rutting && self.deer[i].state != State::PursueDoe && let Some((k, _)) = self.nearest(i, false).filter(|d| d.1 < FOLLOWS) {
            let seconds = below(&mut self.rand, 41) + 20;
            let d = &mut self.deer[i];
            (d.other, d.interest, d.sub) = (Some(k), None, 1);
            d.set(State::PursueDoe, seconds);
        }
    }

    fn give_way(&mut self, i: usize, to: usize) {
        let seconds = below(&mut self.rand, 8) + 6;
        let d = &mut self.deer[i];
        (d.other, d.interest, d.sub) = (Some(to), None, 0);
        d.set(State::FleeFromBuck, seconds);
    }

    /// It is over: the deer does something else, and leaves the others alone for a while.
    fn part(&mut self, i: usize, seconds: i32) {
        self.deer[i].other = None;
        self.choose(i);
        self.deer[i].deer_ms = seconds * 1000 + below(&mut self.rand, 20001);
    }

    /// Goes on with one of the three states.
    pub(crate) fn rut(&mut self, i: usize, ms: i32) {
        let over = self.deer[i].timer < 1;
        let Some(k) = self.deer[i].other else { return self.part(i, 1) };
        let (from, to) = (self.deer[i].position, self.deer[k].position);
        let far = distance(from, to);
        let toward = unit(sub(to, from));
        match self.deer[i].state {
            State::PursueDoe => {
                if over || far > FOLLOWS || !self.deer[k].alive() || self.deer[k].state == State::Flee {
                    return self.part(i, 15);
                }
                let d = &mut self.deer[i];
                // Behind her, and not into her.
                d.target = sub(to, scale(toward, 6.0));
                d.sub = match far {
                    ..12.0 => 2,
                    ..20.0 if d.sub == 2 => 2,
                    ..28.0 => 1,
                    ..45.0 if d.sub > 0 => 1,
                    _ => (d.stamina < 0.3) as u32,
                };
                // Every four seconds or so he lets her hear him, and she walks on a little.
                if far < 25.0 && fraction(&mut self.rand) * 4000.0 < ms as f64 {
                    self.events.push(Event::Call(i, Call::Buck));
                    if self.deer[k].state == State::Forage {
                        let side = [toward[2] * 0.6, 0.0, -toward[0] * 0.6];
                        let side = if below(&mut self.rand, 2) == 0 { side } else { scale(side, -1.0) };
                        let way = scale(unit(add(toward, side)), 200.0);
                        let seconds = below(&mut self.rand, 7) + 6;
                        let her = &mut self.deer[k];
                        (her.sub, her.target) = (2, add(to, way));
                        her.set(State::Forage, seconds);
                    }
                }
            }
            State::FleeFromBuck => {
                if over || far > 220.0 {
                    return self.part(i, 20);
                }
                let d = &mut self.deer[i];
                d.target = sub(from, scale(toward, 250.0));
                d.sub = (d.stamina < 0.2) as u32;
            }
            State::ChallengeBuck => {
                let him = &self.deer[k];
                if him.state != State::ChallengeBuck || him.other != Some(i) || far > MINDS * 1.5 {
                    return self.part(i, 5);
                }
                if over {
                    // The larger one is likelier to stay.
                    let luck = (fraction(&mut self.rand) - 0.5) * EVEN;
                    let (stays, goes) = if self.deer[i].size - him.size + luck > 0.0 { (i, k) } else { (k, i) };
                    self.events.push(Event::Call(stays, Call::Buck));
                    self.part(stays, 20);
                    return self.give_way(goes, stays);
                }
                if far < FACES && self.deer[i].sub < 2 {
                    // They have come up to each other: now it starts.
                    let seconds = below(&mut self.rand, 13) + 10;
                    for a in [i, k] {
                        (self.deer[a].sub, self.deer[a].timer) = (2, seconds * 1000);
                    }
                }
                let d = &mut self.deer[i];
                d.target = to;
                d.sub = match far {
                    // One paws the ground while the other stands, and then the other way round.
                    ..FACES => 2 + ((d.timer / 2500 + (i > k) as i32) % 2) as u32,
                    ..30.0 if d.sub > 1 => d.sub,
                    ..30.0 => 1,
                    _ => 0,
                };
                if far < 40.0 && fraction(&mut self.rand) * 3500.0 < ms as f64 {
                    let call = [Call::Snort1, Call::Snort2, Call::Buck][below(&mut self.rand, 3) as usize];
                    self.events.push(Event::Call(i, call));
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::Rand;
    use crate::deer::{Deer, State};
    use crate::gait::Clips;
    use crate::vector::distance;
    use crate::world::{Source, World};

    fn world(seed: u32) -> World {
        let species = dh2_formats::animal::Species { weight: [80, 375], males: 50, crowding: 100, senses: 0.9, walk: 0.89, run: 15.65, other: 0.0, unknown: [0; 10], turning: 0.1 };
        let clips = Clips::new([1, 7, 9, 0, 2, 1, 3, 3, 5, 0, 0, 2, 1, 1, 0], species.run);
        let mut w = World::new(Rand(seed), vec![Source::hunter([600.0, 0.0, 600.0])], clips, &species);
        w.lively = true;
        w
    }

    fn deer(x: f64, male: bool, size: f64) -> Deer {
        Deer { male, size, rutting: male, position: [x, 0.0, 4000.0], target: [x, 0.0, 4000.0], timer: 60_000, deer_ms: 500, ..Deer::blank() }
    }

    fn run(w: &mut World, seconds: i32, mut each: impl FnMut(&World)) {
        for _ in 0..seconds * 30 {
            w.tick(33, 1.0);
            each(w);
        }
    }

    #[test]
    fn two_bucks_of_a_size_face_each_other_until_one_leaves() {
        for seed in 0..20 {
            let mut w = world(seed);
            w.deer = vec![deer(4000.0, true, 0.8), deer(4090.0, true, 0.82)];
            let (mut met, mut stood, mut left) = (false, 0, false);
            run(&mut w, 60, |w| {
                let far = distance(w.deer[0].position, w.deer[1].position);
                let both = w.deer.iter().all(|d| d.state == State::ChallengeBuck);
                met |= both;
                stood += (both && far < 20.0) as i32;
                left |= w.deer.iter().any(|d| d.state == State::FleeFromBuck);
                assert!(!both || far > 3.0, "seed {seed}: {far}");
            });
            assert!(met && stood > 60 && left, "seed {seed}: {met} {stood} {left}");
        }
    }

    #[test]
    fn a_small_buck_gives_way() {
        for seed in 0..20 {
            let mut w = world(seed);
            w.deer = vec![deer(4000.0, true, 0.6), deer(4060.0, true, 0.95)];
            let (mut fled, mut fought) = (false, false);
            run(&mut w, 20, |w| {
                fled |= w.deer[0].state == State::FleeFromBuck;
                fought |= w.deer.iter().any(|d| d.state == State::ChallengeBuck) || w.deer[1].state == State::FleeFromBuck;
            });
            assert!(fled && !fought, "seed {seed}");
            assert!(distance(w.deer[0].position, w.deer[1].position) > 90.0, "seed {seed}");
        }
    }

    #[test]
    fn a_buck_follows_a_doe_but_not_forever_and_not_in_the_original() {
        for seed in 0..20 {
            let mut w = world(seed);
            w.deer = vec![deer(4000.0, true, 0.8), deer(4200.0, false, 0.6)];
            let (mut near, mut alone) = (f64::MAX, false);
            run(&mut w, 100, |w| {
                near = near.min(distance(w.deer[0].position, w.deer[1].position));
                alone |= near < 30.0 && w.deer[0].state != State::PursueDoe;
            });
            assert!(near < 27.0 && alone, "seed {seed}: {near}");
            let mut w = World { lively: false, ..world(seed) };
            w.deer = vec![deer(4000.0, true, 0.8), deer(4200.0, false, 0.6)];
            run(&mut w, 100, |w| assert!(w.deer[0].state != State::PursueDoe));
        }
    }
}
