//! `*.gmx`: hunting areas.
//!
//! A map is 256 x 256 cells. The file is a list of chunks, read by SMap::Serialize (0x436bf0).

use crate::read::{Reader, Result};
use crate::trails::Trail;

/// Cells along each side.
pub const SIZE: usize = 256;
const CELLS: usize = SIZE * SIZE;
/// World units in a foot.
pub const HEIGHT_SCALE: f32 = 8.0;
/// Width of a cell in the units of object positions.
pub const CELL_SIZE: f32 = 256.0;

/// One of the four kinds of plant that may grow in a cell: see [`crate::forest`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlantChance {
    /// Index in [`Map::plants`].
    pub kind: i16,
    /// From the kind's smallest size at 0 to its largest at 255.
    pub size: u8,
    /// How likely it is, out of 256.
    pub density: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cell {
    pub plants: [PlantChance; 4],
    /// Texture position of the ground's corners: this one, the next column's, the next
    /// column and row's, the next row's.
    pub uv: [[u8; 2]; 4],
    /// Index in [`Map::textures`].
    pub texture: i16,
}

/// Something standing on the map: a tree, a fence, the truck.
#[derive(Debug, Clone, PartialEq)]
pub struct Object {
    /// Catalog name of its model.
    pub name: String,
    pub position: [f32; 2],
    /// In radians.
    pub angle: f32,
    pub height: f32,
    pub scale: f32,
    pub flags: u8,
    /// Not worked out yet: number, byte, two numbers, number.
    pub unknown: (u32, u8, [u32; 2], u16),
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Map {
    /// Name, one byte of meaning unknown, value. `DH2-MapName` and so on.
    pub properties: Vec<(String, u8, String)>,
    /// Height of each cell's first corner: in feet in the file.
    pub heights: Vec<f32>,
    pub cells: Vec<Cell>,
    pub objects: Vec<Object>,
    /// Catalog names of the ground's textures and of the plants.
    pub textures: Vec<String>,
    pub plants: Vec<String>,
    /// Only maps of the new version have these: four more plants for each cell, or none, and trails.
    pub more: Vec<[PlantChance; 4]>,
    /// How often the dice are rolled for each of those four.
    pub times: [u8; 4],
    pub trails: Vec<Trail>,
    /// How high still water stands, in the units of the heights. Only swamps have any.
    pub water: Option<f32>,
}

impl Map {
    pub fn property(&self, name: &str) -> Option<&str> {
        self.properties.iter().find(|p| p.0 == name).map(|p| p.2.as_str())
    }

    /// The height of the ground as the new version shows it: a cubic B-spline over the cells' corners.
    pub fn ground(&self, p: [f32; 2]) -> f32 {
        ground(&self.heights, p)
    }

