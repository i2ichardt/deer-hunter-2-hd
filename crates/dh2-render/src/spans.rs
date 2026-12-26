//! The span buffer: for each line of the screen, which solid surface shows where.
//!
//! Every surface adds one span per line. New spans are compared with those already on the
//! line, in the middle of where they overlap, and the hidden parts are cut away.

use crate::Target;
use crate::camera::Viewport;
use crate::raster::{add_carry, nearest};

pub const NIL: u32 = u32::MAX;
/// The original's memory: triangles are left out of the frame when it is full.
const LIMIT: usize = 70_000;

#[derive(Clone, Copy)]
pub struct Span {
    pub y: i16,
    pub x0: i16,
    pub x1: i16,
    /// 65536 / distance at x0, and its change for each pixel.
    pub z: f32,
    pub dz: f32,
    /// The next span on this line.
    next: u32,
    /// The next span of the same surface.
    pub link: u32,
}

const EMPTY: Span = Span { y: 0, x0: -1, x1: -1, z: 0.0, dz: 0.0, next: NIL, link: NIL };

pub struct Spans {
    /// The first entries are the starts of the lines.
    all: Vec<Span>,
    lines: usize,
}

impl Spans {
    pub fn new(lines: usize) -> Self {
        let mut all = Vec::with_capacity(LIMIT);
        all.resize(lines, EMPTY);
        Spans { all, lines }
    }

    pub fn get(&mut self, i: u32) -> &mut Span {
        &mut self.all[i as usize]
    }
    pub fn span(&self, i: u32) -> Span {
        self.all[i as usize]
    }

    pub fn reserve(&mut self, count: usize) -> Option<u32> {
        let first = self.all.len();
        if first + count >= LIMIT {
            return None;
        }
        self.all.resize(first + count, EMPTY);
        Some(first as u32)
    }

    /// The sky covers the whole viewport behind everything.
    pub fn sky(&mut self, view: &Viewport) -> u32 {
        let count = view.height as usize;
        let first = self.reserve(count).unwrap_or(NIL);
        for k in 0..count {
            let s = self.get(first + k as u32);
            (s.y, s.x0, s.x1, s.z) = ((view.y + k as i32) as i16, view.x as i16, (view.x + view.width - 1) as i16, -65536.0);
        }
        self.insert_all(first, count, view.y);
        first
    }

    /// Links `count` spans in a row into one surface.
    pub fn chain(&mut self, first: u32, count: usize) {
        for k in first..first + count as u32 - 1 {
            self.get(k).link = k + 1;
        }
    }

    pub fn insert_all(&mut self, first: u32, count: usize, top: i32) {
        self.chain(first, count);
        for k in 0..count {
            let line = top + k as i32;
            if (0..self.lines as i32).contains(&line) {
                self.insert(line as u32, first + k as u32);
            } else {
                self.get(first + k as u32).x1 = -1;
                self.get(first + k as u32).x0 = 0;
            }
        }
    }

    /// Moves the start of a span to the right, past `x`.
    fn start_after(&mut self, i: u32, x: i16) {
        let s = self.get(i);
        s.z = ((x as i32 - s.x0 as i32) as f64 * s.dz as f64 + s.z as f64) as f32;
        s.x0 = x + 1;
    }

    fn insert(&mut self, line: u32, new: u32) {
        let (mut p, mut before, mut kept) = (new, line, line);
        let mut cur = self.span(line).next;
        if cur == NIL {
            self.get(line).next = p;
            return;
        }
        loop {
            let c = self.span(cur);
            let after = c.next;
            let mut rest = p;
            let mut go = after;
            if after == NIL || self.span(after).x0 <= self.span(after).x1 {
                let s = self.span(p);
                if c.x1 < s.x0 {
                    self.get(before).next = cur;
                    (before, kept) = (cur, cur);
                } else {
                    if s.x1 < c.x0 {
                        self.get(before).next = p;
                        self.get(p).next = cur;
                        return;
                    }
                    // Depths in the middle of the shared part decide.
                    let middle = (s.x1.min(c.x1) as f64 + s.x0.max(c.x0) as f64) * 0.5;
                    let depth = |s: &Span| s.z as f64 + s.dz as f64 * (middle - s.x0 as f64);
                    let (new_z, old_z) = (depth(&s), depth(&c));
                    if s.x0 == c.x0 {
                        if new_z <= old_z {
                            self.start_after(p, c.x1);
                            self.get(kept).next = cur;
                            if s.x1 <= c.x1 {
                                return;
                            }
                            kept = cur;
                        } else {
                            self.start_after(cur, s.x1);
                            if s.x1 < c.x1 {
                                self.get(kept).next = p;
                                self.get(p).next = cur;
                                return;
                            }
                        }
                    } else if c.x0 < s.x0 {
                        self.get(kept).next = cur;
                        if old_z < new_z {
                            if s.x1 < c.x1 {
                                // The new span lies inside the old one, which goes on behind it.
                                let Some(tail) = self.one(c) else { return };
                                self.start_after(tail, s.x1);
                                let old = self.get(cur);
                                (old.x1, old.link, old.next) = (s.x0 - 1, tail, p);
                                self.get(p).next = tail;
                                return;
                            }
                            self.get(cur).x1 = s.x0 - 1;
                        } else {
                            self.start_after(p, c.x1);
                        }
                        kept = cur;
                    } else if old_z < new_z {
                        self.start_after(cur, s.x1);
                        if s.x1 < c.x1 {
                            self.get(kept).next = p;
                            self.get(p).next = cur;
                            return;
                        }
                    } else {
                        if s.x1 > c.x1 {
                            // The new span also shows on the other side of the old one.
                            let Some(tail) = self.one(s) else { return };
                            self.get(tail).next = NIL;
                            self.start_after(tail, c.x1);
                            self.get(p).link = tail;
                            rest = tail;
                        }
                        self.get(p).x1 = c.x0 - 1;
                        self.get(kept).next = p;
                        self.get(p).next = cur;
                        if s.x1 <= c.x1 {
                            return;
                        }
                        kept = cur;
                    }
                    let r = self.span(rest);
                    if r.x1 < r.x0 {
                        return;
                    }
                    before = kept;
                }
            } else {
                // Drop an empty span and look at this one again.
                self.get(cur).next = self.span(after).next;
                go = cur;
            }
            (cur, p) = (go, rest);
            if cur == NIL {
                let r = self.span(rest);
                if r.x0 <= r.x1 {
                    self.get(before).next = rest;
                }
                return;
            }
        }
    }

    fn one(&mut self, copy: Span) -> Option<u32> {
        let i = self.reserve(1)?;
        *self.get(i) = copy;
        Some(i)
    }

    pub fn write_depth(&mut self, first: u32, target: &mut Target) {
        let mut at = first;
        while at != NIL {
            let s = self.get(at);
            if at == first && s.z < 0.0 {
                s.z = 0.0;
            }
            if s.x0 <= s.x1 {
                let start = s.y as usize * target.width;
                let (mut z, dz) = s.depth_steps();
                for d in &mut target.depth[start + s.x0 as usize..=start + s.x1 as usize] {
                    *d = z as u16;
                    z = add_carry(z, dz);
                }
            }
            at = s.link;
        }
    }
}

impl Span {
    /// Depth as 16.16 with the halves swapped, as the original counts it.
    pub fn depth_steps(&self) -> (u32, u32) {
        (nearest(self.z as f64) as u32, (nearest(self.dz as f64 * 65536.0) as u32).rotate_left(16))
    }
}
