//! `ddraw.dll` for Deer Hunter II (Sunstorm Interactive, 1998).
//!
//! `Deer Hunter 2.exe` imports DDRAW.dll, and Windows looks in the game's own folder first,
//! so this DLL is loaded at startup, before any game code runs. It
//!   - repairs the CD's outdated `Dh2.cfg`, which crashes the game at startup (cfg.rs),
//!   - gives the game a DirectDraw of our own that draws in a window (fake.rs),
//!   - translates the mouse between that window and the game's 640x480 (input.rs),
//!   - draws the 3D world with the Rust renderer in dh2-render (scene.rs).
//!
//! Environment switches:
//!   DH2_SCALE=2           window size as a multiple of 640x480 (default: largest that fits)
//!   DH2_AUTOQUIT=20       close the game after 20 seconds (for tests)
//!   DH2_RENDER=original   let the game's own code draw the 3D world; `compare` draws every
//!                         frame with both and logs how many pixels differ
//!   DH2_TRACE=1           log DirectDraw calls
//!   DH2_FAKE_CURSOR=1     tests: the mouse comes from dh2_input.req, not from the real one,
//!                         and the game is silent unless DH2_SOUND=1
//!   DH2_PROBE=FILE        tests: write down what the animals and weapons do (probe.rs)
//!
//! Ctrl+Shift+F12 always closes the game.

#![cfg(target_arch = "x86")]
#![allow(clippy::missing_safety_doc)]

mod cfg;
mod crash;
mod fake;
mod input;
mod layout;
mod log;
mod probe;
mod scene;
mod world;
mod silent;
mod testkeys;

use core::ffi::{c_char, c_void};
use windows_sys::Win32::System::SystemServices::DLL_PROCESS_ATTACH;

type P = *mut c_void;

/// PE timestamp of the supported EXE (SHA-1 585551228a91d5a9168987a0d8ecfe3623861a3d).
const EXPECTED_TIMESTAMP: u32 = 0x35f9_ad3e;

fn supported_exe() -> bool {
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleA;
    unsafe {
        let base = GetModuleHandleA(core::ptr::null()) as *const u8;
        let pe = base.add(*(base.add(0x3c) as *const u32) as usize);
        base as usize == 0x40_0000 && *(pe.add(8) as *const u32) == EXPECTED_TIMESTAMP
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn DirectDrawCreate(_guid: P, out: *mut P, _outer: P) -> i32 {
    unsafe { fake::create(out) }
}

type EnumCb = unsafe extern "system" fn(P, *const c_char, *const c_char, P) -> i32;

#[unsafe(no_mangle)]
pub unsafe extern "system" fn DirectDrawEnumerateA(cb: Option<EnumCb>, ctx: P) -> i32 {
    if let Some(cb) = cb {
        unsafe { cb(core::ptr::null_mut(), c"Primary Display Driver".as_ptr(), c"display".as_ptr(), ctx) };
    }
    0
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn DllMain(_module: P, reason: u32, _reserved: P) -> i32 {
    if reason == DLL_PROCESS_ATTACH {
        // The EXE is mapped but has not run yet. Only kernel32 calls here (loader lock).
        if !supported_exe() {
            log::line("not the supported Deer Hunter 2.exe: nothing patched");
            return 1;
        }
        let _ = std::fs::remove_file("dh2_ddraw.log");
        log::line("--- Deer Hunter 2 ddraw.dll loaded (Ctrl+Shift+F12 closes the game at any time)");
        crash::install();
        layout::repair(std::path::Path::new("."));
        cfg::repair();
        input::install();
        probe::install();
        scene::install();
        world::install();
        input::start_watchdog();
    }
    1
}
