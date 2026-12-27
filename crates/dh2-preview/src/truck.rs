//! What shots do to the hunter's own truck: tires lose their air, so that it leans, and windows and
//! lamps break. It is all in fun, and the truck is whole again at the next hunt.

use crate::holes::Hole;
use crate::scene::{Scene, Vertex};
use glam::{Vec2, Vec3};
use std::collections::HashMap;

/// World units to a meter of the model.
const METER: f32 = 13.1234;
/// How far the middle of a wheel comes down without air. The shader knows it too.
pub const FLAT: f32 = 1.9;
/// How far from the middle of a wheel its tire begins.
pub const RIM: f32 = 2.95;
/// Where the wheels are, ahead of and beside the middle.
const WHEELS: Vec2 = Vec2::new(21.65, 10.5);
/// Broken glass has its distance from the edge added to this.
pub const BROKEN: f32 = 20.0;
/// A broken mirror has the places on its glass instead: across from this number, and up from
/// `BROKEN` + 2. Its glass is flat, with corners only at its corners.
const MIRROR: f32 = 30.0;
/// Half the width and height of its glass.
const GLASS: [f32; 2] = [1.115, 0.695];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Window,
    /// It only cracks the first time.
    Windshield,
    Headlight,
    Taillight,
    Blinker,
    /// The glass of a side mirror.
    Mirror,
    /// All of a side mirror but its arm. It is knocked off.
    Housing,
}

impl Kind {
    pub fn is_window(self) -> bool {
        matches!(self, Kind::Window | Kind::Windshield)
    }
}

/// Something made of glass.
#[derive(Debug, Clone)]
pub struct Pane {
    pub kind: Kind,
    pub object: usize,
    /// The corners in the scene, by threes, and how far each is from the edge.
    pub corners: Vec<(usize, f32)>,
}

/// Which wheel an object is: front left, front right, rear left or rear right.
pub fn wheel(s: &Scene, object: usize) -> Option<usize> {
    let m = s.objects[object].1.mirror;
    (m < -1.5).then(|| (-m - 1.5) as usize)
}

/// How far the body has come down: in its middle, and for each unit ahead and to the left.
pub fn sag(air: [f32; 4]) -> [f32; 3] {
    let [a, b, c, d] = air.map(|a| (1.0 - a) * FLAT);
    [(a + b + c + d) / 4.0, (a + b - c - d) / 4.0 / WHEELS.x, (a + c - b - d) / 4.0 / WHEELS.y]
}

/// How far the truck has come down at a place, if it stands there.
pub fn drop(s: &Scene, air: [f32; 4], at: Vec2) -> f32 {
    let Some((mid, turn)) = s.truck.filter(|_| air != [1.0; 4]) else { return 0.0 };
    let p = Vec2::from_angle(-turn).rotate(at - mid);
    let [all, x, y] = sag(air);
    if p.x.abs() < 40.0 && p.y.abs() < 17.0 { all + x * p.x + y * p.y } else { 0.0 }
}

fn place(v: &Vertex) -> Vec3 {
    Vec3::from_slice(&v.pos)
}

