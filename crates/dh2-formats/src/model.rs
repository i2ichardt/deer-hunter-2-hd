//! `Resources/*.d2m`: 3D models made of triangles.

use crate::read::{Reader, Result};

#[derive(Debug, Clone, PartialEq)]
pub struct Triangle {
    pub vertices: [u16; 3],
    /// Written by the modelling tool, the same in all of a model's triangles. In our own `D2MF`
    /// files it says what the triangle is made of, from 1; 0 is nothing.
    pub unknown: u16,
    /// Texture position of each corner.
    pub uv: [[f32; 2]; 3],
}

#[derive(Debug, Clone, PartialEq)]
pub struct Model {
    pub vertices: Vec<[f32; 3]>,
    pub triangles: Vec<Triangle>,
    /// Only in `D2MF`: where the corners of each triangle are in the fine picture of its material.
    pub fine: Vec<[[f32; 2]; 3]>,
}

pub fn read(data: &[u8]) -> Result<Model> {
    let mut r = Reader::new(data);
    let close = data.starts_with(b"D2MF");
    r.magic(if close { b"D2MF" } else { b"D2MS" })?;
    let (nv, nt) = (r.count(12)?, r.count(32)?);
    let vertices = (0..nv).map(|_| Ok([r.f32()?, r.f32()?, r.f32()?])).collect::<Result<_>>()?;
    let mut triangles = Vec::with_capacity(nt);
    for _ in 0..nt {
        let vertices = [r.u16()?, r.u16()?, r.u16()?];
        if vertices.iter().any(|&v| v as usize >= nv) {
            return r.fail("a triangle uses a corner that isn't there");
        }
        let unknown = r.u16()?;
        let uv = [[r.f32()?, r.f32()?], [r.f32()?, r.f32()?], [r.f32()?, r.f32()?]];
        triangles.push(Triangle { vertices, unknown, uv });
    }
    let mut fine = Vec::new();
    if close {
        for _ in 0..nt {
            fine.push([[r.f32()?, r.f32()?], [r.f32()?, r.f32()?], [r.f32()?, r.f32()?]]);
        }
    }
    r.end()?;
    Ok(Model { vertices, triangles, fine })
}

#[cfg(test)]
mod tests {
    #[test]
    fn reads_a_triangle_and_refuses_a_missing_corner() {
        let mut d = b"D2MS".to_vec();
        d.extend([3, 0, 0, 0, 1, 0, 0, 0]);
        d.extend((0..9).flat_map(|i| (i as f32).to_le_bytes()));
        d.extend([0, 0, 1, 0, 2, 0, 1, 68]);
        d.extend((0..6).flat_map(|i| (i as f32).to_le_bytes()));
        let m = super::read(&d).unwrap();
        assert_eq!((m.vertices[2], m.triangles[0].uv[2]), ([6.0, 7.0, 8.0], [4.0, 5.0]));
        let mut f = d.clone();
        f[3] = b'F';
        assert!(super::read(&f).is_err());
        f.extend((0..6).flat_map(|i| (i as f32).to_le_bytes()));
        assert_eq!(super::read(&f).unwrap().fine, [[[0.0, 1.0], [2.0, 3.0], [4.0, 5.0]]]);
        d[12 + 36] = 3;
        assert!(super::read(&d).is_err());
    }
}
