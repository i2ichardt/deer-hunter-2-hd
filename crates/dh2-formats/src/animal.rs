//! `*.adf`: what kind of animal a species is. Read by SAnimal's start (0x408420).
//!
//! 20 little endian numbers. Percentages and miles per hour.

use crate::read::{Reader, Result};

/// Metres per second in a mile per hour, as the game has it.
pub const MPH: f64 = 0.44704;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Species {
    /// Lightest and heaviest, in pounds.
    pub weight: [i32; 2],
    /// Percentage that is male.
    pub males: i32,
    /// How many live in ten square miles (a mile is 1610 units).
    pub crowding: i32,
    /// How keen its senses are.
    pub senses: f64,
    /// In units a second.
    pub walk: f64,
    pub run: f64,
    /// Only the crow uses it, probably for its flight.
    pub other: f64,
    /// Numbers the game loads or skips, whose use hasn't been found: at 4 to 14, 24, and 30 to 3c.
    pub unknown: [i32; 10],
    /// Read into the turning speed, which the game then replaces when it moves.
    pub turning: f64,
}

pub fn read(data: &[u8]) -> Result<Species> {
    let mut r = Reader::new(data);
    if r.u32()? != 1 {
        return r.fail("isn't version 1 of an animal file");
    }
    let mut n = [0i32; 19];
    for v in &mut n {
        *v = r.u32()? as i32;
    }
    r.end()?;
    if n[5] < 0 || n[6] < n[5] {
        return r.fail("has weights the wrong way round");
    }
    Ok(Species {
        weight: [n[5], n[6]],
        males: n[7],
        crowding: n[9],
        senses: n[10] as f64 * 0.01,
        walk: n[15] as f64 * MPH,
        run: n[16] as f64 * MPH,
        other: n[17] as f64 * MPH,
        unknown: [n[0], n[1], n[2], n[3], n[4], n[8], n[11], n[12], n[13], n[14]],
        turning: n[18] as f64 * 0.01,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_each_number_from_its_place() {
        let n = [1, 0, 0, 0, 4, 18, 100, 200, 50, 7, 10, 90, 1, 2, 3, 4, 2, 30, 5, 60];
        let data: Vec<u8> = n.iter().flat_map(|v: &i32| v.to_le_bytes()).collect();
        let s = read(&data).unwrap();
        assert_eq!((s.weight, s.males, s.crowding, s.senses), ([100, 200], 50, 10, 0.9));
        assert_eq!((s.walk, s.run, s.other, s.turning), (0.89408, 13.4112, 5.0 * MPH, 0.6));
        assert_eq!(s.unknown, [0, 0, 0, 4, 18, 7, 1, 2, 3, 4]);
        assert!(read(&data[..79]).is_err());
        assert!(read(&[data.clone(), vec![0]].concat()).is_err());
    }
}
