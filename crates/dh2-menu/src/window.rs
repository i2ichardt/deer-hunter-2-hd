//! A window to try the menus in. It is silent unless it gets a speaker.

use crate::assets::{Any, Assets};
use crate::draw::{HEIGHT, WIDTH};
use crate::picture::Picture;
use crate::{Event, Key, Menu, sounds};
use dh2_sound::speaker::Speaker;
use std::ptr::null;
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::SystemInformation::GetTickCount;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{ReleaseCapture, SetCapture, VK_ESCAPE, VK_LEFT, VK_RETURN, VK_RIGHT};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const TITLE: &str = "Deer Hunter II menus";
const BACKSPACE: u32 = 8;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

/// Everything but closing and the mouse pointer is dealt with in [`run`].
unsafe extern "system" fn window_proc(w: HWND, message: u32, a: WPARAM, b: LPARAM) -> LRESULT {
    unsafe {
        match message {
            WM_DESTROY => PostQuitMessage(0),
            WM_SETCURSOR if b as u32 & 0xffff == HTCLIENT => {
                SetCursor(std::ptr::null_mut());
                return 1;
            }
            _ => return DefWindowProcW(w, message, a, b),
        }
        0
    }
}

/// Opens at twice the size if the screen has room for it.
fn open() -> Any<(HWND, i32)> {
    unsafe {
        let class = wide("dh2-menu");
        let module = GetModuleHandleW(null());
        let mut c: WNDCLASSW = std::mem::zeroed();
        c.lpfnWndProc = Some(window_proc);
        c.hInstance = module;
        c.lpszClassName = class.as_ptr();
        RegisterClassW(&c);
        let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;
        let size = |scale| {
            let mut r = RECT { left: 0, top: 0, right: WIDTH * scale, bottom: HEIGHT * scale };
            AdjustWindowRect(&mut r, style, 0);
            (r.right - r.left, r.bottom - r.top)
        };
        let mut room: RECT = std::mem::zeroed();
        SystemParametersInfoW(SPI_GETWORKAREA, 0, (&raw mut room).cast(), 0);
        let (w, h) = size(2);
        let scale = if w <= room.right - room.left && h <= room.bottom - room.top { 2 } else { 1 };
        let (w, h) = size(scale);
        let (at, nothing) = (CW_USEDEFAULT, std::ptr::null_mut());
        let window = CreateWindowExW(
            0,
            class.as_ptr(),
            wide(TITLE).as_ptr(),
            style | WS_VISIBLE,
            at,
            at,
            w,
            h,
            nothing,
            nothing,
            module,
            null(),
        );
        // Even if the console it was started from is minimised.
        ShowWindow(window, SW_RESTORE);
        if window.is_null() { Err("no window".into()) } else { Ok((window, scale)) }
    }
}

fn show(window: HWND, scale: i32, p: &Picture) {
    let pixels: Vec<u8> = p.pixels.iter().flat_map(|c| [c[2], c[1], c[0], 0]).collect();
    unsafe {
        let mut info: BITMAPINFO = std::mem::zeroed();
        info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        let [across, down] = p.size();
        info.bmiHeader.biWidth = across;
        info.bmiHeader.biHeight = -down;
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        let dc = GetDC(window);
        let (w, h) = (p.width, p.height);
        let data = pixels.as_ptr().cast();
        // Smoothly, if the picture is sharper than the window.
        SetStretchBltMode(dc, if p.scale > scale { HALFTONE } else { COLORONCOLOR });
        StretchDIBits(dc, 0, 0, w * scale, h * scale, 0, 0, across, down, data, &info, DIB_RGB_COLORS, SRCCOPY);
        ReleaseDC(window, dc);
    }
}

/// Shows the menus until they are closed. `now` starts at 0. `save` is called when the hunters
/// have to be written.
pub fn run(
    m: &mut Menu,
    a: &mut Assets,
    speaker: Option<&Speaker>,
    mut save: impl FnMut(&Menu) -> Any<()>,
) -> Any<()> {
    let (window, scale) = open()?;
    let start = unsafe { GetTickCount() };
    let mut now = 0;
    let mut pointer = false;
    unsafe { SetTimer(window, 1, 15, None) };
    loop {
        let mut msg: MSG = unsafe { std::mem::zeroed() };
        if unsafe { GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) } <= 0 {
            return Ok(());
        }
        unsafe {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        let at = [msg.lParam as i16 as i32 / scale, (msg.lParam >> 16) as i16 as i32 / scale];
        match msg.message {
            WM_MOUSEMOVE => {
                m.mouse_move(at[0], at[1]);
                pointer = true;
            }
            WM_LBUTTONDOWN => {
                unsafe { SetCapture(window) };
                m.mouse_move(at[0], at[1]);
                m.mouse_down();
            }
            WM_LBUTTONUP => {
                unsafe { ReleaseCapture() };
                m.mouse_up();
            }
            WM_KEYDOWN => m.key(match msg.wParam as u16 {
                VK_RETURN => Key::Enter,
                VK_ESCAPE => Key::Escape,
                VK_LEFT => Key::Left,
                VK_RIGHT => Key::Right,
                k if k as u32 == BACKSPACE => Key::Backspace,
                _ => Key::Other,
            }),
            WM_CHAR => {
                if let Some(c) = char::from_u32(msg.wParam as u32) {
                    m.letter(c);
                }
            }
            WM_TIMER => {
                // The picture of the main menu moves every 11 ms, more often than this comes.
                let to = unsafe { GetTickCount() }.wrapping_sub(start);
                while to - now > 11 {
                    now += 11;
                    m.tick(now);
                }
                show(window, scale, &m.draw(a, pointer)?);
            }
            _ => (),
        }
        for e in m.events() {
            let missing = match e {
                Event::Save => {
                    save(m)?;
                    continue;
                }
                Event::Quit => {
                    unsafe { DestroyWindow(window) };
                    return Ok(());
                }
                Event::Hunt => "the hunt",
                Event::Range => "the target range",
                Event::Print => "printing",
                Event::OtherVersion => "the other version",
                Event::Sound(_) | Event::Silence(_) | Event::Setting(..) | Event::ChangeKey(_) | Event::UsualKeys => {
                    if let Some(s) = speaker {
                        sounds::obey(&mut s.sounds(), &e);
                    }
                    continue;
                }
            };
            let title = wide(&format!("{TITLE}: {missing} isn't part of this yet"));
            unsafe { SetWindowTextW(window, title.as_ptr()) };
        }
    }
}
