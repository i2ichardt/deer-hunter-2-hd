//! Draws the 3D world with dh2-render in place of the game's own renderer.
//!
//! The game collects what the camera may see in a "3D database" and then calls one function
//! (0x45e5d0, slot 0x4b2154 of the software renderer's table) that draws all of it. That slot
//! gets `draw`, which reads the database from the game's memory and hands it to dh2-render.

use crate::log;
use dh2_render::{Camera, Edges, MARK_STRAYS, Options, Renderer, Sky, Target, Texture, Viewport};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use windows_sys::Win32::System::Memory::{PAGE_READWRITE, VirtualProtect};

const SLOT: usize = 0x004b_2154;
const ORIGINAL: usize = 0x0045_e5d0;

type Draw = unsafe extern "thiscall" fn(*mut u8) -> i32;
/// The surface's Lock fills a DDSURFACEDESC2; the picture's address is at +0x24.
type Lock = unsafe extern "thiscall" fn(*mut u8, *mut [u32; 31]) -> i32;
type Unlock = unsafe extern "thiscall" fn(*mut u8);

unsafe fn at<T: Copy>(address: usize) -> T {
    unsafe { (address as *const T).read_unaligned() }
}
unsafe fn list<'a, T>(address: usize, count: usize) -> &'a [T] {
    if address == 0 || count == 0 { &[] } else { unsafe { core::slice::from_raw_parts(address as *const T, count) } }
}

#[repr(C)]
pub struct Triangle {
    pub texture: i16,
    pub corners: [i16; 3],
    pub uv: [[f32; 2]; 3],
    pub run: i16,
    pub flags: i16,
}

#[repr(C)]
pub struct Sprite {
    pub at: [f32; 3],
    pub texture: i16,
    pub pad: i16,
    pub size: f32,
    pub mirrored: i32,
    pub half: f32,
    pub anchor: f32,
}

#[repr(C)]
pub struct Object {
    pub at: [f32; 3],
    pub angle: f32,
    pub size: f32,
    pub unknown: [u32; 6],
    pub texture: i16,
    pub model: i16,
}

#[repr(C)]
struct Model {
    cutout: i32,
    _unknown: [u32; 2],
    corner_count: i32,
    triangle_count: i32,
    corners: usize,
    triangles: usize,
}

const _: () = assert!(size_of::<Triangle>() == 0x24 && size_of::<Sprite>() == 0x20 && size_of::<Object>() == 0x30);

/// The 3D database for one frame. Heights are third here and second in the renderer.
struct Scene<'a> {
    textures: &'a [usize],
    models: &'a [usize],
    corners: &'a [[f32; 3]],
    ground: &'a [Triangle],
    plants: &'a [Triangle],
    sprites: &'a [Sprite],
    objects: &'a [Object],
}

fn upright([x, y, height]: [f32; 3]) -> [f32; 3] {
    [x, height, y]
}

impl<'a> Scene<'a> {
    unsafe fn read(db: usize) -> Self {
        unsafe {
            let part = |pointer: usize, count: usize| (at::<usize>(db + pointer), at::<i32>(db + count).max(0) as usize);
            macro_rules! part { ($p:expr, $n:expr) => {{ let (p, n) = part($p, $n); list(p, n) }} }
            Scene {
                textures: part!(0x08, 0x0c),
                models: part!(0x1c, 0x20),
                corners: part!(0x40, 0x5c),
                ground: part!(0x44, 0x60),
                plants: part!(0x48, 0x64),
                sprites: part!(0x50, 0x6c),
                objects: part!(0x54, 0x74),
            }
        }
    }

