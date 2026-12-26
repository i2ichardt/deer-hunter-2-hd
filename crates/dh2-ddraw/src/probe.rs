//! Tests only (DH2_PROBE=FILE): writes down what the game's own functions for animals and
//! shooting were given and what they made of it, with the state of the random numbers before
//! and after. `cargo run -p dh2-game --example probe` repeats each call in Rust.
//!
//! Every line is a name and numbers. `run` commands (see [`ask`]) call functions that seldom
//! run by themselves.

use core::ffi::c_void;
use std::fmt::Write as _;
use std::io::Write as _;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::{LazyLock, Mutex};
use windows_sys::Win32::System::Memory::{PAGE_EXECUTE_READWRITE, VirtualProtect};
use windows_sys::Win32::System::SystemInformation::GetTickCount;

type P = *mut u8;

static FILE: LazyLock<Option<Mutex<std::fs::File>>> =
    LazyLock::new(|| std::fs::File::create(std::env::var_os("DH2_PROBE")?).ok().map(Mutex::new));
static ASKED: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// A line that is being put together.
struct Line(String);
impl Line {
    fn new(name: &str) -> Line {
        Line(name.into())
    }
    fn n(mut self, v: impl std::fmt::Debug) -> Line {
        let _ = write!(self.0, " {v:?}");
        self
    }
    unsafe fn nums(mut self, p: P, at: &[usize]) -> Line {
        for a in at {
            self = self.n(unsafe { (p.add(*a) as *const f64).read_unaligned() });
        }
        self
    }
    unsafe fn ints(mut self, p: P, at: &[usize]) -> Line {
        for a in at {
            self = self.n(unsafe { *(p.add(*a) as *const i32) });
        }
        self
    }
    /// Everything there is to know about a deer, see `Deer` in the example.
    unsafe fn deer(self, d: P) -> Line {
        unsafe {
            let l = self.n(d as usize).nums(d, &[0x10, 0x18, 0x20, 0x70, 0x78, 0x80, 0x268, 0x270, 0x2e0, 0x938, 0x950]).nums(d, &[0x918, 0x928]);
            let l = l.ints(d, &[0x264, 0x278, 0x960, 0x27c, 0x228, 0x22c, 0x980, 0x2d8, 0x948]);
            let herd = *(d.add(0x908) as *const P);
            let leader = if herd.is_null() { 0 } else { *(herd.add(0x54) as *const usize) };
            l.n((*(d.add(0x8f0) as *const P) == player()) as i32).n(*d.add(0x944)).n(herd as usize).n(leader)
        }
    }
    fn end(mut self) {
        self.0.push('\n');
        if let Some(f) = &*FILE {
            let _ = f.lock().unwrap().write_all(self.0.as_bytes());
        }
    }
}

unsafe fn global<T: Copy>(at: usize) -> T {
    unsafe { (at as *const T).read_unaligned() }
}
unsafe fn player() -> P {
    unsafe { *(global::<P>(0x4d_bec0).add(0x8_0098) as *const P) }
}
/// The C library's random number of this thread.
unsafe fn seed() -> *mut u32 {
    unsafe {
        let data: unsafe extern "C" fn() -> P = core::mem::transmute(0x47_7290usize);
        data().add(0x14) as *mut u32
    }
}

type Tick = unsafe extern "thiscall" fn(P);

static FLY: AtomicUsize = AtomicUsize::new(0);
static FIRE: AtomicUsize = AtomicUsize::new(0);
static HIT: AtomicUsize = AtomicUsize::new(0);
static BIG_FOOT: AtomicUsize = AtomicUsize::new(0);
static FOX: AtomicUsize = AtomicUsize::new(0);
static CROW: AtomicUsize = AtomicUsize::new(0);

/// SProjectile: place, velocity, gravity so far, then speed, mass and drag.
unsafe extern "thiscall" fn fly(this: P) {
    unsafe {
        const PARTS: [usize; 9] = [0x10, 0x18, 0x20, 0x1e8, 0x1f0, 0x1f8, 0x208, 0x210, 0x218];
        let wind = global::<P>(0x4d_7290);
        let mut l = Line::new("fly").n(this as usize).n(*this.add(0x134)).n(global::<f64>(0x4d_7388));
        l = l.nums(wind, &[0x90, 0x98, 0xa0]).nums(this, &[0x220, 0x228, 0x230, 0x90, 0x98, 0xa0]).nums(this, &PARTS);
        core::mem::transmute::<usize, Tick>(FLY.load(Relaxed))(this);
        l.nums(this, &PARTS).n(*this.add(0x134)).end();
    }
}

