//! Stairs and platforms high over the ground, one above another, as those of a fire tower. One gets
//! on and off at the bottom only, and never falls: there are rails wherever one could.

use glam::{Vec2, Vec3};

/// Nobody goes farther at once, or they would miss a step.
const GO: f32 = 1.0;
/// How far up or down the next piece may be.
const STEP: f32 = 3.0;
/// And on a ladder, which goes up more than this for each unit ahead.
const FINE: f32 = 0.2;
const STEEP: f32 = 2.0;
/// How far one gets on it at once.
const RUNG: f32 = 1.7;
/// How far beside the top of a ladder one still finds it.
const BESIDE: f32 = 9.0;
/// From which height one can step to the ground.
const LOW: f32 = 1.9;
/// How far aside one goes who can't go on.
const TURNS: [f32; 7] = [0.0, 0.25, 0.5, 0.75, 1.0, 1.25, 1.45];

pub struct Decks {
    at: Vec2,
    angle: f32,
    /// How high the ground is there.
    base: f32,
    /// Flat pieces with four corners each, before they are turned.
    pieces: Vec<[Vec3; 4]>,
}

impl Decks {
    pub fn new(at: Vec2, angle: f32, base: f32, pieces: Vec<[Vec3; 4]>) -> Decks {
        Decks { at, angle, base, pieces }
    }

    /// Those of another building on the same map, too.
    pub fn add(&mut self, more: Decks) {
        let turn = Vec2::from_angle(more.angle);
        for c in more.pieces {
            self.pieces.push(c.map(|p| self.own(more.at + turn.rotate(p.truncate())).extend(more.base + p.z - self.base)));
        }
    }

    fn own(&self, p: Vec2) -> Vec2 {
        Vec2::from_angle(-self.angle).rotate(p - self.at)
    }

    /// The piece at a place whose height is nearest to that of the feet, and its height there.
    fn under(&self, p: Vec2, feet: f32) -> Option<f32> {
        let q = self.own(p);
        let all = self.pieces.iter().filter(|c| within(c, q)).map(|c| self.base + height(c, q));
        all.filter(|z| (z - feet).abs() <= STEP).min_by(|a, b| (a - feet).abs().total_cmp(&(b - feet).abs()))
    }

    /// Where somebody gets who goes from one place to another, and how high that is, if they are on
    /// it or step on it. `ground`: how high the ground is where they go.
    pub fn walk(&self, from: Vec3, to: Vec2, ground: f32) -> Option<Vec3> {
        let mut start = from.truncate();
        let mut feet = match self.under(start, from.z) {
            Some(z) => z,
            None => {
                // From the ground, where the lowest piece begins. The foot of a ladder is narrow.
                let parts = (start.distance(to) / FINE).ceil().max(1.0);
                let (p, z) = (1..=parts as usize).map(|i| start.lerp(to, i as f32 / parts)).find_map(|p| Some((p, self.under(p, from.z)?)))?;
                start = p;
                z
            }
        };
        let ladder = self.pieces.iter().any(|c| slope(c) > STEEP);
        let first = feet;
        let steps = (start.distance(to) / if ladder { FINE } else { GO }).ceil().max(1.0);
        let step = (to - start) / steps;
        let mut at = start;
        for _ in 0..steps as usize {
            let ways = TURNS.iter().flat_map(|t| [*t, -*t]).map(|t| at + Vec2::from_angle(t).rotate(step) * t.cos());
            let next = ways.filter_map(|p| Some((p, self.under(p, feet)?))).max_by(|a, b| (a.0 - at).dot(step).total_cmp(&(b.0 - at).dot(step)));
            let ahead = next.map_or(0.0, |n| (n.0 - at).dot(step));
            if ahead < step.length_squared() * 0.9 && self.under(at + step, feet).is_none() && feet - ground < LOW {
                return None;
            }
            match next {
                // Nobody runs up a ladder.
                Some((_, z)) if ladder && (z - first).abs() > RUNG && self.steep(at.extend(feet)) > STEEP => break,
                Some((p, z)) => (at, feet) = (p, z),
                // A ladder is narrow: whoever walks off a platform beside it is led to its top.
                None => match self.led(at, step, feet) {
                    Some((p, z)) => (at, feet) = (p, z),
                    None => break,
                },
            }
        }
        Some(at.extend(feet))
    }

