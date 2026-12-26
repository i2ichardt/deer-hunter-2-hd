//! Fills the lists that the renderer draws (see scene.rs) for one frame: SMap::v10, 0x436b70.
//!
//! The game chooses the visible squares of the map, then lists their ground, their plants and
//! the things standing on them. Everything lives in the game's SMap object; its lists have
//! room for the most that the range allows, so nothing here checks for their ends either.
//!
//! `DH2_RENDER` chooses the code as in scene.rs. `compare` runs both and logs differences.

use crate::log;
use crate::scene::{Object, Sprite, Triangle};
use dh2_render::visible_squares;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use windows_sys::Win32::System::Memory::{PAGE_READWRITE, VirtualProtect};

const SLOT: usize = 0x004a_477c;
const ORIGINAL: usize = 0x0043_6b70;

type Build = unsafe extern "thiscall" fn(*mut u8, u32);
/// Gives the thing to draw for an entry that moves by itself, such as an animal.
type Look = unsafe extern "C" fn(usize, u32) -> *const Thing;
type TextureSize = unsafe extern "thiscall" fn(*mut u8) -> i32;

/// The end of a picture. Not quite 1, so that the last column doesn't wrap around.
const END: f32 = 0.98;

/// A square of the map.
#[repr(C)]
struct Square {
    plants: [i16; 4],
    _unknown: [u32; 1],
    /// Below 0: mirrored.
    size: [f32; 4],
    place: [[u8; 2]; 4],
    height: [f32; 4],
    /// The ground picture's position at the four corners, going around.
    uv: [[u8; 2]; 4],
    plant_count: u8,
    _pad: u8,
    ground: i16,
}

/// Something that stands on the map.
#[repr(C)]
struct Thing {
    texture: i16,
    /// Of a decal: its number in the list of decals.
    model: i16,
    x: f32,
    height: f32,
    y: f32,
    size: f32,
    angle: f32,
    flags: u8,
}
const MIRRORED: u8 = 1;
const DECAL: u8 = 2;
const SHOWN: u8 = 4;
/// Stands at its own angle instead of facing the hunter.
const TURNED: u8 = 0x20;
const FROM_BEHIND: u8 = 0x40;

/// The things on a square are a chain of these.
#[repr(C)]
struct Entry {
    thing: usize,
    flags: u8,
    next: *const Entry,
}

/// Something flat on the ground, such as a track: x, height and y of its four corners.
#[repr(C)]
struct Decal {
    _unknown: [u32; 8],
    corners: [[f32; 3]; 4],
    _more: u32,
}

const _: () = assert!(size_of::<Square>() == 0x40 && size_of::<Thing>() == 0x1c && size_of::<Decal>() == 0x54);

struct Map(*mut u8);

impl Map {
    unsafe fn get<T: Copy>(&self, offset: usize) -> T {
        unsafe { self.0.add(offset).cast::<T>().read_unaligned() }
    }
    unsafe fn set<T>(&self, offset: usize, value: T) {
        unsafe { self.0.add(offset).cast::<T>().write_unaligned(value) }
    }
    unsafe fn list<T>(&self, l: List) -> *mut T {
        unsafe { self.get(l.at) }
    }
    unsafe fn count(&self, l: List) -> usize {
        unsafe { self.get::<i32>(l.count).max(0) as usize }
    }
    /// Adds to the end of a list.
    unsafe fn push<T>(&self, l: List, value: T) {
        unsafe {
            let n = self.count(l);
            self.list::<T>(l).add(n).write_unaligned(value);
            self.set(l.count, n as i32 + 1);
        }
    }

    unsafe fn angle(&self) -> f32 {
        unsafe { self.get(0x88) }
    }
    /// "Plants as triangles", for the game's Direct3D mode.
    unsafe fn triangles_only(&self) -> i32 {
        unsafe { self.get(0xf0) }
    }
    unsafe fn square(&self, n: u16) -> &Square {
        unsafe { &*self.get::<*const Square>(0x20160).add(n as usize) }
    }
    unsafe fn texture(&self, n: i16) -> *mut u8 {
        unsafe { self.get::<*const *mut u8>(8).offset(n as isize).read() }
    }

