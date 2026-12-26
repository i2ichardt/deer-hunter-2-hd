//! Sandbags and other things to lay a weapon on, so that the aim is steady.

use dh2_preview::scene::Scene;
use glam::{Vec2, Vec3};
use std::f32::consts::FRAC_PI_2;

/// The things to rest on: the name of the object, and the middle of the top from the object's own.
/// One lays a weapon across them towards the object's front.
const PLACES: [(&str, Vec3); 2] = [("RangeShack", Vec3::new(39.9, 12.1, 15.4)), ("RangeShack", Vec3::new(-44.1, 12.1, 15.4))];
/// World units in a metre of an object.
const METRE: f32 = 4.0 / 0.3048;
/// From how far behind it one can lean onto it, and how far to the side.
const BEHIND: f32 = 40.0;
const BESIDE: f32 = 16.0;
/// The same for a rail or a sill, which is thinner, and past whose ends one can lean a little.
const CLOSE: f32 = 27.0;
const PAST: f32 = 5.0;
/// How far the eye is over the top of what one can lean onto.
const OVER: std::ops::Range<f32> = 2.0..17.0;
/// How far one can look to the side before it goes there, and once it lies there.
const ABOUT: f32 = 0.75;
const TURNS: f32 = 0.42;
/// How far down and up it can point.
const TIPS: [f32; 2] = [-0.14, 0.12];
/// Over a sill, and over one high above the ground.
const WINDOW: [f32; 2] = [-0.25, 0.2];
const TOWER: [f32; 2] = [-0.6, 0.2];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rest {
    /// The middle of the top.
    pub top: Vec3,
    /// Where one shoots to.
    pub yaw: f32,
    /// How far from its middle along it one can lay a weapon. None: only on the middle.
    along: Option<f32>,
    /// How far the weapon turns to the side there, and down and up.
    pub turns: f32,
    pub tips: [f32; 2],
}

/// How a weapon lies there: the place of its fore-end that touches, seen from the eye in metres, and
/// with how much of the view it is drawn, upright, in degrees.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lies {
    pub at: Vec3,
    pub fov: f32,
}

impl Rest {
    pub fn all(scene: &Scene) -> Vec<Rest> {
        let of = |(name, at, angle): &(String, Vec2, f32)| {
            let (at, angle, high) = (*at, *angle, scene.ground(at.x, at.y));
            let here: Vec<Rest> = PLACES.iter().filter(|p| name.contains(p.0)).map(|p| Rest { top: (at + Vec2::from_angle(angle).rotate(p.1.truncate())).extend(high + p.1.z), yaw: angle + FRAC_PI_2, along: None, turns: TURNS, tips: TIPS }).collect();
            here
        };
        let rail = |&(top, yaw, along): &(Vec3, f32, f32)| {
            let high = top.z - scene.ground(top.x, top.y) > 80.0;
            Rest { top, yaw, along: Some(along), turns: if high { 0.75 } else { 0.55 }, tips: if high { TOWER } else { WINDOW } }
        };
        scene.places.iter().flat_map(of).chain(scene.rests.iter().map(rail)).collect()
    }

    /// The place on it that somebody can lean onto whose eye is here and who looks there.
    pub fn takes(&self, at: Vec3, yaw: f32) -> Option<Rest> {
        let d = Vec2::from_angle(-self.yaw).rotate(at.truncate() - self.top.truncate());
        if self.aside(yaw).abs() > ABOUT.max(self.turns + 0.1) || !OVER.contains(&(at.z - self.top.z)) {
            return None;
        }
        let Some(along) = self.along else { return ((-BEHIND..-3.0).contains(&d.x) && d.y.abs() < BESIDE).then_some(*self) };
        let by = d.y.clamp(-along, along);
        // From there on it is the middle.
        let here = Rest { top: self.top + (Vec2::from_angle(self.yaw).perp() * by).extend(0.0), along: Some(0.0), ..*self };
        ((-CLOSE..-3.0).contains(&d.x) && (d.y - by).abs() < PAST).then_some(here)
    }