    /// A step along the edge of a platform toward a ladder that goes down that way.
    fn led(&self, at: Vec2, step: Vec2, feet: f32) -> Option<(Vec2, f32)> {
        let turn = Vec2::from_angle(self.angle);
        self.pieces.iter().filter(|c| slope(c) > STEEP).find_map(|c| {
            let mut c = *c;
            c.sort_by(|a, b| b.z.total_cmp(&a.z));
            let (top, foot) = ((c[0] + c[1]) / 2.0, (c[2] + c[3]) / 2.0);
            let down = turn.rotate((foot - top).truncate()).normalize_or_zero();
            let to = self.at + turn.rotate(top.truncate());
            if (self.base + top.z - feet).abs() > STEP || to.distance(at) > BESIDE || step.dot(down) < 0.6 * step.length() {
                return None;
            }
            // Only aside, not back.
            let aside = (to - at) - down * (to - at).dot(down);
            let p = at + aside.clamp_length_max(step.length());
            (aside.length() > 0.05).then_some(())?;
            Some((p, self.under(p, feet)?))
        })
    }

    /// How steep it is under somebody's feet: 0 if it is flat.
    pub fn steep(&self, p: Vec3) -> f32 {
        let q = self.own(p.truncate());
        let here = self.pieces.iter().filter(|c| within(c, q) && (self.base + height(c, q) - p.z).abs() <= STEP);
        here.map(slope).fold(f32::INFINITY, f32::min).min(10.0)
    }

    /// The middle of every piece, from the lowest on.
    pub fn middles(&self) -> Vec<Vec3> {
        let middle = |c: &[Vec3; 4]| (c[0] + c[1] + c[2] + c[3]) / 4.0;
        self.pieces.iter().map(middle).map(|m| (self.at + Vec2::from_angle(self.angle).rotate(m.truncate())).extend(self.base + m.z)).collect()
    }

    /// The highest place, in the middle of the largest piece there.
    pub fn top(&self) -> Option<Vec3> {
        let middle = |c: &[Vec3; 4]| (c[0] + c[1] + c[2] + c[3]) / 4.0;
        let large = |c: &[Vec3; 4]| (c[1] - c[0]).cross(c[3] - c[0]).length();
        let best = self.pieces.iter().max_by(|a, b| (middle(a).z.round(), large(a)).partial_cmp(&(middle(b).z.round(), large(b))).unwrap_or(std::cmp::Ordering::Equal))?;
        let m = middle(best);
        Some((self.at + Vec2::from_angle(self.angle).rotate(m.truncate())).extend(self.base + m.z))
    }
}

fn slope(c: &[Vec3; 4]) -> f32 {
    let up = (c[1] - c[0]).cross(c[3] - c[0]);
    up.truncate().length() / up.z.abs()
}

fn within(c: &[Vec3; 4], q: Vec2) -> bool {
    let side = |i: usize| (c[(i + 1) % 4] - c[i]).truncate().perp_dot(q - c[i].truncate());
    let all = [side(0), side(1), side(2), side(3)];
    all.iter().all(|s| *s >= -0.01) || all.iter().all(|s| *s <= 0.01)
}

