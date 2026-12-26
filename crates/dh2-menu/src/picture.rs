//! The menus' pictures and the 640x480 picture they are drawn on.
//!
//! Sizes and places are in the original's pixels. New pictures may have more than one pixel for
//! each of those, across and down: their `scale`.

use dh2_formats::read::{Reader, Result};
use dh2_formats::texture::TRANSPARENT;

pub type Rect = [i32; 4];

pub fn contains(r: Rect, x: i32, y: i32) -> bool {
    x >= r[0] && x < r[2] && y >= r[1] && y < r[3]
}

pub fn shifted(r: Rect, x: i32, y: i32) -> Rect {
    [r[0] + x, r[1] + y, r[2] + x, r[3] + y]
}

/// The top row first.
#[derive(Debug, Clone, PartialEq)]
pub struct Picture {
    pub width: i32,
    pub height: i32,
    pub scale: i32,
    /// Red, green, blue.
    pub pixels: Vec<[u8; 3]>,
    /// How much of each pixel is there, up to 255. Without it, magenta isn't there.
    pub alpha: Option<Vec<u8>>,
}

impl Picture {
    pub fn new(width: i32, height: i32) -> Picture {
        Picture::scaled(width, height, 1)
    }

    pub fn scaled(width: i32, height: i32, scale: i32) -> Picture {
        Picture { width, height, scale, pixels: vec![[0; 3]; (width * height * scale * scale) as usize], alpha: None }
    }

    /// From red, green, blue and alpha. `size` is in pixels.
    pub fn from_rgba(size: [u32; 2], rgba: &[u8], scale: i32) -> Picture {
        let [width, height] = size.map(|n| n as i32 / scale);
        // A row or column that isn't a whole pixel of the original is left out.
        let row = size[0] as usize * 4;
        let across = (width * scale) as usize * 4;
        let used = || rgba.chunks(row).take((height * scale) as usize).flat_map(|r| r[..across].chunks(4));
        let pixels = used().map(|c| [c[0], c[1], c[2]]).collect();
        Picture { width, height, scale, pixels, alpha: Some(used().map(|c| c[3]).collect()) }
    }

    /// How many pixels it really has, across and down.
    pub fn size(&self) -> [i32; 2] {
        [self.width * self.scale, self.height * self.scale]
    }

    /// Reads a BMP with 256 colours or 24 bits, which is all the game has.
    pub fn read(data: &[u8]) -> Result<Picture> {
        let mut r = Reader::new(data);
        if r.bytes(2)? != b"BM" {
            return r.fail("not a BMP");
        }
        r.bytes(8)?;
        let start = r.u32()? as usize;
        let header = r.u32()? as usize;
        let (width, height) = (r.u32()? as i32, r.u32()? as i32);
        r.u16()?;
        let bits = r.u16()?;
        let packed = r.u32()?;
        if packed != 0 || !(1..=4096).contains(&width) || !(1..=4096).contains(&height) || !matches!(bits, 8 | 24) {
            return r.fail(format!("a {width}x{height} BMP of {bits} bits, kind {packed}, isn't one of the game's"));
        }
        let mut palette = [[0; 3]; 256];
        if bits == 8 {
            r.seek(14 + header)?;
            let n = start.saturating_sub(14 + header) / 4;
            for p in palette.iter_mut().take(n) {
                let c = r.bytes(4)?;
                *p = [c[2], c[1], c[0]];
            }
        }
        r.seek(start)?;
        let step = bits as usize / 8;
        let row = (width as usize * step).next_multiple_of(4);
        let rows = r.bytes(row * height as usize)?;
        let mut pixels = Vec::with_capacity((width * height) as usize);
        for row in rows.chunks(row).rev() {
            pixels.extend(row[..width as usize * step].chunks(step).map(|c| match c {
                [i] => palette[*i as usize],
                _ => [c[2], c[1], c[0]],
            }));
        }
        Ok(Picture { width, height, scale: 1, pixels, alpha: None })
    }

    /// One of its real pixels.
    pub fn at(&self, x: i32, y: i32) -> [u8; 3] {
        self.pixels[(y * self.width * self.scale + x) as usize]
    }

    /// Changes one of its real pixels.
    pub fn set(&mut self, x: i32, y: i32, c: [u8; 3]) {
        let [w, h] = self.size();
        if (0..w).contains(&x) && (0..h).contains(&y) {
            self.pixels[(y * w + x) as usize] = c;
        }
    }

    /// How much of one of its real pixels is there.
    pub fn alpha(&self, x: i32, y: i32) -> u8 {
        match &self.alpha {
            Some(a) => a[(y * self.width * self.scale + x) as usize],
            None if self.at(x, y) == TRANSPARENT => 0,
            None => 255,
        }
    }

