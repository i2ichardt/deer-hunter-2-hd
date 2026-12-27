//! The plants of the new version, built from real boughs, twigs and leaves.
//!
//! `tools/new-assets/cards_blender.py` renders those. The picture of a plant gives only its
//! outline here; what is shown far away is drawn from the finished plant.

use crate::scene::{PICTURE, Vertex};
use crate::trees::{Dice, Shape, TRUNK};
use dh2_formats::pack::{Form, Grown};
use glam::{Vec2, Vec3};
use std::f32::consts::TAU;

/// Added to the layer of a card: the material of cards.
pub const CARDS: f32 = 400.0;
/// The material of snow that lies on the boughs of a tree close by.
pub const PAD: f32 = 6.0;
/// The part of its card that a side twig fills, across.
const TWIG: f32 = 0.56;
/// What belongs to a tree at any distance, only to one farther away, or only to one close by.
const FAR: f32 = 1.0;
const NEAR: f32 = 2.0;
/// Cards on a sheet.
pub const EACH: usize = 4;

/// The four cards of a sheet, brought to the size of the other pictures. What is grey takes the
/// tint, and wood keeps its colour.
pub fn cut(side: usize, rgba: &[u8], tint: [f32; 3]) -> Vec<Vec<u8>> {
    let half = side / 2;
    let step = (half / PICTURE).max(1);
    (0..EACH)
        .map(|k| {
            let (left, top) = (k % 2 * half, k / 2 * half);
            let mut out = Vec::with_capacity(PICTURE * PICTURE * 4);
            for y in 0..PICTURE {
                for x in 0..PICTURE {
                    let (mut c, mut a) = ([0.0f32; 3], 0.0f32);
                    for j in 0..step {
                        for i in 0..step {
                            let at = ((top + y * step + j) * side + left + x * step + i) * 4;
                            // Nearly empty pixels still say something about the colour beside an edge.
                            let w = rgba[at + 3] as f32 + 1.0;
                            (0..3).for_each(|n| c[n] += rgba[at + n] as f32 * w);
                            a += w;
                        }
                    }
                    let c = c.map(|v| v / a);
                    let grey = 1.0 - ((c[0] - c[2]) / c[0].max(1.0) * 2.2 - 0.3).clamp(0.0, 1.0);
                    (0..3).for_each(|n| out.push((c[n] * (1.0 - grey + grey * tint[n])).min(255.0) as u8));
                    out.push((a / (step * step) as f32 - 1.0) as u8);
                }
            }
            out
        })
        .collect()
}

struct Builder<'a> {
    wood: Vec<Vertex>,
    /// The corners of each spray, which belong together.
    cards: Vec<Vec<Vertex>>,
    layer: usize,
    /// How many layers further the same card with snow is.
    snow: f32,
    /// The side twigs of the boughs, for trees close by, and the layers of their cards.
    near: Vec<Vec<Vertex>>,
    /// Where each piece of the wood ends, and half its width in feet.
    pieces: Vec<(usize, f32)>,
    sprigs: Option<(usize, usize)>,
    own: Dice,
    g: &'a Grown,
    /// The layers of the pictures of its bark and of wood that is cut across.
    bark: Option<[usize; 2]>,
    /// The first of the cards of moss.
    moss: usize,
    /// How often the bark goes around the trunk, and how often it repeats up along it.
    around: Option<[f32; 2]>,
    /// Where the last piece of wood ended, so that the next one goes on from there without a seam.
    joint: Option<Joint>,
}

struct Joint {
    at: Vec3,
    side: Vec3,
    /// How far up the picture of the bark it is, and how often that goes around.
    up: f32,
    times: f32,
    wide: f32,
    ring: Vec<Vec3>,
}

/// How much larger the pattern of the bark is on thick wood, whose plates and cracks are coarser.
/// `r`: half its width in feet.
fn coarse(r: f32) -> f32 {
    (r / 0.5).max(0.0).powf(0.6).clamp(1.0, 2.4)
}

/// What `uv.w` of wood is: a picture of bark goes around it; the same, but it lies on the ground
/// with moss on it; the end of it.
const BARK: f32 = 3.0;
/// The same for birches, which also get dark bands.
const BIRCH: f32 = 3.2;
const LYING: f32 = 4.0;
const END: f32 = 5.0;
/// How wide and high the pictures of bark are, in feet.
const BARK_WIDE: f32 = 1.5;
const BARK_HIGH: f32 = 1.05;

/// How a card is held.
struct Hold {
    stem: Vec3,
    dir: Vec3,
    side: Vec3,
    long: f32,
    /// Next to its length.
    wide: f32,
    droop: f32,
    /// How far its sides hang down.
    fold: f32,
    light: [f32; 2],
    pieces: usize,
}

/// Marks the leaves of what grows on a log.
const ON_LOG: f32 = -9.0;

/// A card as it is held; `half` is how much of its picture it shows to either side.
fn strip(h: &Hold, material: f32, half: f32, snow: f32, when: f32) -> Vec<Vertex> {
    let up = h.side.cross(h.dir).normalize_or(Vec3::Z);
    let corner = |x: f32, t: f32| {
        let p = h.stem + h.dir * h.long * t + h.side * x * h.wide * h.long * 0.5 - Vec3::Z * (h.droop * t * t + h.fold * x.abs() * h.wide * 0.5) * h.long;
        let out = Vec3::new(p.x, p.y, 0.0).normalize_or(Vec3::ZERO);
        let n = (up + out * 0.55 + Vec3::Z * 0.25 + h.side * x * h.fold * 0.7 + h.dir * h.droop * t).normalize_or(Vec3::Z);
        let light = h.light[0] + (h.light[1] - h.light[0]) * t;
        Vertex { pos: [p.x, p.y, p.z, light], normal: [n.x, n.y, n.z, material], uv: [0.5 + x * half, 1.0 - t, snow, when] }
    };
    let mut all = Vec::with_capacity(h.pieces * 12);
    for i in 0..h.pieces {
        let (a, b) = (i as f32 / h.pieces as f32, (i + 1) as f32 / h.pieces as f32);
        let halves: &[[f32; 2]] = if h.fold == 0.0 { &[[-1.0, 1.0]] } else { &[[-1.0, 0.0], [0.0, 1.0]] };
        for &[l, r] in halves {
            let q = [corner(l, a), corner(r, a), corner(r, b), corner(l, b)];
            all.extend([q[0], q[1], q[2], q[0], q[2], q[3]]);
        }
    }
    all
}

