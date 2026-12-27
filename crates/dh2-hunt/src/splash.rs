//! The picture that fills the window from the first moment, while the game is still loading. Until
//! the graphics card is ready Windows itself draws it; a window without anything in it is white.

use dh2_formats::pack;
use dh2_preview::scene::Any;
use std::path::Path;
use std::time::{Duration, Instant};
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::window::Window;

use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::Graphics::Dwm::{DWMWA_CLOAK, DwmSetWindowAttribute};
use windows_sys::Win32::Graphics::Gdi::{BI_RGB, BITMAPINFO, BITMAPINFOHEADER, DIB_RGB_COLORS, GdiFlush, GetDC, ReleaseDC, SRCCOPY, StretchDIBits};
use windows_sys::Win32::UI::WindowsAndMessaging::DisableProcessWindowsGhosting;

/// How long it stays, however fast the computer is.
const STAYS: Duration = Duration::from_millis(2600);

/// Where the buck is in the picture: left, top, right and bottom, as parts of it. It stays whole.
const BUCK: [f32; 4] = [0.515, 0.10, 0.83, 0.80];
/// Nobody sees less of the picture than this, across and down. Narrower windows get dark edges.
const LEAST: [f32; 2] = [0.62, 0.74];
/// The color of those edges.
const DARK: [u8; 3] = [16, 12, 8];

pub struct Splash {
    pub size: (u32, u32),
    /// Red, green, blue and 255, from the upper left on.
    pub pixels: Vec<u8>,
    since: Instant,
}

/// A picture of a file: its size, and red, green, blue and how solid it is.
type Pixels = (usize, usize, Vec<u8>);

fn jpeg(file: &Path) -> Any<Pixels> {
    use zune_jpeg::zune_core::{bytestream::ZCursor, colorspace::ColorSpace, options::DecoderOptions};
    let options = DecoderOptions::default().jpeg_set_out_colorspace(ColorSpace::RGBA);
    let mut d = zune_jpeg::JpegDecoder::new_with_options(ZCursor::new(std::fs::read(file)?), options);
    let all = d.decode()?;
    let (w, h) = d.dimensions().ok_or("no picture")?;
    Ok((w, h, all))
}

/// Which part of the picture a window of this shape shows (left, top, width, height, as parts of
/// it), and where in the window that is (the same, in pixels).
fn layout(w: f32, h: f32, shape: f32) -> ([f32; 4], [f32; 4]) {
    let (wide, high) = ((w / h / shape).min(1.0), (shape / (w / h)).min(1.0));
    let (part, seen) = if wide < LEAST[0] {
        let high = w / LEAST[0] / shape;
        ([LEAST[0], 1.0], [0.0, (h - high) / 2.0, w, high])
    } else if high < LEAST[1] {
        let wide = h / LEAST[1] * shape;
        ([1.0, LEAST[1]], [(w - wide) / 2.0, 0.0, wide, h])
    } else {
        ([wide, high], [0.0, 0.0, w, h])
    };
    // The buck is at the right, and the title has the room at the left.
    let x = (BUCK[2] + 0.03 - part[0]).max(0.0).min(1.0 - part[0]);
    let y = (BUCK[1] - 0.04).min(1.0 - part[1]).max(0.0);
    ([x, y, part[0], part[1]], seen)
}

