//! What shots leave behind on trees, buildings, trucks and rocks: a piece of the surface around the
//! place that was struck, which the shader draws again with a hole in it. Arrows stay in there.

use crate::scene::{Instance, Scene, Vertex};
use glam::{Mat3, Quat, Vec2, Vec3};

/// More holes than this are forgotten, the oldest first, and so are those of so many corners.
pub const MOST: usize = 200;
pub const CORNERS: usize = 60_000;
/// How far above the surface the piece is.
const ABOVE: f32 = 0.02;
/// How far from a shot's end the surface can be: trunks stop shots a little before or behind it.
const NEAR: f32 = 3.0;
/// An arrow, in world units of 3 inches.
const ARROW: f32 = 9.6;

/// What something is made of. The shader knows the numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Stuff {
    Metal = 1,
    Wood,
    Bark,
    Stone,
    Glass,
    Cloth,
    Rubber,
    /// Not struck, but what sticks in there.
    Arrow,
}

impl Stuff {
    /// Of an object by its name, where its fine picture doesn't say so.
    fn named(name: &str) -> Stuff {
        match () {
            _ if name.contains("Glass") => Stuff::Glass,
            _ if name.contains("Wheel") => Stuff::Rubber,
            _ if name.contains("TruckInside") => Stuff::Cloth,
            _ if ["Rock", "Boulder", "Shelter", "Mine"].iter().any(|n| name.contains(n)) => Stuff::Stone,
            _ if name.contains("Truck") || name.contains("Ammo") => Stuff::Metal,
            _ => Stuff::Wood,
        }
    }

    /// In the order of the fine pictures.
    const FINES: [Stuff; 8] = [Stuff::Wood, Stuff::Wood, Stuff::Wood, Stuff::Stone, Stuff::Metal, Stuff::Wood, Stuff::Bark, Stuff::Cloth];

    /// How wide the piece is around a hole, in times the hole's.
    fn around(self) -> f32 {
        match self {
            Stuff::Glass => 11.0,
            Stuff::Bark | Stuff::Stone => 7.0,
            Stuff::Metal | Stuff::Wood => 6.0,
            _ => 4.0,
        }
    }
}

/// A corner of a piece. `mark`: where it is around the hole from -1 to 1, what it is made of, and a
/// number of its own.
#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Corner {
    pub thing: Vertex,
    pub mark: [f32; 4],
}

#[derive(Debug, Clone)]
pub struct Hole {
    pub at: Vec3,
    pub stuff: Stuff,
    pub corners: Vec<Corner>,
    pub place: Instance,
}

/// What made it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shot {
    /// Half as wide as it is, in world units.
    Bullet(f32),
    Arrow,
}

/// Where the shader puts a corner of an object or a plant, but for the wind.
fn world(s: &Scene, i: &Instance, v: &Vertex) -> Vec3 {
    let p = Quat::from_rotation_z(i.angle) * (Vec3::new(v.pos[0], v.pos[1], v.pos[2]) * i.size) + Vec3::from(i.pos);
    let lies = v.normal[3] == 0.0 && v.uv[3] > 3.5;
    p + Vec3::Z * if lies { s.ground(p.x, p.y) - s.ground(i.pos[0], i.pos[1]) } else { 0.0 }
}

/// Where a line goes through a face, as a part of the line.
fn through([a, b, c]: [Vec3; 3], from: Vec3, way: Vec3) -> Option<f32> {
    let (ab, ac) = (b - a, c - a);
    let p = way.cross(ac);
    let size = ab.dot(p);
    if size.abs() < 1e-9 {
        return None;
    }
    let q = (from - a).cross(ab);
    let (u, v, t) = ((from - a).dot(p) / size, way.dot(q) / size, ac.dot(q) / size);
    (u >= 0.0 && v >= 0.0 && u + v <= 1.0 && (0.0..=1.0).contains(&t)).then_some(t)
}

