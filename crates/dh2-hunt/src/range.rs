//! The target range: the original's targets, at distances worth trying a weapon at.

use crate::voice::Aim;
use dh2_preview::render::Camera;
use dh2_preview::scene::Scene;
use dh2_preview::EYES;
use glam::{Vec2, Vec3};

/// World units in a yard.
const YARD: f32 = 24.0;
/// Where one stands in the shelter, seen from its middle: behind the right one of its benches.
const BENCH: Vec2 = Vec2::new(39.5, -10.5);
/// The original's shack has no door. One is inside, sees out of its window, and can't go farther than
/// this to the side and ahead (0x44a93b).
const SHUFFLE: Vec2 = Vec2::new(10.0, 8.0);
/// How high the eyes are there (0x442100): at the height of the window.
const SITTING: f32 = 15.0;
/// How far the targets are, in yards, and how far to the right as a part of that.
const PLACES: [(f32, f32); 8] = [(25.0, -0.12), (25.0, 0.12), (50.0, -0.22), (50.0, 0.16), (100.0, -0.10), (100.0, 0.05), (150.0, -0.03), (200.0, 0.11)];
/// The rings end this far from the middle, as a part of the picture.
const RINGS: f32 = 0.254;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Rings,
    Grid,
    /// A picture of a deer, and one made of foam.
    Deer,
    Foam,
}

/// Where one stands on a map with these objects, and whether that is the original's shack.
pub fn start<'a>(objects: impl IntoIterator<Item = (&'a str, Vec2)>) -> (Vec2, bool) {
    let of = |(name, at): (&str, Vec2)| match () {
        _ if name.contains("RangeShack") => Some((at + BENCH, false)),
        _ if name.contains("T_Shack") => Some((at, true)),
        _ => None,
    };
    objects.into_iter().find_map(of).unwrap_or((Vec2::splat(32768.0), false))
}

/// Whether a tree here would stand between the targets and the hunter, who starts there.
pub fn in_the_way(tree: Vec2, start: Vec2) -> bool {
    let d = tree - start;
    d.y > -120.0 && d.y < 230.0 * YARD && d.x.abs() < 130.0 + d.y.max(0.0) * 0.26
}

struct Target {
    kind: Kind,
    /// The middle of its lower edge. It is square, and looks south.
    at: Vec3,
    size: f32,
    yards: f32,
}

#[derive(Default)]
pub struct Range {
    targets: Vec<Target>,
    pub holes: Vec<Vec3>,
    pub hits: u32,
    points: u32,
    /// The middle of the original's shack, if one is in there.
    shack: Option<Vec2>,
    /// The original has a button that keeps the weapon still (0x432910).
    pub steady: bool,
}

impl Range {
    /// Puts the targets of a map where they are good to shoot at, and the hunter before them.
    pub fn new(scene: &mut Scene, cam: &mut Camera) -> Range {
        let (start, shack) = start(scene.places.iter().map(|p| (p.0.as_str(), p.1)));
        scene.plants.retain(|p| p.1.size < 25.0 || !in_the_way(Vec2::new(p.1.pos[0], p.1.pos[1]), start));
        if shack {
            // Its window is on its own x side, and the targets stand here in the north.
            let window = scene.objects.iter_mut().enumerate().find(|(i, o)| Vec2::new(o.1.pos[0], o.1.pos[1]) == start && !scene.flats.iter().any(|f| f.1 == *i));
            window.into_iter().for_each(|(_, o)| o.1.angle = std::f32::consts::FRAC_PI_2);
        }
        let mut all = Vec::new();
        let mut order: Vec<usize> = (0..scene.flats.len()).collect();
        // One of each first, the rings before all others.
        let kind = |name: &str| match name {
            n if n.contains("Target3") => Kind::Rings,
            n if n.contains("Target2") => Kind::Grid,
            n if n.contains("Target1") => Kind::Deer,
            _ => Kind::Foam,
        };
        order.sort_by_key(|&i| {
            let k = kind(&scene.flats[i].0) as usize;
            let before = scene.flats[..i].iter().filter(|f| kind(&f.0) as usize == k).count();
            (before, k)
        });
        for (&f, (yards, aside)) in order.iter().zip(PLACES) {
            let (name, object) = (scene.flats[f].0.clone(), scene.flats[f].1);
            let p = start + Vec2::new(aside, 1.0) * yards * YARD;
            let at = Vec3::new(p.x, p.y, scene.ground(p.x, p.y));
            let o = &mut scene.objects[object].1;
            (o.pos, o.angle) = (at.into(), 0.0);
            all.push(Target { kind: kind(&name), at, size: o.size, yards });
        }
        *cam = Camera::new(start.extend(scene.ground(start.x, start.y) + if shack { SITTING } else { EYES }), std::f32::consts::FRAC_PI_2, 0.0);
        Range { targets: all, shack: shack.then_some(start), ..Default::default() }
    }