/// SWeapon: `from` and `aim` are vectors.
unsafe extern "thiscall" fn fire(this: P, from: P, aim: P) {
    unsafe {
        let (info, hunter) = (*(this.add(0xa0) as *const P), *(this.add(4) as *const P));
        let mut l = Line::new("fire").n(*seed()).n(*(this as *const usize)).nums(this, &[0xc0, 0xc8]);
        l = l.nums(info, &[0x10, 0x18, 0x28, 0x30]).ints(info, &[0x8, 0xc]).n(*(info.add(0x5c) as *const f32));
        l = l.nums(hunter, &[0x70, 0x78, 0x80]).nums(from, &[8, 0x10, 0x18]).nums(aim, &[8, 0x10, 0x18]);
        core::mem::transmute::<usize, unsafe extern "thiscall" fn(P, P, P)>(FIRE.load(Relaxed))(this, from, aim);
        l.n(*seed()).end();
    }
}

unsafe extern "thiscall" fn hit(this: P, vital: i32, energy: f64) {
    unsafe {
        let all = deer();
        let mut l = Line::new("hit").n(this as usize).n(*seed()).n(vital).n(energy).nums(player(), &[0x10, 0x18, 0x20]);
        l = l.n(all.len());
        for &d in &all {
            l = l.deer(d);
        }
        core::mem::transmute::<usize, unsafe extern "thiscall" fn(P, i32, f64)>(HIT.load(Relaxed))(this, vital, energy);
        for &d in &all {
            l = l.deer(d);
        }
        l.n(*seed()).end();
    }
}

/// Foxes, crows and Bigfoot.
unsafe fn wild(name: &str, this: P, real: &AtomicUsize) {
    unsafe {
        let picture = |p: P| {
            let clip = *(p.add(0x8e4) as *const P);
            if clip.is_null() { 0 } else { *(clip.add(0x60) as *const i16) }
        };
        let mut l = Line::new(name).n(*seed()).n(this as usize).n(global::<i32>(0x4d_7380)).n(global::<f64>(0x4d_7388));
        l = l.n(global::<f64>(0x4c_9a80)).nums(player(), &[0x10, 0x18, 0x20]);
        l = l.nums(this, &NUMS).ints(this, &INTS).n(picture(this));
        core::mem::transmute::<usize, Tick>(real.load(Relaxed))(this);
        l.nums(this, &NUMS).ints(this, &INTS).n(picture(this)).n(*seed()).end();
    }
}
unsafe extern "thiscall" fn fox(this: P) {
    unsafe { wild("fox", this, &FOX) }
}
unsafe extern "thiscall" fn crow(this: P) {
    unsafe { wild("crow", this, &CROW) }
}
unsafe extern "thiscall" fn big_foot(this: P) {
    unsafe { wild("bigfoot", this, &BIG_FOOT) }
}

static TICK: AtomicUsize = AtomicUsize::new(0);
static TICKS: AtomicUsize = AtomicUsize::new(0);

/// The rest of what a deer knows.
unsafe fn more(l: Line, d: P) -> Line {
    unsafe {
        let shown = *(d.add(0x8e4) as *const P);
        let mut l = l.nums(d, &[0x920, 0x1f8, 0x200, 0x208, 0x9a8]);
        l = l.ints(d, &[0x984, 0x988, 0x98c, 0x994, 0x95c, 0x958, 0x990, 0x99c, 0x9b0, 0x9c0, 0x9c4, 0x9c8]);
        l = l.ints(d, &[0x9d0, 0x930, 0x2f8]).n(*d.add(0x1e0)).n(*d.add(0x9b9)).n(*shown.add(0x5c));
        l = l.n(*(shown.add(0x60) as *const i16)).n((shown as usize - d as usize - 0x304) / 100);
        let herd = *(d.add(0x908) as *const P);
        l = l.n(if herd.is_null() { 0 } else { *(herd.add(0x58) as *const usize) });
        l = l.n(*(d.add(0x8f0) as *const usize));
        let ignored = list(d.add(0x968));
        ignored.iter().fold(l.n(ignored.len()), |l, i| l.n(*i as usize))
    }
}