/// Where a line first meets an object or wood.
pub fn ahead(s: &Scene, from: Vec3, way: Vec3, far: f32) -> Option<Vec3> {
    let objects = s.objects.iter().enumerate().filter(|(n, o)| !o.1.turns() && !s.flats.iter().any(|f| f.1 == *n)).map(|(_, o)| (o.0.clone(), &o.1));
    let plants = s.plants.iter().filter(|p| Vec2::new(p.1.pos[0], p.1.pos[1]).distance(from.truncate()) < far).map(|(k, i)| (s.kinds[*k].0.start..s.kinds[*k].0.start + s.kinds[*k].1, i));
    let line = way * far;
    let hits = objects.chain(plants).flat_map(|(r, i)| (r.start as usize..r.end as usize).step_by(3).map(move |k| (i, k))).filter_map(|(i, k)| through([0, 1, 2].map(|c| world(s, i, &s.vertices[k + c])), from, line));
    hits.min_by(f32::total_cmp).map(|t| from + line * t)
}

/// The place of a face that is nearest to a point.
fn nearest([a, b, c]: [Vec3; 3], p: Vec3) -> Vec3 {
    let n = (b - a).cross(c - a).normalize_or_zero();
    let on = p - n * (p - a).dot(n);
    let side = |a: Vec3, b: Vec3| (b - a).cross(on - a).dot(n) >= 0.0;
    if n != Vec3::ZERO && side(a, b) && side(b, c) && side(c, a) {
        return on;
    }
    let edge = |a: Vec3, b: Vec3| a.lerp(b, ((p - a).dot(b - a) / (b - a).length_squared().max(1e-9)).clamp(0.0, 1.0));
    [edge(a, b), edge(b, c), edge(c, a)].into_iter().min_by(|a, b| a.distance_squared(p).total_cmp(&b.distance_squared(p))).unwrap_or(p)
}

fn mix(a: &Corner, b: &Corner, t: f32) -> Corner {
    let of = |a: [f32; 4], b: [f32; 4]| std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t);
    let (x, y) = (&a.thing, &b.thing);
    // Materials are numbers that nothing lies between.
    let mut normal: [f32; 4] = of(x.normal, y.normal);
    normal[3] = x.normal[3];
    let mut mark: [f32; 4] = of(a.mark, b.mark);
    mark[2..].copy_from_slice(&a.mark[2..]);
    Corner { thing: Vertex { pos: of(x.pos, y.pos), normal, uv: of(x.uv, y.uv) }, mark }
}

/// The part of a face where `far` is at most 1.
fn cut(face: Vec<(Corner, Vec3)>, far: impl Fn(Vec3) -> f32) -> Vec<(Corner, Vec3)> {
    let mut out = Vec::with_capacity(face.len() + 1);
    for (i, a) in face.iter().enumerate() {
        let b = &face[(i + 1) % face.len()];
        let (u, v) = (1.0 - far(a.1), 1.0 - far(b.1));
        if u >= 0.0 {
            out.push(*a);
        }
        if (u > 0.0 && v < 0.0) || (u < 0.0 && v > 0.0) {
            let t = u / (u - v);
            out.push((mix(&a.0, &b.0, t), a.1.lerp(b.1, t)));
        }
    }
    out
}

