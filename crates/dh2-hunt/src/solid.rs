//! What one can't walk through: walls, posts, benches, logs. One can walk under a roof and between
//! posts, but not into a room without a way in.

use dh2_preview::scene::{Instance, Scene};
use glam::{Vec2, Vec3};
use std::collections::VecDeque;

/// Half as wide as the hunter.
pub const ROOM: f32 = 6.0;
/// One steps over what is lower than this, and walks under what is higher than that.
const OVER: f32 = 6.0;
const UNDER: f32 = 24.0;
/// How far the points of a plan are from each other.
const GAP: f32 = 1.5;
/// Nobody goes farther at once, or thin walls would let them through.
const STEP: f32 = 2.0;

/// How far aside one goes who can't go on.
const TURNS: [f32; 5] = [0.3, 0.6, 0.9, 1.2, 1.4];

/// An object seen from above, from its own middle and before it is turned.
struct Solid {
    at: Vec2,
    angle: f32,
    low: Vec2,
    wide: usize,
    deep: usize,
    /// For each point the nearest of the object.
    nearest: Vec<Vec2>,
    /// For each point where one can stand nearest to it: the point itself if one can come there.
    free: Vec<u32>,
}

/// Everything solid of a map.
pub struct Solids(Vec<Solid>);

impl Solids {
    pub fn new(s: &Scene) -> Solids {
        // Pictures that stand upright have no thickness.
        let real = |n: &usize| !s.objects[*n].1.turns() && !s.flats.iter().any(|f| f.1 == *n);
        let of = |n: usize| {
            let (range, i): &(_, Instance) = &s.objects[n];
            // In a building one walks on its floor, which is higher than the ground.
            let floor = s.room(Vec2::new(i.pos[0], i.pos[1])).filter(|r| r.at.distance(Vec2::new(i.pos[0], i.pos[1])) < 1.0).map_or(0.0, |r| r.floor(r.at));
            let lift = i.pos[2] - s.ground(i.pos[0], i.pos[1]) - floor;
            let corners: Vec<Vec3> = s.vertices[range.start as usize..range.end as usize].iter().map(|v| Vec3::new(v.pos[0], v.pos[1], v.pos[2]) * i.size + Vec3::Z * lift).collect();
            Solid::new(Vec2::new(i.pos[0], i.pos[1]), i.angle, corners.chunks_exact(3).map(|c| [c[0], c[1], c[2]]))
        };
        Solids((0..s.objects.len()).filter(real).filter_map(of).collect())
    }

    /// Where somebody gets who walks from one place to another. `room` is half as wide as they are,
    /// and not less than [`ROOM`].
    pub fn past(&self, from: Vec2, to: Vec2, room: f32) -> Vec2 {
        let far = from.distance(to);
        let near: Vec<&Solid> = self.0.iter().filter(|b| b.at.distance(from) < far + b.reach()).collect();
        if near.is_empty() {
            return to;
        }
        let steps = (far / STEP).ceil().clamp(1.0, 500.0);
        let mut at = from;
        for _ in 0..steps as u32 {
            let step = (to - from) / steps;
            let next = at + step;
            let lets = |p: Vec2| near.iter().all(|b| b.lets(p, room));
            let out = |mut p: Vec2| {
                // Out of one may be into another.
                for _ in 0..3 {
                    near.iter().for_each(|b| p = b.out(p, room));
                }
                p
            };
            let p = out(next);
            // Along what isn't even, one goes a little aside, but never back.
            let aside = || {
                let ways = TURNS.iter().flat_map(|t| [*t, -*t]).map(|t| out(at + Vec2::from_angle(t).rotate(step) * t.cos()));
                ways.filter(|p| lets(*p)).max_by(|a, b| (*a - at).dot(step).total_cmp(&(*b - at).dot(step))).filter(|p| (*p - at).dot(step) > 0.02 * step.length_squared())
            };
            at = match () {
                _ if lets(p) => p,
                _ if lets(at) => aside().unwrap_or(at),
                // It was in there already.
                _ => near.iter().fold(next, |p, b| b.rescue(p, room)),
            };
        }
        at
    }
}

impl Solids {
    /// How far the nearest part of anything is, or 0 where nobody can get to. Only for what is near.
    pub fn nearest(&self, p: Vec2) -> f32 {
        let far = |b: &Solid| {
            let own = b.own(p);
            b.cell(own).map_or(f32::INFINITY, |c| if c.iter().all(|&i| b.nearest[i].distance(b.point(i)) >= ROOM && b.free[i] != i as u32) { 0.0 } else { c.iter().map(|&i| b.nearest[i].distance(own)).fold(f32::INFINITY, f32::min) })
        };
        self.0.iter().map(far).fold(f32::INFINITY, f32::min)
    }
}