    /// The map as the game plays it (0x436bf0 and 0x436015): rows the other way up, heights in
    /// world units, and the edge raised into a wall of hills.
    pub fn as_played(mut self) -> Map {
        for y in 0..SIZE / 2 {
            for x in 0..SIZE {
                let (a, b) = (y * SIZE + x, (SIZE - 1 - y) * SIZE + x);
                self.heights.swap(a, b);
                self.cells.swap(a, b);
                if !self.more.is_empty() {
                    self.more.swap(a, b);
                }
            }
        }
        for h in &mut self.heights {
            *h *= HEIGHT_SCALE;
        }
        self.water = self.water.map(|w| w * HEIGHT_SCALE);
        let mut rise = 0.0_f32;
        for near in (0..10).rev() {
            let far = SIZE - 1 - near;
            rise += rise * 0.05 + 64.0;
            for i in 0..SIZE {
                for at in [i * SIZE + near, i * SIZE + far, near * SIZE + i, far * SIZE + i] {
                    self.heights[at] += rise;
                }
            }
        }
        for c in &mut self.cells {
            let u = c.uv[0][0];
            c.uv[0][0] = c.uv[3][0];
            c.uv[3][0] = u;
        }
        for o in &mut self.objects {
            o.position[1] = 65536.0 - o.position[1];
        }
        self.trails.iter_mut().flat_map(|t| &mut t.points).for_each(|p| p[1] = 65536.0 - p[1]);
        self
    }
}

/// The same from the heights alone.
pub fn ground(heights: &[f32], [x, y]: [f32; 2]) -> f32 {
    let at = |x: i32, y: i32| heights[y.clamp(0, SIZE as i32 - 1) as usize * SIZE + x.clamp(0, SIZE as i32 - 1) as usize];
    let (x, y) = (x / CELL_SIZE, y / CELL_SIZE);
    let (wx, wy) = (spline(x.fract()), spline(y.fract()));
    wy.iter().enumerate().flat_map(|(j, b)| wx.iter().enumerate().map(move |(i, a)| at(x as i32 + i as i32 - 1, y as i32 + j as i32 - 1) * a * b)).sum()
}

/// How much each of the four corners around a place counts, for a cubic B-spline: slightly softer than
/// the original's ground, and it never overshoots.
pub fn spline(f: f32) -> [f32; 4] {
    let g = 1.0 - f;
    [g * g * g / 6.0, (3.0 * f * f * f - 6.0 * f * f + 4.0) / 6.0, (3.0 * g * g * g - 6.0 * g * g + 4.0) / 6.0, f * f * f / 6.0]
}

fn names(r: &mut Reader) -> Result<Vec<String>> {
    (0..r.count(2)?)
        .map(|_| {
            let n = r.u16()? as usize;
            r.text(n)
        })
        .collect()
}

pub fn read(data: &[u8]) -> Result<Map> {
    let mut r = Reader::new(data);
    r.magic(b"SMAP")?;
    r.bytes(2)?; // version 1.0, which the game doesn't check
    let chunks = r.u32()?;
    let start = r.u32()? as usize;
    r.seek(start)?;
    let mut m = Map::default();
    for _ in 0..chunks {
        let kind = r.u8()?;
        r.u8()?;
        // The chunk's length. The game reads and ignores it, and it is slightly off for the
        // chunks with text in them.
        r.u32()?;
        match kind {
            1 => {
                for _ in 0..r.count(5)? {
                    let (nk, b, nv) = (r.u16()? as usize, r.u8()?, r.u16()? as usize);
                    m.properties.push((r.text(nk)?, b, r.text(nv)?));
                }
            }
            2 => m.heights = (0..CELLS).map(|_| r.f32()).collect::<Result<_>>()?,
            3 => {
                m.cells.reserve(CELLS);
                for _ in 0..CELLS {
                    let mut plants = [PlantChance { kind: 0, size: 0, density: 0 }; 4];
                    let mut uv = [[0; 2]; 4];
                    for (p, uv) in plants.iter_mut().zip(&mut uv) {
                        *p = PlantChance { kind: r.u16()? as i16, size: r.u8()?, density: r.u8()? };
                        *uv = [r.u8()?, r.u8()?];
                    }
                    // How many plants there are, which only the game fills in.
                    if r.u8()? != 0 {
                        return r.fail("a cell has plants already");
                    }
                    m.cells.push(Cell { plants, uv, texture: r.u16()? as i16 });
                }
                r.bytes(CELLS)?; // zero in every map
            }
            4 => {
                r.bytes(CELLS)?; // left-over memory in every map
            }
            5 => {
                for _ in 0..r.count(2)? {
                    let n = r.u16()? as usize;
                    m.objects.push(Object {
                        name: r.text(n)?,
                        position: [r.f32()?, r.f32()?],
                        angle: r.f32()?,
                        height: r.f32()?,
                        scale: r.f32()?,
                        flags: r.u8()?,
                        unknown: (r.u32()?, r.u8()?, [r.u32()?, r.u32()?], r.u16()?),
                    });
                }
            }
            6 => {
                m.textures = names(&mut r)?;
                m.plants = names(&mut r)?;
            }
            7 => {
                m.times = [r.u8()?, r.u8()?, r.u8()?, r.u8()?];
                m.more.reserve(CELLS);
                for _ in 0..CELLS {
                    let mut plants = [PlantChance { kind: 0, size: 0, density: 0 }; 4];
                    for p in &mut plants {
                        *p = PlantChance { kind: r.u8()? as i16, size: r.u8()?, density: r.u8()? };
                    }
                    m.more.push(plants);
                }
            }
            8 => {
                for _ in 0..r.count(6)? {
                    let half = r.f32()?;
                    let points = (0..r.count(8)?).map(|_| Ok([r.f32()?, r.f32()?])).collect::<Result<Vec<_>>>()?;
                    if points.len() < 3 || points.iter().flatten().any(|v| !v.is_finite()) {
                        return r.fail("a trail is damaged");
                    }
                    m.trails.push(Trail { half, points });
                }
            }
            9 => {
                let level = r.f32()?;
                if !level.is_finite() {
                    return r.fail("the water is damaged");
                }
                m.water = Some(level);
            }
            _ => return r.fail(format!("unknown chunk {kind}")),
        }
    }
    r.end()?;
    Ok(m)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A flat map with one property, one object and one plant.
    pub fn sample() -> Vec<u8> {
        let mut d = b"SMAP\x01\0".to_vec();
        let text = |d: &mut Vec<u8>, s: &str| {
            d.extend((s.len() as u16).to_le_bytes());
            d.extend(s.as_bytes());
        };
        d.extend(6u32.to_le_bytes());
        d.extend(14u32.to_le_bytes());
        let chunk = |d: &mut Vec<u8>, kind: u8| d.extend([kind, 0, 0, 0, 0, 0]);
        chunk(&mut d, 1);
        d.extend(1u32.to_le_bytes());
        d.extend([13, 0, 0, 1, 0]);
        d.extend(b"DH2-MapRandom7");
        chunk(&mut d, 2);
        for i in 0..CELLS {
            d.extend(((i / SIZE) as f32).to_le_bytes());
        }
        chunk(&mut d, 3);
        for _ in 0..CELLS {
            for uv in [[0, 0], [1, 0], [1, 1], [0, 1]] {
                d.extend([0, 0, 128, 255, uv[0], uv[1]]);
            }
            d.extend([0, 0, 0]);
        }
        d.extend(vec![0; CELLS]);
        chunk(&mut d, 4);
        d.extend(vec![9; CELLS]);
        chunk(&mut d, 5);
        d.extend(1u32.to_le_bytes());
        text(&mut d, "Truck");
        for v in [100.0f32, 200.0, 0.5, 0.0, 1.2] {
            d.extend(v.to_le_bytes());
        }
        d.extend([0x81; 16]);
        chunk(&mut d, 6);
        for name in ["Grass", "Tree"] {
            d.extend(1u32.to_le_bytes());
            text(&mut d, name);
        }
        d
    }

    #[test]
    fn reads_a_map_as_the_game_plays_it() {
        let m = read(&sample()).unwrap();
        assert_eq!(m.property("DH2-MapRandom"), Some("7"));
        assert_eq!((m.objects[0].name.as_str(), m.objects[0].scale), ("Truck", 1.2));
        assert_eq!((m.textures[0].as_str(), m.plants[0].as_str()), ("Grass", "Tree"));
        let m = m.as_played();
        assert_eq!(m.objects[0].position, [100.0, 65336.0]);
        // The middle is only scaled; the first row of hills adds 64.
        assert_eq!(m.heights[128 * SIZE + 128], 127.0 * 8.0);
        assert_eq!(m.heights[128 * SIZE + 9], 127.0 * 8.0 + 64.0);
    }

    #[test]
    fn refuses_a_damaged_map() {
        let mut d = sample();
        d.push(0);
        assert!(read(&d).is_err());
        d.truncate(d.len() - 9);
        assert!(read(&d).is_err());
        assert!(read(b"SMOP").is_err());
    }

    #[test]
    fn plants_the_same_forest_every_time() {
        use crate::forest::{plant, Kind};
        let m = read(&sample()).unwrap().as_played();
        let kinds = [Some(Kind { scale: 1.0, min: 9.0, max: 19.0, wet: None })];
        let all = plant(&m, &kinds, 5);
        assert_eq!(all, plant(&m, &kinds, 5));
        // Three of the four kinds at this setting, nearly always.
        assert!((195_000..CELLS * 3).contains(&all.len()), "{}", all.len());
        assert!((all[0].size - (9.0 + 10.0 * 128.0 / 255.0) * 8.0).abs() < 0.001);
        assert!(plant(&m, &[None], 5).is_empty());
    }
}