impl Hole {
    /// The holes that a shot makes which came this way and struck something at `at`: none if
    /// nothing is there after all.
    pub fn new(s: &Scene, at: Vec3, way: Vec3, shot: Shot, seed: f32) -> Vec<Hole> {
        let way = way.normalize_or(Vec3::X);
        let (from, line) = (at - way * NEAR, way * NEAR * 2.0);
        // What is there: its corners, where it stands, and its number if it is an object.
        let close = |i: &Instance, reach: f32| Vec2::new(i.pos[0], i.pos[1]).distance(at.truncate()) < reach + NEAR;
        let mut all: Vec<(std::ops::Range<u32>, &Instance, Option<usize>)> = Vec::new();
        for (n, (r, i)) in s.objects.iter().enumerate() {
            let reach = s.vertices[r.start as usize..r.end as usize].iter().map(|v| Vec2::new(v.pos[0], v.pos[1]).length_squared()).fold(0.0, f32::max).sqrt() * i.size;
            if close(i, reach) && !i.turns() && !s.flats.iter().any(|f| f.1 == n) {
                all.push((r.clone(), i, Some(n)));
            }
        }
        for (kind, i) in &s.plants {
            let (r, wood) = &s.kinds[*kind];
            // Trunks don't lean farther than this, and logs aren't longer.
            if *wood > 0 && close(i, i.size * 0.6) {
                all.push((r.start..r.start + wood, i, None));
            }
        }
        let faces = |r: &std::ops::Range<u32>| (r.start as usize..r.end as usize).step_by(3);
        let face = |i: &Instance, k: usize| [0, 1, 2].map(|c| world(s, i, &s.vertices[k + c]));
        let mut best: Option<(f32, Vec3, usize, usize)> = None;
        // Straight on first. A trunk may be thinner there than what stopped the shot.
        for (n, (r, i, _)) in all.iter().enumerate() {
            for k in faces(r) {
                if let Some(t) = through(face(i, k), from, line)
                    && best.is_none_or(|b| t < b.0)
                {
                    best = Some((t, from + line * t, n, k));
                }
            }
        }
        if best.is_none() {
            for (n, (r, i, _)) in all.iter().enumerate() {
                for k in faces(r) {
                    let p = nearest(face(i, k), at);
                    let d = p.distance(at);
                    if d < NEAR && best.is_none_or(|b| d < b.0) {
                        best = Some((d, p, n, k));
                    }
                }
            }
        }
        let Some((_, hit, n, k)) = best else { return Vec::new() };
        let (range, place, object) = &all[n];
        let first = &s.vertices[k];
        let stuff = match object {
            None => Stuff::Bark,
            Some(o) => s.stuff(*o, first),
        };
        let [a, b, c] = face(place, k);
        let mut out = (b - a).cross(c - a).normalize_or(-way);
        if out.dot(way) > 0.0 {
            out = -out;
        }
        // The grain goes up in trees, and with the fine picture elsewhere.
        let grain = match object {
            Some(_) if first.normal[3] > 999.0 => {
                let uv = [0, 1, 2].map(|c| Vec2::new(s.vertices[k + c].uv[2], s.vertices[k + c].uv[3]));
                let (e, f) = (uv[1] - uv[0], uv[2] - uv[0]);
                ((c - a) * e.x - (b - a) * f.x) * e.perp_dot(f).signum()
            }
            // Along a log, which has its longest edges that way.
            None if first.uv[3] > 3.5 => [b - a, c - b, a - c].into_iter().max_by(|a, b| a.length_squared().total_cmp(&b.length_squared())).unwrap_or(Vec3::X),
            _ => Vec3::Z,
        };
        let up = (grain - out * grain.dot(out)).try_normalize().unwrap_or_else(|| out.any_orthonormal_vector());
        let axes = Mat3::from_cols(up.cross(out), up, out);
        let wide = match (shot, stuff) {
            (Shot::Bullet(r), _) => r,
            // Its head cuts farther than the shaft is thick.
            (Shot::Arrow, _) => 0.09,
        } * stuff.around();
        let mut corners = Vec::new();
        let back = Quat::from_rotation_z(-place.angle);
        for k in faces(range) {
            let f = face(place, k);
            let own = f.map(|p| axes.transpose() * (p - hit) / wide);
            let (low, high) = own.iter().fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(*p), b.max(*p)));
            if low.max_element() > 1.0 || high.min_element() < -1.0 {
                continue;
            }
            let n = (f[1] - f[0]).cross(f[2] - f[0]).normalize_or_zero();
            // Its other side, or what stands across.
            let looks = [0, 1, 2].iter().map(|c| Vec3::from_slice(&s.vertices[k + c].normal[..3])).sum::<Vec3>();
            let looks = (Quat::from_rotation_z(place.angle) * looks).dot(out);
            if n.dot(out).abs() < 0.35 || looks < 0.0 {
                continue;
            }
            let lift = back * out * ABOVE / place.size;
            let mut piece: Vec<(Corner, Vec3)> = (0..3)
                .map(|c| {
                    let mut thing = s.vertices[k + c];
                    (0..3).for_each(|i| thing.pos[i] += lift[i]);
                    (Corner { thing, mark: [own[c].x, own[c].y, stuff as u8 as f32, seed] }, own[c])
                })
                .collect();
            for (axis, sign) in [(0, 1.0), (0, -1.0), (1, 1.0), (1, -1.0), (2, 1.0), (2, -1.0)] {
                piece = cut(piece, |p| p[axis] * sign);
            }
            for i in 2..piece.len() {
                corners.extend([piece[0].0, piece[i - 1].0, piece[i].0]);
            }
        }
        let mut made = vec![Hole { at: hit, stuff, corners, place: **place }];
        if shot == Shot::Arrow && !matches!(stuff, Stuff::Stone | Stuff::Metal | Stuff::Glass) {
            made.push(Hole::arrow(hit, way, 1.4, seed));
        }
        made
    }

    /// An arrow that sticks in something, as deep as this.
    pub fn arrow(at: Vec3, way: Vec3, deep: f32, seed: f32) -> Hole {
        let way = way.normalize_or(Vec3::X);
        // It came around its middle a little.
        let x = way.any_orthonormal_vector();
        let turn = Mat3::from_cols(x, way.cross(x), way) * Mat3::from_rotation_z(seed * std::f32::consts::TAU);
        let mut corners = Vec::new();
        // `color`: 0 the shaft, 1 the vane that is up, 2 the others, 3 the nock.
        let mut face = |p: [Vec3; 3], n: Vec3, color: f32| {
            for q in p {
                let (q, n) = (turn * q, turn * n);
                corners.push(Corner { thing: Vertex { pos: [q.x, q.y, q.z, 1.0], normal: [n.x, n.y, n.z, crate::scene::OBJECT], uv: [0.5, 0.5, 0.0, 0.0] }, mark: [color, 0.0, Stuff::Arrow as u8 as f32, seed] });
            }
        };
        let end = deep - ARROW;
        for (z, to, r, color) in [(deep, end, 0.052, 0.0), (end, end - 0.24, 0.046, 3.0)] {
            for k in 0..8 {
                let [a, b] = [k, k + 1].map(|k| Vec2::from_angle(k as f32 / 8.0 * std::f32::consts::TAU));
                let [p, q, u, v] = [(a, z), (b, z), (b, to), (a, to)].map(|(p, z)| (p * r).extend(z));
                let n = (a + b).normalize().extend(0.0);
                face([p, q, u], n, color);
                face([p, u, v], n, color);
                face([u, v, Vec3::Z * to], -Vec3::Z, color);
            }
        }
        for k in 0..3 {
            let d = Vec2::from_angle(k as f32 / 3.0 * std::f32::consts::TAU);
            let p = |r: f32, z: f32| (d * r).extend(end + z);
            let (a, b, c, e) = (p(0.05, 0.35), p(0.21, 0.40), p(0.17, 1.0), p(0.05, 1.75));
            let n = Vec3::Z.cross(d.extend(0.0));
            let color = if k == 0 { 1.0 } else { 2.0 };
            face([a, b, c], n, color);
            face([a, c, e], n, color);
        }
        Hole { at, stuff: Stuff::Arrow, corners, place: Instance { pos: at.into(), size: 1.0, angle: 0.0, seed: 0.0, layer: 0.0, mirror: 0.0 } }
    }
}