impl Solid {
    fn new(at: Vec2, angle: f32, faces: impl Iterator<Item = [Vec3; 3]>) -> Option<Solid> {
        let mut points: Vec<Vec2> = Vec::new();
        for f in faces {
            let part = between(&f);
            for i in 2..part.len() {
                scatter([part[0], part[i - 1], part[i]], &mut points);
            }
        }
        let s = Solid::of(at, angle, &points)?;
        // What nobody can get into, as a truck or a rock, has nothing on its sides to be caught on.
        let around = hull(&points);
        let inside = |i: &usize| s.free[*i] == *i as u32 && around.iter().zip(around.iter().cycle().skip(1)).all(|(a, b)| (*b - *a).perp_dot(s.point(*i) - *a) > 0.0);
        if around.len() < 3 || (0..s.free.len()).any(|i| inside(&i)) {
            return Some(s);
        }
        for (a, b) in around.iter().zip(around.iter().cycle().skip(1)) {
            let n = (a.distance(*b) / GAP * 2.0).ceil() as usize;
            points.extend((0..n).map(|k| a.lerp(*b, k as f32 / n as f32)));
        }
        Solid::of(at, angle, &points)
    }

    fn of(at: Vec2, angle: f32, points: &[Vec2]) -> Option<Solid> {
        let (low, high) = points.iter().fold((Vec2::MAX, Vec2::MIN), |(a, b), p| (a.min(*p), b.max(*p)));
        if points.is_empty() || (high - low).min_element() < 0.01 {
            return None;
        }
        let low = low - ROOM - 2.0 * GAP;
        let size = ((high + ROOM + 2.0 * GAP - low) / GAP).ceil();
        let (wide, deep) = (size.x as usize + 1, size.y as usize + 1);
        let mut s = Solid { at, angle, low, wide, deep, nearest: vec![Vec2::INFINITY; wide * deep], free: vec![u32::MAX; wide * deep] };
        for &p in points {
            let q = ((p - low) / GAP).round();
            let i = q.x as usize + q.y as usize * wide;
            if p.distance_squared(s.point(i)) < s.nearest[i].distance_squared(s.point(i)) {
                s.nearest[i] = p;
            }
        }
        s.spread();
        s.fill();
        Some(s)
    }

    fn point(&self, i: usize) -> Vec2 {
        self.low + Vec2::new((i % self.wide) as f32, (i / self.wide) as f32) * GAP
    }

    /// No part of it is farther from its middle.
    fn reach(&self) -> f32 {
        let far = self.low.abs().max((self.low + Vec2::new(self.wide as f32, self.deep as f32) * GAP).abs());
        far.length()
    }