/// The game's lists: next, previous, what is in it.
unsafe fn list(head: P) -> Vec<P> {
    unsafe {
        let mut all = Vec::new();
        let mut node = *(head as *const *const P);
        while !node.is_null() {
            all.push(*node.add(2));
            node = *node as *const P;
        }
        all
    }
}

/// 0x4195d0: a deer's whole step, when random numbers were drawn and now and then otherwise.
unsafe extern "thiscall" fn tick(this: P) {
    unsafe {
        let run: Tick = core::mem::transmute(TICK.load(Relaxed));
        // Its first step gives it its first picture.
        if deer().iter().any(|d| (*(d.add(0x8e4) as *const P)).is_null()) {
            return run(this);
        }
        let at = |d: P, a: usize| (d.add(a) as *const f64).read_unaligned();
        let herd = |d: P| *(d.add(0x908) as *const usize);
        let mut near = vec![this];
        near.extend(deer().into_iter().filter(|&d| {
            let far = (at(d, 0x10) - at(this, 0x10)).hypot(at(d, 0x20) - at(this, 0x20));
            d != this && (far < 251.0 || (herd(d) != 0 && herd(d) == herd(this)))
        }));
        let sources = list(global::<P>(0x4d_bec0).add(0x3c));
        let wind = global::<P>(0x4d_7290);
        let mut l = Line::new("tick").n(*seed()).n(global::<i32>(0x4d_becc)).n(global::<i32>(0x4d_bed0));
        l = l.n(global::<i32>(0x4d_7380)).n(global::<f64>(0x4d_7388)).n(global::<f64>(0x4c_9a80));
        l = l.n(global::<i32>(0x4e_3114)).nums(wind, &[0x90, 0x98, 0xa0]).nums(this, &[0x280, 0x2a8, 0x2b0]);
        for c in 0..15 {
            l = l.n(*(this.add(0x304 + c * 100 + 0x5a) as *const i16));
        }
        l = l.n(sources.len());
        for &s in &sources {
            l = l.n(s as usize).nums(s, &[0x10, 0x18, 0x20, 0x200, 0x208, 0x210, 0x218, 0x220, 0x228]);
        }
        l = l.n(near.len());
        for &d in &near {
            l = more(l.deer(d), d);
        }
        let before = *seed();
        run(this);
        if *seed() == before && !TICKS.fetch_add(1, Relaxed).is_multiple_of(197) {
            return;
        }
        for &d in &near {
            l = more(l.deer(d), d);
        }
        l.n(*seed()).end();
    }
}

/// What there is to know of a fox, a crow or Bigfoot.
const NUMS: [usize; 12] = [0x10, 0x18, 0x20, 0x70, 0x78, 0x80, 0x918, 0x920, 0x928, 0x220, 0x2d0, 0x2e0];
const INTS: [usize; 7] = [0x2d8, 0x2f8, 0x930, 0x934, 0x938, 0x93c, 0x944];

/// 0x40b260, which fills the map with animals.
unsafe extern "thiscall" fn spawn(this: P, a: P, hunter: P) {
    unsafe {
        let l = Line::new("spawn").n(*seed()).n(global::<i32>(0x4d_becc)).nums(hunter, &[0x10, 0x18, 0x20]);
        core::mem::transmute::<usize, unsafe extern "thiscall" fn(P, P, P)>(0x40_b260)(this, a, hunter);
        let all = deer();
        let mut l = l.n(*seed()).n(global::<i32>(0x4e_3114)).n(all.len());
        for &d in &all {
            let herd = *(d.add(0x908) as *const P);
            let buck = if herd.is_null() { 0 } else { *(herd.add(0x58) as *const usize) };
            l = l.deer(d).n(*d.add(0x1e0)).nums(d, &[0x1f8, 0x208]).n(buck);
        }
        let others = list(global::<P>(0x4d_bec0).add(0x20)).into_iter().filter(|d| !all.contains(d));
        for d in others {
            l = l.nums(d, &NUMS).ints(d, &INTS);
        }
        l.end();
    }
}

static STRIDE: AtomicUsize = AtomicUsize::new(0);