fn height(c: &[Vec3; 4], q: Vec2) -> f32 {
    let up = (c[1] - c[0]).cross(c[3] - c[0]);
    c[0].z - up.truncate().dot(q - c[0].truncate()) / up.z
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two flights over each other, with a landing between them and a platform above.
    fn stairs(angle: f32) -> Decks {
        let p = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        let flat = |x: [f32; 2], y: [f32; 2], z: f32| [p(x[0], y[0], z), p(x[1], y[0], z), p(x[1], y[1], z), p(x[0], y[1], z)];
        let all = vec![
            flat([-28.0, -14.0], [-9.0, -3.0], 0.0),
            [p(-14.0, -9.0, 0.0), p(14.0, -9.0, 36.0), p(14.0, -3.0, 36.0), p(-14.0, -3.0, 0.0)],
            flat([14.0, 24.0], [-9.0, 9.0], 36.0),
            [p(14.0, 3.0, 36.0), p(-14.0, 3.0, 72.0), p(-14.0, 9.0, 72.0), p(14.0, 9.0, 36.0)],
            flat([-30.0, -14.0], [-16.0, 16.0], 72.0),
        ];
        Decks::new(Vec2::new(1000.0, 1000.0), angle, 50.0, all)
    }

    #[test]
    fn a_ladder_goes_up_and_down() {
        let p = Vec3::new;
        let ladder = [p(-2.2, -28.6, -4.8), p(2.2, -28.6, -4.8), p(2.2, -19.3, 74.0), p(-2.2, -19.3, 74.0)];
        let flat = [p(-13.0, -19.4, 74.0), p(13.0, -19.4, 74.0), p(13.0, -9.0, 74.0), p(-13.0, -9.0, 74.0)];
        let d = Decks::new(Vec2::ZERO, 0.0, 0.0, vec![ladder, flat]);
        let mut at = p(0.0, -36.0, 0.0);
        for i in 0..600 {
            let to = at.truncate() + Vec2::new(0.0, if i < 300 { 0.3 } else { -0.3 });
            at = d.walk(at, to, 0.0).unwrap_or(to.extend(0.0));
            if i == 299 {
                assert!((at.z - 74.0).abs() < 0.01, "{at}");
            }
        }
        assert!(at.z == 0.0 && at.y < -28.0, "{at}");
        // Also from beside it, but not from the far end of the platform.
        for (x, down) in [(5.0, true), (-6.5, true), (12.5, false)] {
            let mut at = p(x, -14.0, 74.0);
            for _ in 0..500 {
                let to = at.truncate() - Vec2::new(0.0, 0.3);
                at = d.walk(at, to, 0.0).unwrap_or(to.extend(0.0));
            }
            assert_eq!(at.z == 0.0, down, "{x} {at}");
        }
    }

    #[test]
    fn two_buildings_stand_on_one_map() {
        let mut d = stairs(0.4);
        let quad = vec![[Vec3::new(-8.0, -8.0, 5.0), Vec3::new(8.0, -8.0, 5.0), Vec3::new(8.0, 8.0, 5.0), Vec3::new(-8.0, 8.0, 5.0)]];
        d.add(Decks::new(Vec2::new(1500.0, 900.0), 1.1, 30.0, quad));
        assert!((d.under(Vec2::new(1503.0, 903.0), 35.0).unwrap() - 35.0).abs() < 0.01);
        assert!(d.under(Vec2::new(1512.0, 900.0), 35.0).is_none());
        assert!((d.top().unwrap().z - 122.0).abs() < 0.01);
    }

    fn go(d: &Decks, at: &mut Vec3, to: Vec2, steps: usize) -> bool {
        let to = d.at + Vec2::from_angle(d.angle).rotate(to);
        for _ in 0..steps {
            let by = (to - at.truncate()).clamp_length_max(2.3);
            match d.walk(*at, at.truncate() + by, 50.0) {
                Some(p) => *at = p,
                None => {
                    *at = (at.truncate() + by).extend(50.0);
                    if d.under(at.truncate(), 50.0).is_none() {
                        return false;
                    }
                }
            }
        }
        true
    }

    #[test]
    fn one_climbs_up_and_comes_down_again() {
        for angle in [0.0, 0.7, 2.5] {
            let d = stairs(angle);
            let place = |x: f32, y: f32| d.at + Vec2::from_angle(angle).rotate(Vec2::new(x, y));
            let mut at = place(-29.0, -6.0).extend(50.0);
            go(&d, &mut at, Vec2::new(-20.0, -6.0), 20);
            for (x, y, z) in [(18.0, -6.0, 36.0), (18.0, 6.0, 36.0), (-20.0, 6.0, 72.0), (-20.0, -6.0, 72.0)] {
                assert!(go(&d, &mut at, Vec2::new(x, y), 60));
                assert!(at.truncate().distance(place(x, y)) < 1.0 && (at.z - 50.0 - z).abs() < 0.1, "{angle} {x} {y} {z}: {at}");
            }
            assert_eq!(d.steep(at), 0.0);
            // The first flight is far below: nobody drops onto it, nor over any edge.
            for w in 0..32 {
                let mut p = at;
                assert!(go(&d, &mut p, Vec2::from_angle(w as f32 * 0.2) * 300.0, 200));
                assert!(p.z - 50.0 > 30.0, "{w} {p}");
            }
            for (x, y) in [(-20.0, 6.0), (18.0, 6.0), (18.0, -6.0), (-20.0, -6.0)] {
                assert!(go(&d, &mut at, Vec2::new(x, y), 60));
            }
            assert!((at.z - 50.0).abs() < 0.1);
            // And off it.
            assert!(!go(&d, &mut at, Vec2::new(-60.0, -6.0), 60));
        }
    }

    #[test]
    fn nobody_gets_on_from_beside_or_below() {
        let d = stairs(0.0);
        assert!(d.walk(Vec3::new(1018.0, 990.0, 50.0), Vec2::new(1018.0, 996.0), 50.0).is_none());
        assert!(d.walk(Vec3::new(980.0, 1030.0, 50.0), Vec2::new(980.0, 1005.0), 50.0).is_none());
        assert_eq!(d.top().map(|t| t.z), Some(122.0));
    }
}
