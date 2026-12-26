//! Filling spans with a texture in perspective.
//!
//! The exact texture position is worked out every eighth pixel; between those it moves in
//! even steps.

use core::sync::atomic::{AtomicBool, Ordering::Relaxed};
use crate::camera::{Camera, V3};
use crate::spans::{NIL, Span, Spans};
use crate::{Edges, Poly, Target};

/// To the nearest whole number, as the processor's FIST does it.
pub fn nearest(x: f64) -> i32 {
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    {
        #[cfg(target_arch = "x86")]
        use core::arch::x86::{_mm_cvtsd_si32, _mm_set_sd};
        #[cfg(target_arch = "x86_64")]
        use core::arch::x86_64::{_mm_cvtsd_si32, _mm_set_sd};
        // SAFETY: SSE2 is part of both targets.
        unsafe { _mm_cvtsd_si32(_mm_set_sd(x)) }
    }
    #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
    {
        let r = x.round_ties_even();
        if (-2147483648.0..2147483648.0).contains(&r) { r as i32 } else { i32::MIN }
    }
}
pub fn trunc(x: f64) -> i32 {
    x as i64 as i32
}
pub fn floor(x: f64) -> i32 {
    let t = x as i64;
    (t - (t as f64 > x) as i64) as i32
}
/// Gives dots read outside a texture a wrong colour, so that a comparison can find them.
pub static MARK_STRAYS: AtomicBool = AtomicBool::new(false);

/// To f32, towards zero.
pub fn cut_to_f32(x: f64) -> f32 {
    let r = x as f32;
    if (r as f64).abs() > x.abs() { f32::from_bits(r.to_bits() - 1) } else { r }
}
/// Add, then add the carry too: how the original steps a number whose halves are swapped.
pub fn add_carry(a: u32, b: u32) -> u32 {
    let (sum, carry) = a.overflowing_add(b);
    sum.wrapping_add(carry as u32)
}

/// How a triangle's texture runs over the screen: u/w, v/w and 1/w are straight lines there.
pub struct Gradients<'a> {
    pixels: &'a [u8],
    width: u32,
    height: u32,
    center: [f64; 2],
    u: [f64; 3],
    v: [f64; 3],
    w: [f64; 3],
}

/// Reads the texture along a span.
trait Walk {
    fn start(u: i32, v: i32, g: &Gradients) -> Self;
    fn run(&mut self, g: &Gradients, du: i32, dv: i32, count: usize, out: &mut Vec<u8>);
}

struct Clamped {
    at: i32,
    u: u32,
    v: u32,
    row: i32,
}

impl Walk for Clamped {
    fn start(u: i32, v: i32, g: &Gradients) -> Self {
        let (u, v) = (u.max(0) as u32, v.max(0) as u32);
        Clamped { at: (g.width.wrapping_mul(v >> 16) + (u >> 16)) as i32, u: u << 16, v: v << 16, row: 1 << g.height.trailing_zeros().min(8) }
    }
    fn run(&mut self, g: &Gradients, du: i32, dv: i32, count: usize, out: &mut Vec<u8>) {
        let step = (dv >> 16).wrapping_mul(self.row).wrapping_add(du >> 16);
        let (du, dv) = ((du as u32) << 16, (dv as u32) << 16);
        for _ in 0..count {
            out.push(g.texel(self.at));
            let (u, next_column) = self.u.overflowing_add(du);
            let (v, next_row) = self.v.overflowing_add(dv);
            (self.u, self.v) = (u, v);
            self.at = self.at.wrapping_add(step).wrapping_add(next_column as i32).wrapping_add(if next_row { self.row } else { 0 });
        }
    }
}

struct Wrapped {
    u: u32,
    v: u32,
    u_mask: u32,
    v_mask: u32,
    shift: u32,
}