    /// 0x438580
    unsafe fn choose_squares(&self) {
        unsafe {
            let squares = visible_squares([self.get(0x7c), self.get(0x84)], self.angle(), self.get(0x90), self.get(0xf4));
            let seen = self.0.add(0x60984);
            seen.write_bytes(0, 0x10000);
            for &s in &squares {
                seen.add(s as usize).write(1);
            }
            self.list::<u16>(SQUARES).copy_from_nonoverlapping(squares.as_ptr(), squares.len());
            self.set(SQUARES.count, squares.len() as i32);
        }
    }

    /// 0x438ea0: two triangles for each square.
    unsafe fn build_ground(&self) {
        unsafe {
            // Number 0 means "no corner yet", so the first corner is never used.
            self.push(CORNERS, [1.0f32; 3]);
            let numbers = self.0.add(0x110).cast::<i16>();
            numbers.write_bytes(0, 0x10000);
            let heights: *const f32 = self.get(0x20150);
            let corner = |square: u16, right: usize, up: usize| {
                let place = square as usize + right + up * 256;
                let number = numbers.add(place);
                if number.read_unaligned() == 0 {
                    number.write_unaligned(self.count(CORNERS) as i16);
                    let x = ((square as usize & 255) + right) as f32 * 256.0;
                    let y = ((square as usize >> 8) + up) as f32 * 256.0;
                    self.push(CORNERS, [x, y, heights.add(place).read_unaligned()]);
                }
                number.read_unaligned()
            };
            let squares = self.list::<u16>(SQUARES);
            let triangles = self.list::<Triangle>(GROUND);
            let mut runs = Runs::new(self.count(GROUND), self.square(*squares).ground);
            for i in (0..self.count(SQUARES)).rev() {
                let n = *squares.add(i);
                let s = self.square(n);
                let (a, b, c, d) = (corner(n, 0, 0), corner(n, 1, 0), corner(n, 0, 1), corner(n, 1, 1));
                let uv = s.uv.map(|p| p.map(f32::from));
                let at = self.count(GROUND);
                for (at, corners, uv) in [(at, [a, b, c], [uv[0], uv[1], uv[3]]), (at + 1, [b, d, c], [uv[1], uv[2], uv[3]])] {
                    // The original clears the flags in the plants' list instead of this one.
                    (&raw mut (*self.list::<Triangle>(PLANTS).add(at)).flags).write_unaligned(0);
                    let flags = (*triangles.add(at)).flags;
                    self.push(GROUND, Triangle { texture: s.ground, corners, uv, run: -1, flags });
                }
                runs.next(triangles, at, s.ground);
            }
            runs.end(triangles, self.count(GROUND));
        }
    }

