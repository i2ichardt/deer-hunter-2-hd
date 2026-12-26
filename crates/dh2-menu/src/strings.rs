//! The texts in the program's own string table: names of weapons and equipment.

use dh2_formats::pack;
use dh2_formats::read::{Reader, Result};
use std::collections::HashMap;

const STRINGS: u32 = 6;

/// The texts of either version, in the folder of the game.
pub fn open(game: &std::path::Path) -> crate::assets::Any<HashMap<u32, String>> {
    if pack::is_new(game) { pack::texts(game) } else { pack::file(&game.join("Deer Hunter 2.exe"), read) }
}

/// Reads all string tables of a Windows program.
pub fn read(exe: &[u8]) -> Result<HashMap<u32, String>> {
    let mut r = Reader::new(exe);
    r.seek(0x3c)?;
    let pe = r.u32()? as usize;
    r.seek(pe)?;
    r.magic(b"PE\0\0")?;
    r.u16()?;
    let sections = r.u16()?;
    r.bytes(12)?;
    let optional = r.u16()? as usize;
    r.seek(pe + 24 + 96 + 2 * 8)?;
    let root = r.u32()?;
    r.seek(pe + 24 + optional)?;
    let mut parts = Vec::new();
    for _ in 0..sections {
        r.bytes(8)?;
        let (size, at, raw_size, raw) = (r.u32()?, r.u32()?, r.u32()?, r.u32()?);
        r.bytes(16)?;
        parts.push((at, size.max(raw_size), raw));
    }
    let place = |at: u32| parts.iter().find(|p| at >= p.0 && at - p.0 < p.1).map(|p| (at - p.0 + p.2) as usize);
    let Some(base) = place(root) else { return r.fail("the program has no resources") };

    // What a folder of resources holds: a number, and where it is.
    let list = |at: u32| -> Result<Vec<(u32, u32)>> {
        let mut r = Reader::new(exe);
        r.seek(base + at as usize + 12)?;
        let n = r.u16()? as usize + r.u16()? as usize;
        (0..n).map(|_| Ok((r.u32()?, r.u32()? & 0x7fff_ffff))).collect()
    };
    let mut all = HashMap::new();
    for (_, tables) in list(0)?.into_iter().filter(|t| t.0 == STRINGS) {
        for (block, languages) in list(tables)? {
            let Some(&(_, entry)) = list(languages)?.first() else { continue };
            r.seek(base + entry as usize)?;
            let at = r.u32()?;
            let Some(at) = place(at) else { return r.fail("a text outside the program") };
            r.seek(at)?;
            for i in 0..16 {
                let n = r.u16()? as usize;
                let text = r.bytes(2 * n)?.chunks(2).map(|c| u16::from_le_bytes([c[0], c[1]]));
                if n > 0 {
                    let text = char::decode_utf16(text).map(|c| c.unwrap_or('?')).collect();
                    all.insert((block.saturating_sub(1)) * 16 + i, text);
                }
            }
        }
    }
    Ok(all)
}