    /// Whether one is in the original's shack.
    pub fn shut(&self) -> bool {
        self.shack.is_some()
    }

    /// How high the eyes of one who stands are.
    pub fn eyes(&self) -> f32 {
        if self.shack.is_some() { SITTING } else { EYES }
    }

    /// In the shack one stays, wherever one wants to go.
    pub fn inside(&self, to: Vec2) -> Option<Vec2> {
        self.shack.map(|s| to.clamp(s - SHUFFLE, s + SHUFFLE))
    }

    /// Where a line goes through a target, as a part of the line.
    pub fn struck(&self, from: Vec3, to: Vec3) -> Option<(f32, usize)> {
        let through = |(i, t): (usize, &Target)| {
            let part = (t.at.y - from.y) / (to.y - from.y);
            let p = from.lerp(to, part);
            let (u, v) = t.on(p);
            ((0.0..=1.0).contains(&part) && t.solid(u, v)).then_some((part, i))
        };
        self.targets.iter().enumerate().filter_map(through).min_by(|a, b| a.0.total_cmp(&b.0))
    }

    /// Whether a line goes past one of the targets closely.
    pub fn near(&self, from: Vec3, way: Vec3) -> bool {
        self.targets.iter().any(|t| {
            let (u, v) = t.on(from + way * ((t.at.y - from.y) / way.y.max(1e-3)));
            (u - 0.5).abs().max((v - 0.5).abs()) < 1.0
        })
    }

    /// Makes a hole, and says how good it was.
    pub fn hit(&mut self, i: usize, at: Vec3) -> (String, Aim) {
        self.hits += 1;
        self.holes.push(at - Vec3::Y * 0.2);
        let t = &self.targets[i];
        let (u, v) = t.on(at);
        let (text, points) = t.say(u, v);
        self.points += points;
        let all = if points > 0 { format!(", {} in all", self.points) } else { String::new() };
        (format!("{:.0} yards: {text}{all}", t.yards), t.aim(u, v))
    }

    pub fn fresh(&mut self) {
        self.holes.clear();
        self.points = 0;
    }
}

impl Target {
    /// Where a point is on the picture: from the left and from above, 0 to 1.
    fn on(&self, p: Vec3) -> (f32, f32) {
        ((p.x - self.at.x) / self.size + 0.5, 1.0 - (p.z - self.at.z) / self.size)
    }

    /// Whether there is something at this place, rather than air.
    fn solid(&self, u: f32, v: f32) -> bool {
        match self.kind {
            // Body, neck and head, and legs, roughly.
            Kind::Foam => [[0.12, 0.38, 0.62, 0.60], [0.55, 0.22, 0.86, 0.45], [0.12, 0.60, 0.62, 0.86]].iter().any(|r| (r[0]..r[2]).contains(&u) && (r[1]..r[3]).contains(&v)),
            _ => (0.03..0.97).contains(&u) && (0.09..0.91).contains(&v),
        }
    }

    fn middle(&self) -> Vec2 {
        match self.kind {
            Kind::Rings => Vec2::new(0.496, 0.477),
            Kind::Grid => Vec2::new(0.484, 0.473),
            Kind::Deer => Vec2::new(0.555, 0.465),
            Kind::Foam => Vec2::new(0.48, 0.465),
        }
    }

