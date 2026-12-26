//! Plants the trees and bushes of a map: the original's 0x43a2e0.
//!
//! A map doesn't store its plants. Every cell has four kinds with a size and a density, and the
//! game rolls dice for them from a seed that the map gives, so the same forest grows every time.

use crate::map::{Map, CELL_SIZE, SIZE};
use crate::trails::Paths;

/// The random numbers of the original's C library.
#[derive(Clone)]
pub struct Rand(pub u32);

impl Rand {
    pub fn roll(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(0x343fd).wrapping_add(0x269ec3);
        self.0 >> 16 & 0x7fff
    }
}

/// How big a kind of plant grows: from the catalog, or none if the texture is missing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Kind {
    pub scale: f32,
    pub min: f32,
    pub max: f32,
    /// Between which heights over still water its ground may be, in feet: see [`crate::pack::Grown`].
    pub wet: Option<[f32; 2]>,
}

/// World units in a foot next to people and trees of the new version.
pub const FOOT: f32 = 4.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Plant {
    pub cell: usize,
    /// Index in [`Map::plants`].
    pub kind: usize,
    /// Position in the cell, 0 to 255.
    pub x: u8,
    pub y: u8,
    /// In world units, of which a foot is 8, for 128 pixels of its picture: see
    /// [`Plant::width_and_height`]. The original stores a mirrored plant as a negative size.
    pub size: f32,
    pub mirrored: bool,
    /// Different for every plant, for swaying and shading.
    pub variation: u8,
}

impl Plant {
    /// Size of the plant's whole picture in the world (0x43c0b0 traces shots against this).
    pub fn width_and_height(&self, picture: (u32, u32)) -> [f32; 2] {
        [picture.0 as f32 * self.size / 128.0, picture.1 as f32 * self.size / 128.0]
    }

    pub fn position(&self) -> [f32; 2] {
        [(self.cell % SIZE) as f32 * CELL_SIZE + self.x as f32, (self.cell / SIZE) as f32 * CELL_SIZE + self.y as f32]
    }
}

/// The game's setting for the amount of plants, unless changed. 7 plants everything.
pub const DETAIL: u32 = 5;

/// Nothing grows this near the edge of a trail, in world units.
const CLEAR: f32 = 9.0;

/// Plants a map with a given setting for the amount. The map
/// must be the one from [`Map::as_played`], as the dice go cell by cell.
pub fn plant(map: &Map, kinds: &[Option<Kind>], detail: u32) -> Vec<Plant> {
    let mut rand = Rand(map.property("DH2-MapRandom").and_then(|s| s.trim().parse().ok()).unwrap_or(0));
    let mut all = Vec::new();
    let paths = Paths::new(&map.trails);
    for (cell, c) in map.cells.iter().enumerate() {
        let more = map.more.get(cell).into_iter().flat_map(|m| m.iter().zip(map.times)).flat_map(|(p, n)| (0..n).map(move |i| (p, i > 0)));
        for (p, again) in c.plants.iter().take((detail >> 1) as usize + 1).map(|p| (p, false)).chain(more) {
            // An even setting leaves out every other plant.
            if detail & 1 == 0 && rand.roll() & 1 != 0 {
                continue;
            }
            let Some(kind) = usize::try_from(p.kind).ok().and_then(|k| *kinds.get(k)?) else { continue };
            if rand.roll() & 0xff >= p.density as u32 {
                continue;
            }
            // Worked out in double precision, as the original's floating point unit does.
            let [scale, min, max] = [kind.scale, kind.min, kind.max].map(f64::from);
            let size = (((max - min) * p.size as f64 * 0.003921569_f32 as f64 + min) * 8.0 * scale) as f32;
            if size == 0.0 {
                continue;
            }
            // The second one of a kind is not as large as the first.
            let size = if again { size * (0.62 + rand.roll() as f32 / 32768.0 * 0.5) } else { size };
            let (x, y) = (rand.roll() as u8, rand.roll() as u8);
            let mirrored = rand.roll() & 1 != 0;
            let variation = rand.roll() as u8;
            let one = Plant { cell, kind: p.kind as usize, x, y, size, mirrored, variation };
            if let (Some(level), Some([low, high])) = (map.water, kind.wet) {
                let over = (map.ground(one.position()) - level) / FOOT;
                if !(low..=high).contains(&over) {
                    continue;
                }
            }
            // Trails stay free.
            if map.trails.is_empty() || paths.away(one.position()) > CLEAR {
                all.push(one);
            }
        }
    }
    all
}

#[cfg(test)]
mod tests {
    #[test]
    fn random_numbers_are_the_c_librarys() {
        let mut r = super::Rand(1);
        assert_eq!([r.roll(), r.roll(), r.roll()], [41, 18467, 6334]);
    }
}
