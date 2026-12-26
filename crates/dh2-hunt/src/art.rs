//! The original's pictures of weapons and smoke, and the map of the land.

use crate::overlay::{Image, Overlay};
use dh2_formats::catalog::{Catalog, Resource};
use dh2_formats::pack;
use dh2_formats::texture::TRANSPARENT;
use dh2_menu::picture::Picture;
use dh2_preview::scene::{Any, Scene};
use std::collections::HashMap;
use std::path::PathBuf;

/// The colour that weapon pictures have where one looks through a scope.
const LENS: usize = 249;
/// How many pictures a sequence without any counts as, for the time it takes.
const UNSEEN: usize = 12;

#[derive(Debug, Clone, Copy)]
pub struct Frame {
    pub image: Image,
    /// The pixel that belongs in the middle of the screen.
    pub aim: [f32; 2],
}

pub struct Art {
    folder: PathBuf,
    pub catalog: Catalog,
    sequences: HashMap<String, Vec<Frame>>,
}

/// Reads a picture with what is see-through left out: red, green, blue, alpha.
pub fn cut_out(mut bmp: Vec<u8>) -> Any<(Picture, Vec<u8>)> {
    // Only pictures with a palette have lenses: 8 bits a pixel, and all 256 colours.
    if bmp.len() > 54 + 1024 && bmp[28] == 8 {
        let at = (u32::from_le_bytes([bmp[14], bmp[15], bmp[16], bmp[17]]) as usize).saturating_add(14 + LENS * 4).min(bmp.len());
        if at + 4 <= u32::from_le_bytes([bmp[10], bmp[11], bmp[12], bmp[13]]) as usize && at + 4 <= bmp.len() {
            bmp[at..at + 3].copy_from_slice(&[TRANSPARENT[2], TRANSPARENT[1], TRANSPARENT[0]]);
        }
    }
    let p = Picture::read(&bmp)?;
    let rgba = p.pixels.iter().flat_map(|c| if *c == TRANSPARENT { [0; 4] } else { [c[0], c[1], c[2], 255] }).collect();
    Ok((p, rgba))
}

/// The overlay takes colours that are already darkened by how see-through they are. That has to
/// be done to the light itself, not to the numbers that stand for it.
pub fn fade_edges(rgba: &mut [u8]) {
    for c in rgba.chunks_mut(4).filter(|c| c[3] < 255) {
        let a = (c[3] as f32 / 255.0).powf(1.0 / 2.2);
        (0..3).for_each(|k| c[k] = (c[k] as f32 * a) as u8);
    }
}

impl Art {
    pub fn new(folder: PathBuf, catalog: Catalog) -> Art {
        Art { folder, catalog, sequences: HashMap::new() }
    }

    /// The pictures of a sequence, read the first time it is asked for.
    pub fn sequence(&mut self, o: &mut Overlay, name: &str) -> Any<&[Frame]> {
        if !self.sequences.contains_key(name) {
            let item = format!("Weapon-{name}--3-0");
            if self.catalog.find(&item).is_none() && pack::is_new(&self.folder) {
                // The new version may lack it: the weapon works, and nothing is seen of it.
                let image = o.image(1, 1, &[0; 4]);
                self.sequences.insert(name.into(), vec![Frame { image, aim: [0.0; 2] }; UNSEEN]);
                return Ok(&self.sequences[name]);
            }
            let Some(Resource::Sprite { frames, .. }) = self.catalog.find(&item).map(|i| &i.resource) else {
                return Err(format!("{item} isn't in the catalog").into());
            };
            let mut all: Vec<Frame> = Vec::new();
            for (i, f) in frames.iter().enumerate() {
                let known = frames[..i].iter().position(|g| g.name == f.name).map(|k| all[k].image);
                let image = match known {
                    Some(k) => k,
                    None => {
                        let path = self.folder.join(&f.name);
                        if path.extension().is_some_and(|e| e == "png") {
                            let (w, h, mut rgba) = pack::png(&path)?;
                            fade_edges(&mut rgba);
                            let mut i = o.image(w, h, &rgba);
                            i.fine = true;
                            i
                        } else {
                            let (p, rgba) = pack::file(&path, |d| cut_out(d.to_vec()))?;
                            o.image(p.width as u32, p.height as u32, &rgba)
                        }
                    }
                };
                all.push(Frame { image, aim: f.hot_spot.map(|v| v as f32) });
            }
            if all.is_empty() {
                return Err(format!("{item} has no pictures").into());
            }
            self.sequences.insert(name.into(), all);
        }
        Ok(&self.sequences[name])
    }

    pub fn known(&self, name: &str) -> &[Frame] {
        self.sequences.get(name).map_or(&[], Vec::as_slice)
    }
}

/// Width and height of [`land`].
pub const LAND: usize = 768;

/// The land from above, north at the top: slopes in light and shade, and woods.
pub fn land(s: &Scene, snow: bool) -> Vec<u8> {
    let mut woods = vec![0.0f32; LAND * LAND];
    let cell = 65536.0 / LAND as f32;
    for (_, p) in s.plants.iter().filter(|p| p.1.size > 60.0 && !s.soft_kinds[p.0]) {
        let (x, y) = ((p.pos[0] / cell) as i32, (p.pos[1] / cell) as i32);
        for (dx, dy, w) in [(0, 0, 0.7), (1, 0, 0.35), (-1, 0, 0.35), (0, 1, 0.35), (0, -1, 0.35), (1, 1, 0.15), (-1, 1, 0.15), (1, -1, 0.15), (-1, -1, 0.15)] {
            let (x, y) = (x + dx, y + dy);
            if (0..LAND as i32).contains(&x) && (0..LAND as i32).contains(&y) {
                woods[y as usize * LAND + x as usize] += w;
            }
        }
    }
    let (low, high) = s.heights.iter().fold((f32::MAX, f32::MIN), |(a, b), &h| (a.min(h), b.max(h)));
    let step = ((high - low) / 12.0).max(1.0);
    let at = |x: f32, y: f32| s.ground(x.clamp(0.0, 65000.0), y.clamp(0.0, 65000.0));
    let open = if snow { [214.0, 219.0, 226.0] } else { [176.0, 160.0, 112.0] };
    let wood = if snow { [104.0, 126.0, 118.0] } else { [84.0, 100.0, 58.0] };
    let mut out = Vec::with_capacity(LAND * LAND * 4);
    for row in 0..LAND {
        for x in 0..LAND {
            let y = LAND - 1 - row;
            let (wx, wy) = ((x as f32 + 0.5) * cell, (y as f32 + 0.5) * cell);
            let h = at(wx, wy);
            let slope = [(at(wx + cell, wy) - at(wx - cell, wy)) / (2.0 * cell), (at(wx, wy + cell) - at(wx, wy - cell)) / (2.0 * cell)];
            let light = (1.0 + (slope[0] - slope[1]) * 1.6).clamp(0.55, 1.4);
            let level = |v: f32| (v / step).floor();
            let line = level(h) != level(at(wx + cell, wy)) || level(h) != level(at(wx, wy + cell));
            let k = (woods[y * LAND + x]).min(1.0);
            for c in 0..3 {
                let v = (open[c] + (wood[c] - open[c]) * k) * light * if line { 0.8 } else { 1.0 };
                out.push(v.clamp(0.0, 255.0) as u8);
            }
            out.push(255);
        }
    }
    out
}
