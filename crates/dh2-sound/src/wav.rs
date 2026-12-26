//! The game's sound files: plain WAV, one channel, 8 or 16 bits.

use dh2_formats::read::{Reader, Result};

#[derive(Debug, Clone, PartialEq)]
pub struct Clip {
    pub rate: u32,
    pub samples: Vec<i16>,
}

pub fn read(data: &[u8]) -> Result<Clip> {
    let mut r = Reader::new(data);
    r.magic(b"RIFF")?;
    r.u32()?;
    r.magic(b"WAVE")?;
    let mut format = None;
    loop {
        let name = r.bytes(4)?;
        let size = r.u32()? as usize;
        match name {
            b"fmt " => {
                let start = r.at();
                let (kind, channels, rate) = (r.u16()?, r.u16()?, r.u32()?);
                r.bytes(6)?;
                let bits = r.u16()?;
                if kind != 1 || channels != 1 || !matches!(bits, 8 | 16) || rate == 0 {
                    return r.fail(format!("kind {kind}, {channels} channels, {bits} bits, {rate} Hz isn't a sound of the game"));
                }
                format = Some((rate, bits));
                r.seek(start + size + size % 2)?;
            }
            b"data" => {
                let Some((rate, bits)) = format else { return r.fail("the sound comes before its format") };
                // The last file chunk may say more than there is.
                let d = r.bytes(size.min(r.left()))?;
                let samples = match bits {
                    8 => d.iter().map(|&b| (b as i16 - 128) << 8).collect(),
                    _ => d.chunks_exact(2).map(|c| i16::from_le_bytes([c[0], c[1]])).collect(),
                };
                return Ok(Clip { rate, samples });
            }
            _ => {
                r.bytes(size + size % 2)?;
            }
        }
    }
}

/// A stereo, 16-bit WAV file.
pub fn write_stereo(rate: u32, samples: &[i16]) -> Vec<u8> {
    let size = samples.len() as u32 * 2;
    let mut w = Vec::with_capacity(44 + size as usize);
    w.extend_from_slice(b"RIFF");
    w.extend_from_slice(&(36 + size).to_le_bytes());
    w.extend_from_slice(b"WAVEfmt ");
    for v in [16, 0x0002_0001, rate, rate * 4, 0x0010_0004] {
        w.extend_from_slice(&v.to_le_bytes());
    }
    w.extend_from_slice(b"data");
    w.extend_from_slice(&size.to_le_bytes());
    samples.iter().for_each(|s| w.extend_from_slice(&s.to_le_bytes()));
    w
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wav(bits: u16, data: &[u8]) -> Vec<u8> {
        let mut w = b"RIFF\0\0\0\0WAVELIST\x03\0\0\0abc\0fmt \x10\0\0\0\x01\0\x01\0".to_vec();
        w.extend_from_slice(&11025u32.to_le_bytes());
        w.extend_from_slice(&[0; 6]);
        w.extend_from_slice(&bits.to_le_bytes());
        w.extend_from_slice(b"data");
        w.extend_from_slice(&(data.len() as u32).to_le_bytes());
        w.extend_from_slice(data);
        w
    }

    #[test]
    fn reads_both_widths() {
        assert_eq!(read(&wav(8, &[128, 255, 0])).unwrap(), Clip { rate: 11025, samples: vec![0, 127 << 8, -32768] });
        assert_eq!(read(&wav(16, &[1, 0, 0xff, 0xff])).unwrap().samples, [1, -1]);
        assert!(read(&wav(24, &[0; 3])).is_err());
        assert!(read(&write_stereo(22050, &[1, 2])).is_err());
    }
}
