//! The building of a map that one can go into: its floor, and what is under its roof.

use crate::scene::Vertex;
use dh2_formats::pack::Light;
use glam::{Vec2, Vec3};

/// How far the points at which the height of the floor is known are from each other.
const GAP: f32 = 2.0;
/// What is higher is no floor to step on.
const STEP: f32 = 6.0;

#[derive(Default)]
pub struct Room {
    pub at: Vec2,
    pub angle: f32,
    /// How high the ground is there.
    pub base: f32,
    /// The lowest and highest x and y between the walls, before it is turned. Nothing without walls.
    pub walls: [Vec2; 2],
    /// The same for the roof.
    pub cover: [Vec2; 2],
    /// How high the lower edge and the ridge of the roof are.
    pub roof: [f32; 2],
    /// Whether it has rock around it and is open at its lowest y only.
    pub tunnel: bool,
    /// Where the sun shines in, and lamps. In the world's units, before it is turned.
    pub light: Light,
    wide: usize,
    /// Of the floor, over the ground.
    heights: Vec<f32>,
}

impl Room {
    pub fn new(at: Vec2, angle: f32, base: f32, roof: [f32; 2]) -> Room {
        Room { at, angle, base, roof, cover: [Vec2::MAX, Vec2::MIN], ..Default::default() }
    }

    /// Adds the building itself, or its inside.
    pub fn add(&mut self, mesh: &[Vertex], inside: bool) {
        let p = |v: &Vertex| Vec3::new(v.pos[0], v.pos[1], v.pos[2]);
        let around = |all: &mut dyn Iterator<Item = Vec3>| all.fold([Vec2::MAX, Vec2::MIN], |[a, b], p| [a.min(p.truncate()), b.max(p.truncate())]);
        if inside {
            self.walls = around(&mut mesh.iter().map(p));
        } else {
            let edge = self.roof[0] * 0.75;
            self.cover = around(&mut mesh.iter().map(p).filter(|p| p.z > edge && p.z < self.roof[1]));
            let [low, high] = around(&mut mesh.iter().map(p));
            // Around the building the floor is the ground.
            let size = low.abs().max(high.abs()) + 2.0 * GAP;
            self.wide = (size.max_element() / GAP).ceil() as usize * 2 + 1;
            self.heights = vec![0.0; self.wide * self.wide];
        }
        for f in mesh.chunks_exact(3) {
            let [a, b, c] = [p(&f[0]), p(&f[1]), p(&f[2])];
            let up = (b - a).cross(c - a);
            if a.z.max(b.z).max(c.z) > STEP || up.z.abs() < 0.6 * up.length() || up.z.abs() < 1e-4 {
                continue;
            }
            let half = (self.wide / 2) as f32;
            let first = (a.min(b).min(c).truncate() / GAP + half).ceil().max(Vec2::ZERO);
            let last = (a.max(b).max(c).truncate() / GAP + half).floor().min(Vec2::splat(2.0 * half));
            for j in first.y as usize..=last.y.max(-1.0) as isize as usize {
                for i in first.x as usize..=last.x as usize {
                    let q = (Vec2::new(i as f32, j as f32) - half) * GAP;
                    let side = |a: Vec3, b: Vec3| (b - a).truncate().perp_dot(q - a.truncate()) * up.z.signum();
                    if side(a, b) >= 0.0 && side(b, c) >= 0.0 && side(c, a) >= 0.0 {
                        let z = a.z - up.truncate().dot(q - a.truncate()) / up.z;
                        let h = &mut self.heights[j * self.wide + i];
                        *h = h.max(z);
                    }
                }
            }
        }
        self.close_cracks();
    }

    /// Feet don't fall into the cracks between two boards.
    fn close_cracks(&mut self) {
        let (old, wide) = (self.heights.clone(), self.wide);
        for i in wide..old.len().saturating_sub(wide) {
            let between = old[i - 1].min(old[i + 1]).max(old[i - wide].min(old[i + wide]));
            self.heights[i] = old[i].max(between);
        }
    }

    fn own(&self, p: Vec2) -> Vec2 {
        Vec2::from_angle(-self.angle).rotate(p - self.at)
    }

    /// How high the floor is over the ground.
    pub fn floor(&self, p: Vec2) -> f32 {
        let q = self.own(p) / GAP + (self.wide / 2) as f32;
        let last = self.wide as f32 - 1.0;
        if self.wide == 0 || q.min_element() < 0.0 || q.max_element() >= last {
            return 0.0;
        }
        let (i, j, f) = (q.x as usize, q.y as usize, q.fract());
        let h = |i: usize, j: usize| self.heights[j * self.wide + i];
        (h(i, j) * (1.0 - f.x) + h(i + 1, j) * f.x) * (1.0 - f.y) + (h(i, j + 1) * (1.0 - f.x) + h(i + 1, j + 1) * f.x) * f.y
    }

    /// The ridge runs along the longer side. Half as far as the walls are from each other across
    /// it, less than 0 if that is along y.
    pub fn across(&self) -> f32 {
        let [low, high] = if self.walls[0] == self.walls[1] { self.cover } else { self.walls };
        let half = (high - low) / 2.0;
        if half.x <= half.y { half.x } else { -half.y }
    }

    /// Whether rain and snow don't get to a place. The shader does the same.
    pub fn covers(&self, p: Vec3) -> bool {
        let q = self.own(p.truncate());
        let half = self.across();
        let side = if half > 0.0 { q.x / half } else { q.y / half };
        let high = self.roof[0] + (self.roof[1] - self.roof[0]) * (1.0 - side.abs().min(1.0)).powf(0.6);
        q.cmpgt(self.cover[0]).all() && q.cmplt(self.cover[1]).all() && p.z - self.base < high
    }