impl Builder<'_> {
    fn limb(&mut self, a: Vec3, b: Vec3, wide: [f32; 2], sides: usize, light: f32) {
        #[cfg(test)]
        tests::LIMBS.with_borrow_mut(|l| l.push((a, b, wide)));
        let dir = (b - a).normalize_or(Vec3::Z);
        // It goes on from the piece before, which gives its bark and its corners.
        let before = self.joint.take().filter(|j| j.at.distance(a) < 1e-4 && (j.wide - wide[0]).abs() < 0.25 * j.wide);
        let x = before.as_ref().map_or(Vec3::ZERO, |j| j.side - dir * j.side.dot(dir)).try_normalize().unwrap_or(dir.any_orthonormal_vector());
        let y = dir.cross(x);
        let [r, g, bl] = self.g.bark;
        // The plants without a build of their own are measured in feet twice as long: see plants.py.
        let feet = self.g.feet * if matches!(self.g.form, Form::Bare | Form::Spruce) { 2.0 } else { 1.0 };
        let size = coarse(wide[0].max(wide[1]) * feet);
        let whole = (TAU * wide[0].max(wide[1]) * feet / BARK_WIDE / size).max(0.02);
        // Until it is much thinner, as many pictures go around it as before.
        let times = before.as_ref().map(|j| j.times).filter(|t| *t < whole * 1.8 + 0.6).unwrap_or(whole.round().max(1.0));
        let [times, rate] = self.around.unwrap_or([times, (times / whole).clamp(0.6, 5.0) / BARK_HIGH / size]);
        let start = before.as_ref().map_or_else(|| (a.dot(Vec3::new(311.0, 173.0, 97.0))).sin().abs() * 7.0, |j| j.up);
        let ring = before.filter(|j| j.ring.len() == sides).map(|j| j.ring);
        let length = (b - a).length() * feet * rate;
        let lying = if matches!(self.g.form, Form::Log | Form::Stump) { LYING } else if self.g.birch { BIRCH } else { BARK };
        let corner = |p: Vec3, r2: f32, k: usize| {
            let t = k as f32 / sides as f32 * TAU;
            let n = x * t.cos() + y * t.sin();
            let foot = p == a;
            let q = ring.as_ref().filter(|_| foot).map_or(p + n * r2, |r| r[k % sides]);
            Vertex { pos: [q.x, q.y, q.z, light], normal: [n.x, n.y, n.z, TRUNK], uv: match self.bark {
                Some([layer, _]) => [k as f32 / sides as f32 * times, start + if foot { 0.0 } else { length }, layer as f32, lying],
                None => [r, g, bl, if self.g.birch { 2.0 } else { 1.0 }],
            } }
        };
        for k in 0..sides {
            let q = [corner(a, wide[0], k), corner(a, wide[0], k + 1), corner(b, wide[1], k + 1), corner(b, wide[1], k)];
            self.wood.extend([q[0], q[1], q[2], q[0], q[2], q[3]]);
        }
        let ring = (0..sides).map(|k| Vec3::from_slice(&corner(b, wide[1], k).pos)).collect();
        self.joint = Some(Joint { at: b, side: x, up: start + length, times, wide: wide[1], ring });
        self.pieces.push((self.wood.len(), wide[0].max(wide[1]) * feet));
    }

    fn card(&mut self, which: usize, h: Hold) {
        let all = strip(&h, CARDS + (self.layer + which % EACH) as f32, 0.5, self.snow, if self.sprigs.is_some() { FAR } else { 0.0 });
        self.cards.push(all);
        if let Some((layer, snow)) = self.sprigs {
            self.bough(&h, layer, snow);
        }
    }

    /// Moss that hangs from a limb between two places, down to `long`; or, with a negative one, ferns on top of it.
    fn drape(&mut self, a: Vec3, b: Vec3, long: f32, light: f32, dice: &mut Dice) {
        let along = b - a;
        let side = Vec3::new(along.x, along.y, 0.0).normalize_or(Vec3::X);
        let ferns = long < 0.0;
        let wide = along.length() / long.abs();
        let which = if ferns { 3 } else { (dice.roll() * 2.99) as usize };
        let h = Hold { stem: (a + b) / 2.0, dir: if ferns { Vec3::Z } else { -Vec3::Z }, side: if dice.roll() < 0.5 { side } else { -side }, long: long.abs(), wide, droop: 0.0, fold: 0.0, light: [light, (light * 1.15).min(1.0)], pieces: 1 };
        let mut all = strip(&h, CARDS + (self.moss + which) as f32, 0.5, 0.0, 0.0);
        // It hangs from the limb also where that is not level.
        for v in &mut all {
            v.pos[2] += along.z * (Vec3::from_slice(&v.pos) - h.stem).dot(side) / along.length().max(1e-5) * if along.dot(side) < 0.0 { -1.0 } else { 1.0 };
        }
        self.cards.push(all);
    }

    /// A trunk whose foot is much wider than the rest, with deep folds that run up from its roots.
    /// Gives back its joints.
    fn fluted(&mut self, lean: Vec3, tall: f32, r: f32, end: f32, dice: &mut Dice) -> Vec<Vec3> {
        let feet = self.g.feet;
        // It ends well below the top, also where a tree forks low.
        let high = (6.0 / feet).min(0.12).min(tall / 4.6);
        let folds = (6.0 + dice.roll() * 3.0) as usize;
        let sides = folds * 5;
        // The valleys are on corners.
        let (turn, own) = (TAU / 4.0, [dice.roll() * TAU, dice.roll() * TAU]);
        let flare = self.g.flare * dice.between(0.85, 1.15);
        let middle = |z: f32| {
            let t = (z / tall).max(0.0);
            Vec3::Z * z + lean * tall * (t - 0.35 * t * t)
        };
        let round = |z: f32| r * (1.0 - (1.0 - end) * (z / tall).max(0.0).powf(1.15));
        let at = |k: f32, z: f32| {
            let a = k / sides as f32 * TAU;
            let b = a + own[0] + 0.25 * (a + own[1]).sin();
            let foot = (-(z.max(0.0)) / high).exp();
            // Rounded ridges with sharp valleys between them.
            let fold = (a * folds as f32 / 2.0 + turn).cos().abs();
            let uneven = 1.0 + 0.10 * (a + own[0]).cos() + 0.07 * (a * 2.0 + own[1]).cos();
            let wide = round(z) * (1.0 + flare * foot * uneven) * (1.0 - 0.72 * foot.sqrt() * (1.0 - fold).powf(1.4));
            middle(z) + Vec3::new(b.cos(), b.sin(), 0.0) * wide
        };
        let steps = [-0.35, 0.0, 0.25, 0.55, 0.95, 1.5, 2.3, 3.6].map(|s| s * high);
        let size = coarse(r * feet);
        let whole = TAU * r * feet / BARK_WIDE / size;
        // More of the bark's picture goes around the foot than around the trunk, but it stays the same all the way up.
        let around = (whole * (1.0 + flare * 0.35)).round().max(1.0);
        // Folds and fibres are long there.
        let rate = 1.0 / BARK_HIGH / size / 1.9;
        let Some([layer, _]) = self.bark else { return vec![Vec3::ZERO, Vec3::Z * tall] };
        #[cfg(test)]
        tests::LIMBS.with_borrow_mut(|l| l.push((middle(0.0), middle(steps[7]), [round(0.0), round(steps[7])])));
        for s in steps.windows(2) {
            let corner = |k: usize, z: f32| {
                let (k, e) = (k as f32, high * 0.05);
                let n = (at(k + 0.3, z) - at(k - 0.3, z)).cross(at(k, z + e) - at(k, z - e)).normalize_or(Vec3::X);
                let p = at(k, z);
                let deep = 1.0 - 0.75 * (-(z.max(0.0)) / high).exp() * (1.0 - (k / sides as f32 * TAU * folds as f32 / 2.0 + turn).cos().abs());
                Vertex { pos: [p.x, p.y, p.z, 0.9 * deep], normal: [n.x, n.y, n.z, TRUNK], uv: [k / sides as f32 * around, z * feet * rate, layer as f32, BARK] }
            };
            for k in 0..sides {
                let q = [corner(k, s[0]), corner(k + 1, s[0]), corner(k + 1, s[1]), corner(k, s[1])];
                self.wood.extend([q[0], q[1], q[2], q[0], q[2], q[3]]);
            }
        }
        self.pieces.push((self.wood.len(), f32::INFINITY));
        let first = steps[7];
        self.around = Some([around, rate]);
        let count = 7;
        let mut joints = vec![middle(0.0)];
        let mut from = middle(first * 0.97);
        let mut wide = round(first) * (1.0 + flare * (-3.6f32).exp());
        for i in 1..=count {
            let z = first + (tall - first) * i as f32 / count as f32;
            let to = middle(z) + Vec3::new(dice.between(-1.0, 1.0), dice.between(-1.0, 1.0), 0.0) * 0.003;
            // It tapers out, unless it divides there.
            self.limb(from, to, [wide, round(z) * if i == count && end < 0.5 { 0.15 } else { 1.0 }], if feet > 25.0 { 12 } else { 7 }, 0.92);
            self.pieces.last_mut().into_iter().for_each(|p| p.1 = f32::INFINITY);
            (from, wide) = (to, round(z));
            joints.push(to);
        }
        self.around = None;
        // As even steps, from the ground to the top.
        let find = |t: f32| {
            let z = t * tall;
            let i = joints.windows(2).position(|j| j[1].z >= z).unwrap_or(joints.len() - 2);
            joints[i].lerp(joints[i + 1], ((z - joints[i].z) / (joints[i + 1].z - joints[i].z).max(1e-6)).clamp(0.0, 1.0))
        };
        (0..=8).map(|i| find(i as f32 / 8.0)).collect()
    }

    fn cypress(&mut self, dice: &mut Dice) {
        let g = self.g;
        let feet = g.feet;
        let r = g.girth / feet;
        let card = (g.long / feet).min(0.36);
        let a = dice.roll() * TAU;
        let joints = self.fluted(Vec3::new(a.cos(), a.sin(), 0.0) * g.lean * dice.roll(), 0.965, r, 0.16, dice);
        let on = |t: f32| {
            let f = (t * (joints.len() - 1) as f32).clamp(0.0, joints.len() as f32 - 1.001);
            joints[f as usize].lerp(joints[f as usize + 1], f.fract())
        };
        let much = g.drape.as_ref().map_or(0.0, |d| d.1);
        let old = feet > 45.0;
        for _ in 0..if old { 9 } else { 4 } {
            let (b, t) = (dice.roll() * TAU, g.clear * dice.between(0.45, 1.0));
            let d = Vec3::new(b.cos(), b.sin(), dice.between(-0.1, 0.3));
            let end = on(t) + d * dice.between(1.0, 6.0) / feet;
            self.limb(on(t), end, [r * 0.10, r * 0.03], 3, 0.7);
            if dice.roll() < much {
                self.drape(on(t).lerp(end, 0.2), end, dice.between(1.5, 4.5) / feet, 0.7, dice);
            }
        }
        let limbs = (((1.0 - g.clear) * feet * 0.60) as usize).clamp(14, 40);
        let mut b = dice.roll() * TAU;
        for i in 0..limbs {
            let u = (i as f32 + dice.roll() * 0.7) / limbs as f32;
            b += 2.399963 + dice.between(-0.5, 0.5);
            let from = on((g.clear + (0.955 - g.clear) * u) / 0.965);
            let away = Vec3::new(b.cos(), b.sin(), 0.0);
            let across = Vec3::new(-b.sin(), b.cos(), 0.0);
            // Old ones have flat tops; young ones are cones.
            let full = if old { (0.62 + 0.75 * u).min(1.0) * (1.12 - 0.45 * u * u * u) } else { (1.06 - u).powf(0.7) };
            let reach = (g.wide * full * dice.between(0.55, 1.12)).max(card * 0.55);
            let rise = 0.10 + 0.30 * u + dice.between(-0.10, 0.16);
            let bend = dice.between(-0.25, 0.25);
            let sag = 0.16 + g.droop * 0.5;
            let along = |v: f32| from + (away + across * bend * v * v) * reach * v + Vec3::Z * reach * (rise * v - sag * v * v);
            let thick = r * (0.25 - 0.11 * u) * (reach / g.wide).clamp(0.5, 1.0);
            for k in 0..4 {
                let (p, q) = (k as f32 / 4.0, (k + 1) as f32 / 4.0);
                self.limb(along(p * 0.95), along(q * 0.95), [thick * (1.0 - 0.78 * p), thick * (1.0 - 0.78 * q)], if k < 2 { 5 } else { 3 }, 0.62);
            }
            let light = |v: f32| (0.44 + 0.40 * v * (0.6 + 0.4 * u) + 0.20 * u).min(1.0);
            let many = ((reach / card * 5.0) as usize).clamp(5, 13);
            for q in 0..=many {
                let v = 0.24 + 0.70 * q as f32 / many as f32;
                let s = if q % 2 == 0 { 1.0 } else { -1.0 };
                let tip = q == many;
                let lean = if tip { 0.0 } else { s * dice.between(0.65, 1.15) };
                let d = (away * lean.cos() + across * lean.sin() + Vec3::Z * dice.between(-0.14, 0.10)).normalize_or(away);
                let long = card * dice.between(0.70, 1.08) * (1.12 - 0.35 * v);
                // Flat, one layer above the other, with the sky between.
                let side = (d.cross(Vec3::Z) + Vec3::Z * dice.between(-0.65, 0.65)).normalize_or(across);
                if dice.roll() < g.full {
                    self.card((dice.roll() * EACH as f32) as usize, Hold { stem: along(if tip { 0.74 } else { v }), dir: d, side, long, wide: 0.95, droop: 0.10 + g.droop * dice.between(0.4, 1.4), fold: 0.30, light: [light(v * 0.8), light((v + 0.3).min(1.0))], pieces: 2 });
                }
            }
            // The longest moss hangs from the lower limbs.
            let count = (much * (1.0 + 2.4 * reach / g.wide) * (1.25 - 0.55 * u) + dice.roll()) as usize;
            for _ in 0..count {
                let v = dice.between(0.12, 0.88);
                let half = (dice.between(1.1, 2.0) / feet).min(reach * 0.3);
                let (p, q) = (along((v - half / reach).max(0.02)), along((v + half / reach).min(1.0)));
                self.drape(p, q, dice.between(3.0, 10.5) * (1.1 - 0.4 * u) / feet, 0.62 + 0.25 * v, dice);
            }
        }
        for k in 0..4 {
            let d = (Vec3::Z * if old { 0.8 } else { 2.5 } + dice.direction()).normalize_or(Vec3::Z);
            let side = d.cross(dice.direction()).normalize_or(Vec3::X);
            self.card(k, Hold { stem: on(1.0) - Vec3::Z * card * 0.25, dir: d, side, long: card * 0.85, wide: 0.9, droop: 0.1, fold: 0.2, light: [0.8, 1.0], pieces: 2 });
        }
    }

    /// A live oak. Its trunk ends low, and what goes on are limbs as thick as trees.
    fn sprawl(&mut self, dice: &mut Dice) {
        let g = self.g;
        let feet = g.feet;
        let r = g.girth / feet;
        let card = (g.long / feet).min(0.3);
        let much = g.drape.as_ref().map_or(0.0, |d| d.1);
        let fork = g.clear;
        let a = dice.roll() * TAU;
        let joints = self.fluted(Vec3::new(a.cos(), a.sin(), 0.0) * 0.12, fork * 1.02, r, 0.82, dice);
        let end = joints[joints.len() - 1];
        // The trunk is round on top, where one sees it between the limbs.
        let (dome, light) = ([(0.0, 0.82), (0.22, 0.70), (0.38, 0.45), (0.45, 0.02)], 0.62);
        for d in dome.windows(2) {
            self.limb(end + Vec3::Z * r * d[0].0, end + Vec3::Z * r * d[1].0, [r * d[0].1, r * d[1].1], 12, light);
            self.pieces.last_mut().into_iter().for_each(|w| w.1 = f32::INFINITY);
        }
        let top = end - Vec3::Z * r * 0.30;
        let mains = 5 + (dice.roll() * 2.0) as usize;
        for i in 0..mains {
            let b = a + (i as f32 + dice.between(-0.28, 0.28)) / mains as f32 * TAU;
            let away = Vec3::new(b.cos(), b.sin(), 0.0);
            let across = Vec3::new(-b.sin(), b.cos(), 0.0);
            // Some nearly level and long, others steep.
            let steep = if i % 2 == 0 { dice.between(0.18, 0.42) } else { dice.between(0.9, 1.5) };
            let reach = g.wide * if steep < 0.6 { dice.between(0.80, 0.98) } else { dice.between(0.50, 0.70) };
            let tall = (1.0 - top.z - card * 0.5).min(reach * steep);
            let (bend, wave) = (dice.between(-0.45, 0.45), dice.roll() * TAU);
            let along = |v: f32| {
                top + (away + across * bend * v * v) * reach * v
                    + Vec3::Z * (tall * (1.35 * v - 0.35 * v * v) + reach * 0.075 * ((v * 6.0 + wave).sin() - wave.sin()) * (v * 3.0).min(1.0))
                    + across * reach * 0.07 * (v * 7.5 + wave * 1.7).sin() * (v * 3.0).min(1.0)
            };
            let base = r * dice.between(0.50, 0.66);
            let wide = |v: f32| base * (1.0 - 0.80 * v.powf(0.8)) * if v > 0.99 { 0.2 } else { 1.0 };
            let pieces = 9;
            for k in 0..pieces {
                let (p, q) = (k as f32 / pieces as f32, (k + 1) as f32 / pieces as f32);
                self.limb(along(p), along(q), [wide(p) * 1.02, wide(q)], if k < 5 { 8 } else { 5 }, 0.62 + 0.2 * p);
                self.pieces.last_mut().into_iter().for_each(|w| w.1 = f32::INFINITY);
                if k > 0 && k < 7 && steep < 0.6 && g.drape.is_some() {
                    // Ferns live on the limbs.
                    self.drape(along(p) + Vec3::Z * wide(p) * 0.75, along(q) + Vec3::Z * wide(q) * 0.75, -5.0 / feet * 0.36, 0.75, dice);
                }
                if dice.roll() < much {
                    self.drape(along(p) - Vec3::Z * wide(p) * 0.6, along(q) - Vec3::Z * wide(q) * 0.6, dice.between(3.0, 9.0) / feet, 0.6 + 0.3 * p, dice);
                }
            }
            let light = |p: Vec3| (0.40 + 0.34 * (Vec2::new(p.x, p.y).length() / g.wide).min(1.0) + 0.34 * p.z.powi(2)).min(1.0);
            let subs = 8;
            for k in 0..subs {
                let v = 0.26 + 0.72 * (k as f32 + dice.roll() * 0.6) / subs as f32;
                let s = if k % 2 == 0 { 1.0 } else { -1.0 };
                let from = along(v);
                let d = (away * dice.between(0.3, 0.9) + across * s * dice.between(0.4, 1.0) + Vec3::Z * dice.between(0.25, 1.1)).normalize_or(away);
                let long = (g.wide * dice.between(0.26, 0.44)).min((0.99 - from.z) / d.z.max(0.2));
                let flat = Vec2::new((from + d * long).x, (from + d * long).y).length();
                let long = long * (0.97 * g.wide / flat.max(1e-3)).min(1.0);
                let knee = from + d * long * 0.5 + dice.direction() * long * 0.08;
                let end = knee + (d + Vec3::Z * 0.15).normalize() * long * 0.5;
                let w = wide(v) * 0.52;
                self.limb(from, knee, [w, w * 0.7], 5, 0.65);
                self.limb(knee, end, [w * 0.7, w * 0.3], 4, 0.65);
                if dice.roll() < much * 1.2 {
                    self.drape(from.lerp(knee, 0.4), knee.lerp(end, 0.7), dice.between(2.5, 7.5) / feet, 0.7, dice);
                }
                let bunches = (7.0 * g.full.max(1.0)) as usize;
                for q in 0..bunches {
                    let t = 0.25 + 0.75 * q as f32 / (bunches - 1) as f32;
                    let p = if t < 0.5 { from.lerp(knee, t * 2.0) } else { knee.lerp(end, t * 2.0 - 1.0) };
                    let side_ = if q % 2 == 0 { 1.0 } else { -1.0 };
                    let e = (d * 0.6 + d.cross(Vec3::Z) * side_ * dice.between(0.3, 1.1) + Vec3::Z * dice.between(0.0, 0.7)).normalize_or(d);
                    let twig = p + e * card * dice.between(0.2, 0.55);
                    self.limb(p, twig, [w * 0.22, w * 0.12], 3, 0.6);
                    for m in 0..4 {
                        let dir = (e + dice.direction() * 0.75 - Vec3::Z * 0.05).normalize_or(e);
                        let face = (Vec3::Z + dice.direction() * 0.7).normalize_or(Vec3::Z);
                        let l = light(twig) * if m == 0 { 0.85 } else { 1.0 };
                        self.card((dice.roll() * EACH as f32) as usize, Hold { stem: twig - dir * card * 0.12, dir, side: dir.cross(face).normalize_or(Vec3::Y), long: card * dice.between(0.62, 0.92), wide: 1.0, droop: 0.14, fold: 0.0, light: [l * 0.75, l], pieces: 1 });
                    }
                }
            }
        }
    }

    fn knees(&mut self, dice: &mut Dice) {
        let feet = self.g.feet;
        let count = 6 + (dice.roll() * 4.0) as usize;
        for i in 0..count {
            let a = i as f32 * 2.399963 + dice.between(-0.6, 0.6);
            let far = 0.82 * ((i as f32 + 0.3) / count as f32).sqrt();
            let foot = Vec3::new(a.cos(), a.sin(), 0.0) * far;
            let tall = if i == 0 { 0.98 } else { dice.between(0.28, 0.85) };
            let r = self.g.girth / feet * dice.between(0.8, 1.15) * (0.55 + 0.45 * tall);
            let lean = Vec3::new(dice.between(-1.0, 1.0), dice.between(-1.0, 1.0), 0.0) * 0.10;
            let whole = (TAU * r * feet / BARK_WIDE * 1.6).round().max(1.0);
            self.around = Some([whole, 1.3 / BARK_HIGH]);
            let shape = [(-0.5, 1.35), (0.0, 1.15), (0.22, 0.80), (0.55, 0.55), (0.84, 0.50), (0.96, 0.32), (1.0, 0.05)];
            for s in shape.windows(2) {
                let at = |t: f32| foot + (Vec3::Z + lean * t) * tall * t;
                self.limb(at(s[0].0), at(s[1].0), [s[0].1 * r, s[1].1 * r], 8, 0.92);
                self.pieces.last_mut().into_iter().for_each(|w| w.1 = f32::INFINITY);
            }
        }
        self.around = None;
    }

    fn palm(&mut self, dice: &mut Dice) {
        let count = 9 + (dice.roll() * 4.0) as usize;
        for i in 0..count {
            let a = i as f32 * 2.399963 + dice.between(-0.4, 0.4);
            let u = i as f32 / count as f32;
            let away = Vec3::new(a.cos(), a.sin(), 0.0);
            let dir = (Vec3::Z * (0.62 + 0.8 * u) + away * (1.05 - 0.75 * u) + dice.direction() * 0.08).normalize();
            let level = Vec3::new(-a.sin(), a.cos(), 0.0);
            let side = (level + Vec3::Z * dice.between(-0.3, 0.3)).normalize();
            let which = if dice.roll() < 0.09 { 3 } else { (dice.roll() * 2.99) as usize };
            self.card(which, Hold { stem: away * 0.03 - Vec3::Z * 0.03, dir, side, long: dice.between(0.78, 1.04), wide: 0.95, droop: 0.14, fold: 0.22, light: [0.45, 0.72 + 0.28 * u], pieces: 3 });
        }
    }

    /// Brush: crooked stems that lean away from each other, fork again and again, and carry their leaves only
    /// on the last twigs, so that one sees through it.
    fn thorn(&mut self, dice: &mut Dice) {
        let g = self.g;
        let feet = g.feet;
        let r = g.girth / feet;
        let card = (g.long / feet).min(0.5);
        let stems = g.stems.max(1);
        let turn = dice.roll() * TAU;
        // Where a thing may end: under a wide, flat dome.
        let dome = |p: Vec3| (Vec2::new(p.x, p.y).length() / g.wide).powi(2) + ((p.z - 0.22).max(0.0) / 0.78).powi(2);
        let old = feet > 12.0;
        let mut twigs: Vec<(Vec3, Vec3, f32)> = Vec::new();
        for i in 0..stems {
            let a = turn + (i as f32 + dice.between(-0.3, 0.3)) / stems as f32 * TAU;
            let away = Vec3::new(a.cos(), a.sin(), 0.0);
            let out = dice.between(0.25, 1.0);
            let own = r * dice.between(0.65, 1.0);
            let mut todo = vec![(away * r * 0.8 - Vec3::Z * 0.02, (Vec3::Z + away * out).normalize(), 0u32, own, 0.42 * dice.between(0.8, 1.15))];
            while let Some((mut p, mut d, deep, wide, long)) = todo.pop() {
                let pieces = if deep == 0 { 5 } else { 3 };
                let mut w = wide;
                for k in 0..pieces {
                    // Every piece turns a little, and thick limbs sag before they rise again.
                    d = (d + dice.direction() * if deep == 0 { 0.30 } else { 0.38 } + Vec3::Z * 0.06).normalize_or(d);
                    let q = p + d * long / pieces as f32;
                    if deep > 0 && dome(q) > 0.92 {
                        self.limb(p, p.lerp(q, 0.6), [w, w * 0.15], 3, 0.58 + 0.25 * p.z);
                        break;
                    }
                    let next = w * if k + 1 == pieces { 0.72 } else { 0.90 };
                    let sides = match deep { 0 => if old { 8 } else { 4 }, 1 => if old { 5 } else { 3 }, _ => 3 };
                    self.limb(p, q, [w * if k == 0 && deep == 0 { 1.3 } else { 1.0 }, next], sides, 0.58 + 0.25 * p.z);
                    if deep == 0 {
                        self.pieces.last_mut().into_iter().for_each(|p| p.1 = f32::INFINITY);
                    }
                    (p, w) = (q, next);
                    let bare = p.z < g.clear && deep < 2;
                    if deep < 2 && !bare && k + 1 < pieces && dice.roll() < 0.85 {
                        let side = d.cross(dice.direction()).normalize_or(away);
                        let e = (d * 0.55 + side * dice.between(0.6, 1.1) + away * 0.25).normalize_or(d);
                        todo.push((p, e, deep + 1, w * 0.58, long * dice.between(0.55, 0.85)));
                    }
                    if deep > 0 && !bare {
                        twigs.push((p, d, w));
                    }
                }
                if deep < 2 {
                    for s in [-1.0, 1.0] {
                        let side = d.cross(Vec3::Z).normalize_or(away) * s;
                        let e = (d + side * dice.between(0.35, 0.9) + Vec3::Z * dice.between(-0.1, 0.3)).normalize_or(d);
                        todo.push((p, e, deep + 1, w * 0.80, long * dice.between(0.6, 0.85)));
                    }
                } else {
                    twigs.push((p, d, w));
                }
            }
        }
        // As many as the crown needs, wherever they grew.
        let want = if old { 560.0 } else { 150.0 } * g.full;
        let each = want / twigs.len().max(1) as f32;
        for (p, d, w) in twigs {
            let mut left = each + dice.roll();
            while left >= 1.0 {
                left -= 1.0;
                let e = (d * 0.7 + dice.direction() * 0.9 + Vec3::Z * (0.12 - g.droop * 0.5)).normalize_or(d);
                let long = card * dice.between(0.65, 1.1);
                let stem = p + e * card * dice.between(0.0, 0.22);
                if w * feet > 0.03 {
                    self.limb(p, stem + e * long * 0.2, [w * 0.35, w * 0.15], 3, 0.6);
                }
                let face = (Vec3::Z + dice.direction() * 0.9).normalize_or(Vec3::Z);
                let tip = stem + e * long * 0.7;
                let l = (0.34 + 0.42 * dome(tip).min(1.0) + 0.30 * tip.z).min(1.0);
                self.card((dice.roll() * EACH as f32) as usize, Hold { stem, dir: e, side: e.cross(face).normalize_or(Vec3::Y), long, wide: 1.0, droop: g.droop * dice.between(0.5, 1.2), fold: 0.0, light: [l * 0.75, l], pieces: 1 });
            }
        }
    }

    /// A prickly pear: pads on the edges of older pads, which face any way.
    fn pear(&mut self, dice: &mut Dice) {
        let feet = self.g.feet / 2.0;
        let pad = 0.98 / feet;
        let wide = 1.15;
        let mut todo: Vec<(Vec3, Vec3, f32, u32)> = Vec::new();
        for i in 0..13 {
            let a = i as f32 * 2.399963 + dice.between(-0.3, 0.3);
            let far = (i as f32 / 13.0).sqrt() * wide * 0.60;
            let out = Vec3::new(a.cos(), a.sin(), 0.0);
            let d = (Vec3::Z + out * (0.15 + far * 0.75) + dice.direction() * 0.25).normalize_or(Vec3::Z);
            todo.push((out * far - Vec3::Z * pad * 0.15, d, dice.roll() * TAU, 0));
        }
        let mut made = 0;
        while let Some((p, d, turn, deep)) = (!todo.is_empty()).then(|| todo.remove(0)) {
            if made >= 74 {
                break;
            }
            made += 1;
            let x = d.any_orthonormal_vector();
            let side = x * turn.cos() + d.cross(x) * turn.sin();
            let long = pad * dice.between(0.78, 1.12) * [1.08, 1.0, 0.92, 0.80][deep.min(3) as usize];
            let end = p + d * long;
            let last = deep >= 3 || end.z > 0.86;
            let which = if last && dice.roll() < 0.38 { 1 } else if last && dice.roll() < 0.25 { 3 } else if deep == 0 { 2 } else { (dice.roll() * 1.99) as usize * 2 };
            let l = (0.40 + 0.50 * end.z + 0.18 * (Vec2::new(end.x, end.y).length() / wide)).min(1.0);
            self.card(which, Hold { stem: p, dir: d, side, long, wide: if which == 1 { 1.0 } else { 0.96 }, droop: 0.0, fold: if dice.roll() < 0.5 { 0.10 } else { -0.10 }, light: [l * 0.62, l], pieces: 1 });
            if last {
                continue;
            }
            for k in 0..if dice.roll() < 0.62 { 2 } else { 1 } {
                let s = if k == 0 { 1.0 } else { -1.0 } * dice.between(0.25, 0.95);
                let at = p + d * long * (0.97 - 0.20 * s.abs()) + side * long * 0.36 * s;
                let e = (d + side * s * 0.75 + Vec3::Z * 0.30 + dice.direction() * 0.22).normalize_or(d);
                todo.push((at, e, turn + dice.between(-0.9, 0.9), deep + 1));
            }
        }
    }

    /// The same bough for a tree close by: side twigs that leave it one by one, and snow on them.
    fn bough(&mut self, h: &Hold, layer: usize, snow: usize) {
        let hangs = h.fold == 0.0;
        let feet = h.long * self.g.feet;
        let middle = |t: f32| h.stem + h.dir * h.long * t - Vec3::Z * h.droop * t * t * h.long;
        let light = |t: f32| h.light[0] + (h.light[1] - h.light[0]) * t;
        let up = h.side.cross(h.dir);
        let up = (up * up.z.signum()).normalize_or(Vec3::Z);
        let count = if hangs { (feet * 0.4).round().clamp(1.0, 2.0) } else { (feet * 1.15).round().clamp(2.0, 7.0) } as usize;
        let mut twigs = Vec::new();
        for i in 0..count * 2 {
            let t = 0.07 + 0.8 * (i as f32 + self.own.roll() * 0.7) / (count * 2) as f32;
            let reach = 0.46 * (1.0 - t).powf(0.72) * (0.45 + t * 3.2).min(1.0) + 0.05;
            let s = if i % 2 == 0 { 1.0 } else { -1.0 };
            let out = h.side * s * reach * h.wide * 1.05 - Vec3::Z * h.fold * reach * h.wide;
            let on = h.dir * reach * h.wide * self.own.between(0.55, 0.95) + up * reach * self.own.between(-0.25, 0.28);
            twigs.push((t, (out + on) * h.long * self.own.between(0.85, 1.12)));
        }
        // The end of the bough itself.
        twigs.push((0.62, h.dir * h.long * 0.40 - Vec3::Z * h.droop * 1.5 * h.long * 0.4));
        for (t, way) in twigs {
            let (long, dir) = (way.length() * 1.06, way.normalize_or(h.dir));
            let level = dir.cross(up).normalize_or(h.side);
            let roll = self.own.between(-0.5, 0.5);
            let side = level * roll.cos() + up * roll.sin();
            let which = CARDS + (layer + (self.own.roll() * EACH as f32) as usize % EACH) as f32;
            let lights = [light(t) * 0.8, light((t + 0.4).min(1.0))];
            let one = Hold { stem: middle(t), dir, side, long, wide: TWIG, droop: 0.10 + self.own.roll() * 0.12, fold: 0.45, light: lights, pieces: if hangs { 1 } else { 2 } };
            self.near.push(strip(&one, which, TWIG / 2.0, snow as f32, NEAR));
            if hangs {
                continue;
            }
            // What stands up and hangs down from it.
            let across = Hold { side: (up * 0.9 + level * self.own.between(-0.4, 0.4)).normalize_or(up), long: long * 0.92, fold: 0.0, pieces: 1, light: [lights[0] * 0.75, lights[1] * 0.85], ..one };
            self.near.push(strip(&across, which, TWIG / 2.0, snow as f32, NEAR));
            if snow > 0 && self.own.roll() < 0.6 {
                let load = self.own.between(0.5, 1.2) * (1.0 / self.g.feet) * 0.13;
                let at = |u: f32| one.stem + dir * long * u - Vec3::Z * one.droop * u * u * long;
                let end = self.own.between(0.62, 0.9);
                self.pad(at, [0.06, end], load.min(long * 0.15), 2, lights[1]);
            }
        }
        if snow > 0 && !hangs {
            let load = (1.0 / self.g.feet * 0.17).min(h.long * 0.07);
            self.pad(middle, [0.08, 0.86], load, 5, light(0.9));
        }
    }

    /// Snow along the part `reach` of a twig, half as high as it is wide.
    fn pad(&mut self, at: impl Fn(f32) -> Vec3, reach: [f32; 2], wide: f32, pieces: usize, light: f32) {
        let load: Vec<f32> = (0..=pieces).map(|_| self.own.between(0.45, 1.45)).collect();
        let corner = |i: usize, k: usize| {
            let t = i as f32 / pieces as f32;
            let u = reach[0] + (reach[1] - reach[0]) * t;
            let dir = (at(u + 0.02) - at(u - 0.02)).normalize_or(Vec3::X);
            let side = dir.cross(Vec3::Z).normalize_or(Vec3::Y);
            let up = side.cross(dir);
            let x = [-1.0, -0.55, 0.55, 1.0][k];
            let size = wide * load[i] * (1.0 - (t * 2.0 - 1.0).abs().powi(4) * 0.75);
            let high = [-0.25, 0.62, 0.62, -0.25][k];
            let p = at(u) + side * x * size + up * high * size;
            let ends = dir * if i == 0 { -0.6 } else if i == pieces { 0.6 } else { 0.0 };
            let n = (side * x * 0.9 + up * (1.05 - x.abs() * 0.7) + ends).normalize_or(Vec3::Z);
            Vertex { pos: [p.x, p.y, p.z, light], normal: [n.x, n.y, n.z, PAD], uv: [x, t, 0.0, NEAR] }
        };
        let mut all = Vec::with_capacity(pieces * 18);
        for i in 0..pieces {
            for k in 0..3 {
                let q = [corner(i, k), corner(i, k + 1), corner(i + 1, k + 1), corner(i + 1, k)];
                all.extend([q[0], q[1], q[2], q[0], q[2], q[3]]);
            }
        }
        self.near.push(all);
    }

    fn conifer(&mut self, s: &Shape, dice: &mut Dice) {
        let pine = self.g.form == Form::Pine;
        let r = if self.bark.is_some() { self.g.girth / self.g.feet } else { (s.trunk * 0.9).min(0.9 / self.g.feet + 0.006) };
        if self.bark.is_some() {
            let size = coarse(r * self.g.feet * 2.0);
            let whole = TAU * r * self.g.feet * 2.0 / BARK_WIDE / size;
            self.around = Some([whole.round().max(1.0), whole.round().max(1.0) / whole / BARK_HIGH / size]);
        }
        let steps = 9;
        let mut at = Vec3::Z * -0.02;
        for i in 0..steps {
            let t = (i + 1) as f32 / steps as f32;
            let sway = if pine { 0.006 } else { 0.0015 };
            let next = Vec3::new(dice.between(-sway, sway), dice.between(-sway, sway), s.top * 0.985 * t);
            let thick = |t: f32| r * (1.04 - t).max(0.04);
            self.limb(at, next, [thick(t - 1.0 / steps as f32) * if i == 0 { 1.3 } else { 1.0 }, thick(t)], 9, if i < 2 { 0.85 } else { 0.5 });
            at = next;
        }
        self.around = None;
        let tall = s.top - s.low;
        let longest = (if pine { 5.0 } else { 6.8 } / self.g.feet).min(0.5);
        // Dead branches below the crown.
        for _ in 0..if s.low > 0.12 { 14 } else { 0 } {
            let (a, z) = (dice.roll() * TAU, s.low * dice.between(0.3, 1.05));
            let d = Vec3::new(a.cos(), a.sin(), dice.between(-0.35, 0.1));
            let long = dice.between(0.25, 0.9) * longest;
            self.limb(Vec3::Z * z, Vec3::Z * z + d * long, [r * 0.13, r * 0.03], 3, 0.55);
        }
        let boughs = (if pine { 46.0 } else { 120.0 + self.g.feet * 1.5 } * (0.45 + tall * 0.6)) as usize;
        let mut angle = dice.roll() * TAU;
        for i in 0..boughs {
            let t = (i as f32 + dice.roll()) / boughs as f32;
            let z = s.low + tall * (1.0 - (1.0 - t).powf(1.3)) * 0.975;
            angle += 2.399963 + dice.between(-0.4, 0.4);
            // The crowns of old trees begin raggedly, and have gaps.
            let old = self.bark.is_some();
            if old && dice.roll() > 0.25 + t * 3.2 {
                continue;
            }
            let z = if old && dice.roll() < 0.10 { s.low * dice.between(0.55, 1.0) } else { z };
            let reach = if old { (0.45 + t * 1.6).min(1.0) * dice.between(0.65, 1.15) } else { 1.0 } * s.at(z.max(s.low + 0.05) - 0.012, angle).max(s.at(z.max(s.low + 0.05) + 0.01, angle)) * if pine { dice.between(0.6, 1.1) } else { dice.between(0.82, 1.15) + 0.35 * t };
            let long = reach.max(if pine { 0.03 * longest / 0.11 } else { 0.028 });
            let out = Vec3::new(angle.cos(), angle.sin(), 0.0);
            let across = Vec3::new(-angle.sin(), angle.cos(), 0.0);
            let rise = if pine { 0.1 + 0.6 * t } else { -0.24 + 0.70 * t * t } + dice.between(-0.13, 0.13);
            let droop = if pine { -0.05 } else { self.g.droop * (1.0 - t * 0.8) };
            let dir = (out + Vec3::Z * rise).normalize_or(out);
            let on = |u: f32| Vec3::Z * z + dir * long * u - Vec3::Z * droop * long * u * u;
            // Light reaches the ends of the boughs, and hardly the trunk.
            let light = |u: f32| (0.30 + 0.62 * u * (0.55 + 0.45 * t) + 0.12 * t).min(1.0);
            let wide = if pine { 1.0 } else { 0.82 };
            if long <= longest * 1.15 {
                let roll = dice.between(-0.25, 0.25);
                let side = Vec3::Z * roll - across;
                self.card(i, Hold { stem: on(0.0), dir, side, long, wide, droop, fold: 0.35, light: [light(0.15), light(1.0)], pieces: 2 });
                if !pine {
                    // The twigs below it.
                    let side = -across + Vec3::Z * if i % 2 == 0 { 1.1 } else { -1.1 };
                    self.card(i + 1, Hold { stem: on(0.05) - Vec3::Z * long * 0.03, dir, side: side.normalize(), long: long * 0.92, wide: 0.62, droop: droop + 0.14, fold: 0.0, light: [light(0.1), light(0.7)], pieces: 1 });
                }
                continue;
            }
            for k in 0..4 {
                let (a, b) = (k as f32 / 4.0, (k + 1) as f32 / 4.0);
                let thick = |u: f32| r * 0.22 * (1.05 - u) * (long / 0.2).min(1.0);
                self.limb(on(a * 0.9), on(b * 0.9), [thick(a), thick(b)], 3, light(a) * 0.8);
            }
            let first = if pine { 0.42 } else { 0.07 };
            let count = ((long * (1.0 - first) / longest) * if pine { 5.0 } else { 5.4 }).ceil() as usize + 1;
            for k in 0..=count {
                let u = first + (1.0 - first) * k as f32 / count as f32;
                let tip = k == count;
                let s = if k % 2 == 0 { 1.0 } else { -1.0 };
                // They get shorter toward the end of the bough.
                let l = longest * if tip { 0.75 } else { (1.12 - 0.5 * u) * dice.between(0.78, 1.1) };
                let turn = if tip { 0.0 } else { s * dice.between(0.6, 0.95) };
                let along = (dir - Vec3::Z * droop * 2.0 * u).normalize_or(dir);
                let d = (along * f32::cos(turn) + across * f32::sin(turn) + Vec3::Z * dice.between(-0.12, 0.16)).normalize_or(along);
                let level = d.cross(Vec3::Z).normalize_or(-across);
                let side = (level + Vec3::Z * dice.between(-0.35, 0.35)).normalize_or(level);
                let start = if tip { on(1.0) - along * l * 0.75 } else { on(u) - d * l * 0.05 };
                self.card(i + k, Hold { stem: start, dir: d, side, long: l, wide, droop: if pine { 0.0 } else { 0.12 + droop * 0.4 }, fold: 0.3, light: [light(u * 0.8), light((u + 0.35).min(1.0))], pieces: 2 });
                if !pine && !tip {
                    // The twigs that hang below it.
                    let side = (Vec3::Z * if dice.roll() < 0.5 { 1.0 } else { -1.0 } + level * 0.5).normalize_or(level);
                    self.card(i + k + 1, Hold { stem: start, dir: (d - Vec3::Z * 0.4).normalize_or(d), side, long: l * 0.95, wide: 0.66, droop: 0.15, fold: 0.0, light: [light(u * 0.6), light(u)], pieces: 1 });
                }
                if pine && dice.roll() < 0.8 {
                    let side = (level * 0.3 + Vec3::Z).normalize_or(level);
                    self.card(i + k + 2, Hold { stem: start, dir: (d + Vec3::Z * 0.35).normalize_or(d), side, long: l * 0.95, wide, droop: 0.0, fold: 0.0, light: [light(u * 0.8), light(1.0)], pieces: 1 });
                }
            }
        }
        // The leader is the same close by.
        let near = self.sprigs.take().is_some();
        for k in 0..3 {
            let a = k as f32 * TAU / 6.0;
            let long = longest.min(0.22) * 0.42;
            self.card(2, Hold { stem: Vec3::Z * (s.top - long * 0.95), dir: Vec3::Z, side: Vec3::new(a.cos(), a.sin(), 0.0), long, wide: 0.8, droop: 0.0, fold: 0.0, light: [0.9, 1.0], pieces: 1 });
            if near {
                self.near.extend(self.cards.last().cloned());
            }
        }
    }

    /// Wood that forks until it is thin, within the outline. Calls `end` at the thin ends.
    fn fork(&mut self, s: &Shape, dice: &mut Dice, from: Vec3, dir: Vec3, long: f32, wide: f32, depth: u32, ends: &mut Vec<(Vec3, Vec3, f32)>) {
        let pieces = if depth > 2 { 3 } else { 2 };
        let (mut p, mut d) = (from, dir);
        let mut joints = vec![(from, dir)];
        for i in 0..pieces {
            d = (d + dice.direction() * 0.13 + Vec3::Z * 0.05).normalize_or(d);
            let q = p + d * long / pieces as f32;
            let at = |i: usize| wide * (1.0 - 0.38 * i as f32 / pieces as f32) * if depth == 0 && i == pieces { 0.3 } else { 1.0 };
            self.limb(p, q, [at(i), at(i + 1)], if depth > 3 { 9 } else if depth > 1 { 5 } else { 3 }, 0.9);
            p = q;
            joints.push((p, d));
        }
        if depth <= 1 {
            ends.push((joints[pieces / 2].0, d, long));
        }
        if depth == 0 {
            return;
        }
        let children = 3 + (dice.roll() < 0.7) as usize;
        let turn = dice.roll() * TAU;
        let (x, y) = d.any_orthonormal_pair();
        for i in 0..children {
            let a = turn + (i as f32 + dice.between(-0.25, 0.25)) / children as f32 * TAU;
            // One goes on, the others leave to the sides.
            let lean = if i == 0 { dice.between(0.1, 0.35) } else { dice.between(0.55, 1.05) * self.g.spread };
            let e = (d * lean.cos() + (x * a.cos() + y * a.sin()) * lean.sin() + Vec3::Z * if i == 0 { 0.3 } else { 0.12 }).normalize_or(d);
            let start = if i == 0 { p } else { joints[pieces - i.min(pieces - 1) / 2].0 };
            let mut l = long * if i == 0 { dice.between(0.72, 0.9) } else { dice.between(0.55, 0.82) };
            for _ in 0..6 {
                let tip = start + e * l * 1.7;
                // A round crown: an egg that begins above the first fork.
                let low = s.top * 0.16;
                let (h, w) = (((tip.z - low) / (s.top - low) - 0.5) * 2.0, Vec2::new(tip.x, tip.y).length() / s.widest);
                if h.abs() < 1.0 && h * h + w * w < 1.0 {
                    break;
                }
                l *= 0.78;
            }
            self.fork(s, dice, start, e, l, wide * if i == 0 { 0.6 } else { 0.45 }, depth - 1, ends);
        }
    }

    fn bare(&mut self, s: &Shape, dice: &mut Dice) {
        let mut ends = Vec::new();
        let r = if self.bark.is_some() { self.g.girth / self.g.feet } else { (s.trunk * 1.15).min(1.1 / self.g.feet + 0.006) };
        for i in 0..self.g.stems.max(1) {
            let a = i as f32 * 2.4;
            let lean = if self.g.stems > 1 { 0.16 } else { 0.03 };
            let d = Vec3::new(a.cos() * lean, a.sin() * lean, 1.0).normalize();
            // Roots spread at its foot, below the ground of a slope too.
            let foot = Vec3::new(a.cos(), a.sin(), 0.0) * r * 0.8;
            for (low, high, wide) in [(-2.4, 0.0, [1.75, 1.52]), (0.0, 0.7, [1.52, 1.24]), (0.7, 1.8, [1.24, 1.08])] {
                self.limb(foot + d * low * r, foot + d * high * r, wide.map(|w| w * r), 9, 0.7);
            }
            let long = s.top * if self.g.birch { 0.33 } else { 0.30 };
            self.fork(s, dice, Vec3::new(a.cos(), a.sin(), 0.0) * r * 0.8, d, long, r, 4, &mut ends);
        }
        let longest = 5.0 / self.g.feet;
        for (i, &(p, d, l)) in ends.iter().enumerate() {
            let size = (l * 2.1).clamp(longest * 0.45, longest * 1.0);
            for k in 0..1 {
                let dir = (d + dice.direction() * 0.4 + Vec3::Z * 0.1).normalize_or(d);
                let side = dir.cross(dice.direction()).normalize_or(Vec3::X);
                self.card(i + k & 1, Hold { stem: p, dir, side, long: size * dice.between(0.8, 1.15), wide: 1.0, droop: 0.0, fold: 0.0, light: [0.85, 1.0], pieces: 1 });
            }
        }
    }

    /// A trunk from the ground up that gets thinner, with its bark all in one. Gives back its joints.
    fn trunk(&mut self, foot: Vec3, lean: Vec3, tall: f32, r: f32, end: f32, dice: &mut Dice) -> Vec<Vec3> {
        let steps = 8;
        let size = coarse(r * self.g.feet);
        let whole = TAU * r * self.g.feet / BARK_WIDE / size;
        // The bark of the longleaf pine is on a higher picture.
        let high = size * BARK_HIGH * if self.g.form == Form::Tall { 1.9 } else { 1.0 };
        self.around = Some([whole.round().max(1.0), whole.round().max(1.0) / whole.max(0.1) / high]);
        let mut joints = vec![foot - Vec3::Z * 0.012];
        let thick = |t: f32| r * (1.0 - (1.0 - end) * t.powf(1.25));
        for i in 0..steps {
            let t = (i + 1) as f32 / steps as f32;
            // Leaning trunks turn up again.
            let sway = Vec3::new(dice.between(-1.0, 1.0), dice.between(-1.0, 1.0), 0.0) * 0.0045;
            let next = foot + Vec3::Z * tall * t + lean * tall * (t - 0.35 * t * t) + sway;
            self.limb(joints[i], next, [thick(t - 1.0 / steps as f32) * if i == 0 { 1.38 } else { 1.0 }, thick(t) * if i + 1 == steps { 0.15 } else { 1.0 }], if self.g.feet > 25.0 { 10 } else { 5 }, if i == 0 { 0.8 } else { 0.92 });
            joints.push(next);
            // It always shows, also its thin end.
            self.pieces.last_mut().into_iter().for_each(|p| p.1 = f32::INFINITY);
        }
        self.around = None;
        joints
    }

    /// Limbs that leave the trunk one by one, with loose leaves only near their ends.
    fn open(&mut self, dice: &mut Dice) {
        let g = self.g;
        let feet = g.feet;
        let r = g.girth / feet;
        let card = (g.long / feet).min(0.5);
        let stems = g.stems.max(1);
        let turn = dice.roll() * TAU;
        // No twig is thinner than half an inch, or the leaves on it would seem to hang in the air.
        let least = 0.021 / feet;
        for one in 0..stems {
            let a = turn + one as f32 / stems as f32 * TAU + dice.between(-0.3, 0.3);
            let out = Vec3::new(a.cos(), a.sin(), 0.0);
            let lean = out * if stems > 1 { g.lean * dice.between(0.5, 1.2) } else { g.lean * dice.between(0.0, 1.0) };
            let tall = if one == 0 { 0.93 } else { dice.between(0.74, 0.92) };
            let foot = if stems > 1 { out * r * 1.25 } else { Vec3::ZERO };
            let joints = if g.flare > 0.0 { self.fluted(lean, tall, r, 0.22, dice) } else { self.trunk(foot, lean, tall, r * if stems > 1 { 0.82 } else { 1.0 }, 0.22, dice) };
            let on = |t: f32| {
                let f = (t * (joints.len() - 1) as f32).clamp(0.0, joints.len() as f32 - 1.001);
                joints[f as usize].lerp(joints[f as usize + 1], f.fract())
            };
            // Dead twigs below the crown.
            if feet > 25.0 {
                for _ in 0..5 {
                    let (b, t) = (dice.roll() * TAU, g.clear * dice.between(0.35, 1.0));
                    let d = Vec3::new(b.cos(), b.sin(), dice.between(-0.2, 0.35));
                    self.limb(on(t), on(t) + d * dice.between(1.0, 4.5) / feet, [r * 0.09, r * 0.03], 3, 0.8);
                }
            }
            let limbs = (((1.0 - g.clear) * feet * 0.42) as usize).clamp(7, 20) * if stems > 1 { 3 } else { 4 } / 4;
            let mut b = dice.roll() * TAU;
            for i in 0..limbs {
                let u = (i as f32 + dice.roll() * 0.8) / limbs as f32;
                let t = (g.clear + (0.97 - g.clear) * u) / tall.max(g.clear + 0.1);
                b += 2.399963 + dice.between(-0.5, 0.5);
                let from = on(t.min(0.985));
                // Widest a third of the way up the crown, and round on top.
                let full = (0.62 + 1.5 * u).min(1.0) * (1.0 - (u * 0.98).powi(3)).max(0.12).sqrt();
                let reach = g.wide * full * dice.between(0.62, 1.12) * if stems > 1 { 0.72 } else { 1.0 };
                let rise = (0.30 + 0.95 * u) * dice.between(0.7, 1.25) - g.droop * 0.5;
                let away = Vec3::new(b.cos(), b.sin(), 0.0);
                let across = Vec3::new(-b.sin(), b.cos(), 0.0);
                let bend = dice.between(-0.22, 0.22);
                let along = |v: f32| from + (away + across * bend * v) * reach * v + Vec3::Z * reach * (rise * v - (rise * 0.45 + g.droop * 0.35) * v * v);
                let thick = r * (0.34 - 0.18 * u) * (reach / g.wide).clamp(0.5, 1.0);
                let pieces = 4;
                for k in 0..pieces {
                    let (p, q) = (k as f32 / pieces as f32, (k + 1) as f32 / pieces as f32);
                    self.limb(along(p), along(q), [p, q].map(|v| (thick * (1.0 - 0.8 * v)).max(least * (1.6 - 0.6 * v))), if k < 2 { 5 } else { 3 }, 0.62);
                }
                // Light reaches the outside and the top.
                let light = |p: Vec3| {
                    let far = (Vec2::new(p.x, p.y).length() / g.wide.max(0.01)).min(1.0);
                    (0.42 + 0.40 * far.powf(1.4) + 0.30 * u * u).min(1.0)
                };
                let leaves = |me: &mut Self, dice: &mut Dice, p: Vec3, d: Vec3, size: [f32; 2]| {
                    let long = card * dice.between(size[0], size[1]);
                    // They lie rather flat, one above the other.
                    let dir = (d + dice.direction() * 0.30 - Vec3::Z * (g.droop * 0.8)).normalize_or(d);
                    let face = (Vec3::Z + dice.direction() * 0.85 * g.spread).normalize_or(Vec3::Z);
                    let side = dir.cross(face).normalize_or(Vec3::Y);
                    let l = light(p + dir * long * 0.5);
                    let which = (dice.roll() * EACH as f32) as usize;
                    me.card(which, Hold { stem: p, dir, side, long, wide: 1.0, droop: 0.10 + g.droop * 0.3, fold: 0.0, light: [l * 0.8, l], pieces: 1 });
                };
                let count = ((reach * feet / 2.6) as usize).clamp(2, 7);
                for k in 0..count {
                    let v = 0.36 + 0.58 * (k as f32 + dice.roll() * 0.7) / count as f32;
                    let s = if k % 2 == 0 { 1.0 } else { -1.0 };
                    let p = along(v);
                    let d = (away + across * (bend + s * dice.between(0.7, 1.3)) + Vec3::Z * dice.between(0.0, 0.55)).normalize_or(away);
                    let long = (reach * 0.42).max(card * 0.35) * dice.between(0.7, 1.2) * (1.15 - 0.5 * v);
                    let end = p + d * long;
                    self.limb(p, end, [(thick * 0.34).max(least), (thick * 0.14).max(least * 0.7)], 3, 0.6);
                    if dice.roll() < g.full {
                        leaves(self, dice, p + d * long * 0.55, d, [0.75, 1.05]);
                    }
                    if dice.roll() < g.full {
                        let up = (d + away * 0.8 + Vec3::Z * dice.between(-0.1, 0.5)).normalize_or(d);
                        leaves(self, dice, p + d * long * 0.25, up, [0.65, 0.95]);
                    }
                }
                let last = (along(1.0) - along(0.85)).normalize_or(away);
                leaves(self, dice, along(0.86), last, [0.85, 1.1]);
                let aside = (last + across * dice.between(-0.7, 0.7) + Vec3::Z * 0.3).normalize_or(last);
                leaves(self, dice, along(0.70), aside, [0.75, 1.0]);
            }
            // The top.
            for _ in 0..3 {
                let d = (Vec3::Z * 1.3 + dice.direction()).normalize_or(Vec3::Z);
                let side = d.cross(dice.direction()).normalize_or(Vec3::X);
                self.card(one as usize, Hold { stem: on(0.95), dir: d, side, long: card * 0.9, wide: 1.0, droop: 0.1, fold: 0.0, light: [0.85, 1.0], pieces: 1 });
            }
        }
    }

    /// A pine whose boughs leave the trunk in rings, a year of growth apart.
    fn rings(&mut self, dice: &mut Dice) {
        let g = self.g;
        let feet = g.feet;
        let r = g.girth / feet;
        let lean = Vec3::new(1.0, 0.0, 0.0) * g.lean;
        // Very old ones stand on roots as wide as rooms.
        let joints = if g.flare > 0.0 { self.fluted(lean, 0.97, r, 0.14, dice) } else { self.trunk(Vec3::ZERO, lean, 0.97, r, 0.14, dice) };
        let much = g.drape.as_ref().map_or(0.0, |d| d.1);
        let on = |t: f32| {
            let f = (t * (joints.len() - 1) as f32).clamp(0.0, joints.len() as f32 - 1.001);
            joints[f as usize].lerp(joints[f as usize + 1], f.fract())
        };
        let young = g.clear < 0.1;
        let card = (g.long / feet).min(0.42);
        if !young {
            for _ in 0..16 {
                let (b, t) = (dice.roll() * TAU, g.clear * dice.between(0.4, 1.02));
                let d = Vec3::new(b.cos(), b.sin(), dice.between(-0.2, 0.15));
                let end = on(t) + d * dice.between(1.0, 6.0) / feet;
                self.limb(on(t), end, [r * 0.10, r * 0.03], 3, 0.7);
                if much > 0.0 && dice.roll() < much {
                    self.drape(on(t).lerp(end, 0.25), end, dice.between(1.5, 4.0) / feet, 0.75, dice);
                }
            }
        }
        let gap = (feet * 0.055).clamp(0.75, 2.9) * (1.0 - 0.38 * g.hang) / feet;
        let count = ((0.96 - g.clear) / gap) as usize;
        for i in 0..count {
            let u = (i as f32 + dice.between(-0.2, 0.2)).max(0.0) / count as f32;
            if !young && dice.roll() < 0.12 - 0.08 * g.hang {
                continue;
            }
            let turn = dice.roll() * TAU;
            let boughs = if young { 6 } else { 5 };
            for k in 0..boughs {
                if !young && dice.roll() < 0.18 - 0.08 * g.hang {
                    continue;
                }
                let b = turn + (k as f32 + dice.between(-0.25, 0.25)) / boughs as f32 * TAU;
                let away = Vec3::new(b.cos(), b.sin(), 0.0);
                let across = Vec3::new(-b.sin(), b.cos(), 0.0);
                let full = if young { (1.02 - u) * (0.8 + 0.35 * (u * 9.0).min(1.0) - 0.15) } else { (0.55 + 0.25 * g.hang + 1.6 * u).min(1.0) * (1.02 - u).powf(0.55 + 0.12 * g.hang) };
                let reach = (g.wide * full * dice.between(0.7, 1.12)).max(if young { 0.03 } else { card * (0.4 + 0.25 * g.hang) });
                let rise = if young { 0.25 + 0.6 * u } else { 0.02 + 0.55 * u * u } + dice.between(-0.08, 0.1);
                // Those that hang do it more the lower they are.
                let rise = rise + (if young { -0.10 + 0.55 * u } else { -0.34 + 0.50 * u } - rise) * g.hang;
                let bend = 0.10 - 0.26 * g.hang * (1.0 - 0.6 * u);
                let from = on((g.clear + (0.97 - g.clear) * u + dice.between(-0.2, 0.2) * gap) / 0.97);
                // Their ends turn up.
                let along = |v: f32| from + away * reach * v + Vec3::Z * reach * (rise * v + bend * v * v);
                let light = |v: f32| (0.42 + 0.46 * v * (0.6 + 0.4 * u) + 0.14 * u).min(1.0);
                if reach <= card * 1.1 {
                    let side = (-across + Vec3::Z * dice.between(-0.35, 0.35)).normalize_or(across);
                    self.card(k, Hold { stem: from, dir: (along(1.0) - from).normalize_or(away), side, long: reach * 1.1, wide: 1.0, droop: -0.06 + 0.20 * g.hang, fold: 0.25, light: [light(0.2), light(1.0)], pieces: 2 });
                    if young {
                        let side = (across * 0.4 + Vec3::Z).normalize_or(Vec3::Z);
                        self.card(k + 1, Hold { stem: from, dir: (along(1.0) - from).normalize_or(away), side, long: reach, wide: 0.9, droop: -0.05, fold: 0.0, light: [light(0.1), light(0.9)], pieces: 1 });
                    }
                    continue;
                }
                let thick = r * (0.26 - 0.12 * u);
                for q in 0..3 {
                    let (a, c) = (q as f32 / 3.0, (q + 1) as f32 / 3.0);
                    self.limb(along(a * 0.9), along(c * 0.9), [thick * (1.0 - 0.8 * a), thick * (1.0 - 0.8 * c) * if q == 2 { 0.4 } else { 1.0 }], if q == 0 { 4 } else { 3 }, 0.6);
                }
                if much > 0.0 && dice.roll() < much * (1.0 - u) {
                    self.drape(along(0.15), along(0.62), dice.between(2.0, 6.0) / feet, 0.70, dice);
                }
                let many = ((reach / card * 3.4) as usize).clamp(3, 9);
                for q in 0..=many {
                    let v = 0.30 + 0.62 * q as f32 / many as f32;
                    let s = if q % 2 == 0 { 1.0 } else { -1.0 };
                    let tip = q == many;
                    let lean = if tip { 0.0 } else { s * dice.between(0.6, 1.0) };
                    let d = (away * lean.cos() + across * lean.sin() + Vec3::Z * (rise * 0.5 + bend * v * g.hang + dice.between(-0.02, 0.22) * (1.0 - g.hang))).normalize_or(away);
                    let long = card * dice.between(0.72, 1.05) * (1.15 - 0.35 * v);
                    // Flat, so that one sees the layers.
                    let side = (d.cross(Vec3::Z) + Vec3::Z * dice.between(-0.30, 0.30)).normalize_or(across);
                    self.card(k + q, Hold { stem: along(if tip { 0.72 } else { v }), dir: d, side, long, wide: 1.0, droop: -0.05 + 0.20 * g.hang, fold: 0.22, light: [light(v * 0.8), light((v + 0.3).min(1.0))], pieces: 2 });
                }
            }
        }
        for k in 0..3 {
            let a = k as f32 * TAU / 6.0;
            let long = card * if young { 0.55 } else { 0.7 };
            self.card(2, Hold { stem: Vec3::new(on(1.0).x, on(1.0).y, 1.0 - long * 0.93), dir: Vec3::Z, side: Vec3::new(a.cos(), a.sin(), 0.0), long, wide: 0.8, droop: 0.0, fold: 0.0, light: [0.9, 1.0], pieces: 1 });
        }
    }

    /// A longleaf pine: a long bare trunk, and a few crooked limbs with needles in tufts at the ends
    /// of their twigs, so that the sky shows between them.
    fn tall(&mut self, dice: &mut Dice) {
        let g = self.g;
        let feet = g.feet;
        let r = g.girth / feet;
        let card = (g.long / feet).min(0.4);
        let a = dice.roll() * TAU;
        let joints = self.trunk(Vec3::ZERO, Vec3::new(a.cos(), a.sin(), 0.0) * g.lean * dice.roll(), 0.95, r, 0.20, dice);
        let on = |t: f32| {
            let f = (t * (joints.len() - 1) as f32).clamp(0.0, joints.len() as f32 - 1.001);
            joints[f as usize].lerp(joints[f as usize + 1], f.fract())
        };
        if g.clear < 0.1 {
            // A young one: a plume up to its tip, and branches in rings around the stem that turn up
            // at their ends, the longest ones lowest, all of them brushes of long needles.
            let brush = |me: &mut Self, dice: &mut Dice, p: Vec3, d: Vec3, long: f32, cards: usize, l: f32| {
                let first = d.cross(dice.direction()).normalize_or(Vec3::X);
                for k in 0..cards {
                    let a = (k as f32 + dice.between(-0.2, 0.2)) * TAU / 2.0 / cards as f32;
                    let side = first * a.cos() + d.cross(first) * a.sin();
                    let which = (dice.roll() * EACH as f32) as usize;
                    me.card(which, Hold { stem: p, dir: (d + dice.direction() * 0.12).normalize_or(d), side, long, wide: dice.between(0.85, 1.1), droop: 0.10, fold: 0.0, light: [l * 0.7, l], pieces: 1 });
                }
            };
            let long = card.min(0.30);
            for (t, size, l) in [(0.30, 0.95, 0.62), (0.50, 0.95, 0.70), (0.70, 0.90, 0.80), (0.79, 0.95, 0.92)] {
                brush(self, dice, on(t / 0.95), Vec3::Z, long * size, 2, l);
            }
            let rings = 5;
            let mut b = dice.roll() * TAU;
            for i in 0..rings {
                let u = i as f32 / (rings - 1) as f32;
                let count = if i < 3 { 5 } else { 4 };
                for k in 0..count {
                    b += TAU / count as f32 + dice.between(-0.3, 0.3);
                    let from = on((0.16 + 0.60 * u + dice.between(-0.03, 0.03)) / 0.95);
                    let away = Vec3::new(b.cos(), b.sin(), 0.0);
                    let reach = g.wide * (1.0 - 0.62 * u) * dice.between(0.6, 1.15);
                    let knee = from + (away + Vec3::Z * dice.between(0.15, 0.5)) * reach * 0.6;
                    let d = (away + Vec3::Z * dice.between(0.5, 1.1)).normalize();
                    self.limb(from, knee, [r * 0.34, r * 0.24], 3, 0.7);
                    self.limb(knee, knee + d * long * 0.5, [r * 0.24, r * 0.12], 3, 0.7);
                    let l = 0.62 + 0.22 * u + 0.10 * k as f32 / count as f32;
                    let [short, tip] = [dice.between(0.62, 0.8), dice.between(0.68, 0.92)].map(|v| v * long);
                    brush(self, dice, from.lerp(knee, 0.45), (knee - from).normalize_or(d), short, 1, l * 0.85);
                    brush(self, dice, knee, d, tip, 2, l);
                }
            }
            return;
        }
        // Stubs of the limbs that it has dropped.
        for _ in 0..7 {
            let (b, t) = (dice.roll() * TAU, g.clear * dice.between(0.55, 1.02));
            let d = Vec3::new(b.cos(), b.sin(), dice.between(-0.25, 0.25));
            let end = on(t) + d * dice.between(1.0, 5.5) / feet;
            self.limb(on(t), end, [r * 0.12, r * 0.05], 3, 0.7);
        }
        let limbs = (((1.0 - g.clear) * feet * 0.75) as usize).clamp(12, 30);
        let mut b = dice.roll() * TAU;
        for i in 0..limbs {
            let u = (i as f32 + dice.roll() * 0.9) / limbs as f32;
            b += 2.399963 + dice.between(-0.6, 0.6);
            let from = on((g.clear + (0.94 - g.clear) * u) / 0.95);
            let away = Vec3::new(b.cos(), b.sin(), 0.0);
            let across = Vec3::new(-b.sin(), b.cos(), 0.0);
            let full = (0.60 + 1.3 * u).min(1.0) * (1.0 - (u * 0.97).powi(3)).max(0.10).sqrt();
            let reach = (g.wide * full * dice.between(0.55, 1.15)).max(card * 0.5);
            // The lower ones hang a little before they turn up.
            let rise = -0.12 + 0.95 * u * u + dice.between(-0.12, 0.18);
            let bend = dice.between(-0.3, 0.3);
            let along = |v: f32| from + (away + across * bend * v * v) * reach * v + Vec3::Z * reach * (rise * v + 0.26 * v * v * v);
            let thick = r * (0.27 - 0.12 * u) * (reach / g.wide).clamp(0.55, 1.0);
            for k in 0..4 {
                let (p, q) = (k as f32 / 4.0, (k + 1) as f32 / 4.0);
                self.limb(along(p), along(q), [thick * (1.0 - 0.75 * p), thick * (1.0 - 0.75 * q)], if k < 2 { 5 } else { 3 }, 0.62);
            }
            // Two cards through each other are a round bunch from every side.
            let bunch = |me: &mut Self, dice: &mut Dice, p: Vec3, d: Vec3, size: f32| {
                let long = card * size * dice.between(0.82, 1.1);
                let dir = (d + dice.direction() * 0.15).normalize_or(d);
                let side = dir.cross(dice.direction()).normalize_or(Vec3::X);
                let out = (Vec2::new(p.x, p.y).length() / g.wide.max(0.01)).min(1.0);
                let l = (0.56 + 0.26 * out + 0.26 * u).min(1.0);
                let which = (dice.roll() * EACH as f32) as usize;
                for (k, side) in [side, dir.cross(side)].into_iter().enumerate() {
                    me.card(which + k, Hold { stem: p, dir, side, long, wide: 1.0, droop: 0.06, fold: 0.0, light: [l * 0.72, l], pieces: 1 });
                    // Lit like a round bunch: flat cards that differ in their light would look like leaves.
                    for v in me.cards.last_mut().into_iter().flatten() {
                        let at = Vec3::from_slice(&v.pos);
                        let n = Vec3::new(at.x, at.y, 0.0).normalize_or(Vec3::Z) * 0.8 + Vec3::Z * 0.75 + (at - p - dir * long * 0.4) / long * 1.1 + Vec3::from_slice(&v.normal) * 0.25;
                        let n = n.normalize_or(Vec3::Z);
                        v.normal[..3].copy_from_slice(&n.to_array());
                    }
                }
            };
            let tip = (along(1.0) - along(0.8)).normalize_or(away);
            bunch(self, dice, along(0.9), (tip + Vec3::Z * 0.25).normalize_or(tip), 1.0);
            let sides = ((reach * feet / 2.3) as usize).clamp(2, 6);
            for k in 0..sides {
                let v = 0.32 + 0.52 * (k as f32 + dice.roll() * 0.8) / sides as f32;
                let s = if k % 2 == 0 { 1.0 } else { -1.0 };
                let d = (away * dice.between(0.5, 1.0) + across * s * dice.between(0.6, 1.1) + Vec3::Z * dice.between(0.05, 0.75)).normalize_or(away);
                let p = along(v);
                let end = p + d * (reach * 0.30).min(card * 0.8) * dice.between(0.6, 1.1);
                self.limb(p, end, [thick * 0.40, thick * 0.22], 3, 0.6);
                if dice.roll() < g.full {
                    bunch(self, dice, end, d, 0.88);
                }
            }
        }
        for k in 0..3 {
            let d = (Vec3::Z * 1.6 + dice.direction()).normalize_or(Vec3::Z);
            let side = d.cross(dice.direction()).normalize_or(Vec3::X);
            self.card(k, Hold { stem: on(1.0) - Vec3::Z * card * 0.2, dir: d, side, long: card * 0.8, wide: 1.0, droop: 0.0, fold: 0.0, light: [0.85, 1.0], pieces: 1 });
        }
    }

    /// The flat end of wood that broke or was cut.
    fn end(&mut self, middle: Vec3, way: Vec3, r: f32, sides: usize, rough: f32, dice: &mut Dice) {
        let Some([_, layer]) = self.bark else { return };
        let x = way.any_orthonormal_vector();
        let y = way.cross(x);
        let rim: Vec<Vertex> = (0..sides)
            .map(|k| {
                let (s, c) = (k as f32 / sides as f32 * TAU).sin_cos();
                let p = middle + (x * c + y * s) * r + way * rough * dice.between(-0.2, 1.0);
                Vertex { pos: [p.x, p.y, p.z, 0.9], normal: [way.x, way.y, way.z, TRUNK], uv: [0.5 + c * 0.44, 0.5 + s * 0.44, layer as f32, END] }
            })
            .collect();
        let hub = Vertex { pos: [middle.x, middle.y, middle.z, 0.9], normal: [way.x, way.y, way.z, TRUNK], uv: [0.5, 0.5, layer as f32, END] };
        for k in 0..sides {
            self.wood.extend([hub, rim[k], rim[(k + 1) % sides]]);
        }
        // Whole plants are made of pairs of triangles.
        if sides % 2 == 1 {
            self.wood.extend([hub; 3]);
        }
        self.pieces.push((self.wood.len(), r * self.g.feet));
    }

    /// A trunk that fell long ago, along x and as long as 1. The shader lays it on the ground.
    fn log(&mut self, dice: &mut Dice) {
        let feet = self.g.feet;
        let r = self.g.girth / feet;
        let steps = 9;
        // Huge ones would show their edges.
        let sides = if self.g.girth > 1.8 { 14 } else { 9 };
        let size = coarse(r * feet);
        let whole = TAU * r * feet / BARK_WIDE / size;
        self.around = Some([whole.round().max(1.0), whole.round().max(1.0) / whole.max(0.1) / BARK_HIGH / size]);
        let bow = dice.between(-0.025, 0.025);
        let at = |t: f32| Vec3::new(t - 0.5, bow * (t * 5.0).sin(), r * 0.36);
        let thick = |t: f32| r * (1.12 - 0.62 * t);
        for i in 0..steps {
            let (a, b) = (i as f32 / steps as f32, (i + 1) as f32 / steps as f32);
            self.limb(at(a), at(b), [thick(a), thick(b)], sides, 0.95);
        }
        self.around = None;
        self.end(at(0.0), -Vec3::X, thick(0.0) * 0.985, sides, r * 0.5, dice);
        self.end(at(1.0), Vec3::X, thick(1.0) * 0.985, sides, r * 0.7, dice);
        for i in 0..7 {
            let t = 0.25 + 0.72 * (i as f32 + dice.roll()) / 7.0;
            let a = dice.between(-1.5, 1.5);
            let d = Vec3::new(dice.between(0.3, 0.9), a.sin(), a.cos()).normalize();
            let long = dice.between(0.5, 4.2) / feet;
            let wide = thick(t) * dice.between(0.16, 0.30);
            let knee = at(t) + d * long * 0.55;
            self.limb(at(t), knee, [wide, wide * 0.75], 5, 0.95);
            self.limb(knee, knee + (d + dice.direction() * 0.45).normalize() * long * 0.5, [wide * 0.75, wide * 0.3], 4, 0.95);
        }
        if self.g.drape.is_some() {
            // Young hemlocks have taken root along its top, between ferns, and moss hangs down its sides.
            for i in 0..self.g.stems.max(1) * 4 {
                let t = 0.06 + 0.88 * (i as f32 + dice.roll()) / (self.g.stems.max(1) * 4) as f32;
                let root = at(t) + Vec3::new(0.0, dice.between(-0.35, 0.35) * thick(t), thick(t) * 0.90);
                let tall = dice.between(1.2, 5.0) * if dice.roll() < 0.25 { 1.5 } else { 1.0 } / feet;
                let a = dice.roll() * TAU;
                // Three rings of boughs, shorter toward the top, and the top itself.
                for k in 0..6 {
                    let ring = (k / 3) as f32 * 1.4;
                    let b = a + k as f32 * TAU / 3.0 + ring * 0.7;
                    let out = Vec3::new(b.cos(), b.sin(), 0.0);
                    let stem = root + Vec3::Z * tall * (0.10 + 0.25 * ring);
                    self.card((i + k) as usize, Hold { stem, dir: (out + Vec3::Z * 1.1).normalize(), side: Vec3::new(-b.sin(), b.cos(), 0.0), long: tall * (0.62 - 0.15 * ring), wide: 1.1, droop: 0.3, fold: 0.0, light: [0.6 + 0.12 * ring, 0.8 + 0.1 * ring], pieces: 1 });
                }
                for k in 0..2 {
                    let b = a + k as f32 * TAU / 4.0;
                    self.card((i + k) as usize, Hold { stem: root, dir: Vec3::Z, side: Vec3::new(b.cos(), b.sin(), 0.0), long: tall, wide: 0.42, droop: 0.0, fold: 0.0, light: [0.8, 1.0], pieces: 1 });
                }
            }
            for i in 0..12 {
                let t = 0.04 + 0.92 * i as f32 / 12.0;
                let half = 0.45 / 12.0;
                for s in [-1.0, 1.0] {
                    let side = |t: f32, high: f32, out: f32| at(t) + Vec3::new(0.0, s * thick(t) * out, thick(t) * high);
                    if dice.roll() < 0.75 {
                        self.drape(side(t - half, 0.45, 0.86), side(t + half, 0.45, 0.86), (thick(t) * dice.between(0.7, 1.2)).max(0.4 / feet), 0.8, dice);
                    }
                    if dice.roll() < 0.25 {
                        self.drape(side(t - half, 0.80, 0.4), side(t + half, 0.80, 0.4), -4.0 / feet * dice.between(0.35, 0.7), 0.6, dice);
                    }
                }
            }
            // The shader lays all of it on the ground together with the log.
            for v in self.cards.iter_mut().flatten() {
                v.uv[2] = ON_LOG;
            }
        }
    }

    fn stump(&mut self, dice: &mut Dice) {
        let r = self.g.girth / self.g.feet;
        let size = coarse(r * self.g.feet);
        let whole = TAU * r * self.g.feet / BARK_WIDE / size;
        self.around = Some([whole.round().max(1.0), whole.round().max(1.0) / whole.max(0.1) / BARK_HIGH / size]);
        let at = |t: f32| Vec3::new(0.0, 0.0, t);
        for (a, b, w) in [(-0.05, 0.12, [1.65, 1.28]), (0.12, 0.4, [1.28, 1.05]), (0.4, 0.92, [1.05, 1.0])] {
            self.limb(at(a), at(b), w.map(|w| w * r), 11, 0.95);
        }
        self.around = None;
        self.end(at(0.9), Vec3::Z, r, 11, 0.10, dice);
        // Roots.
        for k in 0..5 {
            let a = (k as f32 + dice.between(-0.3, 0.3)) * TAU / 5.0;
            let d = Vec3::new(a.cos(), a.sin(), 0.0);
            self.limb(d * r * 0.8 + Vec3::Z * 0.22, d * r * dice.between(1.7, 2.3) - Vec3::Z * 0.06, [r * 0.42, r * 0.16], 5, 0.85);
        }
    }

    fn shrub(&mut self, s: &Shape, dice: &mut Dice) {
        for i in 0..14 {
            let a = i as f32 * 2.399963 + dice.between(-0.3, 0.3);
            let out = Vec3::new(a.cos(), a.sin(), 0.0);
            let far = (i as f32 / 14.0).sqrt() * s.widest * 0.62;
            let dir = (Vec3::Z + out * (0.12 + far * 0.9) + dice.direction() * 0.1).normalize_or(Vec3::Z);
            let turn = a + dice.between(0.4, 2.7);
            let side = Vec3::new(turn.cos(), turn.sin(), 0.0);
            let long = s.top * dice.between(1.0, 1.35) * (1.0 - far * 0.5);
            self.card(2 + i % 2, Hold { stem: out * far * 0.7 - Vec3::Z * 0.02, dir, side, long, wide: 1.05, droop: 0.0, fold: 0.0, light: [0.55, 1.0], pieces: 1 });
        }
    }

    fn leafy(&mut self, s: &Shape, dice: &mut Dice) {
        let bush = s.low < 0.1;
        let tall = s.top - s.low;
        let mut ends = Vec::new();
        let r = (s.trunk * if bush { 0.5 } else { 1.1 }).min(1.1 / self.g.feet + 0.006);
        if !bush {
            self.limb(Vec3::Z * -0.02, Vec3::Z * 0.02, [r * 1.45, r * 1.06], 9, 0.7);
            self.fork(s, dice, Vec3::ZERO, Vec3::Z, (s.low * 1.05).max(0.16), r, 3, &mut ends);
        }
        let card = (5.2 / self.g.feet).min(0.42);
        let boughs = if bush { 26 } else { 74 };
        let mut angle = dice.roll() * TAU;
        let mut made = 0;
        while made < boughs {
            angle += 2.399963 + dice.between(-0.3, 0.3);
            let z = s.low + tall * dice.between(0.04, 0.95);
            let full = s.at(z, angle);
            if dice.roll() * s.widest > full + 0.01 {
                continue;
            }
            made += 1;
            let blob = (s.widest * dice.between(0.26, 0.42)).min(full * 0.8).max(card * 0.4);
            let r2 = (full - blob * 0.9).max(0.0) * if made % 5 == 0 { 0.3 } else { 1.0 };
            let node = Vec3::new(angle.cos() * r2, angle.sin() * r2, z);
            // From the nearest thin end of the wood, if that isn't above it.
            let near = ends.iter().map(|e| e.0).filter(|e| e.z < z + 0.02).min_by(|a, b| a.distance(node).total_cmp(&b.distance(node)));
            let start = near.unwrap_or(Vec3::Z * (z - r2 * 0.7 - 0.03).max(0.0));
            let bend = start + (node - start) * 0.55 + Vec3::Z * blob * 0.12;
            self.limb(start, bend, [r * 0.24, r * 0.16], 3, 0.5);
            self.limb(bend, node, [r * 0.16, r * 0.06], 3, 0.5);
            let count = ((blob / card).powi(2) * 15.0 * self.g.full).clamp(4.0, 14.0) as usize;
            for k in 0..count {
                let mut d = dice.direction();
                d.z = d.z * 0.8 + 0.2;
                let d = d.normalize_or(Vec3::Z);
                let p = node + d * Vec3::new(1.0, 1.0, 0.72) * blob * dice.between(0.2, 0.75);
                let dir = (d + dice.direction() * 0.6 + Vec3::Z * -0.15).normalize_or(Vec3::X);
                let face = (d * 0.6 + Vec3::Z * 0.9 + dice.direction() * 0.6).normalize_or(Vec3::Z);
                let side = dir.cross(face).normalize_or(Vec3::Y);
                let out = (Vec2::new(p.x, p.y).length() / full.max(0.01)).min(1.0);
                let light = ((0.30 + 0.70 * out.powf(1.5).max((p.z - s.low) / tall * 0.85)) * (0.74 + 0.26 * d.z)).clamp(0.26, 1.0);
                let long = card * dice.between(0.8, 1.2);
                self.card(k, Hold { stem: p - dir * long * 0.45, dir, side: -side, long, wide: 1.0, droop: 0.1, fold: 0.0, light: [light * 0.85, light], pieces: 1 });
            }
        }
    }
}