/// 0x442b80: the hunter's steps, and what can be seen and heard of them.
unsafe extern "thiscall" fn stride(this: P) {
    unsafe {
        const KNOWN: [usize; 11] = [0x200, 0x208, 0x210, 0x1e0, 0x1e8, 0x1f0, 0x2f0, 0x2f8, 0x300, 0x10, 0x20];
        let mut l = Line::new("stride").n(global::<i32>(0x4d_7380)).n(global::<f64>(0x4d_7388));
        l = l.ints(this, &[0x268, 0x264, 0x2c0, 0x230, 0x234, 0x238]).nums(this, &[0x90, 0x98, 0xa0, 0x310, 0x318, 0x320, 0x18]).nums(this, &KNOWN);
        core::mem::transmute::<usize, Tick>(STRIDE.load(Relaxed))(this);
        l.ints(this, &[0x2c0]).nums(this, &KNOWN).end();
    }
}

/// `probe WHAT` in dh2_input.req: done at the next step of the hunt, in the game's own thread.
pub fn ask(what: &str) {
    ASKED.lock().unwrap().push(what.into());
}

/// Called by the game's own thread in every step of a hunt.
pub fn step() {
    if FILE.is_none() {
        return;
    }
    let asked = std::mem::take(&mut *ASKED.lock().unwrap());
    for a in asked {
        unsafe {
            if player().is_null() {
                continue;
            }
            match a.as_str() {
                "start" => start(),
                "score" => scores(),
                "calls" => calls(),
                "hits" => hits(),
                "traces" => traces(),
                _ => {}
            }
        }
    }
}

unsafe fn deer() -> Vec<P> {
    unsafe {
        let mut all = Vec::new();
        let mut node = *(global::<P>(0x4d_bec0).add(0x20) as *const *const P);
        while !node.is_null() {
            let animal = *node.add(2);
            if *(animal as *const usize) == 0x4a_2a3c {
                all.push(animal);
            }
            node = *node as *const P;
        }
        all
    }
}

/// The hunt's settings and all its deer.
unsafe fn start() {
    unsafe {
        Line::new("hunt").n(global::<i32>(0x4d_becc)).n(global::<i32>(0x4c_ae30)).n(global::<i32>(0x4c_ae34)).nums(player(), &[0x10, 0x18, 0x20]).end();
        for d in deer() {
            Line::new("deer").deer(d).end();
        }
    }
}

/// 0x41dfd0 for made-up deer.
unsafe fn scores() {
    unsafe {
        let score: unsafe extern "thiscall" fn(P, i32) -> f64 = core::mem::transmute(0x41_dfd0usize);
        let Some(&d) = deer().first() else { return };
        let (points, antlers, size) = (d.add(0x278) as *mut i32, d.add(0x960) as *mut i32, d.add(0x270) as *mut f64);
        let kept = (*points, *antlers, *size);
        for i in 0..8000 {
            (*points, *antlers, *size) = (i % 20, if i / 20 % 2 == 0 { 15 } else { i / 40 % 15 }, 0.5 + (i % 101) as f64 * 0.005);
            let firearm = i / 7 % 2;
            let l = Line::new("score").n(*seed()).n(*points).n(*antlers).n(*size).n(firearm);
            let s = score(d, firearm);
            l.n(s).n(*seed()).end();
        }
        (*points, *antlers, *size) = kept;
    }
}