    /// 0x439330: trees and bushes.
    unsafe fn build_plants(&self) {
        unsafe {
            let squares = self.list::<u16>(SQUARES);
            let place = |n: u16, s: &Square, k: usize| {
                let [x, y] = s.place[k];
                [x as f32 + (n & 255) as f32 * 256.0, y as f32 + (n >> 8) as f32 * 256.0, s.height[k]]
            };
            if self.triangles_only() != 1 {
                // The original starts one square too late: it takes a leftover from an earlier
                // frame and skips the first square, which is the farthest one.
                for i in (1..=self.count(SQUARES)).rev() {
                    let n = *squares.add(i);
                    let s = self.square(n);
                    for k in 0..s.plant_count as usize {
                        self.push(SPRITES, Sprite {
                            at: place(n, s, k),
                            texture: s.plants[k],
                            pad: (*self.list::<Sprite>(SPRITES).add(self.count(SPRITES))).pad,
                            size: s.size[k].abs(),
                            mirrored: (s.size[k] < 0.0) as i32,
                            half: 0.5,
                            anchor: 0.0,
                        });
                    }
                }
                return;
            }
            let triangles = self.list::<Triangle>(PLANTS);
            let mut runs = None;
            let first = self.count(PLANTS);
            for i in (0..self.count(SQUARES)).rev() {
                let n = *squares.add(i);
                let s = self.square(n);
                for k in 0..s.plant_count as usize {
                    let at = self.count(PLANTS);
                    self.push_quad_triangles(s.plants[k], None);
                    runs.get_or_insert_with(|| Runs::new(first, s.plants[k])).next(triangles, at, s.plants[k]);
                    let [x, y, height] = place(n, s, k);
                    let sign = if s.size[k] < 0.0 { -1.0 } else { 1.0 };
                    let size = (s.size[k] * sign) as f64;
                    let (dx, dy) = ((-(self.angle() as f64).cos()) as f32 * sign, (self.angle() as f64).sin() as f32 * sign);
                    let [w, h] = self.picture_size(s.plants[k]);
                    let w = w * size * 0.00390625;
                    let (dx, dy) = ((w * dx as f64) as f32, (w * dy as f64) as f32);
                    let top = (h * size * 0.0078125 + height as f64) as f32;
                    self.push_quad_corners([x, y], [dx, dy], top, height);
                }
            }
            match runs {
                Some(r) => r.end(triangles, self.count(PLANTS)),
                None => (&raw mut (*triangles.add(first)).run).write_unaligned(0),
            }
        }
    }

    unsafe fn picture_size(&self, texture: i16) -> [f64; 2] {
        unsafe {
            let t = self.texture(texture);
            let methods = t.cast::<*const TextureSize>().read();
            [0x34, 0x38].map(|m: usize| methods.byte_add(m).read()(t) as f64)
        }
    }

    /// Two triangles for the four corners that come next. `flags` is left alone if None.
    unsafe fn push_quad_triangles(&self, texture: i16, flags: Option<i16>) {
        unsafe {
            let c = self.count(CORNERS) as i16;
            let list = self.list::<Triangle>(PLANTS);
            for (corners, uv, run) in [
                ([c, c.wrapping_add(1), c.wrapping_add(3)], [[0.0, 0.0], [END, 0.0], [0.0, END]], 2),
                ([c.wrapping_add(1), c.wrapping_add(2), c.wrapping_add(3)], [[END, 0.0], [END, END], [0.0, END]], -1),
            ] {
                let flags = flags.unwrap_or((*list.add(self.count(PLANTS))).flags);
                self.push(PLANTS, Triangle { texture, corners, uv, run, flags });
            }
        }
    }

    unsafe fn push_quad_corners(&self, [x, y]: [f32; 2], [dx, dy]: [f32; 2], top: f32, bottom: f32) {
        let (x0, y0, x1, y1) = (x - dx, y - dy, x + dx, y + dy);
        for corner in [[x0, y0, top], [x1, y1, top], [x1, y1, bottom], [x0, y0, bottom]] {
            unsafe { self.push(CORNERS, corner) };
        }
    }

    /// 0x439930: everything that isn't a plant.
    unsafe fn build_things(&self) {
        unsafe {
            let squares = self.list::<u16>(SQUARES);
            let chains = self.0.add(0x20164).cast::<*const Entry>();
            let mut decals = 0;
            for i in (0..self.count(SQUARES)).rev() {
                let mut entry = chains.add(*squares.add(i) as usize).read();
                while let Some(e) = entry.as_ref() {
                    let thing = if e.flags & 1 == 0 { e.thing as *const Thing } else { self.get::<Look>(0x9c)(e.thing, e.flags as u32) };
                    if let Some(t) = thing.as_ref().filter(|t| t.flags & SHOWN != 0) {
                        if t.flags & DECAL != 0 {
                            let d = self.get::<*const Decal>(0x60178).wrapping_offset(t.model as isize);
                            if self.get::<i32>(0x10c) >= decals && !d.is_null() {
                                decals += 1;
                                self.push_quad_triangles(t.texture, Some(1));
                                for [x, height, y] in (*d).corners {
                                    self.push(CORNERS, [x, y, height]);
                                }
                            }
                        } else if t.texture != -1 {
                            self.add_thing(t);
                        }
                    }
                    entry = (*entry).next;
                }
            }
        }
    }