/// How many parts the near boughs are in, by the side of the tree they are on.
pub const SIDES: usize = 8;

/// The side of a tree in this direction from its middle.
pub fn side_of(way: Vec2) -> usize {
    (way.to_angle().rem_euclid(TAU) / TAU * SIDES as f32) as usize % SIDES
}

/// By sides, and from the outside in, so that what hides the rest can be drawn first. The second
/// is where each side ends.
fn sorted(all: Vec<Vec<Vertex>>) -> Near {
    let mut parts: Vec<(usize, f32, Vec<Vertex>)> = Vec::with_capacity(all.len());
    for one in all {
        let middle = one.iter().map(|v| Vec2::new(v.pos[0], v.pos[1])).sum::<Vec2>() / one.len().max(1) as f32;
        parts.push((side_of(middle), middle.length(), one));
    }
    parts.sort_by(|a, b| a.0.cmp(&b.0).then(b.1.total_cmp(&a.1)));
    let mut near = Near::default();
    for (side, _, one) in parts {
        near.corners.extend(one);
        near.ends[side..].fill(near.corners.len() as u32);
    }
    near
}

/// Half as thick as a limb that shows from far, in feet.
const STOUT: f32 = 0.14;

/// The boughs of a tree close by.
#[derive(Default)]
pub struct Near {
    pub corners: Vec<Vertex>,
    pub ends: [u32; SIDES],
    /// How many corners of the wood show from far, and from not so far.
    pub stout: [u32; 2],
}