/// Draws a part of a picture into a rectangle, blending by how solid it is. Each pixel is the mean
/// of what it covers, so that it stays sharp and calm at every size.
fn draw(out: &mut [u8], size: (usize, usize), (w, h, from): &Pixels, part: [f32; 4], to: [f32; 4]) {
    // For each pixel along one side: the first one of the picture, and how much of it and its followers.
    let weights = |begin: f32, long: f32, many: usize, at: f32, len: f32, room: usize| -> Vec<(usize, usize, Vec<f32>)> {
        let (first, last) = (at.round().max(0.0) as usize, ((at + len).round() as usize).min(room));
        let step = long / len;
        let reach = step.max(1.0);
        (first..last).map(|i| {
            let middle = begin + (i as f32 + 0.5 - at) * step - 0.5;
            let a = (middle - reach).ceil().max(0.0) as usize;
            let b = ((middle + reach).floor().max(0.0) as usize).min(many - 1);
            let mut all: Vec<f32> = (a..=b.max(a)).map(|k| (1.0 - (k as f32 - middle).abs() / reach).max(0.0)).collect();
            let sum: f32 = all.iter().sum();
            if sum > 0.0 { all.iter_mut().for_each(|v| *v /= sum) } else { all = vec![1.0] }
            (i, a.min(many - 1), all)
        }).collect()
    };
    let across = weights(part[0] * *w as f32, part[2] * *w as f32, *w, to[0], to[2], size.0);
    let down = weights(part[1] * *h as f32, part[3] * *h as f32, *h, to[1], to[3], size.1);
    if across.is_empty() || down.is_empty() {
        return;
    }
    let left = across[0].0;
    // Several rows at a time, on several threads.
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get().min(8));
    let rows = down.len().div_ceil(threads);
    let line = size.0 * 4;
    let top = down[0].0;
    let area = &mut out[top * line..(top + down.len()) * line];
    std::thread::scope(|s| {
        for (area, down) in area.chunks_mut(rows * line).zip(down.chunks(rows)) {
            let across = &across;
            s.spawn(move || {
                let mut sums = vec![0.0f32; w * 4];
                for (row, (_, a, parts)) in area.chunks_mut(line).zip(down) {
                    sums.fill(0.0);
                    for (k, part) in parts.iter().enumerate() {
                        let y = (a + k).min(h - 1);
                        for (p, s) in from[y * w * 4..(y + 1) * w * 4].chunks_exact(4).zip(sums.chunks_exact_mut(4)) {
                            let solid = p[3] as f32 / 255.0 * part;
                            for c in 0..3 {
                                s[c] += p[c] as f32 * solid;
                            }
                            s[3] += solid;
                        }
                    }
                    for (p, (_, a, parts)) in row[left * 4..].chunks_exact_mut(4).zip(across) {
                        let mut c = [0.0f32; 4];
                        for (k, part) in parts.iter().enumerate() {
                            let x = (a + k).min(w - 1) * 4;
                            for i in 0..4 {
                                c[i] += sums[x + i] * part;
                            }
                        }
                        for i in 0..3 {
                            p[i] = (c[i] + p[i] as f32 * (1.0 - c[3])).round().clamp(0.0, 255.0) as u8;
                        }
                    }
                }
            });
        }
    });
}

impl Splash {
    /// The picture of a version for a window of this size: our own, or the original's from the
    /// player's copy.
    pub fn new(dir: &Path, size: (u32, u32)) -> Splash {
        let (w, h) = (size.0.max(1) as usize, size.1.max(1) as usize);
        let new = pack::is_new(dir);
        let mut pixels: Vec<u8> = if new { [DARK[0], DARK[1], DARK[2], 255] } else { [0, 0, 0, 255] }.repeat(w * h);
        let done = if new { own(&mut pixels, (w, h), dir) } else { original(&mut pixels, (w, h), dir) };
        // Without it the window is dark, and the game starts all the same.
        if let Err(e) = done {
            eprintln!("The first picture can't be shown: {e}");
        }
        Splash { size: (w as u32, h as u32), pixels, since: Instant::now() }
    }

    /// Shows a window that is still hidden, with the picture in it from the first moment.
    pub fn show(window: &Window, dir: &Path) -> Splash {
        let s = Splash::new(dir, window.inner_size().into());
        let Some(own) = handle(window) else {
            window.set_visible(true);
            return s;
        };
        let cloak = |on: i32| unsafe { DwmSetWindowAttribute(own, DWMWA_CLOAK as u32, (&raw const on).cast(), 4) };
        // While it loads it doesn't answer, and Windows would soon put a pale copy over it.
        unsafe { DisableProcessWindowsGhosting() };
        cloak(1);
        window.set_visible(true);
        s.paint(window);
        cloak(0);
        // It may have got another size when it appeared.
        let now: (u32, u32) = window.inner_size().into();
        if now != s.size && now.0 > 0 && now.1 > 0 {
            let s = Splash { since: s.since, ..Splash::new(dir, now) };
            s.paint(window);
            return s;
        }
        s
    }