impl Scene {
    /// What an object is made of at one of its corners.
    fn stuff(&self, object: usize, v: &Vertex) -> Stuff {
        let fine = (v.normal[3] > 999.0).then(|| v.normal[3] as usize - 1000);
        if let Some(i) = fine.and_then(|l| self.fines.iter().position(|f| *f == Some(l))) {
            return Stuff::FINES[i];
        }
        let stuff = Stuff::named(&self.names[object]);
        if !matches!(stuff, Stuff::Wood | Stuff::Stone) {
            return stuff;
        }
        // Panes, tin and iron have no fine picture: glass is dark and blue.
        let layer = &self.layers[self.objects[object].1.layer as usize];
        let at = |v: f32| ((v.rem_euclid(1.0) * crate::scene::PICTURE as f32) as usize).min(crate::scene::PICTURE - 1);
        let c = &layer[(at(v.uv[1]) * crate::scene::PICTURE + at(v.uv[0])) * 4..][..3];
        if c[2] as f32 > c[0] as f32 * 1.12 && c[0] < 90 { Stuff::Glass } else { stuff }
    }
}

/// All holes that there are.
#[derive(Default)]
pub struct Holes {
    pub all: Vec<Hole>,
    /// Some are new since they were last drawn.
    pub changed: bool,
}