impl Walk for Wrapped {
    fn start(u: i32, v: i32, g: &Gradients) -> Self {
        let bits = g.width.trailing_zeros();
        let shift = bits.wrapping_sub(2) & 31;
        let u_mask = (g.width << 14).wrapping_sub(1);
        Wrapped { u: (u >> 2) as u32 & u_mask, v: (v as u32) << shift, u_mask, v_mask: (g.height - 1) << ((bits + 14) & 31), shift }
    }
    fn run(&mut self, g: &Gradients, du: i32, dv: i32, count: usize, out: &mut Vec<u8>) {
        let (du, dv) = ((du >> 2) as u32, (dv as u32) << self.shift);
        for _ in 0..count {
            out.push(g.pixels.get((((self.v & self.v_mask) + self.u) >> 14) as usize).copied().unwrap_or(0));
            self.u = self.u.wrapping_add(du) & self.u_mask;
            self.v = self.v.wrapping_add(dv);
        }
    }
}

impl<'a> Gradients<'a> {
    pub(crate) fn new(cam: &Camera, poly: &Poly<'a>, levels: bool) -> Self {
        let t = poly.texture;
        let mut level = 0;
        if levels && cam.scale[0] < poly.nearest {
            level = floor((poly.nearest as f64 / cam.scale[0] as f64).log2()).clamp(0, t.levels as i32 - 1) as u32;
        }
        let (mut skip, mut w, mut h) = (0, t.width, t.height);
        for _ in 0..level {
            skip += (w * h) as usize;
            (w, h) = ((w >> 1).max(1), (h >> 1).max(1));
        }
        // The picture's rows and columns, scaled to the screen.
        let scaled = |v: V3| {
            let [x, y, z] = v;
            [x as f64 * cam.scale[0] as f64, y as f64 * cam.scale[1] as f64, z as f64]
        };
        let (p, m, n) = (scaled(cam.place(poly.origin)), scaled(cam.turn(poly.along_u)), scaled(cam.turn(poly.along_v)));
        // Each is the constant part, then the change to the right and up.
        let cross = |a: [f64; 3], b: [f64; 3], k: f64| {
            [a[1] * b[0] - a[0] * b[1], a[2] * b[1] - a[1] * b[2], a[0] * b[2] - a[2] * b[0]].map(|x| (x * k) as f32 as f64)
        };
        Gradients {
            pixels: t.pixels.get(skip..).unwrap_or(&[]),
            width: w,
            height: h,
            center: cam.center.map(f64::from),
            u: cross(n, p, 65536.0),
            v: cross(p, m, 65536.0),
            w: cross(m, n, (1u32 << level) as f64),
        }
    }

    /// Rounding can lead a little past the first or last row. The original reads whatever is in
    /// memory there: mostly a stray dot, sometimes a crash (at 0x4659c7). Here the row next to
    /// it is used, the only place where the pictures differ on purpose.
    fn texel(&self, at: i32) -> u8 {
        let near = || {
            let rows = (self.pixels.len() / self.width as usize) as i32;
            let row = at.div_euclid(self.width as i32).clamp(0, (rows - 1).max(0));
            let c = self.pixels.get((row * self.width as i32 + at.rem_euclid(self.width as i32)) as usize).copied().unwrap_or(0);
            if MARK_STRAYS.load(Relaxed) { !c } else { c }
        };
        self.pixels.get(at as usize).copied().unwrap_or_else(near)
    }

