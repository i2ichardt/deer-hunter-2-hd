//! Narrow trails and forest roads of the new version's maps. A cell is 32 feet wide, far more than
//! a deer trail, so they are stored as winding lines.
//!
//! All of them are closed lines, if need be around the outside of the map. So one can tell which
//! side of them a place is on, and a coarse grid of distances with a sign gives a sharp trail.

use crate::map::{CELL_SIZE, SIZE};

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Trail {
    /// Half its width, in world units.
    pub half: f32,
    pub points: Vec<[f32; 2]>,
}

/// What is wider is no trail but the bed of a run.
pub const RUN: f32 = 34.0;
/// Farther than this from a trail doesn't matter.
pub const FAR: f32 = 128.0;
/// The widest half of a trail.
pub const WIDE: f32 = 64.0;

fn distance([x, y]: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let t = (((x - a[0]) * dx + (y - a[1]) * dy) / (dx * dx + dy * dy).max(1e-6)).clamp(0.0, 1.0);
    (x - a[0] - dx * t).hypot(y - a[1] - dy * t)
}

/// Trails by the cells they pass.
pub struct Paths {
    cells: Vec<Vec<([f32; 2], [f32; 2], f32)>>,
}

impl Paths {
    pub fn new(trails: &[Trail]) -> Paths {
        let mut cells = vec![Vec::new(); if trails.is_empty() { 0 } else { SIZE * SIZE }];
        for t in trails {
            for (i, &a) in t.points.iter().enumerate() {
                let b = t.points[(i + 1) % t.points.len()];
                let side = |k: usize| {
                    let cell = |v: f32| (v / CELL_SIZE).floor().clamp(-1.0, SIZE as f32) as i32;
                    cell(a[k].min(b[k]) - FAR).max(0)..=cell(a[k].max(b[k]) + FAR).min(SIZE as i32 - 1)
                };
                for y in side(1) {
                    for x in side(0) {
                        cells[y as usize * SIZE + x as usize].push((a, b, t.half));
                    }
                }
            }
        }
        Paths { cells }
    }

    /// How far a place is from the edge of the nearest trail, less than 0 on it.
    pub fn away(&self, at: [f32; 2]) -> f32 {
        let [x, y] = at.map(|v| (v / CELL_SIZE).clamp(0.0, SIZE as f32 - 1.0) as usize);
        self.cells.get(y * SIZE + x).into_iter().flatten().map(|&(a, b, half)| distance(at, a, b) - half).fold(FAR, f32::min)
    }

    /// For each of `n` by `n` places over the map, a byte each: the distance from the middle of the
    /// nearest trail, which is less than 0 on one side of it, half of that trail's width, and the
    /// same two for the bed of a run.
    pub fn field(&self, trails: &[Trail], n: usize) -> Vec<u8> {
        let step = SIZE as f32 * CELL_SIZE / n as f32;
        let mut out = Vec::with_capacity(n * n * 4);
        let mut cuts = [Vec::new(), Vec::new()];
        for j in 0..n {
            let y = j as f32 * step;
            cuts.iter_mut().for_each(Vec::clear);
            for t in trails {
                for (i, a) in t.points.iter().enumerate() {
                    let b = t.points[(i + 1) % t.points.len()];
                    if (a[1] <= y) != (b[1] <= y) {
                        cuts[(t.half > RUN) as usize].push(a[0] + (y - a[1]) / (b[1] - a[1]) * (b[0] - a[0]));
                    }
                }
            }
            cuts.iter_mut().for_each(|c| c.sort_unstable_by(f32::total_cmp));
            for i in 0..n {
                let x = i as f32 * step;
                let cell = (y / CELL_SIZE) as usize * SIZE + (x / CELL_SIZE) as usize;
                for (run, cuts) in cuts.iter().enumerate() {
                    let sign = if cuts.partition_point(|&c| c < x) % 2 == 0 { 1.0 } else { -1.0 };
                    let near = self.cells.get(cell).into_iter().flatten().filter(|c| (c.2 > RUN) as usize == run).map(|&(a, b, half)| (distance([x, y], a, b), half)).min_by(|a, b| a.0.total_cmp(&b.0));
                    let (d, half) = near.unwrap_or((FAR, 0.0));
                    out.push((127.5 + sign * d.min(FAR) / FAR * 127.0).round() as u8);
                    out.push((half / WIDE * 255.0).clamp(0.0, 255.0) as u8);
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_trail_has_two_sides() {
        let ring = Trail { half: 12.0, points: vec![[1000.0, 1000.0], [5000.0, 1000.0], [5000.0, 5000.0], [1000.0, 5000.0]] };
        let all = [ring];
        let p = Paths::new(&all);
        assert_eq!(p.away([3000.0, 1000.0]), -12.0);
        assert_eq!(p.away([3000.0, 1020.0]), 8.0);
        assert_eq!(p.away([3000.0, 3000.0]), FAR);
        let f = p.field(&all, 1024);
        let at = |x: usize, y: usize| f[(y * 1024 + x) * 4] as i32 - 127;
        assert!(at(40, 15) > 0 && at(40, 17) < 0 && at(40, 40) == -126 || at(40, 40) == -127, "{} {} {}", at(40, 15), at(40, 17), at(40, 40));
        assert!(Paths::new(&[]).away([1.0, 1.0]) == FAR);
    }
}
