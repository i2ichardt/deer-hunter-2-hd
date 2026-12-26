//! Import table patches, mouse coordinates and safety for windowed mode.
//!
//! The game thinks its window's client area is 640x480. Ours can be any size, so the few
//! USER32 calls that turn screen coordinates into game coordinates, and the mouse messages,
//! are translated here.

use crate::{fake, log, silent, testkeys};
use core::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering::Relaxed};
use windows_sys::Win32::Foundation::{HWND, POINT, RECT};
use windows_sys::Win32::Graphics::Gdi::{ClientToScreen, ScreenToClient};
use windows_sys::Win32::Storage::FileSystem::CreateFileA;
use windows_sys::Win32::System::Memory::{PAGE_READWRITE, VirtualProtect};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, TerminateProcess};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_CONTROL, VK_F12, VK_SHIFT};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

type P = *mut c_void;

// Import table slots in Deer Hunter 2.exe.
const IAT_COCREATEINSTANCE: u32 = 0x004a_05a8;
const IAT_PLAYSOUND: u32 = 0x004a_056c;
const IAT_CREATEFILE: u32 = 0x004a_0288;
const IAT_CLIENTTOSCREEN: u32 = 0x004a_04a0;
const IAT_GETCURSORPOS: u32 = 0x004a_04b0;
const IAT_SCREENTOCLIENT: u32 = 0x004a_04b8;
const IAT_GETCLIENTRECT: u32 = 0x004a_04bc;
const IAT_CLIPCURSOR: u32 = 0x004a_0538;
const IAT_PEEKMESSAGE: u32 = 0x004a_0470;
const IAT_GETMESSAGE: u32 = 0x004a_0474;

unsafe fn patch_iat(slot: u32, f: *const ()) {
    let p = slot as usize as *mut usize;
    let mut old = 0u32;
    unsafe {
        VirtualProtect(p as *const c_void, 4, PAGE_READWRITE, &mut old);
        *p = f as usize;
        VirtualProtect(p as *const c_void, 4, old, &mut old);
    }
}

pub fn install() {
    unsafe {
        patch_iat(IAT_COCREATEINSTANCE, co_create_instance as *const ());
        patch_iat(IAT_CREATEFILE, create_file as *const ());
        patch_iat(IAT_CLIENTTOSCREEN, client_to_screen as *const ());
        patch_iat(IAT_GETCURSORPOS, get_cursor_pos as *const ());
        patch_iat(IAT_SCREENTOCLIENT, screen_to_client as *const ());
        patch_iat(IAT_GETCLIENTRECT, get_client_rect as *const ());
        patch_iat(IAT_CLIPCURSOR, clip_cursor as *const ());
        patch_iat(IAT_PEEKMESSAGE, peek_message as *const ());
        patch_iat(IAT_GETMESSAGE, get_message as *const ());
    }
    if *FAKE_CURSOR {
        testkeys::install();
    }
    if *silent::ON {
        unsafe { patch_iat(IAT_PLAYSOUND, silent::play_sound as *const ()) };
    }
}

// ------------------------------------------------------------------ COM and files

const CLSID_DIRECTDRAW: [u8; 16] =
    [0xe0, 0x0e, 0xb7, 0xd7, 0x40, 0x43, 0xcf, 0x11, 0xb0, 0x63, 0x00, 0x20, 0xaf, 0xc2, 0xcd, 0x35];

const CLSID_DIRECTSOUND: [u8; 16] =
    [0x46, 0xd9, 0xd4, 0x47, 0xe8, 0x62, 0xcf, 0x11, 0x93, 0xbc, 0x44, 0x45, 0x53, 0x54, 0x00, 0x00];

windows_link::link!("ole32.dll" "system" fn CoCreateInstance(clsid: *const [u8; 16], outer: P, ctx: u32, iid: *const [u8; 16], out: *mut P) -> i32);

/// The game makes its DirectDraw through COM, which would give it the system's.
unsafe extern "system" fn co_create_instance(clsid: *const [u8; 16], outer: P, ctx: u32, iid: *const [u8; 16], out: *mut P) -> i32 {
    unsafe {
        if *clsid == CLSID_DIRECTDRAW {
            return fake::create(out);
        }
        let r = CoCreateInstance(clsid, outer, ctx, iid, out);
        if r >= 0 && *silent::ON && *clsid == CLSID_DIRECTSOUND {
            silent::mute(*out);
        }
        r
    }
}

