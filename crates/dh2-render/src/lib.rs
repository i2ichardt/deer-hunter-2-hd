//! The software renderer of Deer Hunter II (1998), rebuilt in Rust from `Deer Hunter 2.exe`.
//!
//! It draws 8-bit pictures with a 16-bit depth buffer. A frame goes like this:
//!   1. `Renderer::begin` starts the frame with the sky as the farthest surface,
//!   2. `solid` adds ground and solid model triangles. Nothing is drawn yet: each line of the
//!      screen keeps a sorted list of the visible pieces ("spans", see spans.rs),
//!   3. `flush` draws those pieces, so every solid pixel is drawn exactly once,
//!   4. `cutout` draws triangles with see-through pixels (trees, some models) right away,
//!      against the depth buffer, and `sprite` does the same for flat pictures.
//!
//! The arithmetic follows the original's x87 code: results kept in registers are f64 here,
//! results the original stored are f32. World coordinates are x, height, y.

mod camera;
mod raster;
mod spans;
mod squares;

pub use camera::{Camera, Viewport};
pub use raster::MARK_STRAYS;
pub use squares::visible_squares;
use camera::{Edge, V3, Vertex, cross, dot, normalized, sub};
use raster::{Gradients, cut_to_f32, floor, trunc};
use spans::{NIL, Spans};

/// 65536 / distance is what the depth buffer holds.
const DEPTH: f64 = 65536.0;

/// Pictures with their half-size copies one after the other, one byte per pixel.
#[derive(Clone, Copy)]
pub struct Texture<'a> {
    pub pixels: &'a [u8],
    pub width: u32,
    pub height: u32,
    pub levels: u32,
}

/// How a cutout triangle reads its texture outside 0..1.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Edges {
    Clamp,
    Wrap,
}

/// A picture behind everything that turns with the camera.
#[derive(Clone, Copy)]
pub struct Sky<'a> {
    pub pixels: &'a [u8],
    pub width: u32,
    pub height: u32,
    /// Where the picture sits when looking level and north, as a part of its size.
    pub offset: [f32; 2],
}

/// The game's drawing options.
#[derive(Clone, Copy)]
pub struct Options<'a> {
    /// Far triangles use the smaller copies of their texture.
    pub triangle_levels: bool,
    pub sprite_levels: bool,
    pub cull_backs: bool,
    pub sky_color: Option<u8>,
    pub sky: Option<Sky<'a>>,
    /// This color is see-through.
    pub clear_color: u8,
}

/// The picture and depth buffer being drawn, both `width` wide.
pub struct Target<'a> {
    pub width: usize,
    pub height: usize,
    pub pixels: &'a mut [u8],
    pub depth: &'a mut [u16],
}

struct Poly<'a> {
    texture: Texture<'a>,
    nearest: f32,
    origin: V3,
    along_u: V3,
    along_v: V3,
}

pub struct Renderer<'a> {
    camera: Camera,
    options: Options<'a>,
    spans: Spans,
    /// Solid triangles in the order added, with their first span. None is the sky.
    solids: Vec<(Option<Poly<'a>>, u32)>,
    line: Vec<u8>,
}

impl<'a> Renderer<'a> {
    pub fn begin(camera: Camera, options: Options<'a>, screen_height: usize) -> Self {
        let view = camera.view;
        let mut spans = Spans::new(screen_height);
        let sky = spans.sky(&view);
        Renderer { camera, options, spans, solids: vec![(None, sky)], line: Vec::with_capacity(2048) }
    }

    /// Whether triangles seen from behind are left out from here on.
    pub fn set_cull_backs(&mut self, on: bool) {
        self.options.cull_backs = on;
    }

    pub fn solid(&mut self, corners: [V3; 3], uv: [[f32; 2]; 3], texture: Texture<'a>) {
        let Some((poly, first, count, top)) = self.prepare(corners, uv, texture) else { return };
        self.spans.insert_all(first, count, top);
        self.solids.push((Some(poly), first));
    }

    /// Draws everything added with `solid`, and the sky where nothing was.
    pub fn flush(&mut self, target: &mut Target) {
        for i in 0..self.solids.len() {
            let first = self.solids[i].1;
            self.spans.write_depth(first, target);
            match &self.solids[i].0 {
                None => self.draw_sky(first, target),
                Some(poly) => {
                    let g = Gradients::new(&self.camera, poly, self.options.triangle_levels);
                    g.draw_solid(&self.spans, first, target, &mut self.line);
                }
            }
        }
        self.solids.clear();
    }