/// The three calls in every season, with deer in all states.
unsafe fn calls() {
    unsafe {
        let hunter = player();
        let season = 0x4d_becc as *mut i32;
        let (kept_season, all) = (*season, deer());
        // SCallBuck, SCallCow, SCallRut, SAntlers and the three scents: their method 31.
        let methods = [0x40_e400usize, 0x40_e710, 0x40_ead0, 0x40_c7d0, 0x44_5fa0, 0x44_61d0, 0x44_63e0];
        for (kind, method) in methods.into_iter().enumerate() {
            let Some(slot) = slots(method).first().copied() else { continue };
            for round in 0..600i32 {
                *season = round % 3;
                let mut call = [0usize; 0x40];
                (call[0], call[1]) = (slot - 31 * 4, hunter as usize);
                let now = GetTickCount() as i32;
                let last = if round % 7 == 0 { 0 } else { now - round * 37 % 13_000 };
                let count = round * 5 % 34;
                let usage = [last, count, count * (round * 91 % 9000), round * 91 % 9000, 10_000];
                call[0x28..0x2d].copy_from_slice(&usage.map(|v| v as usize));
                let mut kept = Vec::new();
                for (i, &d) in all.iter().enumerate() {
                    let at = |a: usize| d.add(a) as *mut i32;
                    let k = [0x10, 0x14, 0x20, 0x24, 0x228, 0x22c, 0x264, 0x27c, 0x8f0, 0x980].map(|a| (at(a), *at(a)));
                    kept.push(k);
                    let r = i as i32 + round;
                    (*at(0x228), *at(0x22c), *at(0x264), *at(0x27c), *at(0x8f0)) =
                        ([1, 6, 7, 10, 2][r as usize % 5], r % 5, r / 5 % 2, r / 3 % 2, 0);
                    let far = 100.0 + 90.0 * (r % 13) as f64;
                    (d.add(0x10) as *mut f64).write_unaligned((hunter.add(0x10) as *const f64).read_unaligned() + far);
                    (d.add(0x20) as *mut f64).write_unaligned((hunter.add(0x20) as *const f64).read_unaligned());
                }
                let mut l = Line::new("call").n(kind).n(*season).n(*seed()).n(all.len()).nums(hunter, &[0x208, 0x210, 0x220, 0x228]);
                l = usage.iter().fold(l, |l, v| l.n(*v)).nums(hunter, &[0x10, 0x18, 0x20]);
                for &d in &all {
                    l = l.deer(d);
                }
                core::mem::transmute::<usize, Tick>(method)(call.as_mut_ptr() as P);
                l = l.nums(hunter, &[0x208, 0x210, 0x220, 0x228]);
                l = call[0x28..0x2c].iter().fold(l, |l, v| l.n(*v as i32));
                for &d in &all {
                    l = l.deer(d);
                }
                l.n(*seed()).end();
                kept.iter().flatten().for_each(|(at, v)| **at = *v);
            }
        }
        *season = kept_season;
    }
}

/// Hits every deer until it is dead.
unsafe fn hits() {
    unsafe {
        for (i, d) in deer().into_iter().enumerate() {
            for n in 0..12 {
                if *(d.add(0x228) as *const i32) == 0xc || *(d.add(0x2e0) as *const f64) <= 0.1 {
                    break;
                }
                hit(d, (n % 3 == 2) as i32, 5.0 + (i * 13 % 40 + n * 5) as f64);
            }
        }
    }
}

/// The original's vector: a method table, then three numbers.
#[repr(C)]
struct Vector([usize; 2], [f64; 3]);

/// 0x43c0b0: what a line of the map, from its second end to its first, runs into. A thing in
/// between counts from `below` under the line to `above` it. 0 when it does.
type Trace = unsafe extern "thiscall" fn(map: P, to: *const Vector, from: *const Vector, below: f32, above: f32, what: u32) -> i32;
const TRACE: usize = 0x43_c0b0;

/// The call of it for all that moves (0x4064ef), noted for what is as fast as a bullet.
unsafe extern "thiscall" fn moving(map: P, to: *const Vector, from: *const Vector, below: f32, above: f32, what: u32) -> i32 {
    unsafe {
        let free = core::mem::transmute::<usize, Trace>(TRACE)(map, to, from, below, above, what);
        let (a, b) = ((*from).1, (*to).1);
        if (a[0] - b[0]).hypot(a[2] - b[2]) > 30.0 {
            let l = a.iter().chain(&b).fold(Line::new("line"), |l, v| l.n(*v));
            let l = l.n(below).n(above).n(what).n(free);
            l.n(*(map.add(0xa4) as *const usize)).n(*map.add(0xa8)).end();
        }
        free
    }
}

/// How many lines across and down [`traces`] draws through every deer.
const ACROSS: i32 = 40;
const DOWN: i32 = 24;