/// As [`crate::trees::plant`]. `layer` is that of the first of its cards, and `snow` how many
/// layers further those with snow are; `sprigs` is the same for the side twigs of a tree close by,
/// which come last.
pub fn plant(rgba: &[u8], outline: [f32; 4], g: &Grown, layer: usize, snow: usize, sprigs: Option<(usize, usize)>, bark: Option<[usize; 2]>, moss: usize, seed: u32) -> (Vec<Vertex>, u32, Near) {
    let s = Shape::new(rgba, outline);
    let mut dice = Dice::new(seed);
    let mut b = Builder { wood: Vec::new(), cards: Vec::new(), layer, snow: snow as f32, near: Vec::new(), sprigs: sprigs.filter(|_| matches!(g.form, Form::Spruce | Form::Pine)), own: Dice::new(seed ^ 0x5a5a), g, bark, around: None, joint: None, pieces: Vec::new(), moss };
    match g.form {
        Form::Spruce | Form::Pine => b.conifer(&s, &mut dice),
        Form::Bare => b.bare(&s, &mut dice),
        Form::Shrub => b.shrub(&s, &mut dice),
        Form::Leafy => b.leafy(&s, &mut dice),
        Form::Open => b.open(&mut dice),
        Form::Rings => b.rings(&mut dice),
        Form::Tall => b.tall(&mut dice),
        Form::Log => b.log(&mut dice),
        Form::Stump => b.stump(&mut dice),
        Form::Cypress => b.cypress(&mut dice),
        Form::Sprawl => b.sprawl(&mut dice),
        Form::Knees => b.knees(&mut dice),
        Form::Palm => b.palm(&mut dice),
        Form::Thorn => b.thorn(&mut dice),
        Form::Pear => b.pear(&mut dice),
    }
    for i in (1..b.cards.len()).rev() {
        let j = (dice.roll() * (i + 1) as f32) as usize;
        b.cards.swap(i, j);
    }
    // What shows from far first, so that the rest can be left out there: thin limbs are less than a
    // pixel wide, and needles hide the limbs that bear them.
    let least = if matches!(g.form, Form::Rings | Form::Cypress) { f32::MAX } else { STOUT };
    let (mut thin, mut middle) = (Vec::new(), Vec::new());
    let mut stout = Vec::with_capacity(b.wood.len());
    let mut from = 0;
    for &(to, wide) in &b.pieces {
        if wide >= least { &mut stout } else if wide >= STOUT * 0.5 { &mut middle } else { &mut thin }.extend_from_slice(&b.wood[from..to]);
        from = to;
    }
    let far = stout.len() as u32;
    stout.extend(middle);
    let shows = [far, stout.len() as u32];
    stout.extend(thin);
    b.wood = stout;
    let wood = b.wood.len() as u32;
    let mut leaves: Vec<Vertex> = b.cards.into_iter().flatten().collect();
    // The rest say how soon they go, in the fraction of their material.
    let stay = (leaves.len() as f32 * STAY) as usize / 6 * 6;
    let going = (leaves.len() - stay).max(1) as f32;
    for (i, one) in leaves[stay..].chunks_mut(6).enumerate() {
        let last = 0.05 + 0.9 * (i * 6) as f32 / going;
        one.iter_mut().for_each(|v| v.normal[3] += last);
    }
    b.wood.extend(leaves);
    let mut near = sorted(b.near);
    near.stout = shows;
    (b.wood, wood, near)
}