    /// Whether a place is between the walls and under the roof, and how far from the walls, up to 1.
    pub fn inside(&self, p: Vec3) -> f32 {
        let q = self.own(p.truncate());
        let deep = (q - self.walls[0]).min(self.walls[1] - q).min_element();
        if deep <= 0.0 || !self.covers(p) { 0.0 } else { (deep / 12.0).min(1.0) }
    }
}

/// What animals go around: all that is under the roof, and a little more.
#[derive(Debug, Clone, Copy)]
pub struct House {
    at: Vec2,
    angle: f32,
    low: Vec2,
    high: Vec2,
}

/// How far from the roof's edge animals stay.
const SHY: f32 = 14.0;

impl House {
    pub fn new(r: &Room) -> House {
        House::of(r.at, r.angle, r.cover)
    }

    /// Of a building that has no rooms, from its lowest to its highest x and y.
    pub fn of(at: Vec2, angle: f32, size: [Vec2; 2]) -> House {
        House { at, angle, low: size[0] - SHY, high: size[1] + SHY }
    }

    fn own(&self, p: Vec2) -> Vec2 {
        Vec2::from_angle(-self.angle).rotate(p - self.at)
    }

    fn world(&self, p: Vec2) -> Vec2 {
        self.at + Vec2::from_angle(self.angle).rotate(p)
    }

    /// The nearest place outside.
    pub fn out(&self, p: Vec2) -> Vec2 {
        let q = self.own(p);
        let (a, b) = (q - self.low, self.high - q);
        let deep = a.min(b).min_element();
        if deep <= 0.0 {
            return p;
        }
        self.world(match deep {
            _ if deep == a.x => Vec2::new(self.low.x, q.y),
            _ if deep == b.x => Vec2::new(self.high.x, q.y),
            _ if deep == a.y => Vec2::new(q.x, self.low.y),
            _ => Vec2::new(q.x, self.high.y),
        })
    }

    /// Whether the straight way between two places leads through it.
    fn between(&self, a: Vec2, b: Vec2) -> bool {
        let way = b - a;
        let (mut from, mut to) = (0.0f32, 1.0f32);
        for k in 0..2 {
            if way[k].abs() < 1e-4 {
                if a[k] <= self.low[k] + 0.5 || a[k] >= self.high[k] - 0.5 {
                    return false;
                }
                continue;
            }
            let (u, v) = ((self.low[k] + 0.5 - a[k]) / way[k], (self.high[k] - 0.5 - a[k]) / way[k]);
            (from, to) = (from.max(u.min(v)), to.min(u.max(v)));
        }
        from < to
    }

    /// Which corner to go to first on the way from one place to another, if it stands between them.
    pub fn around(&self, from: Vec2, to: Vec2) -> Option<Vec2> {
        let (a, b) = (self.own(self.out(from)), self.own(self.out(to)));
        if !self.between(a, b) {
            return None;
        }
        let far = |p: Vec2| self.low * (1.0 - p) + self.high * p + (p * 2.0 - 1.0) * 2.0;
        let corners = [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y].map(far);
        let rest = |i: usize| {
            // From a corner straight on, or by the next one.
            let next = [corners[(i + 1) % 4], corners[(i + 3) % 4]].into_iter().filter(|n| !self.between(*n, b));
            if self.between(corners[i], b) { next.map(|n| corners[i].distance(n) + n.distance(b)).fold(f32::INFINITY, f32::min) } else { corners[i].distance(b) }
        };
        let seen = (0..4).filter(|&i| !self.between(a, corners[i]));
        seen.map(|i| (a.distance(corners[i]) + rest(i), i)).min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, i)| self.world(corners[i]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_floor_is_as_high_as_its_boards() {
        let v = |x: f32, y: f32, z: f32| Vertex { pos: [x, y, z, 1.0], normal: [0.0; 4], uv: [0.0; 4] };
        let board = |z: f32, s: f32| [v(-s, -s, z), v(s, -s, z), v(s, s, z), v(-s, -s, z), v(s, s, z), v(-s, s, z)];
        let mut r = Room::new(Vec2::new(1000.0, 1000.0), 0.5, 10.0, [50.0, 100.0]);
        r.add(&[board(4.0, 40.0), board(60.0, 45.0), board(90.0, 45.0)].concat(), false);
        r.add(&board(5.0, 30.0), true);
        assert_eq!(r.floor(Vec2::new(1010.0, 1005.0)), 5.0);
        assert_eq!(r.floor(Vec2::new(1100.0, 1005.0)), 0.0);
        assert!((r.floor(r.at + Vec2::from_angle(0.5).rotate(Vec2::new(36.0, 0.0))) - 4.0).abs() < 0.01);
        assert!(r.covers(Vec3::new(1000.0, 1000.0, 100.0)) && !r.covers(Vec3::new(1000.0, 1000.0, 112.0)) && !r.covers(Vec3::new(1090.0, 1000.0, 20.0)));
        // Animals get around it from everywhere, and never through it.
        let h = House::new(&r);
        for i in 0..40 {
            let turn = |i: usize| r.at + Vec2::from_angle(i as f32 * 0.157) * 150.0;
            for k in 0..40 {
                let (mut p, to) = (turn(i), turn(k));
                let mut way = 0.0;
                while p.distance(to) > 1.0 {
                    p += (h.around(p, to).unwrap_or(to) - p).clamp_length_max(1.0);
                    way += 1.0;
                    assert!(h.out(p).distance(p) < 1.0 && way < 500.0, "{i} {k} {p} {to}");
                }
            }
        }
        assert!(r.inside(Vec3::new(1000.0, 1000.0, 30.0)) == 1.0 && r.inside(Vec3::new(1000.0, 1043.0, 30.0)) == 0.0);
    }
}