    /// How far to the left of straight ahead that is.
    pub fn aside(&self, yaw: f32) -> f32 {
        let d = yaw - self.yaw;
        d.sin().atan2(d.cos())
    }

    /// Where the eye is when a weapon lies there and points there. `fov` is that of the view: the
    /// weapon is drawn with another, so it only seems to lie there from the right distance.
    pub fn eye(&self, lies: Lies, yaw: f32, pitch: f32, fov: f32) -> Vec3 {
        let wide = |f: f32| (f / 2.0).to_radians().tan();
        let from = lies.at * Vec3::new(1.0, wide(lies.fov) / wide(fov), 1.0) * METRE;
        let side = Vec2::from_angle(yaw - FRAC_PI_2).extend(0.0);
        let ahead = (Vec2::from_angle(yaw) * pitch.cos()).extend(pitch.sin());
        self.top - (side * from.x + ahead * from.y + side.cross(ahead) * from.z)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_weapon_lies_on_the_bags_wherever_it_points() {
        let r = Rest { top: Vec3::new(100.0, 200.0, 15.0), yaw: FRAC_PI_2, along: None, turns: TURNS, tips: TIPS };
        let lies = Lies { at: Vec3::new(0.0, 0.55, -0.09), fov: 60.0 };
        for (yaw, pitch) in [(FRAC_PI_2, 0.0), (1.2, 0.2), (1.9, -0.1)] {
            let d = r.top - r.eye(lies, yaw, pitch, 46.4);
            let ahead = (Vec2::from_angle(yaw) * pitch.cos()).extend(pitch.sin());
            let up = Vec2::from_angle(yaw - FRAC_PI_2).extend(0.0).cross(ahead);
            // As far below the middle of the picture as the weapon's own fore-end.
            let seen = d.dot(up) / d.dot(ahead) / 23.2_f32.to_radians().tan();
            assert!((seen - -0.09 / 0.55 / 30_f32.to_radians().tan()).abs() < 1e-3, "{seen}");
            assert!((8.0..11.0).contains(&d.dot(ahead)) && d.z < 3.0);
        }
    }

    #[test]
    fn one_has_to_stand_behind_it_and_look_over_it() {
        let r = Rest { top: Vec3::new(0.0, 0.0, 15.0), yaw: FRAC_PI_2, along: None, turns: TURNS, tips: TIPS };
        let takes = |x: f32, y: f32, yaw: f32| r.takes(Vec3::new(x, y, 22.0), yaw).is_some();
        assert!(takes(3.0, -22.0, 1.4));
        assert!(!takes(3.0, -22.0, -1.4));
        assert!(!takes(3.0, 10.0, 1.4));
        assert!(!takes(30.0, -22.0, 1.4));
        // Angles don't end at a full turn.
        assert!(takes(3.0, -22.0, 1.4 + std::f32::consts::TAU));
    }
    #[test]
    fn along_a_rail_it_lies_where_one_stands() {
        let r = Rest { top: Vec3::new(0.0, 0.0, 113.0), yaw: FRAC_PI_2, along: Some(16.0), turns: 0.75, tips: TOWER };
        let on = |x: f32, z: f32| r.takes(Vec3::new(x, -9.0, z), 1.4).map(|r| r.top.x);
        assert!(on(7.0, 122.0).is_some_and(|x| (x - 7.0).abs() < 0.01) && on(18.0, 122.0).is_some_and(|x| (x - 16.0).abs() < 0.01));
        // Neither from beyond its end, nor from the ground below.
        assert!(on(24.0, 122.0).is_none() && on(7.0, 22.0).is_none());
        // There it stays.
        let lies = r.takes(Vec3::new(7.0, -9.0, 122.0), 1.4);
        assert!(lies.is_some_and(|l| l.takes(Vec3::new(8.0, -9.0, 122.0), 1.0).map(|r| r.top) == Some(l.top)));
    }
}
