//! The original's vectors: x, height, z. Directions are measured from +z towards +x.

use std::f64::consts::{FRAC_PI_2, PI};

pub type V = [f64; 3];

pub fn add(a: V, b: V) -> V {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn scale(a: V, s: f64) -> V {
    a.map(|v| v * s)
}
/// 0x470d70
pub fn length(a: V) -> f64 {
    (a[2] * a[2] + a[1] * a[1] + a[0] * a[0]).sqrt()
}
/// 0x4052d0. Nothing stays nothing.
pub fn unit(a: V) -> V {
    let l = length(a);
    if l == 0.0 { [0.0; 3] } else { scale(a, 1.0 / l) }
}
/// Distance over the ground, which is what the animals go by.
pub fn distance(a: V, b: V) -> f64 {
    let (x, z) = (a[0] - b[0], a[2] - b[2]);
    (z * z + x * x).sqrt()
}
/// Direction over the ground, from 0 up to a full turn, in radians (0x408c60).
pub fn heading(a: V) -> f64 {
    let h = a[0].atan2(a[2]);
    if h < 0.0 { h + std::f64::consts::TAU } else { h }
}
/// Turned over the ground (the last part of 0x470990).
pub fn turned(a: V, angle: f64) -> V {
    let (sin, cos) = angle.sin_cos();
    [a[0] * cos + a[2] * sin, a[1], a[2] * cos - a[0] * sin]
}

/// The direction an animal faces after one step of the game, on its way to a target (0x408970).
/// The turn is for each step, however long that took.
pub(crate) fn turned_to(facing: V, position: V, target: V, speed: f64) -> V {
    let most = (speed * 0.15).min(FRAC_PI_2);
    // Measured from straight away from the target, so nothing is left to turn at half a turn.
    let off = heading(turned(facing, -heading(sub(position, target))));
    if off > 0.0 { turned(facing, most * (1.0 - off / PI)) } else { facing }
}

/// A direction that was meant for somebody who looks along +z, for one who looks along
/// `facing` (0x470b60). It is tilted along its own heading, so what was to the side also ends
/// up higher when `facing` does.
pub(crate) fn seen_from(a: V, facing: V) -> V {
    let own = heading(a);
    let [x, y, z] = turned(a, -own);
    let (sin, cos) = facing[1].atan2(facing[0].hypot(facing[2])).sin_cos();
    turned([x, y * cos + z * sin, z * cos - y * sin], own + heading(facing))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turning_adds_to_the_heading() {
        let a = turned([0.0, 0.0, 2.0], 0.5);
        assert!((heading(a) - 0.5).abs() < 1e-12);
        assert!((heading(turned(a, -1.0)) - (std::f64::consts::TAU - 0.5)).abs() < 1e-12);
        assert_eq!(unit([0.0; 3]), [0.0; 3]);
    }
}