/// The part of its leaves that a plant keeps far away.
pub const STAY: f32 = 0.45;

/// The finished plant from the side, for far away: where its ground is `base` down the picture.
/// The colours have the shade within the plant, but no light yet.
pub fn portrait(corners: &[Vertex], layers: &[Vec<u8>], base: f32, winter: bool) -> Vec<u8> {
    const MORE: usize = 2;
    let n = PICTURE * MORE;
    let mut color = vec![[0.0f32; 4]; n * n];
    let mut depth = vec![f32::MAX; n * n];
    let bright: [f32; 256] = std::array::from_fn(|v| (v as f32 / 255.0).powf(2.2));
    for t in corners.chunks_exact(3) {
        let at: [Vec3; 3] = std::array::from_fn(|k| {
            let p = t[k].pos;
            Vec3::new((0.5 + p[0]) * n as f32, (base - p[2]) * n as f32, p[1])
        });
        let whole = (at[1] - at[0]).truncate().perp_dot((at[2] - at[0]).truncate());
        if whole.abs() < 1e-3 {
            continue;
        }
        let face = {
            let p = |k: usize| Vec3::from_slice(&t[k].pos);
            (p(1) - p(0)).cross(p(2) - p(0)).normalize_or(Vec3::Z)
        };
        let lo = at[0].min(at[1]).min(at[2]).max(Vec3::ZERO);
        let hi = at[0].max(at[1]).max(at[2]).min(Vec3::splat(n as f32 - 1.0));
        let material = t[0].normal[3];
        // The side of a card that is seen from here, which looks along +y.
        let above = face.y * face.z.signum() < 0.0;
        for y in lo.y as usize..=hi.y.max(0.0) as usize {
            // Only the part of the row between the triangle's edges, and a pixel more for rounding.
            let middle = y as f32 + 0.5;
            let (mut from, mut to) = (f32::MAX, f32::MIN);
            for (a, b) in [(at[0], at[1]), (at[1], at[2]), (at[2], at[0])] {
                if (a.y <= middle) != (b.y <= middle) {
                    let x = a.x + (middle - a.y) / (b.y - a.y) * (b.x - a.x);
                    (from, to) = (from.min(x), to.max(x));
                }
            }
            if from > to {
                continue;
            }
            for x in lo.x.max(from - 1.5) as usize..=hi.x.min(to + 0.5).max(0.0) as usize {
                let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                let w0 = (at[1].truncate() - p).perp_dot(at[2].truncate() - p) / whole;
                let w1 = (at[2].truncate() - p).perp_dot(at[0].truncate() - p) / whole;
                let w = [w0, w1, 1.0 - w0 - w1];
                if w.iter().any(|&w| w < 0.0) {
                    continue;
                }
                let mix = |f: &dyn Fn(&Vertex) -> f32| f(&t[0]) * w[0] + f(&t[1]) * w[1] + f(&t[2]) * w[2];
                let far = mix(&|v| v.pos[1]);
                let i = y * n + x;
                if far >= depth[i] {
                    continue;
                }
                let light = mix(&|v| v.pos[3]);
                let c = if material >= CARDS {
                    let mut layer = (material - CARDS) as usize;
                    let upright = face.z.abs() < 0.25;
                    if winter && (above || upright) {
                        layer += t[0].uv[2] as usize;
                    }
                    let (u, v) = (mix(&|v| v.uv[0]), mix(&|v| v.uv[1]));
                    let at = |v: f32| ((v * PICTURE as f32) as usize).min(PICTURE - 1);
                    let q = &layers[layer][(at(v) * PICTURE + at(u)) * 4..][..4];
                    if q[3] < 110 {
                        continue;
                    }
                    [q[0], q[1], q[2]].map(|v| bright[v as usize])
                } else if t[0].uv[3] >= BARK {
                    let at = |v: f32| (v.rem_euclid(1.0) * PICTURE as f32) as usize % PICTURE;
                    let q = &layers[t[0].uv[2] as usize][(at(mix(&|v| v.uv[1])) * PICTURE + at(mix(&|v| v.uv[0]))) * 4..][..4];
                    [q[0], q[1], q[2]].map(|v| bright[v as usize])
                } else {
                    [t[0].uv[0], t[0].uv[1], t[0].uv[2]].map(|v| v * 0.8)
                };
                depth[i] = far;
                color[i] = [c[0] * light, c[1] * light, c[2] * light, 1.0];
            }
        }
    }
    let mut out = vec![0u8; PICTURE * PICTURE * 4];
    let mut small = vec![[0.0f32; 4]; PICTURE * PICTURE];
    for y in 0..n {
        for x in 0..n {
            (0..4).for_each(|k| small[y / MORE * PICTURE + x / MORE][k] += color[y * n + x][k]);
        }
    }
    let known: Vec<_> = small.iter().filter(|c| c[3] > 0.0).collect();
    let all = known.iter().map(|c| c[3]).sum::<f32>().max(1.0);
    let mean: [f32; 3] = std::array::from_fn(|k| known.iter().map(|c| c[k]).sum::<f32>() / all);
    for (o, c) in out.chunks_mut(4).zip(&small) {
        let rgb = if c[3] > 0.0 { std::array::from_fn(|k| c[k] / c[3]) } else { mean };
        (0..3).for_each(|k| o[k] = (rgb[k].powf(1.0 / 2.2) * 255.0).min(255.0) as u8);
        // Thin twigs should not vanish.
        o[3] = (c[3] / (MORE * MORE) as f32 * 1.1 * 255.0).min(255.0) as u8;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    thread_local! {
        /// Every piece of wood of the plant that grows now: from where, to where, and half its width there.
        pub static LIMBS: std::cell::RefCell<Vec<(Vec3, Vec3, [f32; 2])>> = const { std::cell::RefCell::new(Vec::new()) };
    }

    /// The thickest end of wood, in feet, that neither goes on nor is inside other wood.
    fn bluntest(limbs: &[(Vec3, Vec3, [f32; 2])], feet: f32) -> (f32, f32) {
        let open = |i: usize| {
            let (a, b, [_, r]) = limbs[i];
            !limbs.iter().enumerate().any(|(k, &(p, q, [m, n]))| {
                let t = ((b - p).dot(q - p) / (q - p).length_squared().max(1e-12)).clamp(0.0, 1.0);
                // What starts here goes on only if it doesn't turn back.
                let on = (q - p).normalize_or(Vec3::Z).dot((b - a).normalize_or(Vec3::Z)) > -0.3;
                k != i && ((t > 0.0 && t < 1.0 && b.distance(p.lerp(q, t)) + 0.5 * r < m + (n - m) * t) || (on && b.distance(p) < 0.6 * r.max(m) && m > 0.45 * r))
            })
        };
        (0..limbs.len()).filter(|&i| limbs[i].2[1] * feet > 0.02 && open(i)).map(|i| (limbs[i].2[1] * feet, limbs[i].1.z * feet)).fold((0.0, 0.0), |a, b| if b.0 > a.0 { b } else { a })
    }

    /// No tree ends like a sawn-off post: a trunk divides or tapers out.
    #[test]
    fn no_wood_ends_like_a_post() {
        let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let all = dh2_formats::pack::plants(&assets).unwrap();
        assert!(all.len() > 50);
        let rgba = picture_of_a_tree();
        let mut names: Vec<_> = all.iter().filter(|p| !matches!(p.1.form, Form::Log | Form::Stump | Form::Knees)).collect();
        names.sort_by(|a, b| a.0.cmp(b.0));
        let mut bad = Vec::new();
        for (name, g) in names {
            let feet = g.feet * if matches!(g.form, Form::Bare | Form::Spruce) { 2.0 } else { 1.0 };
            let worst = (0..24).map(|i| {
                LIMBS.with_borrow_mut(Vec::clear);
                plant(&rgba, [0.1, 0.48, 0.99, 0.52], g, 0, 0, Some((4, 1)), Some([0, 1]), 0, i * 77 + 5);
                LIMBS.with_borrow(|l| bluntest(l, feet))
            }).fold((0.0, 0.0), |a: (f32, f32), b| if b.0 > a.0 { b } else { a });
            println!("{name:28} {:?} half as thick as {:.2} feet, {:.0} feet up", g.form, worst.0, worst.1);
            if worst.0 > 0.12 {
                bad.push(name);
            }
        }
        assert!(bad.is_empty(), "{bad:?}");
    }

    fn picture_of_a_tree() -> Vec<u8> {
        let n = PICTURE;
        let mut rgba = vec![0; n * n * 4];
        for y in 0..n {
            for x in 0..n {
                let (u, v) = (x as f32 / n as f32 - 0.5, y as f32 / n as f32);
                if u.hypot(v - 0.4) < 0.3 || (u.abs() < 0.02 && (0.4..0.99).contains(&v)) {
                    rgba[(y * n + x) * 4 + 3] = 255;
                }
            }
        }
        rgba
    }

    #[test]
    fn plants_stay_near_their_outline() {
        let (n, rgba) = (PICTURE, picture_of_a_tree());
        for form in [Form::Spruce, Form::Pine, Form::Bare, Form::Shrub, Form::Leafy, Form::Open, Form::Rings, Form::Tall, Form::Log, Form::Stump, Form::Cypress, Form::Sprawl, Form::Knees, Form::Palm, Form::Thorn, Form::Pear] {
            let g = Grown { form, feet: 40.0, ..Default::default() };
            let (all, wood, near) = plant(&rgba, [0.1, 0.48, 0.99, 0.52], &g, 0, 0, Some((4, 1)), Some([0, 1]), 0, 3);
            assert!(near.ends[SIDES - 1] as usize == near.corners.len());
            assert_eq!(near.corners.is_empty(), !matches!(form, Form::Spruce | Form::Pine), "{form:?}");
            let leaves = !matches!(form, Form::Log | Form::Stump | Form::Knees);
            assert!((wood < all.len() as u32) == leaves && all.len() % 6 == 0, "{form:?}");
            for v in all.iter().chain(&near.corners) {
                assert!(v.pos[0].hypot(v.pos[1]) < 1.1 && v.pos[2] < 1.5 && v.pos[2] > if matches!(form, Form::Knees | Form::Palm) { -0.6 } else { -0.2 }, "{form:?} {:?}", v.pos);
            }
            let p = portrait(&all, &vec![vec![255; n * n * 4]; EACH], 0.99, false);
            assert!(p.chunks(4).filter(|c| c[3] > 128).count() > n, "{form:?}");
        }
    }
}