    pub fn cutout(&mut self, corners: [V3; 3], uv: [[f32; 2]; 3], texture: Texture<'a>, edges: Edges, target: &mut Target) {
        let Some((poly, first, count, _)) = self.prepare(corners, uv, texture) else { return };
        self.spans.chain(first, count);
        let g = Gradients::new(&self.camera, &poly, self.options.triangle_levels);
        g.draw_cutout(&self.spans, first, target, &mut self.line, edges, self.options.clear_color);
    }

    /// Works out where a triangle is on the screen: its first span, how many, and the top line.
    fn prepare(&mut self, corners: [V3; 3], uv: [[f32; 2]; 3], texture: Texture<'a>) -> Option<(Poly<'a>, u32, usize, i32)> {
        let [a, b, c] = corners;
        let normal = normalized(cross(sub(c, a), sub(b, a)));
        let plane = dot(normal, a) as f32;
        let away = dot(self.camera.position, normal) - plane as f64 <= 0.0;
        if away && self.options.cull_backs {
            return None;
        }
        let mut ring: Vec<Vertex> = corners.iter().map(|&p| self.camera.vertex(p)).collect();
        let (mut nearest, mut farthest) = (1e8f32, -1e8f32);
        for v in &ring {
            nearest = nearest.min(v.at[2]);
            farthest = farthest.max(v.at[2]);
        }
        let (all, any) = ring.iter().fold((15, 0), |(all, any), v| (all & v.outside(), any | v.outside()));
        if all != 0 || nearest > self.camera.far {
            return None;
        }
        let corner = ring[0].at;
        if away {
            ring[1..].reverse();
        }
        for edge in [Edge::Right, Edge::Left, Edge::Top, Edge::Bottom] {
            if any & edge.bit() != 0 {
                ring = self.camera.clip(&ring, edge);
            }
        }
        if farthest > self.camera.far {
            ring = self.camera.clip_far(&ring);
        }
        if ring.is_empty() {
            return None;
        }
        // Which way the texture runs across the triangle.
        let uv = uv.map(|p| p.map(|x| if x <= 0.0 { 0.0 } else { x.min(0.9995) }));
        let ([u0, v0], [u1, v1], [u2, v2]) = (uv[0].map(f64::from), uv[1], uv[2]);
        let less = |x: f32, y: f64| (x as f64 - y) as f32 as f64;
        let (du1, dv1, du2, dv2) = (less(u1, u0), less(v1, v0), less(u2, u0), less(v2, v0));
        let (to_b, to_c) = (sub(b, a), sub(c, a));
        let det = du1 * dv2 - du2 * dv1;
        let point = |u: f64, v: f64| -> V3 {
            let (s, t) = if det == 0.0 { (0.0, 0.0) } else { ((du2 * v - u * dv2) / det, (u * dv1 - du1 * v) / det) };
            core::array::from_fn(|i| {
                let p = (to_b[i] as f64 * s + a[i] as f64) as f32;
                (to_c[i] as f64 * t + p as f64) as f32
            })
        };
        let origin = point(u0, v0);
        let (along_u, along_v) = (sub(point((u0 - 1.0) as f32 as f64, v0), origin), sub(point(u0, (v0 - 1.0) as f32 as f64), origin));
        let (per_u, per_v) = (1.0 / texture.width as f64, 1.0 / texture.height as f64);
        let poly = Poly { texture, nearest, origin, along_u: along_u.map(|x| (x as f64 * per_u) as f32), along_v: along_v.map(|x| (x as f64 * per_v) as f32) };
        let (first, count, top) = self.edges(&ring, corner, normal)?;
        Some((poly, first, count, top))
    }