    unsafe fn add_thing(&self, t: &Thing) {
        unsafe {
            if t.model != -1 {
                let unknown = (*self.list::<Object>(OBJECTS).add(self.count(OBJECTS))).unknown;
                self.push(OBJECTS, Object {
                    at: [t.x, t.y, t.height],
                    angle: t.angle,
                    size: t.size,
                    unknown,
                    texture: t.texture,
                    model: t.model,
                });
                return;
            }
            let picture = self.texture(t.texture);
            let (scale, anchor) = (picture.add(0x364).cast::<f32>().read(), picture.add(0x38).cast::<f32>().read());
            let size = (t.size as f64 * scale as f64 * 8.0) as f32;
            if t.flags & (TURNED | FROM_BEHIND) == 0 && self.triangles_only() == 0 {
                self.push(SPRITES, Sprite {
                    at: [t.x, t.y, t.height],
                    texture: t.texture,
                    pad: (*self.list::<Sprite>(SPRITES).add(self.count(SPRITES))).pad,
                    size,
                    mirrored: (t.flags & MIRRORED) as i32,
                    half: 0.0,
                    anchor,
                });
                return;
            }
            self.push_quad_triangles(t.texture, Some(1));
            let (mut dx, mut dy): (f32, f32);
            if t.flags & TURNED != 0 {
                (dx, dy) = ((t.angle as f64).cos() as f32, -(t.angle as f64).sin() as f32);
            } else {
                (dx, dy) = (-(self.angle() as f64).cos() as f32, (self.angle() as f64).sin() as f32);
                if t.flags & FROM_BEHIND != 0 {
                    (dx, dy) = (-dx, -dy);
                }
            }
            if t.flags & MIRRORED != 0 {
                (dx, dy) = (-dx, -dy);
            }
            let [w, h] = self.picture_size(t.texture);
            let (w, h) = (w * size as f64 * 0.00390625, h * size as f64 * 0.0078125);
            // Only the second one uses the width rounded.
            let d = [(w * dx as f64) as f32, (w as f32 as f64 * dy as f64) as f32];
            let below = anchor as f64 * h;
            let (top, bottom) = ((h - below + t.height as f64) as f32, (t.height as f64 - below) as f32);
            self.push_quad_corners([t.x, t.y], d, top, bottom);
        }
    }
}

#[derive(Clone, Copy)]
struct List {
    at: usize,
    count: usize,
    size: usize,
    name: &'static str,
}
const CORNERS: List = List { at: 0x40, count: 0x5c, size: 12, name: "corners" };
const GROUND: List = List { at: 0x44, count: 0x60, size: 0x24, name: "ground" };
const PLANTS: List = List { at: 0x48, count: 0x64, size: 0x24, name: "plants" };
const SPRITES: List = List { at: 0x50, count: 0x6c, size: 0x20, name: "sprites" };
const OBJECTS: List = List { at: 0x54, count: 0x74, size: 0x30, name: "objects" };
const SQUARES: List = List { at: 0x58, count: 0x70, size: 2, name: "squares" };

/// The first triangle of a row with the same picture says how many there are, the others -1.
struct Runs {
    start: usize,
    texture: i16,
}

