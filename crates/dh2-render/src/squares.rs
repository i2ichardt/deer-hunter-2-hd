//! Which squares of the map to draw (0x438580).
//!
//! From above, the visible part is a kite: it starts a little behind the hunter, widens to
//! both sides and ends in a point far ahead. Two points walk down its two edges from the far
//! end, and the line between them picks up the squares it crosses.

/// Squares in a row of the map. The last row and column have no square of their own.
const SIDE: i32 = 256;
/// World units along one side of a square.
const SQUARE: f64 = 256.0;

type Point = [f32; 2];

/// The numbers (row * 256 + column) of the squares to draw, from far to near, each once.
/// `angle` is in radians, `fov` in degrees, `range` in half squares.
pub fn visible_squares(position: Point, angle: f32, fov: f32, range: i32) -> Vec<u16> {
    let [x, y] = position.map(|p| p.clamp(8.0, 65271.0) as f64);
    let angle = angle as f64;
    // A bit wider than the picture. The original's pi is this short.
    #[allow(clippy::approx_constant)]
    let wide = (fov as f64 + 28.0) * 0.5 * 3.14159;
    let (inner, outer) = (wide * 0.002777777777777778, wide * 0.005555555555555556);
    let range = range as f64 * 128.0;
    let ahead = |a: f64| [(a.sin() * range + x) as f32, (a.cos() * range + y) as f32];

    let far = ahead(angle);
    let near = [(x - angle.sin() * 512.0) as f32, (y - angle.cos() * 512.0) as f32];
    let left = [ahead(angle - inner), ahead(angle - outer), near];
    let right = [ahead(angle + inner), ahead(angle + outer), near];

    let mut squares = Squares { seen: vec![false; (SIDE * SIDE) as usize], list: Vec::new() };
    let (mut l, mut r) = (far, far);
    let mut from = [far, far];
    for (&to_l, &to_r) in left.iter().zip(&right) {
        let (dl, dr) = (between(from[0], to_l), between(from[1], to_r));
        from = [to_l, to_r];
        let longer = length(dl).max(length(dr)) as f32 as f64;
        let steps = (longer * 0.0078125 + 2.0) as i32;
        let step = |d: Point| d.map(|d| (d as f64 / steps as f64) as f32);
        let (dl, dr) = (step(dl), step(dr));
        for _ in 0..steps {
            squares.cross(l, r);
            l = add(l, dl);
            r = add(r, dr);
        }
    }
    squares.list
}

struct Squares {
    seen: Vec<bool>,
    list: Vec<u16>,
}

impl Squares {
    /// Takes the squares on the line from `a` to `b`.
    fn cross(&mut self, a: Point, b: Point) {
        let d = between(a, b);
        let count = (d[0].abs().max(d[1].abs()) as f64 * 0.010416666977107525) as f32 as f64;
        let step = d.map(|d| (d as f64 / count) as f32 as f64);
        let [mut x, mut y] = a.map(f64::from);
        for _ in 0..=count.ceil() as i32 {
            let (column, row) = ((x / SQUARE) as i32, (y / SQUARE) as i32);
            if (0..SIDE - 1).contains(&column) && (0..SIDE - 1).contains(&row) {
                let n = row * SIDE + column;
                if !core::mem::replace(&mut self.seen[n as usize], true) {
                    self.list.push(n as u16);
                }
            }
            x += step[0];
            y += step[1];
        }
    }
}

fn between(a: Point, b: Point) -> Point {
    [b[0] - a[0], b[1] - a[1]]
}
fn add(a: Point, d: Point) -> Point {
    [a[0] + d[0], a[1] + d[1]]
}
fn length([x, y]: Point) -> f64 {
    (x as f64).hypot(y as f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square(x: f32, y: f32) -> u16 {
        (y as u16 >> 8) << 8 | x as u16 >> 8
    }

    #[test]
    fn looks_ahead_and_not_behind() {
        let squares = visible_squares([32000.0, 32000.0], 0.0, 50.0, 40);
        assert!(squares.contains(&square(32000.0, 32000.0)));
        assert!(squares.contains(&square(32000.0, 36000.0)));
        assert!(!squares.contains(&square(32000.0, 30000.0)));
        assert!(!squares.contains(&square(36000.0, 32000.0)));
    }

    #[test]
    fn lists_each_square_once_and_only_real_ones() {
        for corner in [[0.0, 0.0], [65535.0, 65535.0], [0.0, 65535.0]] {
            for turn in 0..8 {
                let squares = visible_squares(corner, turn as f32 * 0.7, 50.0, 60);
                let mut once = squares.clone();
                once.sort();
                once.dedup();
                assert_eq!(once.len(), squares.len());
                assert!(squares.iter().all(|s| s & 255 != 255 && s >> 8 != 255));
            }
        }
    }
}
