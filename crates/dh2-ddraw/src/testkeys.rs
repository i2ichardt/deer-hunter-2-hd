//! Tests only (DH2_FAKE_CURSOR=1): keyboard and mouse movement that come from dh2_input.req.
//!
//! In a hunt the game reads DirectInput, which gives nothing to a window that isn't in front.
//! These replace the game's two readers, SDXKeyboard::Update (0x46fc20, 256 key states at
//! this+4) and SDXMouse::Update (0x46f2b0, movement at this+0x10, button states at +0x18).

use std::sync::atomic::{AtomicI32, AtomicU8, Ordering::Relaxed};
use windows_sys::Win32::System::Memory::{PAGE_EXECUTE_READWRITE, VirtualProtect};

static KEYS: [AtomicU8; 256] = [const { AtomicU8::new(0) }; 256];
static DX: AtomicI32 = AtomicI32::new(0);
static DY: AtomicI32 = AtomicI32::new(0);
static BUTTONS: [AtomicU8; 3] = [const { AtomicU8::new(0) }; 3];

/// `k` is a DirectInput key code.
pub fn key(k: usize, down: bool) {
    KEYS[k & 255].store(if down { 0x80 } else { 0 }, Relaxed);
}
pub fn motion(x: i32, y: i32) {
    DX.fetch_add(x, Relaxed);
    DY.fetch_add(y, Relaxed);
}
pub fn button(b: usize, down: bool) {
    BUTTONS[b % 3].store(down as u8, Relaxed);
}

unsafe extern "thiscall" fn keyboard_update(this: *mut u8) -> u8 {
    crate::probe::step();
    for (i, k) in KEYS.iter().enumerate() {
        unsafe { *this.add(4 + i) = k.load(Relaxed) };
    }
    1
}

unsafe extern "thiscall" fn mouse_update(this: *mut i32) -> u32 {
    unsafe {
        *this.add(4) = DX.swap(0, Relaxed);
        *this.add(5) = DY.swap(0, Relaxed);
        for (i, b) in BUTTONS.iter().enumerate() {
            let (state, down) = (&mut *this.add(6 + i), b.load(Relaxed) as i32);
            // 1 just pressed, 2 held, 3 just released, 0 up
            *state = match (*state, down) {
                (0 | 3, 1) => 1,
                (_, 1) => 2,
                (1 | 2, _) => 3,
                _ => 0,
            };
            *this.add(9 + i) = down;
        }
    }
    1
}

unsafe fn jump(at: usize, to: usize) {
    unsafe {
        let mut old = 0u32;
        VirtualProtect(at as *const _, 5, PAGE_EXECUTE_READWRITE, &mut old);
        *(at as *mut u8) = 0xe9;
        ((at + 1) as *mut u32).write_unaligned(to.wrapping_sub(at + 5) as u32);
        VirtualProtect(at as *const _, 5, old, &mut old);
    }
}

pub fn install() {
    unsafe {
        jump(0x0046_fc20, keyboard_update as *const () as usize);
        jump(0x0046_f2b0, mouse_update as *const () as usize);
    }
}