impl Holes {
    pub fn add(&mut self, h: Hole) {
        if h.corners.is_empty() || h.corners.len() > CORNERS / 4 {
            return;
        }
        self.all.push(h);
        while self.all.len() > MOST || self.all.iter().map(|h| h.corners.len()).sum::<usize>() > CORNERS {
            self.all.remove(0);
        }
        self.changed = true;
    }

    /// Takes the arrows away.
    pub fn pull(&mut self) {
        self.all.retain(|h| h.stuff != Stuff::Arrow);
        self.changed = true;
    }

    pub fn clear(&mut self) {
        *self = Holes { all: Vec::new(), changed: true };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_face_is_cut_at_the_edges_of_the_piece() {
        let corner = |x: f32, y: f32| (Corner { thing: Vertex { pos: [x, y, 0.0, 1.0], normal: [0.0, 0.0, 1.0, 3.0], uv: [x, y, 0.0, 0.0] }, mark: [x, y, 1.0, 0.5] }, Vec3::new(x, y, 0.0));
        let mut f = vec![corner(-5.0, -5.0), corner(5.0, -5.0), corner(0.0, 9.0)];
        for (axis, sign) in [(0, 1.0), (0, -1.0), (1, 1.0), (1, -1.0)] {
            f = cut(f, |p| p[axis] * sign);
        }
        assert_eq!(f.len(), 4);
        for (c, p) in &f {
            assert!(p.x.abs() < 1.001 && p.y.abs() < 1.001);
            // What belongs to the corner went along.
            assert!((c.mark[0] - p.x).abs() < 1e-4 && (c.thing.uv[1] - p.y).abs() < 1e-4 && c.mark[2] == 1.0 && c.thing.normal[3] == 3.0);
        }
    }

    #[test]
    fn the_nearest_place_of_a_face_is_on_it() {
        let f = [Vec3::ZERO, Vec3::X * 4.0, Vec3::Y * 4.0];
        assert!(nearest(f, Vec3::new(1.0, 1.0, 3.0)).distance(Vec3::new(1.0, 1.0, 0.0)) < 1e-5);
        assert!(nearest(f, Vec3::new(-2.0, 1.0, 0.0)).distance(Vec3::new(0.0, 1.0, 0.0)) < 1e-5);
        assert!(nearest(f, Vec3::new(4.0, 4.0, 1.0)).distance(Vec3::new(2.0, 2.0, 0.0)) < 1e-5);
    }

    #[test]
    fn old_holes_make_room_for_new_ones() {
        let mut all = Holes::default();
        for i in 0..MOST + 5 {
            all.add(Hole::arrow(Vec3::splat(i as f32), Vec3::Y, 1.0, 0.3));
        }
        assert_eq!(all.all.len(), MOST);
        assert_eq!(all.all[0].at.x, 5.0);
    }
}
