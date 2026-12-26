//! What a straight line through the world runs into (TraceShot, 0x43c0b0).
//!
//! In here everything is in map units, eight to an animal's unit: a map is 65536 wide.

use crate::vector::{V, add, scale, turned, unit};
use dh2_formats::forest::Plant;
use dh2_formats::map::{CELL_SIZE, Map, SIZE};

/// The heights of the ground.
#[derive(Debug, Clone, PartialEq)]
pub struct Ground {
    heights: Vec<f32>,
    /// How high still water stands, in swamps.
    water: Option<f32>,
}

/// Units of an animal's position, of two feet each, that it wades at the most: a little over the knees of a deer.
pub const WADES: f64 = 1.1;
/// The same for a fox.
pub const PADDLES: f64 = 0.35;

impl Ground {
    /// Of a map from [`Map::as_played`].
    pub fn new(map: &Map) -> Ground {
        assert_eq!(map.heights.len(), SIZE * SIZE);
        Ground { heights: map.heights.clone(), water: map.water }
    }

    /// How deep the water is at an animal's place, in its own units, as the new version draws the ground.
    /// 0 where it is dry, and everywhere without any.
    pub fn depth(&self, p: V) -> f64 {
        let Some(level) = self.water else { return 0.0 };
        let (x, y) = ((p[0] * 8.0).clamp(0.0, 65535.0) as f32, (p[2] * 8.0).clamp(0.0, 65535.0) as f32);
        ((level - dh2_formats::map::ground(&self.heights, [x, y])) as f64 / 8.0).max(0.0)
    }

    /// Where an animal goes that heads for `target` but doesn't go into water deeper than `most`: there, or
    /// to a place nearby from which the way goes on.
    pub fn around_water(&self, from: V, facing: V, target: V, most: f64) -> V {
        if self.water.is_none() {
            return target;
        }
        let here = self.depth(from);
        // Where it is too deep already, it must get shallower.
        let good = |way: V| {
            let mut last = here;
            [2.0, 5.0, 9.0, 14.0, 20.0].iter().all(|&far| {
                let deep = self.depth(add(from, scale(way, far)));
                let fine = deep <= most || deep < last;
                last = deep;
                fine
            })
        };
        let flat = |v: V| unit([v[0], 0.0, v[2]]);
        let to = [target[0] - from[0], 0.0, target[2] - from[2]];
        let ahead = if to[0].hypot(to[2]) > 0.01 { flat(to) } else { flat(facing) };
        if good(ahead) {
            return target;
        }
        // The smallest turn from where it looks now, so that it follows the shore instead of going to and fro.
        let now = flat(facing);
        for i in 0..17 {
            for side in [1.0, -1.0] {
                let way = turned(now, side * i as f64 * std::f64::consts::PI / 16.0);
                if good(way) {
                    return add(from, scale(way, 24.0));
                }
            }
        }
        // On a small island it turns to where the water is least deep.
        let least = (0..16).map(|i| add(from, scale(turned(now, i as f64 * std::f64::consts::PI / 8.0), 12.0))).min_by(|a, b| self.depth(*a).total_cmp(&self.depth(*b)));
        least.unwrap_or(target)
    }

    /// The nearest place to this one that isn't deeper than `most`.
    pub fn ashore(&self, p: V, most: f64) -> V {
        if self.depth(p) <= most {
            return p;
        }
        let at = |i: usize| add(p, turned([0.0, 0.0, (i as f64).sqrt() * 8.0], i as f64 * 2.399963));
        (0..6000).map(at).find(|&q| self.depth(q) <= most && (480.0..7712.0).contains(&q[0]) && (480.0..7712.0).contains(&q[2])).unwrap_or(p)
    }

    /// 0x43a0b0. Each cell is two triangles, split from its lower right to its upper left.
    pub fn height(&self, x: f64, z: f64) -> f64 {
        let place = |v: f64| {
            let v = if v < 0.0 {
                v + 65536.0
            } else if v >= 65536.0 {
                v - 65536.0
            } else {
                v
            };
            let v = v.min(65278.0) / CELL_SIZE as f64;
            (v as usize, v.fract())
        };
        let ((cx, fx), (cz, fz)) = (place(x), place(z));
        let at = |x, z| self.heights[(cz + z) * SIZE + cx + x] as f64;
        if fx + fz < 1.0 {
            at(0, 0) + (at(1, 0) - at(0, 0)) * fx + (at(0, 1) - at(0, 0)) * fz
        } else {
            at(1, 1) + (at(0, 1) - at(1, 1)) * (1.0 - fx) + (at(1, 0) - at(1, 1)) * (1.0 - fz)
        }
    }