/// Lines through every deer, straight ahead as the hunter looks, and what each of them meets.
unsafe fn traces() {
    unsafe {
        let map = global::<P>(0x4d_7370);
        if map.is_null() {
            return;
        }
        let trace: Trace = core::mem::transmute(TRACE);
        let float = |p: P, a: usize| (p.add(a) as *const f32).read_unaligned();
        let yaw = float(map, 0x88);
        for d in deer() {
            let shown = *(d.add(0x8e4) as *const P);
            if shown.is_null() {
                continue;
            }
            let at = [0x10, 0x18, 0x20].map(|a| (d.add(a) as *const f64).read_unaligned() * 8.0);
            let (sin, cos) = (yaw as f64).sin_cos();
            let mut seen = String::new();
            let mut sprite = [0.0f32; 6];
            for row in 0..DOWN {
                for column in 0..ACROSS {
                    let side = (column as f64 + 0.5 - ACROSS as f64 / 2.0) * 1.3;
                    let up = (DOWN - row) as f64 * 1.9 - 6.05;
                    let end = |far: f64| Vector([0x4a_0ab4, 0], [at[0] + cos * side + sin * far, at[1] + up, at[2] - sin * side + cos * far]);
                    // Pictures only, by their outline and by the heart and lungs.
                    let struck = trace(map, &end(9.0), &end(-9.0), 0.0, 0.0, 0x32) == 0;
                    let whom = *(map.add(0xa4) as *const P);
                    seen.push(match (struck, whom == d, *map.add(0xa8) & 0x20 != 0) {
                        (false, ..) => '.',
                        (_, false, _) => '?',
                        (_, _, false) => 'o',
                        _ => 'X',
                    });
                    if struck && whom == d {
                        let texture = *(*(map.add(8) as *const *const P)).add(*(map.add(0xc0) as *const i16) as usize);
                        sprite = [float(map, 0xc4), float(map, 0xc8), float(map, 0xcc), float(map, 0xd0), float(texture, 0x364), *map.add(0xd8) as f32];
                    }
                }
            }
            let l = Line::new("trace").n(yaw).nums(player(), &[0x10, 0x18, 0x20]).deer(d);
            let l = l.n((shown as usize - d as usize - 0x304) / 100).n(*(shown.add(0x60) as *const i16)).n(*shown.add(0x5c));
            let mut l = sprite.iter().fold(l, |l, v| l.n(*v));
            let _ = write!(l.0, " {seen}");
            l.end();
        }
    }
}

/// Where a method is in the game's method tables.
fn slots(method: usize) -> Vec<usize> {
    (0x4a_0000..0x4c_8800).step_by(4).filter(|&a| unsafe { *(a as *const usize) } == method).collect()
}

fn hook(method: usize, new: usize, kept: &AtomicUsize) {
    kept.store(method, Relaxed);
    for a in slots(method) {
        unsafe { write(a, &new.to_le_bytes()) };
    }
}

unsafe fn write(at: usize, bytes: &[u8]) {
    unsafe {
        let mut old = 0u32;
        VirtualProtect(at as *const c_void, bytes.len(), PAGE_EXECUTE_READWRITE, &mut old);
        core::ptr::copy_nonoverlapping(bytes.as_ptr(), at as *mut u8, bytes.len());
        VirtualProtect(at as *const c_void, bytes.len(), old, &mut old);
    }
}

pub fn install() {
    if FILE.is_none() {
        return;
    }
    hook(0x44_4e40, fly as *const () as usize, &FLY);
    hook(0x44_d620, fire as *const () as usize, &FIRE);
    hook(0x41_95d0, tick as *const () as usize, &TICK);
    hook(0x41_dec0, hit as *const () as usize, &HIT);
    hook(0x42_1ef0, fox as *const () as usize, &FOX);
    hook(0x41_5e90, crow as *const () as usize, &CROW);
    hook(0x40_cb00, big_foot as *const () as usize, &BIG_FOOT);
    hook(0x44_2b80, stride as *const () as usize, &STRIDE);
    unsafe { write(0x40_64f0, &(moving as *const () as usize).wrapping_sub(0x40_64f4).to_le_bytes()) };
    // There is always a licence for a doe (this read whether there is).
    unsafe { write(0x40_b2cd, &[0x6a, 1, 0x5a]) };
    unsafe { write(0x42_5120, &(spawn as *const () as usize).wrapping_sub(0x42_5124).to_le_bytes()) };
    // Bigfoot always comes to Washington, unless this is to be left alone.
    if std::env::var_os("DH2_PROBE_LUCK").is_none() {
        unsafe { write(0x40_b56e, &[0x7f]) };
    }
}