    fn around(&self, i: usize) -> impl Iterator<Item = usize> + use<> {
        let (x, y, w, d) = ((i % self.wide) as i32, (i / self.wide) as i32, self.wide as i32, self.deep as i32);
        let all = [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)];
        all.into_iter().map(move |(a, b)| (x + a, y + b)).filter(move |&(x, y)| x >= 0 && y >= 0 && x < w && y < d).map(move |(x, y)| (x + y * w) as usize)
    }

    /// Tells every point which part of the object is nearest, from one to the next.
    fn spread(&mut self) {
        for _ in 0..2 {
            for back in [false, true] {
                for n in 0..self.nearest.len() {
                    let i = if back { self.nearest.len() - 1 - n } else { n };
                    let p = self.point(i);
                    let best = self.around(i).map(|k| self.nearest[k]).fold(self.nearest[i], |a, b| if b.distance_squared(p) < a.distance_squared(p) { b } else { a });
                    self.nearest[i] = best;
                }
            }
        }
    }

    /// Goes everywhere one can get to from outside, and from there into the rest.
    fn fill(&mut self) {
        let mut next = VecDeque::from([0usize]);
        self.free[0] = 0;
        let mut open = Vec::new();
        while let Some(i) = next.pop_front() {
            open.push(i);
            for k in self.around(i) {
                if self.free[k] == u32::MAX && self.nearest[k].distance(self.point(k)) >= ROOM {
                    self.free[k] = k as u32;
                    next.push_back(k);
                }
            }
        }
        next.extend(open);
        while let Some(i) = next.pop_front() {
            for k in self.around(i) {
                if self.free[k] == u32::MAX {
                    self.free[k] = self.free[i];
                    next.push_back(k);
                }
            }
        }
    }

    fn own(&self, p: Vec2) -> Vec2 {
        Vec2::from_angle(-self.angle).rotate(p - self.at)
    }

    fn world(&self, p: Vec2) -> Vec2 {
        self.at + Vec2::from_angle(self.angle).rotate(p)
    }

    /// The four points around a place, if it is on the plan.
    fn cell(&self, own: Vec2) -> Option<[usize; 4]> {
        let q = (own - self.low) / GAP;
        let on = q.x >= 0.0 && q.y >= 0.0 && q.x < (self.wide - 1) as f32 && q.y < (self.deep - 1) as f32;
        let i = q.x as usize + q.y as usize * self.wide;
        on.then_some([i, i + 1, i + self.wide, i + self.wide + 1])
    }

    /// Moves somebody who is too near away from the nearest part.
    fn out(&self, p: Vec2, room: f32) -> Vec2 {
        let own = self.own(p);
        let Some(cell) = self.cell(own) else { return p };
        let part = cell.map(|i| self.nearest[i]).into_iter().min_by(|a, b| a.distance_squared(own).total_cmp(&b.distance_squared(own))).unwrap_or(own);
        let away = own - part;
        if away.length() >= room || away.length() < 1e-4 {
            return p;
        }
        self.world(part + away.normalize() * (room + 0.001))
    }

    /// Whether somebody can be here.
    fn lets(&self, p: Vec2, room: f32) -> bool {
        let own = self.own(p);
        let Some(cell) = self.cell(own) else { return true };
        cell.iter().any(|&i| self.free[i] == i as u32) && cell.iter().all(|&i| self.nearest[i].distance(own) > room - 0.05)
    }

    fn rescue(&self, p: Vec2, room: f32) -> Vec2 {
        if self.lets(p, room) {
            return p;
        }
        self.cell(self.own(p)).map_or(p, |c| self.world(self.point(self.free[c[0]] as usize)))
    }
}

/// The corners around all these points, one after another to the left.
fn hull(points: &[Vec2]) -> Vec<Vec2> {
    let mut all = points.to_vec();
    all.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    let mut out: Vec<Vec2> = Vec::new();
    for half in 0..2 {
        let from = out.len();
        for &p in &all {
            while out.len() >= from + 2 && (out[out.len() - 1] - out[out.len() - 2]).perp_dot(p - out[out.len() - 1]) <= 1e-4 {
                out.pop();
            }
            out.push(p);
        }
        out.pop();
        if half == 0 {
            all.reverse();
        }
    }
    out
}

/// The part of a face that is between a hunter's knees and the top of the head.
fn between(face: &[Vec3; 3]) -> Vec<Vec3> {
    let mut all = face.to_vec();
    for (height, sign) in [(OVER, 1.0), (UNDER, -1.0)] {
        let inside = |p: &Vec3| (p.z - height) * sign;
        let mut kept = Vec::with_capacity(all.len() + 1);
        for (i, a) in all.iter().enumerate() {
            let b = &all[(i + 1) % all.len()];
            let (u, v) = (inside(a), inside(b));
            if u >= 0.0 {
                kept.push(*a);
            }
            if (u > 0.0 && v < 0.0) || (u < 0.0 && v > 0.0) {
                kept.push(a.lerp(*b, u / (u - v)));
            }
        }
        all = kept;
    }
    all
}