    /// Where a line first goes under the ground, as a fraction of its length. This isn't the
    /// original's way, which is outside TraceShot and hasn't been read, but exact for its
    /// triangles: over each the height changes evenly.
    pub fn hit(&self, line: &Line) -> Option<f64> {
        let way: [f64; 2] = [line.to[0] - line.from[0], line.to[2] - line.from[2]];
        let mut cuts = vec![0.0, 1.0];
        // Cell borders in both directions, and the diagonals.
        for (start, step) in [
            (line.from[0], way[0]),
            (line.from[2], way[1]),
            (line.from[0] + line.from[2], way[0] + way[1]),
        ] {
            let size = CELL_SIZE as f64;
            let (a, b) = (start.min(start + step), start.max(start + step));
            let mut border = (a / size).ceil() * size;
            while border < b {
                cuts.push((border - start) / step);
                border += size;
            }
        }
        cuts.sort_by(f64::total_cmp);
        let above = |t: f64| {
            let p = line.at(t);
            p[1] - self.height(p[0], p[2])
        };
        let mut last = (0.0, above(0.0));
        if last.1 < 0.0 {
            return Some(0.0);
        }
        for t in cuts {
            let now = above(t);
            if now < 0.0 {
                return Some(last.0 + (t - last.0) * last.1 / (last.1 - now));
            }
            last = (t, now);
        }
        None
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Line {
    pub from: V,
    pub to: V,
}

impl Line {
    pub fn at(&self, t: f64) -> V {
        std::array::from_fn(|i| self.from[i] + (self.to[i] - self.from[i]) * t)
    }

    /// Where it first enters or leaves an upright cylinder (0x43e760).
    fn cylinder(&self, x: f64, z: f64, radius: f64) -> Option<f64> {
        let (x0, z0) = (self.from[0] - x, self.from[2] - z);
        let (dx, dz) = (self.to[0] - self.from[0], self.to[2] - self.from[2]);
        let a = dz * dz + dx * dx;
        let b = 2.0 * (z0 * dz + x0 * dx);
        let inner = b * b - 4.0 * a * (z0 * z0 + x0 * x0 - radius * radius);
        if inner < 0.0 {
            return None;
        }
        let near = (-b - inner.sqrt()) / (2.0 * a);
        let far = (-b + inner.sqrt()) / (2.0 * a);
        [near, far].into_iter().find(|&t| t > 0.0 && t <= 1.0)
    }

    /// Where it crosses an upright wall between two points, and how far along that is, from 0
    /// to 1 (0x43e8e0).
    fn wall(&self, a: [f64; 2], b: [f64; 2]) -> Option<(f64, f64)> {
        let along = [b[0] - a[0], b[1] - a[1]];
        let width = along[0].hypot(along[1]);
        // Distance from the wall, and place along it, of both ends.
        let place = |p: V| {
            let (x, z) = (p[0] - a[0], p[2] - a[1]);
            ((z * along[0] - x * along[1]) / width, (x * along[0] + z * along[1]) / width)
        };
        let ((d0, s0), (d1, s1)) = (place(self.from), place(self.to));
        if d0 * d1 > 1e-7 || d0 == d1 {
            return None;
        }
        let t = d0 / (d0 - d1);
        let s = s0 + (s1 - s0) * t;
        (0.0..=width).contains(&s).then_some((t, s / width))
    }
}

/// The part of a plant that stops shots.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Trunk {
    pub x: f64,
    pub z: f64,
    pub base: f64,
    pub height: f64,
    pub radius: f64,
}

impl Trunk {
    /// `outline` as in the catalog's texture: top, left, base, right.
    pub fn new(plant: &Plant, outline: [f32; 4], picture: (u32, u32), ground: &Ground) -> Trunk {
        let [x, z] = plant.position().map(f64::from);
        let [top, left, _, right] = outline.map(f64::from);
        Trunk {
            x,
            z,
            base: ground.height(x, z),
            height: plant.width_and_height(picture)[1] as f64 * (1.0 - top),
            radius: (right - left) * 0.5 * plant.size as f64,
        }
    }