/// Files the game looked for and did not find go to the log.
unsafe extern "system" fn create_file(name: *const u8, access: u32, share: u32, sa: P, disp: u32, flags: u32, tpl: P) -> P {
    unsafe {
        let h = CreateFileA(name, access, share, sa as *const _, disp, flags, tpl);
        if h as isize == -1 && !name.is_null() {
            let e = windows_sys::Win32::Foundation::GetLastError();
            let n = core::ffi::CStr::from_ptr(name as *const _).to_string_lossy();
            log::line(&format!("file not opened: {n} (error {e})"));
            windows_sys::Win32::Foundation::SetLastError(e);
        }
        h
    }
}

// ------------------------------------------------------------------ coordinates

static FAKE_CURSOR: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| std::env::var("DH2_FAKE_CURSOR").is_ok_and(|v| v == "1"));
static FAKE_X: AtomicI32 = AtomicI32::new(320);
static FAKE_Y: AtomicI32 = AtomicI32::new(240);

/// Window client pixels to game pixels.
fn to_game(h: HWND, p: &mut POINT) {
    let v = fake::view(h);
    p.x = ((p.x - v.x) as i64 * fake::W as i64).div_euclid(v.w.max(1) as i64) as i32;
    p.y = ((p.y - v.y) as i64 * fake::H as i64).div_euclid(v.h.max(1) as i64) as i32;
}
fn to_window(h: HWND, p: &mut POINT) {
    let v = fake::view(h);
    p.x = v.x + p.x * v.w / fake::W;
    p.y = v.y + p.y * v.h / fake::H;
}
fn is_game(h: HWND) -> bool {
    !h.is_null() && h == fake::game_hwnd()
}

unsafe extern "system" fn get_cursor_pos(p: *mut POINT) -> i32 {
    unsafe {
        if *FAKE_CURSOR {
            *p = POINT { x: FAKE_X.load(Relaxed), y: FAKE_Y.load(Relaxed) };
            client_to_screen(fake::game_hwnd(), p);
            return 1;
        }
        GetCursorPos(p)
    }
}
unsafe extern "system" fn screen_to_client(h: HWND, p: *mut POINT) -> i32 {
    unsafe {
        let r = ScreenToClient(h, p);
        if is_game(h) {
            to_game(h, &mut *p);
        }
        r
    }
}
unsafe extern "system" fn client_to_screen(h: HWND, p: *mut POINT) -> i32 {
    unsafe {
        if is_game(h) {
            to_window(h, &mut *p);
        }
        ClientToScreen(h, p)
    }
}
unsafe extern "system" fn get_client_rect(h: HWND, r: *mut RECT) -> i32 {
    unsafe {
        if is_game(h) {
            *r = RECT { left: 0, top: 0, right: fake::W, bottom: fake::H };
            return 1;
        }
        GetClientRect(h, r)
    }
}
/// The mouse stays free: the game only locks it for fullscreen.
unsafe extern "system" fn clip_cursor(_r: *const RECT) -> i32 {
    1
}

unsafe fn fix_mouse(m: *mut MSG) {
    unsafe {
        if m.is_null() || !is_game((*m).hwnd) || !(WM_MOUSEFIRST..=WM_MBUTTONDBLCLK).contains(&(*m).message) || *FAKE_CURSOR {
            return;
        }
        let l = (*m).lParam as u32;
        let mut p = POINT { x: l as u16 as i16 as i32, y: (l >> 16) as u16 as i16 as i32 };
        to_game((*m).hwnd, &mut p);
        (*m).lParam = ((p.x as u16 as u32) | ((p.y as u16 as u32) << 16)) as isize;
    }
}
unsafe extern "system" fn peek_message(m: *mut MSG, h: HWND, a: u32, b: u32, remove: u32) -> i32 {
    unsafe {
        let r = PeekMessageA(m, h, a, b, remove);
        if r != 0 {
            fix_mouse(m);
        } else {
            // The game's main loop never waits; leave the processor some room.
            fake::idle();
        }
        r
    }
}
unsafe extern "system" fn get_message(m: *mut MSG, h: HWND, a: u32, b: u32) -> i32 {
    unsafe {
        let r = GetMessageA(m, h, a, b);
        if r > 0 {
            fix_mouse(m);
        }
        r
    }
}