/// Points all over a face, seen from above.
fn scatter(face: [Vec3; 3], out: &mut Vec<Vec2>) {
    let mut all = vec![face.map(|p| p.truncate())];
    while let Some([a, b, c]) = all.pop() {
        let sides = [a.distance_squared(b), b.distance_squared(c), c.distance_squared(a)];
        let longest = sides[0].max(sides[1]).max(sides[2]);
        if longest <= GAP * GAP {
            out.extend([a, b, c]);
        } else if longest == sides[0] {
            let m = (a + b) / 2.0;
            all.extend([[a, m, c], [m, b, c]]);
        } else if longest == sides[1] {
            let m = (b + c) / 2.0;
            all.extend([[a, b, m], [a, m, c]]);
        } else {
            let m = (c + a) / 2.0;
            all.extend([[a, b, m], [m, b, c]]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Upright walls between these corners, one after another.
    fn walls(all: &[[f32; 4]], z: [f32; 2], angle: f32) -> Solids {
        let faces = all.iter().flat_map(|w| {
            let c = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
            let [a, b, d, e] = [c(w[0], w[1], z[0]), c(w[2], w[3], z[0]), c(w[2], w[3], z[1]), c(w[0], w[1], z[1])];
            [[a, b, d], [a, d, e]]
        });
        Solids(Solid::new(Vec2::new(1000.0, 1000.0), angle, faces).into_iter().collect())
    }

    const ROOM_WITH_DOOR: [[f32; 4]; 5] = [[-40.0, -30.0, 40.0, -30.0], [40.0, -30.0, 40.0, 30.0], [-40.0, -30.0, -40.0, 30.0], [-40.0, 30.0, -10.0, 30.0], [10.0, 30.0, 40.0, 30.0]];

    fn walk(s: &Solids, from: Vec2, to: Vec2) -> Vec2 {
        let mut at = from;
        for _ in 0..300 {
            at = s.past(at, at + (to - at).clamp_length_max(3.0), ROOM);
        }
        at
    }

    #[test]
    fn one_goes_in_by_the_door_only() {
        for angle in [0.0, 0.7, 2.0] {
            let s = walls(&ROOM_WITH_DOOR, [0.0, 60.0], angle);
            let turn = |x: f32, y: f32| Vec2::new(1000.0, 1000.0) + Vec2::from_angle(angle).rotate(Vec2::new(x, y));
            let middle = turn(0.0, 0.0);
            assert!(walk(&s, turn(0.0, 80.0), middle).distance(middle) < 0.1);
            for from in [turn(0.0, -80.0), turn(90.0, 0.0), turn(-90.0, 5.0)] {
                assert!(walk(&s, from, middle).distance(middle) > 30.0);
                // Not at any speed either.
                assert!(s.past(from, middle, ROOM).distance(middle) > 30.0);
            }
            // And out again.
            assert!(walk(&s, middle, turn(0.0, 80.0)).distance(turn(0.0, 80.0)) < 0.1);
            assert!(walk(&s, middle, turn(0.0, -80.0)).distance(middle) < 25.0);
        }
    }

    #[test]
    fn a_closed_room_puts_one_outside() {
        let mut all = ROOM_WITH_DOOR.to_vec();
        all.push([-10.0, 30.0, 10.0, 30.0]);
        let s = walls(&all, [0.0, 60.0], 0.3);
        let middle = Vec2::new(1000.0, 1000.0);
        let out = s.past(middle, middle + Vec2::X, ROOM);
        assert!(out.distance(middle) > 30.0 && s.0[0].lets(out, ROOM));
    }

    #[test]
    fn one_walks_under_roofs_and_over_floors() {
        for z in [[0.0, 5.0], [26.0, 40.0]] {
            let s = walls(&ROOM_WITH_DOOR, z, 0.0);
            let (from, to) = (Vec2::new(900.0, 900.0), Vec2::new(1100.0, 1100.0));
            assert_eq!(s.past(from, to, ROOM), to);
        }
    }

    #[test]
    fn a_wall_is_smooth_to_walk_along() {
        let s = walls(&ROOM_WITH_DOOR, [0.0, 60.0], 0.0);
        let mut at = Vec2::new(965.0, 960.0);
        for _ in 0..40 {
            let next = s.past(at, at + Vec2::new(1.5, 1.0), ROOM);
            assert!(next.x > at.x + 1.3, "{at} {next}");
            at = next;
        }
        assert!((at.y - 964.0).abs() < 0.2, "{at}");
    }

    #[test]
    fn an_uneven_wall_holds_nobody() {
        // As the side of a truck: with wheels, a bumper and gaps.
        let mut all = Vec::new();
        for i in 0..10 {
            let (x, y) = (-60.0 + 12.0 * i as f32, [0.0, 2.0, 0.7, 3.0, 0.4][i % 5]);
            all.extend([[x, y, x + 12.0, y], [x + 12.0, y, x + 12.0, 0.0], [x + 12.0, 0.0, x + 12.0, 3.0 * (i % 2) as f32]]);
        }
        for angle in [0.0_f32, 0.035, 0.6, 2.6] {
            let s = walls(&all, [0.0, 60.0], angle);
            let turn = |v: Vec2| Vec2::from_angle(angle).rotate(v);
            for (from, way) in [(-50.0, Vec2::new(1.0, -1.0)), (50.0, Vec2::new(-1.0, -1.0))] {
                let mut at = Vec2::new(1000.0, 1000.0) + turn(Vec2::new(from, 14.0));
                let start = at;
                for _ in 0..60 {
                    at = s.past(at, at + turn(way) * 3.0, ROOM);
                }
                let along = turn(Vec2::X * way.x).dot(at - start);
                assert!(along > 90.0, "{angle} {way} {along}");
            }
        }
    }
}