    pub fn fill(&mut self, r: Rect, c: [u8; 3]) {
        let [w, h] = self.size();
        let r = r.map(|n| n * self.scale);
        for y in r[1].max(0)..r[3].min(h) {
            for x in r[0].max(0)..r[2].min(w) {
                self.set(x, y, c);
            }
        }
    }

    /// Draws part of a picture into a rectangle, stretched to fit.
    pub fn draw(&mut self, p: &Picture, from: Rect, to: Rect) {
        self.draw_pixels(p, from.map(|n| n * p.scale), to.map(|n| n * self.scale));
    }

    /// The same with both rectangles in real pixels.
    pub fn draw_pixels(&mut self, p: &Picture, from: Rect, to: Rect) {
        let [w, h] = self.size();
        let (fw, fh) = (from[2] - from[0], from[3] - from[1]);
        let (tw, th) = (to[2] - to[0], to[3] - to[1]);
        for y in to[1].max(0)..to[3].min(h) {
            let sy = from[1] + (y - to[1]) * fh / th;
            for x in to[0].max(0)..to[2].min(w) {
                let sx = from[0] + (x - to[0]) * fw / tw;
                let (c, a) = (p.at(sx, sy), p.alpha(sx, sy) as u32);
                let old = self.at(x, y);
                // Nothing mixes with a place where there is nothing yet.
                if a == 255 || a > 127 && old == TRANSPARENT {
                    self.set(x, y, c);
                } else if a > 0 && old != TRANSPARENT {
                    self.set(x, y, [0, 1, 2].map(|k| ((c[k] as u32 * a + old[k] as u32 * (255 - a) + 127) / 255) as u8));
                }
            }
        }
    }

    pub fn whole(&self) -> Rect {
        [0, 0, self.width, self.height]
    }

    pub fn write_png(&self, path: &std::path::Path) -> std::result::Result<(), Box<dyn std::error::Error>> {
        let file = std::io::BufWriter::new(std::fs::File::create(path)?);
        let mut e = png::Encoder::new(file, self.size()[0] as u32, self.size()[1] as u32);
        e.set_color(png::ColorType::Rgb);
        e.write_header()?.write_image_data(self.pixels.as_flattened())?;
        Ok(())
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// A 24-bit BMP.
    pub fn bmp(p: &Picture) -> Vec<u8> {
        let mut d = b"BM\0\0\0\0\0\0\0\0\x36\0\0\0\x28\0\0\0".to_vec();
        d.extend_from_slice(&p.width.to_le_bytes());
        d.extend_from_slice(&p.height.to_le_bytes());
        d.extend_from_slice(&[1, 0, 24, 0]);
        d.resize(54, 0);
        for y in (0..p.height).rev() {
            for x in 0..p.width {
                let c = p.at(x, y);
                d.extend_from_slice(&[c[2], c[1], c[0]]);
            }
            while (d.len() - 54) % 4 != 0 {
                d.push(0);
            }
        }
        d
    }

    #[test]
    fn reads_and_draws() {
        let mut p = Picture::new(3, 2);
        p.set(0, 0, [1, 2, 3]);
        p.set(2, 1, TRANSPARENT);
        assert_eq!(Picture::read(&bmp(&p)).unwrap(), p);
        let mut to = Picture::new(8, 8);
        to.fill([0, 0, 8, 8], [9; 3]);
        to.draw(&p, p.whole(), [1, 1, 7, 5]);
        assert_eq!((to.at(2, 2), to.at(3, 1), to.at(6, 4), to.at(0, 0)), ([1, 2, 3], [0; 3], [9; 3], [9; 3]));
        to.draw(&p, p.whole(), [-1, -1, 2, 1]);
        assert_eq!(to.at(0, 0), [0; 3]);
    }

    #[test]
    fn sharper_pictures_take_the_same_room() {
        // 2x1 of the original's pixels, with a row to spare.
        let rgba: Vec<u8> = (0..12).flat_map(|i| [i * 10, 0, 0, if i == 1 { 128 } else { 255 }]).collect();
        let p = Picture::from_rgba([4, 3], &rgba, 2);
        assert_eq!((p.width, p.height, p.size()), (2, 1, [4, 2]));
        let mut to = Picture::scaled(3, 2, 2);
        to.fill([0, 0, 3, 2], [0, 0, 200]);
        to.draw(&p, p.whole(), [1, 1, 3, 2]);
        assert_eq!((to.at(1, 2), to.at(2, 2), to.at(3, 2), to.at(5, 3)), ([0, 0, 200], [0; 3], [5, 0, 100], [70, 0, 0]));
        let mut nothing = Picture::new(2, 1);
        nothing.fill([0, 0, 2, 1], TRANSPARENT);
        nothing.draw(&p, p.whole(), [0, 0, 2, 1]);
        assert_eq!(nothing.at(0, 0), [0; 3]);
    }
}
