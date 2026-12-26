//! Footprints that stay in soft ground, in the new version.
//!
//! The ground's shader looks up which prints are near a pixel and presses their pictures into it.

use crate::scene::Scene;
use glam::Vec2;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    Boot,
    Hoof,
    Fox,
    Bigfoot,
}

impl Kind {
    pub const ALL: [Kind; 4] = [Kind::Boot, Kind::Hoof, Kind::Fox, Kind::Bigfoot];

    /// The file of its picture in `tracks/`.
    pub fn file(self) -> &'static str {
        ["boot.png", "hoof.png", "fox.png", "bigfoot.png"][self as usize]
    }
    /// How long the square of its picture is, and how deep it goes into snow, in world units.
    fn size(self) -> [f32; 2] {
        [[6.4, 0.85], [2.6, 0.75], [2.0, 0.5], [8.5, 1.4]][self as usize]
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Print {
    pub at: Vec2,
    pub yaw: f32,
    pub kind: Kind,
    pub left: bool,
}

/// Pixels along each side of a picture of a print.
pub const PICTURE: usize = 256;
/// The most prints there are. The oldest go first.
pub const MOST: usize = 6000;
/// Cells along each side of the square around the viewer that shows prints, their size in world
/// units, and how many prints each can show. The shader has the same numbers.
pub const CELLS: usize = 128;
pub const CELL: f32 = 8.0;
pub const DEEP: usize = 6;
/// Falling snow has filled a print after so many seconds.
const FILLED: f32 = 1500.0;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Pressed {
    at: [f32; 2],
    /// Which way its toes point, divided by the size of the square.
    ahead: [f32; 2],
    /// How deep, in world units.
    deep: f32,
    /// The number of its picture.
    kind: f32,
    /// -1 for a right foot.
    side: f32,
    size: f32,
}

#[derive(Default)]
pub struct Tracks {
    /// Prints, how soft the ground is there, and how much snow had fallen when they were made. A
    /// new one replaces the oldest at `next` once there are too many.
    all: Vec<(Print, f32, f32)>,
    next: usize,
    /// The time of the last list, how much snow had fallen by then, and how much falls a second.
    now: f32,
    fallen: f32,
    falling: f32,
    /// Where the list for the shader was made for, and when.
    made: Option<(Vec2, f32)>,
}

impl Tracks {
    /// None yet, where so much snow falls.
    pub fn new(falling: f32) -> Tracks {
        Tracks { falling, ..Default::default() }
    }

    pub fn add(&mut self, p: Print, scene: &Scene) {
        self.add_old(p, 0.0, scene);
    }

    /// A print that has been there for a while.
    pub fn add_old(&mut self, p: Print, age: f32, scene: &Scene) {
        if scene.growth.is_none() {
            return;
        }
        let one = (p, scene.soft(p.at), self.fallen - age * self.falling);
        if self.all.len() < MOST {
            self.all.push(one);
        } else {
            self.all[self.next] = one;
            self.next = (self.next + 1) % MOST;
        }
        self.made = None;
    }

    /// Another graphics card or buffer needs the list again.
    pub fn renew(&mut self) {
        self.made = None;
    }

    pub fn clear(&mut self, falling: f32) {
        *self = Tracks::new(falling);
    }

    pub fn len(&self) -> usize {
        self.all.len()
    }

    pub fn is_empty(&self) -> bool {
        self.all.is_empty()
    }

    /// The prints around the viewer, and which of them each cell shows, counted from 1. Nothing if
    /// the last list still does.
    pub fn list(&mut self, eye: Vec2, seconds: f32, falling: f32) -> Option<(Vec<Pressed>, Vec<u32>)> {
        self.fallen += (seconds - self.now).clamp(0.0, 1.0) * falling;
        (self.now, self.falling) = (seconds, falling);
        if self.made.is_some_and(|(at, when)| at.distance(eye) < CELL * 4.0 && (seconds - when).abs() < 20.0) {
            return None;
        }
        self.made = Some((eye, seconds));
        let reach = (CELLS / 2 - 6) as f32 * CELL;
        let mut prints = Vec::new();
        let mut cells = vec![0u32; CELLS * CELLS * DEEP];
        // The newest first, so that they are the ones that a full cell shows.
        let order = (0..self.all.len()).map(|i| (self.next + self.all.len() - 1 - i) % self.all.len());
        for (p, soft, when) in order.map(|i| self.all[i]) {
            let d = (p.at - eye).abs();
            if d.max_element() > reach {
                continue;
            }
            let [size, deep] = p.kind.size();
            let left = 1.0 - (self.fallen - when) / FILLED;
            if left < 0.12 {
                continue;
            }
            prints.push(Pressed {
                at: p.at.into(),
                ahead: (Vec2::from_angle(p.yaw) / size).into(),
                deep: deep * soft * left.min(1.0),
                kind: p.kind as u32 as f32,
                side: if p.left { 1.0 } else { -1.0 },
                size,
            });
            // Whatever cell its square can reach, however it is turned.
            let r = size * 0.71;
            let [lo, hi] = [p.at - r, p.at + r].map(|q| (q / CELL).floor().as_ivec2());
            for y in lo.y..=hi.y {
                for x in lo.x..=hi.x {
                    let c = (y.rem_euclid(CELLS as i32) as usize * CELLS + x.rem_euclid(CELLS as i32) as usize) * DEEP;
                    if let Some(free) = cells[c..c + DEEP].iter_mut().find(|v| **v == 0) {
                        *free = prints.len() as u32;
                    }
                }
            }
        }
        Some((prints, cells))
    }
}

/// Leaves prints behind someone who walks.
#[derive(Debug, Clone, Copy)]
pub struct Walker {
    last: Vec2,
    left: bool,
}

impl Walker {
    pub fn new(at: Vec2) -> Walker {
        Walker { last: at, left: false }
    }

    /// The next print, if the feet have gone far enough since the last one.
    pub fn step(&mut self, at: Vec2, kind: Kind, stride: f32, apart: f32) -> Option<Print> {
        let way = at - self.last;
        // Whoever is somewhere else at once didn't walk there.
        if way.length() > stride * 6.0 {
            self.last = at;
        }
        if way.length() < stride || way.length() > stride * 6.0 {
            return None;
        }
        self.last = at;
        self.left = !self.left;
        let side = way.normalize_or(Vec2::X).perp() * if self.left { apart } else { -apart };
        // Feet point a little outward.
        let yaw = way.to_angle() + if self.left { 0.09 } else { -0.09 };
        Some(Print { at: at + side, yaw, kind, left: self.left })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tracks(prints: &[(Vec2, f32)]) -> Tracks {
        let p = |&(at, when): &(Vec2, f32)| (Print { at, yaw: 0.0, kind: Kind::Boot, left: true }, 1.0, when);
        Tracks { all: prints.iter().map(p).collect(), ..Default::default() }
    }

    #[test]
    fn cells_know_their_prints() {
        let at = Vec2::new(2044.0, 2052.0);
        let mut t = tracks(&[(at, 0.0), (Vec2::new(9000.0, 0.0), 0.0)]);
        let (prints, cells) = t.list(Vec2::new(2000.0, 2000.0), 1.0, 0.0).unwrap();
        assert_eq!(prints.len(), 1);
        let c = (at / CELL).floor().as_ivec2() % CELLS as i32;
        assert_eq!(cells[(c.y as usize * CELLS + c.x as usize) * DEEP], 1);
        assert!(t.list(Vec2::new(2001.0, 2000.0), 1.1, 0.0).is_none());
        assert!(t.list(Vec2::new(2100.0, 2000.0), 1.1, 0.0).is_some());
    }

    #[test]
    fn snow_fills_them() {
        let mut t = tracks(&[(Vec2::ZERO, 0.0)]);
        let fresh = t.list(Vec2::ZERO, 0.0, 1.0).unwrap().0[0].deep;
        // Nothing falls for a while, then a little, then much.
        let mut seconds = 0.0;
        let mut after = |falling: f32| {
            for _ in 0..(FILLED / 2.0) as u32 {
                seconds += 1.0;
                t.list(Vec2::ZERO, seconds, falling);
            }
            t.made = None;
            t.list(Vec2::ZERO, seconds, 0.0).unwrap().0.first().map_or(0.0, |p| p.deep)
        };
        assert_eq!(after(0.0), fresh);
        let half = after(1.0);
        assert!(half > fresh * 0.4 && half < fresh * 0.6);
        assert_eq!(after(0.0), half);
        assert_eq!(after(1.0), 0.0);
    }

    #[test]
    fn feet_take_turns() {
        let mut w = Walker::new(Vec2::ZERO);
        assert!(w.step(Vec2::new(5.0, 0.0), Kind::Boot, 14.0, 2.0).is_none());
        let a = w.step(Vec2::new(15.0, 0.0), Kind::Boot, 14.0, 2.0).unwrap();
        let b = w.step(Vec2::new(30.0, 0.0), Kind::Boot, 14.0, 2.0).unwrap();
        assert!(a.left != b.left && a.at.y == 2.0 && b.at.y == -2.0);
        assert!(w.step(Vec2::new(900.0, 0.0), Kind::Boot, 14.0, 2.0).is_none());
    }
}