    pub fn hit(&self, line: &Line) -> Option<f64> {
        let t = line.cylinder(self.x, self.z, self.radius)?;
        within(line, t, self.base, self.base + self.height).then_some(t)
    }
}

/// The original can allow some more at the bottom and the top, but for a shot it allows nothing.
fn within(line: &Line, t: f64, bottom: f64, top: f64) -> bool {
    let y = line.at(t)[1];
    bottom < y && y < top
}

/// Trunks by the cell they stand in.
pub struct Forest {
    cells: Vec<Vec<Trunk>>,
}

impl Forest {
    pub fn new(trunks: impl IntoIterator<Item = Trunk>) -> Forest {
        let mut cells = vec![Vec::new(); SIZE * SIZE];
        for t in trunks {
            let cell = |v: f64| (v / CELL_SIZE as f64).clamp(0.0, SIZE as f64 - 1.0) as usize;
            cells[cell(t.z) * SIZE + cell(t.x)].push(t);
        }
        Forest { cells }
    }

    /// The first trunk on a line. Looks a cell further on all sides, as the original does.
    pub fn hit(&self, line: &Line) -> Option<(f64, Trunk)> {
        let cells = |i: usize| {
            let (a, b) = (line.from[i].min(line.to[i]), line.from[i].max(line.to[i]));
            let cell = |v: f64| (v / CELL_SIZE as f64).floor().clamp(-1.0, SIZE as f64) as i32;
            (cell(a) - 1).max(0) as usize..(cell(b) + 2).clamp(0, SIZE as i32) as usize
        };
        cells(2)
            .flat_map(|z| cells(0).map(move |x| z * SIZE + x))
            .flat_map(|c| &self.cells[c])
            .filter_map(|t| Some((t.hit(line)?, *t)))
            .min_by(|a, b| a.0.total_cmp(&b.0))
    }
}

/// An animal is a flat picture that is turned to the player.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Picture<'a> {
    pub width: u32,
    pub height: u32,
    /// How far up from its lower edge the feet are, from 0 to 1.
    pub feet: f64,
    /// The heart and lungs: top, left, bottom, right, from 0 to 1.
    pub vital: [f64; 4],
    /// Which parts are the animal, row by row from the top, for a picture shrunk to `rows` rows.
    pub mask: &'a [bool],
    pub rows: u32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AnimalHit {
    pub at: f64,
    pub vital: bool,
}

impl Picture<'_> {
    /// `feet` is where the animal stands, `scale` the deer's own times its picture's, and
    /// `view` the direction the player looks, as a heading.
    pub fn hit(&self, line: &Line, feet: V, scale: f64, view: f64, mirrored: bool) -> Option<AnimalHit> {
        let size = scale * 8.0;
        let half = self.width as f64 * size / 256.0;
        let height = self.height as f64 * size / 128.0;
        let bottom = feet[1] - height * self.feet;
        let side = if mirrored { -half } else { half };
        let (sin, cos) = view.sin_cos();
        let (x, z) = (cos * side, -sin * side);
        let (t, u) = line.wall([feet[0] - x, feet[2] - z], [feet[0] + x, feet[2] + z])?;
        if !within(line, t, bottom, bottom + height) {
            return None;
        }
        let v = 1.0 - (line.at(t)[1] - bottom) / height;
        let edge = |v: f64| if v >= 1.0 { 0.98 } else { v.max(0.0) };
        let (u, v) = (edge(u), edge(v));
        let (rows, columns) = (self.rows as usize, self.mask.len() / self.rows as usize);
        // The original counts rows from the bottom.
        let row = (((1.0 - v) * rows as f64) as usize).min(rows - 1);
        let pixel = (rows - 1 - row) * columns + (u * columns as f64) as usize;
        let [top, left, low, right] = self.vital;
        let vital = left <= u && u <= right && top <= v && v <= low;
        // Within the vital rectangle even a gap in the picture counts.
        (vital || self.mask[pixel]).then_some(AnimalHit { at: t, vital })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ground(h: impl Fn(usize, usize) -> f32) -> Ground {
        Ground { heights: (0..SIZE * SIZE).map(|i| h(i % SIZE, i / SIZE)).collect(), water: None }
    }

    #[test]
    fn deer_go_around_deep_water() {
        // A lake with a shore that gets deeper toward its middle.
        let mut g = ground(|x, y| 400.0 - 40.0 * (12.0 - ((x as f32 - 128.0).hypot(y as f32 - 128.0))).max(0.0).min(6.0));
        g.water = Some(360.0);
        let (mut p, mut facing, goal) = ([3500.0, 0.0, 4096.0], [1.0, 0.0, 0.0], [4700.0, 0.0, 4100.0]);
        assert!(g.depth([4096.0, 0.0, 4096.0]) > 20.0 && g.depth(p) == 0.0);
        let mut target = goal;
        let mut there = false;
        for _ in 0..4000 {
            target = g.around_water(p, facing, target, WADES);
            facing = crate::vector::turned_to(facing, p, target, 1.0);
            p = add(p, scale(unit(facing), 1.0));
            assert!(g.depth(p) < WADES + 1.0, "{p:?} {}", g.depth(p));
            if crate::vector::distance(p, target) < 5.0 {
                target = goal;
            }
            there |= crate::vector::distance(p, goal) < 30.0;
        }
        assert!(there, "{p:?}");
        assert!(g.depth(g.ashore([4096.0, 0.0, 4096.0], WADES)) <= WADES);
    }

    #[test]
    fn ground_height_is_even_over_each_triangle() {
        let g = ground(|x, z| if (x, z) == (11, 10) { 100.0 } else { 0.0 });
        let at = |x: f64, z: f64| g.height((10.0 + x) * 256.0, (10.0 + z) * 256.0);
        assert_eq!((at(1.0, 0.0), at(0.0, 0.0), at(0.0, 1.0), at(1.0, 1.0)), (100.0, 0.0, 0.0, 0.0));
        assert_eq!((at(0.5, 0.25), at(0.5, 0.5), at(0.75, 0.75)), (50.0, 50.0, 25.0));
    }

    #[test]
    fn a_line_meets_the_ground_where_their_heights_agree() {
        let g = ground(|x, z| (x * 7 % 5 * 20 + z * 3 % 4 * 30) as f32);
        let line = Line { from: [3000.0, 300.0, 4000.0], to: [4500.0, -10.0, 5200.0] };
        let p = line.at(g.hit(&line).unwrap());
        assert!((p[1] - g.height(p[0], p[2])).abs() < 1e-6);
        assert_eq!(g.hit(&Line { from: [3000.0, 500.0, 4000.0], to: [9000.0, 500.0, 4000.0] }), None);
    }

    #[test]
    fn trunks_stop_a_line_at_their_near_side() {
        let trunk = Trunk { x: 5000.0, z: 5000.0, base: 0.0, height: 100.0, radius: 10.0 };
        let behind = Trunk { x: 5200.0, ..trunk };
        let forest = Forest::new([behind, trunk]);
        let line = |y, z| Line { from: [4000.0, y, z], to: [6000.0, y, z] };
        let (t, hit) = forest.hit(&line(50.0, 5000.0)).unwrap();
        assert!((t - 0.495).abs() < 1e-9 && hit == trunk);
        assert!(forest.hit(&line(50.0, 5010.5)).is_none());
        assert!(forest.hit(&line(100.5, 5000.0)).is_none());
    }

    #[test]
    fn an_animal_is_hit_on_its_pixels() {
        // 4 x 2, the animal is the right half.
        let mask = [false, false, true, true].repeat(2);
        let p = Picture { width: 4, height: 2, feet: 0.0, vital: [0.0, 0.5, 0.5, 0.75], mask: &mask, rows: 2 };
        // Looking along +z, 32 times as big: 128 units wide and 64 high.
        let shot = |x, y, mirrored| {
            let line = Line { from: [x, y, 0.0], to: [x, y, 200.0] };
            p.hit(&line, [1000.0, 0.0, 100.0], 512.0, 0.0, mirrored)
        };
        assert_eq!(shot(1010.0, 50.0, false), Some(AnimalHit { at: 0.5, vital: true }));
        assert_eq!(shot(1010.0, 20.0, false), Some(AnimalHit { at: 0.5, vital: false }));
        assert_eq!(shot(990.0, 20.0, false), None);
        assert!(shot(990.0, 20.0, true).is_some());
        assert_eq!(shot(1010.0, 300.0, false), None);
    }
}