    unsafe fn texture(&self, i: i16) -> Option<Texture<'a>> {
        // The original falls back to the first texture for a bad number.
        let t = *self.textures.get(i as usize).or(self.textures.first())?;
        unsafe {
            let (levels, width, height) = (at::<u32>(t + 0x54), at::<u32>(t + 0x58), at::<u32>(t + 0x5c));
            let mut size = 0;
            let (mut w, mut h) = (width, height);
            for _ in 0..levels.clamp(1, 16) {
                size += (w * h) as usize;
                (w, h) = ((w >> 1).max(1), (h >> 1).max(1));
            }
            let pixels = list(at(t + 0x3c4), size);
            (!pixels.is_empty()).then_some(Texture { pixels, width, height, levels })
        }
    }

    fn corners(&self, t: &Triangle) -> Option<[[f32; 3]; 3]> {
        // The game's triangles go the other way round than the renderer's.
        let [a, b, c] = t.corners.map(|i| self.corners.get(i as u16 as usize).map(|&p| upright(p)));
        Some([a?, c?, b?])
    }

    /// The triangles of an object, turned and moved to its place.
    unsafe fn object(&self, o: &Object, cutout: bool, mut put: impl FnMut([[f32; 3]; 3], [[f32; 2]; 3], Texture<'a>)) {
        if o.model == -1 {
            return;
        }
        let Some(&m) = self.models.get(o.model as usize).or(self.models.first()) else { return };
        let (Some(m), Some(texture)) = (unsafe { (m as *const Model).as_ref() }, unsafe { self.texture(o.texture) }) else { return };
        if (m.cutout != 0) != cutout {
            return;
        }
        let corners: &[[f32; 3]] = unsafe { list(m.corners, m.corner_count.max(0) as usize) };
        let triangles: &[Triangle] = unsafe { list(m.triangles, m.triangle_count.max(0) as usize) };
        let (sin, cos) = (o.angle as f64).sin_cos();
        let (sin, cos, size) = (sin as f32 as f64, cos as f32 as f64, o.size as f64);
        let placed: Vec<[f32; 3]> = corners
            .iter()
            .map(|p| {
                let [x, y, z] = p.map(f64::from);
                let [ox, oy, oz] = o.at.map(f64::from);
                [((cos * x - sin * y) * size + ox) as f32, (z * size + oz) as f32, (size * (sin * x + cos * y) + oy) as f32]
            })
            .collect();
        for t in triangles {
            if let [Some(&a), Some(&b), Some(&c)] = t.corners.map(|i| placed.get(i as u16 as usize)) {
                put([a, b, c], t.uv, texture);
            }
        }
    }
}

unsafe fn options<'a>() -> Options<'a> {
    unsafe {
        let flags: u32 = at(0x004c_eac4);
        let (width, height) = (at::<u32>(0x0056_ccd8), at::<u32>(0x0056_ccec));
        let sky = Sky {
            pixels: list(at(0x0153_0fb4), (width * height) as usize),
            width,
            height,
            offset: [at(0x004e_4150), at(0x0056_ce30)],
        };
        Options {
            triangle_levels: flags & 1 != 0,
            sprite_levels: flags & 2 != 0,
            cull_backs: true,
            sky_color: (flags & 8 != 0).then(|| at(0x0139_5f34)),
            sky: (flags & 0x80 != 0 && !sky.pixels.is_empty()).then_some(sky),
            clear_color: at(0x0253_6ae0),
        }
    }
}

unsafe fn camera() -> Camera {
    unsafe {
        let [x, y, _, _, width, height] = at::<[i32; 6]>(0x0139_6840);
        let view = Viewport { x, y, width, height };
        Camera::new(at(0x0139_6740), at(0x0139_6750), at(0x0139_6838), at(0x0139_683c), view, at(0x0253_6ad8), at(0x0139_3f60))
    }
}

unsafe fn render(db: usize, target: &mut Target) {
    unsafe {
        let scene = Scene::read(db);
        let options = options();
        let mut r = Renderer::begin(camera(), options, target.height);
        for t in scene.ground {
            if let (Some(c), Some(texture)) = (scene.corners(t), scene.texture(t.texture)) {
                r.solid(c, [t.uv[0], t.uv[2], t.uv[1]], texture);
            }
        }
        for o in scene.objects {
            scene.object(o, false, |c, uv, texture| r.solid(c, uv, texture));
        }
        r.flush(target);
        for o in scene.objects {
            scene.object(o, true, |c, uv, texture| r.cutout(c, uv, texture, Edges::Wrap, target));
        }
        // Plants show from both sides.
        r.set_cull_backs(false);
        for t in scene.plants {
            if let (Some(c), Some(texture)) = (scene.corners(t), scene.texture(t.texture)) {
                let edges = if t.flags & 1 != 0 { Edges::Wrap } else { Edges::Clamp };
                r.cutout(c, [t.uv[0], t.uv[2], t.uv[1]], texture, edges, target);
            }
        }
        for s in scene.sprites {
            if let Some(texture) = scene.texture(s.texture) {
                r.sprite(upright(s.at), s.size * 0.0078125, s.mirrored != 0, s.anchor, texture, target);
            }
        }
    }
}