// ------------------------------------------------------------------ watchdog and test input

fn quit(why: &str) {
    log::line(why);
    unsafe { TerminateProcess(GetCurrentProcess(), 0) };
}

/// Tests write `dh2_input.req`, one command a line, in game pixels:
/// `move X Y`, `click X Y`, `rclick X Y`, `key VK` (decimal), `char C`, `wait MS`, and for
/// what the hunt reads through DirectInput: `hold DIK MS`, `down DIK`, `up DIK`, `turn DX DY`, `fire`.
fn run_requests() {
    let Ok(t) = std::fs::read_to_string("dh2_input.req") else { return };
    let _ = std::fs::remove_file("dh2_input.req");
    let h = fake::game_hwnd();
    let nap = |ms| std::thread::sleep(std::time::Duration::from_millis(ms));
    for line in t.lines() {
        let w: Vec<&str> = line.split_whitespace().collect();
        let n = |i: usize| w.get(i).and_then(|s| s.parse::<i32>().ok()).unwrap_or(0);
        let post = |m: u32, wp: usize, lp: isize| unsafe {
            PostMessageA(h, m, wp, lp);
        };
        match w.first().copied() {
            Some(c @ ("move" | "click" | "rclick")) => {
                FAKE_X.store(n(1), Relaxed);
                FAKE_Y.store(n(2), Relaxed);
                let lp = ((n(1) as u16 as u32) | ((n(2) as u16 as u32) << 16)) as isize;
                post(WM_MOUSEMOVE, 0, lp);
                nap(120);
                if c != "move" {
                    let (d, u, k) = if c == "click" { (WM_LBUTTONDOWN, WM_LBUTTONUP, 1) } else { (WM_RBUTTONDOWN, WM_RBUTTONUP, 2) };
                    post(d, k, lp);
                    nap(120);
                    post(u, 0, lp);
                }
            }
            Some("key") => {
                post(WM_KEYDOWN, n(1) as usize, 1);
                nap(80);
                post(WM_KEYUP, n(1) as usize, 0xc000_0001u32 as i32 as isize);
            }
            Some("char") => post(WM_CHAR, w.get(1).and_then(|s| s.bytes().next()).unwrap_or(b' ') as usize, 1),
            Some("hold") => {
                testkeys::key(n(1) as usize, true);
                nap(n(2).max(0) as u64);
                testkeys::key(n(1) as usize, false);
            }
            Some(c @ ("down" | "up")) => testkeys::key(n(1) as usize, c == "down"),
            Some("turn") => testkeys::motion(n(1), n(2)),
            Some("fire") => {
                testkeys::button(0, true);
                nap(150);
                testkeys::button(0, false);
            }
            Some("probe") => crate::probe::ask(w.get(1).copied().unwrap_or("")),
            Some("wait") => nap(n(1).max(0) as u64),
            _ => {}
        }
        nap(60);
    }
}

pub fn start_watchdog() {
    static STARTED: AtomicBool = AtomicBool::new(false);
    if STARTED.swap(true, Relaxed) {
        return;
    }
    let autoquit: Option<u64> = std::env::var("DH2_AUTOQUIT").ok().and_then(|v| v.parse().ok());
    let start = std::time::Instant::now();
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(std::time::Duration::from_millis(8));
            fake::tick();
            if autoquit.is_some_and(|s| start.elapsed().as_secs() >= s) {
                quit("DH2_AUTOQUIT: time is up");
            }
            let down = |k: u16| unsafe { GetAsyncKeyState(k as i32) as u16 & 0x8000 != 0 };
            if down(VK_CONTROL) && down(VK_SHIFT) && down(VK_F12) {
                // Only the game in front: other copies keep running.
                if unsafe { GetForegroundWindow() } == fake::game_hwnd() {
                    quit("Ctrl+Shift+F12: closing");
                }
            }
        }
    });
    std::thread::spawn(|| {
        loop {
            std::thread::sleep(std::time::Duration::from_millis(50));
            run_requests();
        }
    });
}