impl Runs {
    fn new(start: usize, texture: i16) -> Self {
        Runs { start, texture }
    }
    unsafe fn next(&mut self, list: *mut Triangle, at: usize, texture: i16) {
        unsafe {
            if texture == self.texture {
                (&raw mut (*list.add(at)).run).write_unaligned(-1);
            } else {
                self.end(list, at);
                (self.start, self.texture) = (at, texture);
            }
        }
    }
    unsafe fn end(&self, list: *mut Triangle, end: usize) {
        unsafe { (&raw mut (*list.add(self.start)).run).write_unaligned((end - self.start) as i16) }
    }
}

unsafe extern "thiscall" fn build(this: *mut u8, what: u32) {
    let map = Map(this);
    unsafe {
        if what & 0x10 != 0 {
            map.choose_squares();
        }
        for l in [GROUND, PLANTS, CORNERS, SPRITES, OBJECTS] {
            map.set(l.count, 0);
        }
        if what & 1 != 0 {
            map.build_ground();
        }
        if what & 2 != 0 {
            map.build_plants();
        }
        if what & 4 != 0 {
            map.build_things();
        }
    }
}

/// Runs the original and this version on spoiled lists, so that a value that only one of them
/// writes shows too. The original's lists are put back for drawing.
unsafe extern "thiscall" fn compare(this: *mut u8, what: u32) {
    static CALL: AtomicU32 = AtomicU32::new(0);
    const LISTS: [List; 6] = [SQUARES, CORNERS, GROUND, PLANTS, SPRITES, OBJECTS];
    let map = Map(this);
    unsafe {
        let original: Build = core::mem::transmute::<usize, Build>(ORIGINAL);
        original(this, what);
        // The ground clears flags in the plants' list, so look that far.
        let lengths = LISTS.map(|l| l.size * map.count(l).max(if l.at == PLANTS.at { map.count(GROUND) } else { 0 }));
        let bytes = |i: usize| core::slice::from_raw_parts_mut(map.list::<u8>(LISTS[i]), lengths[i]);
        let read = || core::array::from_fn::<_, 6, _>(|i| (map.count(LISTS[i]), bytes(i).to_vec()));
        let run = |f: Build| {
            for i in 0..6 {
                if LISTS[i].at != SQUARES.at || what & 0x10 != 0 {
                    bytes(i).fill(0xcd);
                }
            }
            let t = std::time::Instant::now();
            f(this, what);
            (t.elapsed().as_secs_f64() * 1e3, read())
        };
        let drawn = read();
        let (time, theirs) = run(original);
        let (our_time, ours) = run(build);
        let mut report = String::new();
        for (l, (a, b)) in LISTS.iter().zip(theirs.iter().zip(&ours)) {
            let wrong: Vec<usize> = (0..a.1.len()).filter(|&i| a.1[i] != b.1[i]).collect();
            if a.0 != b.0 || !wrong.is_empty() {
                let first = wrong.first().map(|i| (i / l.size, i % l.size));
                report += &format!(" {}: {} for {}, {} bytes differ, first {first:x?};", l.name, b.0, a.0, wrong.len());
            }
        }
        for (i, (count, old)) in drawn.iter().enumerate() {
            bytes(i).copy_from_slice(old);
            map.set(LISTS[i].count, *count as i32);
        }
        let n = CALL.fetch_add(1, Relaxed);
        let counts = drawn.map(|d| d.0);
        log::line(&format!("lists {n} ({what:#x}, {counts:?}): original {time:.2} ms, Rust {our_time:.2} ms;{report}"));
    }
}

pub fn install() {
    let f = match std::env::var("DH2_RENDER").unwrap_or_default().as_str() {
        "original" => return,
        "compare" => compare as Build,
        _ => build as Build,
    };
    unsafe {
        let slot = SLOT as *mut usize;
        let mut old = 0u32;
        VirtualProtect(slot.cast(), 4, PAGE_READWRITE, &mut old);
        if slot.read_unaligned() == ORIGINAL {
            slot.write_unaligned(f as usize);
        } else {
            log::line(&format!("the map's table holds {:#x}: left alone", slot.read_unaligned()));
        }
        VirtualProtect(slot.cast(), 4, old, &mut old);
    }
}
