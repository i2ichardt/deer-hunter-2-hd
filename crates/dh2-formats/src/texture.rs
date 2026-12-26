//! `Resources/*.mip`: pictures one after another, each in several sizes.

use crate::read::{Reader, Result};

/// The transparent colour of trees, animals and other cut-outs is pure magenta.
pub const TRANSPARENT: [u8; 3] = [255, 0, 255];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Texture {
    pub width: u32,
    pub height: u32,
    /// Red, green, blue.
    pub palette: Vec<[u8; 3]>,
    /// One palette index a pixel, from full size down to 2x2. The bottom row comes first.
    pub levels: Vec<Vec<u8>>,
    /// Our own pictures aren't limited to a palette: red, green, blue, alpha, top row first. Then
    /// there are no palette and levels.
    pub direct: Option<Vec<u8>>,
}

impl Texture {
    fn read(r: &mut Reader) -> Result<Texture> {
        let (width, height, levels, size) = (r.u32()?, r.u32()?, r.u32()?, r.u32()?);
        if !(1..=4096).contains(&width) || !(1..=4096).contains(&height) || !(1..=12).contains(&levels) {
            return r.fail(format!("a {width}x{height} picture with {levels} sizes makes no sense"));
        }
        let sizes: Vec<usize> = (0..levels).map(|i| ((width >> i) * (height >> i)) as usize).collect();
        if sizes.iter().sum::<usize>() != size as usize {
            return r.fail("the picture's sizes don't add up");
        }
        let palette = r.bytes(1024)?.chunks(4).map(|c| [c[2], c[1], c[0]]).collect();
        let levels = sizes.iter().map(|&n| r.bytes(n).map(<[u8]>::to_vec)).collect::<Result<_>>()?;
        Ok(Texture { width, height, palette, levels, direct: None })
    }

    /// The full-size picture as red, green, blue, alpha, with the top row first.
    pub fn rgba(&self) -> Vec<u8> {
        if let Some(p) = &self.direct {
            return p.clone();
        }
        self.levels[0]
            .chunks_exact(self.width as usize)
            .rev()
            .flatten()
            .flat_map(|&i| {
                let c = self.palette[i as usize];
                [c[0], c[1], c[2], if c == TRANSPARENT { 0 } else { 255 }]
            })
            .collect()
    }
}

/// Every picture with where it starts, which is how the catalog refers to it.
pub fn read_with_offsets(data: &[u8]) -> Result<Vec<(usize, Texture)>> {
    let mut r = Reader::new(data);
    let mut all = Vec::new();
    while r.left() > 0 {
        all.push((r.at(), Texture::read(&mut r)?));
    }
    Ok(all)
}

pub fn read(data: &[u8]) -> Result<Vec<Texture>> {
    Ok(read_with_offsets(data)?.into_iter().map(|t| t.1).collect())
}

#[cfg(test)]
mod tests {
    #[test]
    fn reads_pictures_one_after_another() {
        let mut one = Vec::new();
        for v in [4u32, 4, 2, 20] {
            one.extend(v.to_le_bytes());
        }
        one.extend([255, 0, 255, 0, 1, 2, 3, 0]);
        one.extend(vec![0; 1016]);
        one.extend([1; 20]);
        one[1040] = 0;
        let two = [one.clone(), one.clone()].concat();
        let t = super::read_with_offsets(&two).unwrap();
        assert_eq!((t.len(), t[1].0, t[1].1.levels.len()), (2, one.len(), 2));
        // The first pixel in the file is the bottom left one, and transparent here.
        assert_eq!(t[0].1.rgba()[44..56], [3, 2, 1, 255, 255, 0, 255, 0, 3, 2, 1, 255]);
        assert!(super::read(&two[..two.len() - 1]).is_err());
    }
}