/// Runs `f` on the picture and depth buffer the game is about to show.
unsafe fn with_target(this: *mut u8, f: impl FnOnce(&mut Target)) -> bool {
    unsafe {
        let surface: *mut u8 = at(this as usize + 0xd8);
        let mut desc = [0u32; 31];
        desc[0] = 0x7c;
        let (lock, unlock): (Lock, Unlock) = (core::mem::transmute(0x0045_8740usize), core::mem::transmute(0x0045_8850usize));
        if lock(surface, &mut desc) == 0 {
            return false;
        }
        let (width, height) = (at::<u32>(0x0056_cce4) as usize, at::<u32>(0x0056_cce8) as usize);
        let depth: *mut u16 = at(0x0153_0f90);
        if desc[9] != 0 && !depth.is_null() {
            f(&mut Target {
                width,
                height,
                pixels: core::slice::from_raw_parts_mut(desc[9] as *mut u8, width * height),
                depth: core::slice::from_raw_parts_mut(depth, width * height),
            });
        }
        unlock(surface);
        true
    }
}

unsafe extern "thiscall" fn draw(this: *mut u8) -> i32 {
    unsafe { with_target(this, |target| render(at(this as usize + 0xb4), target)) as i32 }
}

unsafe extern "thiscall" fn compare(this: *mut u8) -> i32 {
    static FRAME: AtomicU32 = AtomicU32::new(0);
    unsafe {
        let original: Draw = core::mem::transmute(ORIGINAL);
        let t0 = std::time::Instant::now();
        let result = original(this);
        let theirs = t0.elapsed();
        with_target(this, |target| {
            let (mut pixels, mut depth) = (vec![0u8; target.pixels.len()], vec![0u16; target.depth.len()]);
            let mut mine = Target { width: target.width, height: target.height, pixels: &mut pixels, depth: &mut depth };
            let t0 = std::time::Instant::now();
            render(at(this as usize + 0xb4), &mut mine);
            let ours = t0.elapsed();
            let v = camera().view;
            let (mut color, mut far, mut first) = (0, 0, None);
            for y in v.y..v.y + v.height {
                for x in v.x..v.x + v.width {
                    let i = y as usize * target.width + x as usize;
                    let wrong = pixels[i] != target.pixels[i];
                    color += wrong as u32;
                    if depth[i] != target.depth[i] {
                        far += 1;
                        if far == 1 { log::line(&format!("DEPTH at {x},{y}: {} {} view {v:?}", target.depth[i], depth[i])); }
                    }
                    if wrong && first.is_none() {
                        first = Some((x, y, target.pixels[i], pixels[i], target.depth[i]));
                    }
                }
            }
            // Of those, the dots where the original read outside a texture.
            let mut strays = 0;
            if color > 0 {
                let (mut marked, mut depth) = (vec![0u8; pixels.len()], vec![0u16; pixels.len()]);
                MARK_STRAYS.store(true, Relaxed);
                render(at(this as usize + 0xb4), &mut Target { width: target.width, height: target.height, pixels: &mut marked, depth: &mut depth });
                MARK_STRAYS.store(false, Relaxed);
                strays = (0..pixels.len()).filter(|&i| marked[i] != pixels[i] && pixels[i] != target.pixels[i]).count();
            }
            let scene = Scene::read(at(this as usize + 0xb4));
            let c = camera();
            let n = FRAME.fetch_add(1, Relaxed);
            log::line(&format!(
                "frame {n}: {color} of {} pixels differ ({strays} strays), {far} depths, first {first:?}; {} ground {} plants {} sprites {} objects; at {:?} {:?}; original {:.1} ms, Rust {:.1} ms",
                v.width * v.height,
                scene.ground.len(),
                scene.plants.len(),
                scene.sprites.len(),
                scene.objects.len(),
                c.position,
                c.angles,
                theirs.as_secs_f64() * 1e3,
                ours.as_secs_f64() * 1e3,
            ));
            if color > 0 && n > 0 && std::path::Path::new("dh2_diff.req").exists() {
                let _ = std::fs::remove_file("dh2_diff.req");
                let size = format!("{} {}\n", target.width, target.height).into_bytes();
                let _ = std::fs::write("dh2_diff.bin", [&size[..], target.pixels, &pixels].concat());
            }
        });
        result
    }
}

pub fn install() {
    let mode = std::env::var("DH2_RENDER").unwrap_or_default();
    let f = match mode.as_str() {
        "original" => return,
        "compare" => compare as Draw,
        _ => draw as Draw,
    };
    unsafe {
        let mut old = 0u32;
        VirtualProtect(SLOT as *const _, 4, PAGE_READWRITE, &mut old);
        let found: usize = at(SLOT);
        if found == ORIGINAL {
            (SLOT as *mut usize).write_unaligned(f as usize);
        } else {
            log::line(&format!("the renderer's table holds {found:#x}: left alone"));
        }
        VirtualProtect(SLOT as *const _, 4, old, &mut old);
    }
}
