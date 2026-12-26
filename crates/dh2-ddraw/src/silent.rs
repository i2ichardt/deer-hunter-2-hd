//! Tests only (DH2_FAKE_CURSOR=1 without DH2_SOUND=1): the game runs its sound code as always,
//! but every sound plays at volume 0. A test on the hidden desktop is heard otherwise.

use core::ffi::c_void;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use windows_sys::Win32::System::Memory::{PAGE_READWRITE, VirtualProtect};

type P = *mut c_void;
type Create = unsafe extern "system" fn(P, *mut u32, *mut P, P) -> i32;
type Duplicate = unsafe extern "system" fn(P, P, *mut P) -> i32;
type SetVolume = unsafe extern "system" fn(P, i32) -> i32;

const PRIMARY: u32 = 1;
const VOLUME_CONTROL: u32 = 0x80;
const SILENCE: i32 = -10_000;

static CREATE: AtomicUsize = AtomicUsize::new(0);
static DUPLICATE: AtomicUsize = AtomicUsize::new(0);
static SET_VOLUME: AtomicUsize = AtomicUsize::new(0);

pub static ON: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| {
    let on = |name| std::env::var(name).is_ok_and(|v| v == "1");
    on("DH2_FAKE_CURSOR") && !on("DH2_SOUND")
});

/// Puts `new` in an object's method table and keeps the method that was there.
unsafe fn replace(object: P, method: usize, new: usize, kept: &AtomicUsize) {
    unsafe {
        let slot = (*(object as *const *mut usize)).add(method);
        if *slot != new {
            let mut old = 0u32;
            VirtualProtect(slot as *const c_void, 4, PAGE_READWRITE, &mut old);
            kept.store(*slot, Relaxed);
            *slot = new;
            VirtualProtect(slot as *const c_void, 4, old, &mut old);
        }
    }
}

/// `sound` is a new IDirectSound.
pub unsafe fn mute(sound: P) {
    unsafe {
        replace(sound, 3, create as *const () as usize, &CREATE);
        replace(sound, 5, duplicate as *const () as usize, &DUPLICATE);
    }
}

unsafe fn quiet(buffer: P) {
    unsafe {
        replace(buffer, 15, set_volume as *const () as usize, &SET_VOLUME);
        set_volume(buffer, SILENCE);
    }
}

unsafe extern "system" fn create(this: P, desc: *mut u32, out: *mut P, outer: P) -> i32 {
    unsafe {
        let real: Create = core::mem::transmute(CREATE.load(Relaxed));
        let flags = desc.add(1);
        let before = *flags;
        if before & PRIMARY == 0 {
            *flags |= VOLUME_CONTROL;
        }
        let r = real(this, desc, out, outer);
        *flags = before;
        if r >= 0 && before & PRIMARY == 0 {
            quiet(*out);
        }
        r
    }
}

unsafe extern "system" fn duplicate(this: P, from: P, out: *mut P) -> i32 {
    unsafe {
        let real: Duplicate = core::mem::transmute(DUPLICATE.load(Relaxed));
        let r = real(this, from, out);
        if r >= 0 {
            quiet(*out);
        }
        r
    }
}

unsafe extern "system" fn set_volume(this: P, _volume: i32) -> i32 {
    unsafe {
        let real: SetVolume = core::mem::transmute(SET_VOLUME.load(Relaxed));
        real(this, SILENCE)
    }
}

/// The splash screen's sound goes through PlaySound.
pub unsafe extern "system" fn play_sound(_name: *const u8, _module: P, _flags: u32) -> i32 {
    1
}