    /// Goes through the visible spans of a surface with a line of texture for each.
    fn each_line<W: Walk>(&self, spans: &Spans, first: u32, line: &mut Vec<u8>, mut draw: impl FnMut(&Span, &[u8])) {
        let (mut at, mut last) = (first, None::<Span>);
        // Two additions each, in this order: another order can end on the next texel.
        let (mut u, mut v, mut w_kept) = (0.0, 0.0, 0.0f32);
        while at != NIL {
            let s = spans.span(at);
            at = s.link;
            if s.x1 < s.x0 {
                continue;
            }
            let w;
            match last {
                None => {
                    let (right, up) = (s.x0 as f64 - self.center[0], self.center[1] - s.y as f64);
                    let value = |g: [f64; 3]| g[1] * right + g[2] * up + g[0];
                    (u, v, w) = (value(self.u), value(self.v), value(self.w));
                }
                Some(l) => {
                    let (right, up) = ((s.x0 as i32 - l.x0 as i32) as f64, (l.y as i32 - s.y as i32) as f64);
                    u = u + self.u[1] * right + self.u[2] * up;
                    v = v + self.v[1] * right + self.v[2] * up;
                    w = self.w[1] * right + w_kept as f64 + self.w[2] * up;
                }
            }
            w_kept = w as f32;
            last = Some(s);
            line.clear();
            self.texture_line::<W>(u, v, w, (s.x1 - s.x0) as usize + 1, line);
            draw(&s, line);
        }
    }

    fn texture_line<W: Walk>(&self, u: f64, v: f64, w: f64, count: usize, out: &mut Vec<u8>) {
        let dw = self.w[1];
        let (u_turn, v_turn) = (self.u[1] * w - dw * u, w * self.v[1] - v * dw);
        let over = 1.0 / w;
        let mut walk = W::start(nearest(u * over), nearest(v * over), self);
        let part = dw * (count.min(9) - 1) as f64;
        let mut next = w + part;
        let mut f = 1.0 / (w * next);
        let step = |f: f64| (nearest(f * u_turn), nearest(f * v_turn));
        if count > 8 {
            for _ in 0..(count - 1) / 8 - 1 {
                let (du, dv) = step(f);
                walk.run(self, du, dv, 8, out);
                let after = next + part;
                f = 1.0 / (next * after);
                next = after;
            }
            let (du, dv) = step(f);
            walk.run(self, du, dv, 8, out);
            f = 1.0 / ((dw * ((count - 1) & 7) as f64 + next) * next);
        }
        let (du, dv) = step(f);
        walk.run(self, du, dv, ((count - 1) & 7) + 1, out);
    }

    pub fn draw_solid(&self, spans: &Spans, first: u32, target: &mut Target, line: &mut Vec<u8>) {
        self.each_line::<Clamped>(spans, first, line, |s, texels| {
            let start = s.y as usize * target.width + s.x0 as usize;
            target.pixels[start..start + texels.len()].copy_from_slice(texels);
        });
    }

    pub fn draw_cutout(&self, spans: &Spans, first: u32, target: &mut Target, line: &mut Vec<u8>, edges: Edges, clear: u8) {
        let draw = |s: &Span, texels: &[u8]| {
            let start = s.y as usize * target.width + s.x0 as usize;
            let (mut z, dz) = s.depth_steps();
            let out = target.pixels[start..].iter_mut().zip(&mut target.depth[start..]);
            for ((p, d), &c) in out.zip(texels) {
                if *d <= z as u16 && c != clear {
                    (*p, *d) = (c, z as u16);
                }
                z = add_carry(z, dz);
            }
        };
        match edges {
            Edges::Clamp => self.each_line::<Clamped>(spans, first, line, draw),
            Edges::Wrap => self.each_line::<Wrapped>(spans, first, line, draw),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reading_past_a_texture_uses_the_nearest_row() {
        let pixels: Vec<u8> = (0..16).collect();
        let g = Gradients { pixels: &pixels, width: 4, height: 4, center: [0.0; 2], u: [0.0; 3], v: [0.0; 3], w: [0.0; 3] };
        assert_eq!([-1, -4, 0, 15, 16, 19].map(|at| g.texel(at)), [3, 0, 0, 15, 12, 15]);
    }

    #[test]
    fn cutting_to_f32_goes_towards_zero() {
        assert_eq!(cut_to_f32(2329.49999), 2329.4998);
        assert_eq!(cut_to_f32(-2329.49999), -2329.4998);
        assert_eq!(cut_to_f32(0.5), 0.5);
    }
}