    /// Follows the outline down both sides and makes one span for each line.
    fn edges(&mut self, ring: &[Vertex], corner: V3, normal: V3) -> Option<(u32, usize, i32)> {
        let cam = &self.camera;
        let screen: Vec<[f32; 2]> = ring.iter().map(|v| cam.project(v.at)).collect();
        let (mut hi, mut lo) = (0, 0);
        for (i, p) in screen.iter().enumerate() {
            if p[1] > screen[lo][1] {
                lo = i;
            } else if p[1] < screen[hi][1] {
                hi = i;
            }
        }
        let (top, bottom) = (floor(screen[hi][1] as f64 + 1.0), floor(screen[lo][1] as f64));
        if bottom < top {
            return None;
        }
        let count = (bottom - top + 1) as usize;
        let first = self.spans.reserve(count)?;
        let n = cam.turn(normalized(normal));
        let d = dot(corner, n);
        // Only the first division uses the distance unrounded.
        let across = (n[0] as f64 * DEPTH / (d * cam.scale[0] as f64)) as f32;
        let d = d as f32 as f64;
        let down = (n[1] as f64 * DEPTH / (d * cam.scale[1] as f64)) as f32 as f64;
        let base = (n[2] as f64 * DEPTH / d) as f32 as f64;
        let len = ring.len();
        // One side of the outline: calls `put(span, line, first, x, slope)` for each line it
        // crosses; `first` is the line where this edge starts.
        let mut side = |step: usize, put: &mut dyn FnMut(&mut spans::Span, i32, i32, f64, f64)| {
            let mut i = hi;
            while i != lo {
                let j = (i + step) % len;
                let ([x0, y0], [x1, y1]) = (screen[i].map(f64::from), screen[j].map(f64::from));
                let (from, to) = (trunc(y0 + 1.0), trunc(y1));
                if from <= to {
                    let dy = y1 - y0;
                    let (x, slope) = if dy < 0.0001 {
                        (if step == 1 { x0 } else { x1 }, (x1 - x0) as f32)
                    } else {
                        let slope = ((x1 - x0) / dy) as f32;
                        (((from as f64 - y0) * slope as f64 + x0) as f32 as f64, slope)
                    };
                    let mut x = x;
                    for y in from..=to {
                        if let Some(s) = usize::try_from(y - top).ok().filter(|&k| k < count) {
                            put(self.spans.get(first + s as u32), y, from, x, slope as f64);
                        }
                        x += slope as f64;
                    }
                }
                i = j;
            }
        };
        let (cx, cy) = (cam.center[0] as f64, cam.center[1] as f64);
        let across64 = across as f64;
        let mut z = 0.0;
        side(len - 1, &mut |s, y, from, x, slope| {
            if y == from {
                z = ((cy - y as f64) * down + (x - cx) * across64 + base) as f32 as f64;
            }
            s.x0 = trunc(x + 1.0) as i16;
            // The processor is set to cut digits off here, for the x values.
            s.z = cut_to_f32(z);
            s.dz = across;
            z += (slope * across64 - down) as f32 as f64;
        });
        // The original has a special case for upright edges, which a wrong test never lets run.
        side(1, &mut |s, _, _, x, _| s.x1 = trunc(x) as i16);
        for k in 0..count as u32 {
            self.spans.get(first + k).y = (top + k as i32) as i16;
        }
        Some((first, count, top))
    }

    fn draw_sky(&self, first: u32, target: &mut Target) {
        let Some(color) = self.options.sky_color else { return };
        let view = self.camera.view;
        let mut at = first;
        while at != NIL {
            let s = self.spans.span(at);
            at = s.link;
            if s.x1 < s.x0 {
                continue;
            }
            let start = s.y as usize * target.width + s.x0 as usize;
            let out = &mut target.pixels[start..start + (s.x1 - s.x0) as usize + 1];
            let Some(sky) = self.options.sky else {
                out.fill(color);
                continue;
            };
            let (w, h) = (sky.width as f64, sky.height as f64);
            let [pitch, yaw, _] = self.camera.angles.map(f64::from);
            let fov = self.camera.fov as f64;
            let row0 = trunc(-pitch * (1.0 / 180.0) * h + sky.offset[1] as f64 * h);
            let col0 = trunc(-yaw * (1.0 / 360.0) * w + sky.offset[0] as f64 * w) & (sky.width as i32 - 1);
            let step = trunc(fov * (1.0 / 360.0) * w * 65536.0 / view.width as f64);
            let row_step = trunc(fov * (1.0 / 180.0) * h * 65536.0 / view.height as f64);
            let row = ((s.y as i32 - view.height / 2 - view.y).wrapping_mul(row_step) >> 16) + row0;
            if row <= 0 || row >= sky.height as i32 {
                out.fill(color);
                continue;
            }
            let row = &sky.pixels[row as usize * sky.width as usize..][..sky.width as usize];
            let mut u = (s.x0 as i32 - view.width / 2 - view.x).wrapping_mul(step).wrapping_add(col0 << 16);
            for p in out {
                *p = row[(u >> 16) as usize & (row.len() - 1)];
                u = u.wrapping_add(step);
            }
        }
    }