    fn aim(&self, u: f32, v: f32) -> Aim {
        let d = Vec2::new(u, v) - self.middle();
        match () {
            _ if d.length() < 0.055 => Aim::Good,
            // Neither far off nor clearly to one side.
            _ if d.length() < 0.11 || d.abs().min_element() > d.abs().max_element() * 0.6 => Aim::Hit,
            _ if d.x.abs() > d.y.abs() => if d.x > 0.0 { Aim::Right } else { Aim::Left },
            _ => if d.y > 0.0 { Aim::Low } else { Aim::High },
        }
    }

    fn say(&self, u: f32, v: f32) -> (String, u32) {
        let from = Vec2::new(u, v) - self.middle();
        match self.kind {
            Kind::Rings => {
                let ring = (from.length() / RINGS * 10.0) as u32;
                let points = 10_u32.saturating_sub(ring);
                match points {
                    0 => ("outside the rings".into(), 0),
                    10 => ("bull's eye, 10 points".into(), 10),
                    1 => ("1 point".into(), 1),
                    n => (format!("{n} points"), n),
                }
            }
            Kind::Grid => {
                let d = from / 0.072;
                let part = |n: f32, more: &str, less: &str| {
                    let n = n.round() as i32;
                    (n != 0).then(|| format!("{} {}", n.abs(), if n > 0 { more } else { less }))
                };
                let all: Vec<String> = [part(d.x, "right", "left"), part(d.y, "low", "high")].into_iter().flatten().collect();
                (if all.is_empty() { "in the middle".into() } else { format!("squares off: {}", all.join(", ")) }, 0)
            }
            Kind::Deer | Kind::Foam => {
                (if from.length() < 0.055 { "in the heart" } else { "missed the heart" }.into(), 0)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn target(kind: Kind) -> Range {
        Range { targets: vec![Target { kind, at: Vec3::new(100.0, 600.0, 10.0), size: 26.0, yards: 25.0 }], ..Default::default() }
    }

    #[test]
    fn nothing_stands_before_the_targets() {
        for (yards, aside) in PLACES {
            assert!((0..=20).all(|i| in_the_way(Vec2::ONE + Vec2::new(aside, 1.0) * yards * YARD * i as f32 / 20.0, Vec2::ONE)));
        }
        assert!(!in_the_way(Vec2::new(900.0, 100.0), Vec2::ZERO));
    }

    #[test]
    fn the_middle_scores_ten_and_beside_it_is_nothing() {
        let mut r = target(Kind::Rings);
        let from = Vec3::new(100.0, 0.0, 20.0);
        let middle = Vec3::new(100.0 - 0.1, 600.0, 10.0 + 26.0 * 0.523);
        let (part, i) = r.struck(from, from.lerp(middle, 2.0)).unwrap();
        assert!((part - 0.5).abs() < 1e-4);
        assert_eq!(r.hit(i, middle).0, "25 yards: bull's eye, 10 points, 10 in all");
        assert_eq!(r.hit(i, middle + Vec3::X * 26.0 * RINGS * 0.35).0, "25 yards: 7 points, 17 in all");
        assert!(r.struck(from, from + (middle + Vec3::X * 20.0 - from) * 2.0).is_none());
        assert!(r.struck(from, from.lerp(middle, 0.9)).is_none());
    }

    #[test]
    fn the_grid_tells_how_far_off_a_shot_is() {
        let mut r = target(Kind::Grid);
        let middle = Vec3::new(100.0 + 26.0 * (0.484 - 0.5), 600.0, 10.0 + 26.0 * (1.0 - 0.473));
        assert_eq!(r.hit(0, middle).0, "25 yards: in the middle");
        assert_eq!(r.hit(0, middle + Vec3::new(2.0, 0.0, 1.0) * 26.0 * 0.072).0, "25 yards: squares off: 2 right, 1 high");
    }
}