/// The glass that a face of an object belongs to, by the first of its corners.
pub fn pane(s: &Scene, object: usize, first: usize) -> Option<Pane> {
    let (range, i) = &s.objects[object];
    let name = &s.names[object];
    if i.mirror != -1.0 || !["TruckGlass", "TruckNose", "TruckTrim", "TruckDoor"].iter().any(|n| name.contains(n)) {
        return None;
    }
    let range = range.start as usize..range.end as usize;
    let key = |k: usize| place(&s.vertices[k]).to_array().map(|v| (v * 1000.0).round() as i32);
    // Everything that hangs together with a face.
    let mut at: HashMap<[i32; 3], Vec<usize>> = HashMap::new();
    range.clone().for_each(|k| at.entry(key(k)).or_default().push(k - (k - range.start) % 3));
    let whole = |first: usize| {
        let (mut faces, mut open) = (vec![first], vec![first]);
        let mut seen: std::collections::HashSet<usize> = [first].into();
        while let Some(f) = open.pop() {
            for k in f..f + 3 {
                for &n in &at[&key(k)] {
                    if seen.insert(n) {
                        faces.push(n);
                        open.push(n);
                    }
                }
            }
        }
        faces
    };
    let mut faces = whole(first);
    let bounds = |faces: &[usize]| faces.iter().flat_map(|f| *f..*f + 3).map(|k| place(&s.vertices[k]) / METER).fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(p), b.max(p)));
    let (low, high) = bounds(&faces);
    let mid = (low + high) / 2.0;
    // Which side is outside.
    let out = if name.contains("Left") { 1.0 } else { -1.0 };
    let kind = match () {
        _ if name.contains("TruckGlass") && high.z - low.z < 0.2 => Kind::Headlight,
        _ if name.contains("TruckGlass") => if mid.x > 0.0 && mid.y.abs() < 0.2 { Kind::Windshield } else { Kind::Window },
        // Fluted, which nothing else there is.
        _ if name.contains("TruckNose") && faces.len() > 1500 => Kind::Blinker,
        _ if name.contains("TruckTrim") && high.x < -2.6 && faces.len() > 200 => Kind::Taillight,
        // Farther out than the arm. The glass is less high than what is around it.
        _ if name.contains("TruckDoor") && mid.y * out > 0.12 => if high.z - low.z < 0.115 { Kind::Mirror } else { Kind::Housing },
        _ => return None,
    };
    if kind == Kind::Housing {
        let beside = |f: usize| (f..f + 3).any(|k| (place(&s.vertices[k]) / METER).y * out > 0.12);
        let mut left: std::collections::BTreeSet<usize> = range.clone().step_by(3).filter(|f| beside(*f)).collect();
        faces.clear();
        while let Some(f) = left.pop_first() {
            let one = whole(f);
            one.iter().for_each(|f| { left.remove(f); });
            let (low, high) = bounds(&one);
            if (low + high).y / 2.0 * out > 0.12 {
                faces.extend(one);
            }
        }
    }
    if kind == Kind::Taillight {
        // Three pieces, one above the other.
        faces = range.clone().step_by(3).filter(|f| (*f..*f + 3).map(|k| place(&s.vertices[k]) / METER).all(|p| p.x < -2.6 && p.y * mid.y > 0.0 && (0.928..1.264).contains(&p.z))).collect();
    }
    faces.sort_unstable();
    // The sides of only one face are the edge.
    let mut sides: HashMap<[[i32; 3]; 2], (usize, [Vec3; 2])> = HashMap::new();
    for f in &faces {
        for (a, b) in [(0, 1), (1, 2), (2, 0)] {
            let mut k = [key(f + a), key(f + b)];
            k.sort_unstable();
            sides.entry(k).or_insert((0, [place(&s.vertices[f + a]), place(&s.vertices[f + b])])).0 += 1;
        }
    }
    let edge: Vec<[Vec3; 2]> = sides.into_values().filter(|s| s.0 == 1).map(|s| s.1).collect();
    let far = |p: Vec3| edge.iter().map(|[a, b]| (p - a.lerp(*b, ((p - *a).dot(*b - *a) / (*b - *a).length_squared().max(1e-9)).clamp(0.0, 1.0))).length()).fold(3.0, f32::min);
    let corners = faces.iter().flat_map(|f| *f..*f + 3).map(|k| (k, far(place(&s.vertices[k])))).collect();
    Some(Pane { kind, object, corners })
}

impl Pane {
    /// Of all of a mirror, only its glass.
    pub fn glass(&self, s: &Scene) -> Option<Pane> {
        self.corners.iter().step_by(3).filter_map(|c| pane(s, self.object, c.0)).find(|p| p.kind == Kind::Mirror)
    }

    /// Whether a hole is in it.
    pub fn has(&self, h: &Hole) -> bool {
        h.object.is_some_and(|(o, k)| o == self.object && self.corners.iter().any(|c| c.0 == k))
    }

    /// What the shader needs to know of each corner, once it is broken.
    pub fn marks(&self, s: &Scene) -> Vec<(usize, [f32; 2])> {
        let at = |k: usize| place(&s.vertices[k]);
        let (low, high) = self.corners.iter().fold((Vec3::MAX, Vec3::MIN), |(a, b), c| (a.min(at(c.0)), b.max(at(c.0))));
        let (mid, half) = ((low + high) / 2.0, ((high - low) / 2.0).max(Vec3::splat(1e-3)));
        let mark = |&(k, far): &(usize, f32)| {
            let p = (at(k) - mid) / half;
            let mark = match self.kind {
                Kind::Mirror => [BROKEN + 2.0 + p.z * GLASS[1], MIRROR + p.y * GLASS[0]],
                kind => [BROKEN + far, if kind.is_window() { 1.0 } else { 0.35 }],
            };
            (k, mark)
        };
        self.corners.iter().map(mark).collect()
    }

    /// Notes it in the scene. The shader leaves only jagged pieces along the edge.
    pub fn smash(&self, s: &mut Scene) {
        for (k, mark) in self.marks(s) {
            let v = &mut s.vertices[k];
            if self.kind == Kind::Housing {
                v.pos[..3].fill(0.0);
            }
            v.uv[2..].copy_from_slice(&mark);
        }
    }
}

/// Whether a corner is one of broken glass, where nothing is any more.
pub fn is_gone(v: &Vertex) -> bool {
    v.normal[3] == crate::scene::OBJECT && v.uv[2] > BROKEN - 5.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_leans_to_the_flat_tire() {
        let at = |air, x: f32, y: f32| {
            let [all, a, b] = sag(air);
            all + a * x * WHEELS.x + b * y * WHEELS.y
        };
        assert_eq!(sag([1.0; 4]), [0.0; 3]);
        assert!((at([0.0; 4], 1.0, -1.0) - FLAT).abs() < 1e-5);
        // Front right.
        let one = [1.0, 0.0, 1.0, 1.0];
        assert!((at(one, 1.0, -1.0) - FLAT * 0.75).abs() < 1e-5);
        assert!(at(one, -1.0, 1.0) < 0.0 && at(one, 1.0, 1.0) > 0.0);
    }
}