    /// A flat picture that always faces the camera. `at` is the middle of its foot, `anchor`
    /// moves it down by that part of its height.
    pub fn sprite(&mut self, at: V3, scale: f32, mirrored: bool, anchor: f32, texture: Texture<'a>, target: &mut Target) {
        let (cam, view) = (&self.camera, self.camera.view);
        let p = cam.vertex(at).at;
        let distance = (p[2] as f64 / (cam.angles[0] as f64).to_radians().cos()) as f32;
        if distance < cam.near || distance > cam.far {
            return;
        }
        let [px, py] = cam.project(p);
        let size = |n: u32, f: f32| (n as f64 * f as f64 / distance as f64 * scale as f64) as f32;
        let (w, h) = (size(texture.width, cam.scale[0]), size(texture.height, cam.scale[1]));
        if w == 0.0 || h == 0.0 {
            return;
        }
        let py = (h as f64 * anchor as f64 + py as f64) as f32;
        let (px64, py64, w64, h64) = (px as f64, py as f64, w as f64, h as f64);
        let (right_end, bottom_end) = (view.x + view.width, view.y + view.height);
        if px64 + w64 * 0.5 <= view.x as f64 || px64 - w64 * 0.5 >= right_end as f64 || py <= 0.0 || py64 - h64 >= bottom_end as f64 {
            return;
        }
        let up = [0.0, 1.0, 0.0];
        let n = normalized(cross(cross(p, up), up));
        let d = dot(n, p) as f32 as f64;
        let (mut pixels, mut tw, mut th) = (texture.pixels, texture.width, texture.height);
        if self.options.sprite_levels {
            for level in 1..texture.levels {
                if (1u32 << level) as f64 * (cam.scale[0] as f64) < trunc(p[2] as f64) as f64 {
                    pixels = pixels.get((tw * th) as usize..).unwrap_or(&[]);
                    (tw, th) = (tw >> 1, th >> 1);
                }
            }
        }
        let left = (px64 - w64 * 0.5) as f32 as f64;
        let right = (px64 + w64 * 0.5) as f32 as f64;
        let top = (py64 - h64) as f32 as f64;
        let depth = trunc(
            (px64 - cam.center[0] as f64) * (n[0] as f64 * DEPTH / (d * cam.scale[0] as f64))
                + (cam.center[1] as f64 - py64) * (n[1] as f64 * DEPTH / (d * cam.scale[1] as f64))
                + n[2] as f64 * DEPTH / d,
        ) as u16;
        let (x0, y0) = (floor(left + 1.0).max(view.x), floor(top + 1.0).max(view.y));
        let (x1, y1) = (floor(right).min(right_end), floor(py64).min(bottom_end));
        let ustep = trunc(((tw << 16) as f64) / w64);
        let vstep = trunc(((th << 16) as f64) / h64);
        let mut v = trunc((y0 as f64 - top) * vstep as f64) as u32;
        let from = x0 as f64 - left;
        let u0 = trunc(if mirrored { w64 - from } else { from } * ustep as f64);
        let ustep = if mirrored { ustep.wrapping_neg() } else { ustep };
        if x1 <= x0 {
            return;
        }
        for y in y0..y1 {
            let start = y as usize * target.width;
            let (from, to) = (start + x0 as usize, start + x1 as usize);
            let row = ((v >> 16) * tw) as usize;
            let mut u = (u0 as u32).rotate_right(16);
            for (p, z) in target.pixels[from..to].iter_mut().zip(&mut target.depth[from..to]) {
                let c = pixels.get(row + (u & 0xffff) as usize).copied().unwrap_or(self.options.clear_color);
                if c != self.options.clear_color && *z <= depth {
                    (*p, *z) = (c, depth);
                }
                u = raster::add_carry(u, (ustep as u32).rotate_right(16));
            }
            v = v.wrapping_add(vstep as u32);
        }
    }
}
