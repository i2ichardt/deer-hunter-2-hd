//! Builds plants with real depth out of the game's flat pictures.
//!
//! The picture gives a plant its outline and its colours. The leaves, needles and twigs
//! themselves are drawn here, because 256 pixels for a whole tree are far too few up close.

use crate::scene::{Vertex, PICTURE};
use dh2_formats::forest::Rand;
use glam::{Vec2, Vec3};
use std::f32::consts::TAU;

pub const TRUNK: f32 = 0.0;
/// Added to the layer of the leaf picture: the material of leaves.
pub const LEAVES: f32 = 10.0;

pub struct Dice(Rand);

impl Dice {
    pub fn new(seed: u32) -> Dice {
        Dice(Rand(seed))
    }
    pub(crate) fn roll(&mut self) -> f32 {
        self.0.roll() as f32 / 32768.0
    }
    pub(crate) fn between(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.roll()
    }
    pub(crate) fn direction(&mut self) -> Vec3 {
        let (z, a) = (self.between(-1.0, 1.0), self.roll() * TAU);
        let r = (1.0 - z * z).sqrt();
        Vec3::new(r * a.cos(), r * a.sin(), z)
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Foliage {
    Oval,
    Maple,
    Needles,
    Bare,
}

pub const FOLIAGE: [Foliage; 4] = [Foliage::Oval, Foliage::Maple, Foliage::Needles, Foliage::Bare];

impl Foliage {
    /// Which leaves a plant of the game has, by its catalog name.
    pub fn of(name: &str) -> Foliage {
        let is = |s: &str| name.contains(s);
        // Our own plants say it in words.
        if name.starts_with("Plant-") {
            return match () {
                _ if is("Pine") || is("Fir") || is("Spruce") || is("Cedar") => Foliage::Needles,
                _ if is("Bare") => Foliage::Bare,
                _ if is("Maple") => Foliage::Maple,
                _ => Foliage::Oval,
            };
        }
        if is("Pine") || is("-W_") {
            Foliage::Needles
        } else if is("-P_") {
            Foliage::Bare
        } else if is("-M_") || is("-T_") {
            Foliage::Maple
        } else {
            Foliage::Oval
        }
    }
}

/// A picture of one spray of leaves. The stem comes in at the middle of the bottom edge.
/// Red is brightness, green differs from leaf to leaf, blue is where snow settles.
struct Spray {
    p: Vec<[f32; 4]>,
}

impl Spray {
    fn put(&mut self, x: i32, y: i32, c: [f32; 3], cover: f32) {
        let n = PICTURE as i32;
        if cover <= 0.0 || x < 0 || y < 0 || x >= n || y >= n {
            return;
        }
        let q = &mut self.p[(y * n + x) as usize];
        let a = cover.min(1.0);
        let keep = if q[3] == 0.0 { 0.0 } else { 1.0 - a };
        for k in 0..3 {
            q[k] = q[k] * keep + c[k] * (1.0 - keep);
        }
        q[3] = q[3].max(a);
    }

    /// A tapering line, in pixels.
    fn line(&mut self, a: Vec2, b: Vec2, wide: [f32; 2], c: [f32; 3]) {
        let edge = wide[0].max(wide[1]) + 1.0;
        let (lo, hi) = (a.min(b) - edge, a.max(b) + edge);
        for y in lo.y as i32..=hi.y as i32 {
            for x in lo.x as i32..=hi.x as i32 {
                let p = Vec2::new(x as f32, y as f32);
                let t = ((p - a).dot(b - a) / (b - a).length_squared().max(0.01)).clamp(0.0, 1.0);
                let w = wide[0] + (wide[1] - wide[0]) * t;
                let away = p.distance(a + (b - a) * t);
                self.put(x, y, c, w - away + 0.5);
            }
        }
    }

    fn leaf(&mut self, base: Vec2, dir: Vec2, long: f32, maple: bool, shade: f32, hue: f32) {
        let side = dir.perp();
        let middle = base + dir * long * 0.5;
        let edge = long * 0.75;
        for y in (middle.y - edge) as i32..=(middle.y + edge) as i32 {
            for x in (middle.x - edge) as i32..=(middle.x + edge) as i32 {
                let d = Vec2::new(x as f32, y as f32) - base;
                let (t, s) = (d.dot(dir) / long, d.dot(side) / long);
                let (inside, vein) = if maple {
                    // Five points around a centre near the stem.
                    let c = Vec2::new(t - 0.36, s);
                    let a = c.y.atan2(c.x);
                    let lobe = (a * 2.5).cos().abs().powf(1.4);
                    let notch = 0.05 * (a * 17.0).cos();
                    let r = (0.20 + 0.36 * lobe + notch * lobe) * (1.0 - 0.28 * (a.abs() / 3.14));
                    (r - c.length(), (a * 2.5).sin().abs() * c.length())
                } else {
                    let w = 0.27 * (std::f32::consts::PI * t.clamp(0.0, 1.0).powf(0.8)).sin();
                    (w - s.abs(), s.abs().min(((t * 9.0 - s.abs() * 9.0).fract() - 0.5).abs() * 0.12))
                };
                let cover = inside * long + 0.5;
                if cover > 0.0 {
                    let light = shade * (0.82 + 0.25 * t) * if vein < 0.012 { 1.22 } else { 1.0 } * if s > 0.0 { 1.0 } else { 0.86 };
                    self.put(x, y, [light.min(1.0), hue, 0.5 + 0.5 * shade], cover);
                }
            }
        }
    }

    fn twigs(&mut self, dice: &mut Dice, at: Vec2, dir: Vec2, long: f32, wide: f32, depth: u32) {
        let end = at + dir * long;
        self.line(at, end, [wide, wide * 0.6], [0.55, 0.5, 0.6]);
        if depth == 0 {
            return;
        }
        for i in 0..4 {
            let from = at + (end - at) * (0.35 + 0.65 * i as f32 / 3.0);
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let turn = side * dice.between(0.25, 0.8);
            let d = Vec2::from_angle(turn).rotate(dir);
            let shorter = long * dice.between(0.45, 0.7);
            self.twigs(dice, from, d, shorter, wide * 0.55, depth - 1);
        }
    }
}

pub fn spray(kind: Foliage) -> Vec<u8> {
    let n = PICTURE as f32;
    let mut s = Spray { p: vec![[0.5, 0.5, 0.0, 0.0]; PICTURE * PICTURE] };
    let mut dice = Dice::new(kind as u32 * 31 + 9);
    let stem = Vec2::new(n / 2.0, n - 4.0);
    match kind {
        Foliage::Oval | Foliage::Maple => {
            let maple = kind == Foliage::Maple;
            let mut ends = Vec::new();
            for i in 0..9 {
                let a = (i as f32 - 4.0) * 0.27 + dice.between(-0.1, 0.1);
                let end = stem + Vec2::new(a.sin(), -a.cos()) * n * dice.between(0.55, 0.8) * (1.0 - 0.25 * a.abs());
                s.line(stem, end, [3.5, 1.0], [0.25, 0.2, 0.0]);
                ends.push(end);
            }
            // The leaves at the back first, and darker.
            let count = 120;
            for i in 0..count {
                let front = i as f32 / count as f32;
                let end = ends[i % ends.len()];
                let at = stem + (end - stem) * dice.between(0.3, 1.0) + Vec2::new(dice.between(-26.0, 26.0), dice.between(-20.0, 20.0));
                let out = (at - stem).normalize_or(Vec2::NEG_Y);
                let dir = Vec2::from_angle(dice.between(-1.2, 1.2)).rotate(out);
                let long = if maple { dice.between(52.0, 84.0) } else { dice.between(46.0, 76.0) };
                s.leaf(at, dir, long, maple, (0.38 + 0.42 * front) * dice.between(0.8, 1.2), dice.roll());
            }
        }
        Foliage::Needles => {
            // A flat bough: side twigs that get shorter toward the tip, all covered in needles.
            let height = n - 16.0;
            let needles = |s: &mut Spray, dice: &mut Dice, a: Vec2, b: Vec2, long: f32| {
                let dir = (b - a).normalize_or(Vec2::NEG_Y);
                let steps = (a.distance(b) / 2.6) as i32;
                for i in 0..=steps {
                    let t = i as f32 / steps.max(1) as f32;
                    for side in [-1.0, 1.0] {
                        let d = Vec2::from_angle(side * dice.between(0.5, 0.95)).rotate(dir);
                        let from = a + (b - a) * t;
                        let c = [dice.between(0.35, 0.85), dice.roll(), dice.between(0.3, 1.0)];
                        s.line(from, from + d * long * (1.0 - 0.35 * t), [1.3, 0.6], c);
                    }
                }
                s.line(a, b, [2.2, 1.2], [0.35, 0.3, 0.8]);
            };
            for i in 0..26 {
                let t = i as f32 / 26.0;
                let from = stem - Vec2::Y * height * t;
                let side = if i % 2 == 0 { 1.0 } else { -1.0 };
                let long = n * 0.46 * (1.0 - t).powf(0.75) * dice.between(0.75, 1.0) * (0.55 + t * 1.5).min(1.0);
                let d = Vec2::from_angle(side * dice.between(0.75, 0.95)).rotate(Vec2::NEG_Y);
                let end = from + d * long;
                for k in [0.4, 0.65] {
                    let twig = Vec2::from_angle(side * -0.6).rotate(d) * long * 0.35;
                    let base = from + d * long * k;
                    needles(&mut s, &mut dice, base, base + twig, 15.0);
                }
                needles(&mut s, &mut dice, from, end, 17.0);
            }
            needles(&mut s, &mut dice, stem, stem - Vec2::Y * (height - 10.0), 17.0);
        }
        Foliage::Bare => s.twigs(&mut dice, stem, Vec2::NEG_Y, n * 0.42, 6.0, 4),
    }
    // Spread the colours a little beyond the edges, for the smaller sizes.
    let size = PICTURE;
    for _ in 0..4 {
        let old = s.p.clone();
        for y in 1..size - 1 {
            for x in 1..size - 1 {
                let i = y * size + x;
                if old[i][3] == 0.0 && old[i][2] == 0.0 {
                    if let Some(j) = [i - 1, i + 1, i - size, i + size].into_iter().find(|&j| old[j][3] > 0.0 || old[j][2] > 0.0) {
                        s.p[i] = [old[j][0], old[j][1], old[j][2].max(0.01), 0.0];
                    }
                }
            }
        }
    }
    s.p.iter().flatten().map(|v| (v * 255.0) as u8).collect()
}

/// What the picture says about a plant's shape. Everything is relative to the picture's size,
/// with the ground at 0.
pub(crate) struct Shape {
    axis: f32,
    base: f32,
    /// Top and bottom of the crown.
    pub top: f32,
    pub low: f32,
    pub trunk: f32,
    pub widest: f32,
    /// How far the crown reaches to the left and right at each height.
    reach: Vec<[f32; 2]>,
}

const ROWS: usize = 64;

impl Shape {
    pub fn new(rgba: &[u8], [_, left, base, right]: [f32; 4]) -> Shape {
        let n = PICTURE;
        // The catalog's top, for stopping bullets, is below the real one.
        let first = rgba.chunks(4).position(|c| c[3] > 128).unwrap_or(0);
        let top = (first / n) as f32 / n as f32;
        let axis = (left + right) / 2.0;
        // The catalog's trunk is a little wider than the one in the picture.
        let trunk = ((right - left) * 0.28).clamp(0.007, 0.019);
        let reach: Vec<[f32; 2]> = (0..ROWS)
            .map(|r| {
                let y = (r * 2 + 1) * n / (ROWS * 2);
                let mut sides = [Vec::new(), Vec::new()];
                for x in 0..n {
                    if rgba[(y * n + x) * 4 + 3] > 128 {
                        let d = (x as f32 + 0.5) / n as f32 - axis;
                        sides[(d > 0.0) as usize].push(d.abs());
                    }
                }
                sides.map(|mut s| {
                    s.sort_by(f32::total_cmp);
                    s.get(s.len() * 97 / 100).copied().unwrap_or(0.0)
                })
            })
            .collect();
        let wide = |r: usize| reach[r][0].max(reach[r][1]);
        let widest = (0..ROWS).map(wide).fold(0.02, f32::max);
        let low = (0..ROWS).rev().find(|&r| wide(r) > (widest * 0.3).max(trunk * 1.8)).unwrap_or(ROWS - 1);
        let low = base - ((low as f32 + 1.0) / ROWS as f32).min(base);
        Shape { axis, base, top: base - top, low, trunk, widest, reach }
    }

    /// How far the crown reaches at a height, in a direction.
    pub fn at(&self, z: f32, angle: f32) -> f32 {
        let r = (self.base - z) * ROWS as f32 - 0.5;
        let i = r.clamp(0.0, ROWS as f32 - 1.001);
        let f = i.fract();
        let side = angle.cos() * 0.5 + 0.5;
        let one = |i: usize| self.reach[i][0] * (1.0 - side) + self.reach[i][1] * side;
        one(i as usize) * (1.0 - f) + one(i as usize + 1) * f
    }

    fn picture(&self, p: Vec3) -> [f32; 2] {
        [self.axis + p.x, self.base - p.z]
    }
}

struct Builder {
    wood: Vec<Vertex>,
    leaves: Vec<[Vertex; 6]>,
    bark: [f32; 2],
    layer: f32,
}

impl Builder {
    fn limb(&mut self, a: Vec3, b: Vec3, wide: [f32; 2], sides: usize, light: f32) {
        let dir = (b - a).normalize_or(Vec3::Z);
        let x = dir.any_orthonormal_vector();
        let y = dir.cross(x);
        let corner = |p: Vec3, r: f32, k: usize| {
            let t = k as f32 / sides as f32 * TAU;
            let n = x * t.cos() + y * t.sin();
            let q = p + n * r;
            Vertex { pos: [q.x, q.y, q.z, light], normal: [n.x, n.y, n.z, TRUNK], uv: [self.bark[0], self.bark[1], 0.0, 0.0] }
        };
        for k in 0..sides {
            let q = [corner(a, wide[0], k), corner(a, wide[0], k + 1), corner(b, wide[1], k + 1), corner(b, wide[1], k)];
            self.wood.extend([q[0], q[1], q[2], q[0], q[2], q[3]]);
        }
    }

    /// A spray that starts at `stem` and points along `up`.
    fn card(&mut self, stem: Vec3, up: Vec3, side: Vec3, size: [f32; 2], normal: Vec3, light: f32, color: [f32; 2]) {
        let corner = |x: f32, y: f32| {
            let p = stem + side * x * size[0] / 2.0 + up * (y * 0.5 + 0.5) * size[1];
            Vertex { pos: [p.x, p.y, p.z, light], normal: [normal.x, normal.y, normal.z, LEAVES + self.layer], uv: [color[0], color[1], x, y] }
        };
        let q = [corner(-1.0, -1.0), corner(1.0, -1.0), corner(1.0, 1.0), corner(-1.0, 1.0)];
        self.leaves.push([q[0], q[1], q[2], q[0], q[2], q[3]]);
    }

    fn broadleaf(&mut self, s: &Shape, dice: &mut Dice) {
        let tall = s.top - s.low;
        let bush = s.low < 0.06;
        let mut z = 0.0;
        let mut at = Vec3::ZERO;
        let top = s.low + tall * 0.75;
        let steps = 7;
        for i in 0..steps {
            let t = i as f32 / steps as f32;
            let next = Vec3::new(dice.between(-0.006, 0.006), dice.between(-0.006, 0.006), top * (t + 1.0 / steps as f32));
            let flare = if i == 0 { 1.5 } else { 1.0 };
            let r = s.trunk * if bush { 0.4 } else { 1.0 };
            self.limb(at - Vec3::Z * 0.01, next, [r * (1.0 - 0.8 * t) * flare, r * (0.89 - 0.8 * t)], 9, if z < s.low { 0.9 } else { 0.5 });
            (at, z) = (next, next.z);
        }
        let boughs = if bush { 30 } else { 52 };
        let card = 0.112 * (0.45 + s.widest) * if bush { 0.75 } else { 1.0 };
        let mut made = 0;
        let mut angle = dice.roll() * TAU;
        while made < boughs {
            angle += 2.399963 + dice.between(-0.3, 0.3);
            let z = s.low + tall * dice.between(0.04, 0.98);
            let full = s.at(z, angle);
            // Wide parts of the crown get more boughs.
            if dice.roll() * s.widest > full + 0.01 {
                continue;
            }
            made += 1;
            let blob = (s.widest * dice.between(0.2, 0.34)).min(full * 0.75).max(card * 0.4);
            let r = (full - blob * 0.9).max(0.0) * if made % 5 == 0 { 0.3 } else { 1.0 };
            let node = Vec3::new(angle.cos() * r, angle.sin() * r, z);
            let fork = Vec3::Z * (z - r * dice.between(0.5, 0.9) - 0.03).clamp(s.low * 0.85, top);
            let bend = fork + (node - fork) * 0.55 - Vec3::Z * r * 0.08;
            self.limb(fork, bend, [s.trunk * 0.32, s.trunk * 0.2], 4, 0.5);
            self.limb(bend, node, [s.trunk * 0.2, s.trunk * 0.07], 4, 0.5);
            for _ in 0..20 {
                let mut d = dice.direction();
                d.z = d.z * 0.8 + 0.2;
                let d = d.normalize_or(Vec3::Z);
                let p = node + d * Vec3::new(1.0, 1.0, 0.72) * blob * dice.between(0.25, 0.8);
                // Leaves hang outward and a little down, with their faces to the light.
                let up = (d + dice.direction() * 0.6 + Vec3::new(0.0, 0.0, -0.25)).normalize_or(Vec3::X);
                let face = (d + Vec3::Z * 0.7 + dice.direction() * 0.7).normalize_or(Vec3::Z);
                let side = up.cross(face).normalize_or(Vec3::Y);
                let crown = Vec3::new(p.x, p.y, (p.z - s.low - tall * 0.45) * 0.7).normalize_or(Vec3::Z);
                let normal = (crown * 0.55 + d * 0.6 + Vec3::Z * 0.12).normalize_or(Vec3::Z);
                let out = (Vec2::new(p.x, p.y).length() / full.max(0.01)).min(1.0);
                let light = (0.34 + 0.66 * out.powf(1.5).max((p.z - s.low) / tall * 0.8)) * (0.72 + 0.28 * d.z);
                let size = card * dice.between(0.8, 1.2);
                let color = s.picture(p + Vec3::X * dice.between(-0.02, 0.02));
                self.card(p - up * size * 0.3, up, side, [size, size], normal, light.clamp(0.3, 1.0), color);
            }
        }
    }

    fn conifer(&mut self, s: &Shape, dice: &mut Dice) {
        let r = s.trunk * 0.9;
        let steps = 6;
        for i in 0..steps {
            let t = i as f32 / steps as f32;
            let z = |t: f32| Vec3::Z * (s.top * 0.97 * t - 0.01);
            self.limb(z(t), z(t + 1.0 / steps as f32), [r * (1.05 - t) * if i == 0 { 1.25 } else { 1.0 }, r * (0.88 - t).max(0.03)], 8, if i == 0 { 0.8 } else { 0.45 });
        }
        let tall = s.top - s.low;
        let boughs = (150.0 * (0.5 + tall)) as usize;
        let mut angle = 0.0;
        for i in 0..boughs {
            // Closer together toward the top, where they are short.
            let t = (i as f32 + dice.roll()) / boughs as f32;
            let z = s.low + tall * (1.0 - (1.0 - t).powf(1.25)) * 0.97;
            angle += 2.399963 + dice.between(-0.4, 0.4);
            // The tip droops, so the bough starts above the row it fills.
            let long = (s.at(z - 0.012, angle).max(s.at(z + 0.01, angle)) * dice.between(0.72, 1.06)).max(0.018);
            let out = Vec3::new(angle.cos(), angle.sin(), 0.0);
            let rise = -0.38 + 0.75 * t + dice.between(-0.08, 0.08);
            let dir = (out + Vec3::Z * rise).normalize_or(out);
            let across = Vec3::new(-angle.sin(), angle.cos(), 0.0);
            let start = Vec3::Z * (z - rise * long * 0.4);
            let color = s.picture(start + dir * long * 0.75);
            for (roll, scale) in [(dice.between(-0.25, 0.25), 1.0), (dice.between(0.5, 0.9), 0.85), (-dice.between(0.5, 0.9), 0.85)] {
                let flat = dir.cross(across).normalize_or(Vec3::Z);
                let side = across * f32::cos(roll) + flat * f32::sin(roll);
                let normal = (out * 0.6 + Vec3::Z * 0.75 + side * roll * -0.2).normalize_or(Vec3::Z);
                let wide = (long * 0.85).clamp(0.02, 0.17);
                self.card(start, dir, side, [wide * scale, long * scale], normal, dice.between(0.62, 0.92), color);
            }
        }
        for k in 0..3 {
            let a = k as f32 * TAU / 6.0;
            let side = Vec3::new(a.cos(), a.sin(), 0.0);
            self.card(Vec3::Z * (s.top - 0.05), Vec3::Z, side, [0.035, 0.055], Vec3::Z, 1.0, s.picture(Vec3::Z * (s.top - 0.03)));
        }
    }

    fn bare(&mut self, s: &Shape, dice: &mut Dice, from: Vec3, dir: Vec3, long: f32, wide: f32, depth: u32) {
        let middle = from + dir * long * 0.5 + dice.direction() * long * 0.06;
        let end = from + dir * long;
        let sides = if depth > 2 { 8 } else { 4 };
        self.limb(from, middle, [wide, wide * 0.82], sides, 0.85);
        self.limb(middle, end, [wide * 0.82, wide * 0.66], sides, 0.85);
        if depth == 0 {
            for _ in 0..2 {
                let up = (dir + dice.direction() * 0.45).normalize_or(Vec3::Z);
                let side = up.cross(dice.direction()).normalize_or(Vec3::X);
                let size = long * dice.between(1.2, 1.8);
                self.card(middle, up, side, [size, size], (up + Vec3::Z).normalize_or(Vec3::Z), 0.9, self.bark);
            }
            return;
        }
        let children = if depth > 2 { 4 } else { 3 };
        let turn = dice.roll() * TAU;
        for i in 0..children {
            let a = turn + (i as f32 + dice.between(-0.2, 0.2)) / children as f32 * TAU;
            let spread = Vec3::new(a.cos(), a.sin(), 0.0) * dice.between(0.5, 0.95);
            let d = (dir * 0.9 + spread + Vec3::Z * 0.28).normalize_or(Vec3::Z);
            let start = from + (end - from) * dice.between(0.72, 1.0);
            // Stay inside the outline of the picture.
            let mut l = long * dice.between(0.62, 0.86);
            for _ in 0..6 {
                let tip = start + d * l * 1.8;
                if tip.z < s.top && Vec2::new(tip.x, tip.y).length() < s.widest {
                    break;
                }
                l *= 0.8;
            }
            self.bare(s, dice, start, d, l, wide * 0.6, depth - 1);
        }
    }
}

/// Its trunk and branches come first, then its leaves in random order, so that the first part of
/// the leaves makes a thinner tree of the same shape. Also says how many corners are wood.
pub fn plant(rgba: &[u8], outline: [f32; 4], kind: Foliage, layer: usize, seed: u32) -> (Vec<Vertex>, u32) {
    let s = Shape::new(rgba, outline);
    let mut dice = Dice::new(seed);
    // Bark is seen best halfway up the trunk.
    let bark = [s.axis, s.base - (s.low * 0.5).max(0.01)];
    let mut b = Builder { wood: Vec::new(), leaves: Vec::new(), bark, layer: layer as f32 };
    match kind {
        Foliage::Needles => b.conifer(&s, &mut dice),
        Foliage::Bare => {
            let bush = s.top < 0.7;
            let (long, depth) = if bush { (s.top * 0.25, 3) } else { (s.top * 0.33, 4) };
            b.bare(&s, &mut dice, Vec3::Z * -0.01, Vec3::Z, long, s.trunk * if bush { 0.8 } else { 1.3 }, depth);
        }
        _ => b.broadleaf(&s, &mut dice),
    }
    for i in (1..b.leaves.len()).rev() {
        let j = (dice.roll() * (i + 1) as f32) as usize;
        b.leaves.swap(i, j);
    }
    let wood = b.wood.len() as u32;
    b.wood.extend(b.leaves.into_iter().flatten());
    (b.wood, wood)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plants_stay_within_their_picture() {
        // A round crown on a trunk.
        let n = PICTURE;
        let mut rgba = vec![0; n * n * 4];
        for y in 0..n {
            for x in 0..n {
                let (u, v) = (x as f32 / n as f32 - 0.5, y as f32 / n as f32);
                let crown = u.hypot(v - 0.4) < 0.3;
                if crown || (u.abs() < 0.02 && (0.4..0.99).contains(&v)) {
                    rgba[(y * n + x) * 4 + 3] = 255;
                }
            }
        }
        for kind in FOLIAGE {
            let (all, wood) = plant(&rgba, [0.1, 0.48, 0.99, 0.52], kind, 7, 3);
            assert!(wood > 0 && wood < all.len() as u32 && all.len() % 6 == 0, "{kind:?}");
            for v in &all {
                assert!(v.pos.iter().all(|c| c.is_finite()), "{kind:?}");
                assert!(v.pos[0].hypot(v.pos[1]) < 0.45 && v.pos[2] < 1.05 && v.pos[2] > -0.15, "{kind:?} {:?}", v.pos);
            }
        }
    }
}