    fn paint(&self, window: &Window) {
        let Some(own) = handle(window) else { return };
        let (w, h) = (self.size.0 as i32, self.size.1 as i32);
        let turned: Vec<u8> = self.pixels.chunks_exact(4).flat_map(|p| [p[2], p[1], p[0], 0]).collect();
        let head = BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, biCompression: BI_RGB, biSizeImage: 0, biXPelsPerMeter: 0, biYPelsPerMeter: 0, biClrUsed: 0, biClrImportant: 0 };
        let about = BITMAPINFO { bmiHeader: head, bmiColors: [Default::default()] };
        // SAFETY: the window is there, and the pixels are as many as the header says.
        unsafe {
            let dc = GetDC(own);
            StretchDIBits(dc, 0, 0, w, h, 0, 0, w, h, turned.as_ptr().cast(), &about, DIB_RGB_COLORS, SRCCOPY);
            GdiFlush();
            ReleaseDC(own, dc);
        }
    }

    /// How many seconds more it should be seen.
    pub fn left(&self) -> f32 {
        STAYS.saturating_sub(self.since.elapsed()).as_secs_f32()
    }
}

fn handle(window: &Window) -> Option<HWND> {
    match window.window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(h) => Some(h.hwnd.get() as HWND),
        _ => None,
    }
}

fn own(out: &mut [u8], size: (usize, usize), dir: &Path) -> Any<()> {
    let picture = jpeg(&dir.join("splash.jpg"))?;
    let (part, seen) = layout(size.0 as f32, size.1 as f32, picture.0 as f32 / picture.1 as f32);
    draw(out, size, &picture, part, seen);
    let (w, h, title) = pack::png(&dir.join("splash-title.png"))?;
    let title = (w as usize, h as usize, title);
    // Between the left edge and the antlers.
    let antlers = (BUCK[0] - part[0]) / part[2];
    let edge = 0.035;
    let wide = (antlers - edge * 1.5).min(0.42) * seen[2];
    let high = wide * h as f32 / w as f32;
    draw(out, size, &title, [0.0, 0.0, 1.0, 1.0], [seen[0] + edge * seen[2], seen[1] + 0.05 * seen[3], wide, high]);
    Ok(())
}

fn original(out: &mut [u8], size: (usize, usize), dir: &Path) -> Any<()> {
    let p = dh2_menu::picture::Picture::read(&std::fs::read(dir.join("splash.bmp"))?)?;
    let [w, h] = p.size();
    let k = (size.0 as f32 / 640.0).min(size.1 as f32 / 480.0);
    let to = [(size.0 as f32 - 640.0 * k) / 2.0, (size.1 as f32 - 480.0 * k) / 2.0, 640.0 * k, 480.0 * k];
    draw(out, size, &(w as usize, h as usize, crate::game::rgba(&p)), [0.0, 0.0, 1.0, 1.0], to);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_buck_stays_whole_on_every_screen() {
        for (w, h) in [(1920, 1080), (1920, 1200), (1280, 1024), (1024, 768), (640, 480), (2560, 1080), (3440, 1440), (5120, 1440), (1080, 1920), (3840, 2160)] {
            let (part, seen) = layout(w as f32, h as f32, 16.0 / 9.0);
            assert!(part[0] <= BUCK[0] - 0.2 && part[1] <= BUCK[1], "{w} {h} {part:?}");
            assert!(part[0] + part[2] >= BUCK[2] && part[1] + part[3] >= BUCK[3], "{w} {h} {part:?}");
            assert!(part[0] >= 0.0 && part[1] >= 0.0 && part[0] + part[2] < 1.001 && part[1] + part[3] < 1.001);
            // Not stretched.
            let shape = part[2] / part[3] * 16.0 / 9.0;
            assert!((shape / (seen[2] / seen[3]) - 1.0).abs() < 0.01, "{w} {h} {shape} {seen:?}");
        }
    }

    #[test]
    fn a_picture_keeps_its_colors_at_another_size() {
        let from = (4, 4, [200, 100, 50, 255].repeat(16));
        for n in [1, 3, 4, 9] {
            let mut out = [0, 0, 0, 255].repeat(n * n);
            draw(&mut out, (n, n), &from, [0.0, 0.0, 1.0, 1.0], [0.0, 0.0, n as f32, n as f32]);
            assert_eq!(out, [200, 100, 50, 255].repeat(n * n));
        }
    }
}
