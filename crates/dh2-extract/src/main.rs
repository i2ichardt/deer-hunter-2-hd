//! dh2-extract IMAGE FOLDER: takes the files out of an image of your own Deer Hunter II CD, a .iso
//! or .bin file, for the installer. Without FOLDER it only lists them.

use std::fs::File;
use std::io::{Error, ErrorKind, Read, Result, Seek, SeekFrom};
use std::path::Path;

const SIZE: usize = 2048;

struct Disc<F> {
    file: F,
    /// How long a sector is in the image, and where its data starts.
    sector: (u64, u64),
    /// The names are the long ones of Windows, in UTF-16.
    long_names: bool,
}

/// A file of the disc: its name with the folders, and where it is.
#[derive(Debug, Clone, PartialEq)]
struct Entry {
    name: String,
    at: u32,
    size: u32,
}

fn bad(why: &str) -> Error {
    Error::new(ErrorKind::InvalidData, why)
}

fn number(b: &[u8]) -> u32 {
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

impl<F: Read + Seek> Disc<F> {
    /// Finds out how the image is laid out, and the first folder of the disc.
    fn open(mut file: F) -> Result<(Self, Entry)> {
        // Only the data, or whole sectors: those of CD-ROM, of CD-ROM XA, or without their start.
        for sector in [(2048, 0), (2352, 16), (2352, 24), (2336, 8)] {
            let mut b = [0; 5];
            file.seek(SeekFrom::Start(16 * sector.0 + sector.1 + 1))?;
            if file.read_exact(&mut b).is_err() || &b != b"CD001" {
                continue;
            }
            let mut disc = Disc { file, sector, long_names: false };
            let mut root = None;
            for at in 16..32 {
                let d = disc.read(at, SIZE as u32)?;
                let long = d[0] == 2 && d[88] == b'%' && d[89] == b'/' && matches!(d[90], b'@' | b'C' | b'E');
                if &d[1..6] != b"CD001" || d[0] == 255 {
                    break;
                }
                if d[0] == 1 || long {
                    root = Some(Entry { name: String::new(), at: number(&d[158..]), size: number(&d[166..]) });
                    disc.long_names = long;
                }
            }
            return Ok((disc, root.ok_or_else(|| bad("this disc has no files"))?));
        }
        Err(bad("this isn't the image of a CD with files"))
    }

    fn read(&mut self, at: u32, size: u32) -> Result<Vec<u8>> {
        let mut all = Vec::new();
        for i in 0..size.div_ceil(SIZE as u32) {
            self.file.seek(SeekFrom::Start((at as u64 + i as u64) * self.sector.0 + self.sector.1))?;
            let from = all.len();
            all.resize(from + SIZE.min(size as usize - from), 0);
            self.file.read_exact(&mut all[from..])?;
        }
        Ok(all)
    }

    fn list(&mut self, folder: &Entry, deep: u32, all: &mut Vec<Entry>) -> Result<()> {
        if deep > 16 {
            return Err(bad("the folders of this disc are damaged"));
        }
        let b = self.read(folder.at, folder.size)?;
        for sector in b.chunks(SIZE) {
            let mut rest = sector;
            // An entry never goes on in the next sector.
            while let Some(&long) = rest.first().filter(|&&l| l > 0) {
                let e = rest.get(..long as usize).filter(|e| e.len() > 33).ok_or_else(|| bad("a folder of this disc is damaged"))?;
                rest = &rest[long as usize..];
                let name = e.get(33..33 + e[32] as usize).ok_or_else(|| bad("a name on this disc is damaged"))?;
                // This folder, and the one around it.
                if matches!(name, [0] | [1]) {
                    continue;
                }
                let name = if self.long_names {
                    String::from_utf16_lossy(&name.chunks_exact(2).map(|c| u16::from_be_bytes([c[0], c[1]])).collect::<Vec<_>>())
                } else {
                    String::from_utf8_lossy(name).into_owned()
                };
                let name = name.split(';').next().unwrap_or_default().trim_end_matches('.');
                if name.is_empty() || name.contains(['/', '\\', ':']) {
                    return Err(bad("a name on this disc is damaged"));
                }
                let entry = Entry { name: format!("{}{name}", folder.name), at: number(&e[2..]), size: number(&e[10..]) };
                if e[25] & 2 != 0 {
                    self.list(&Entry { name: entry.name + "/", ..entry }, deep + 1, all)?;
                } else {
                    all.push(entry);
                }
            }
        }
        Ok(())
    }
}

fn run(image: &str, to: Option<&String>) -> Result<()> {
    let (mut disc, root) = Disc::open(File::open(image)?)?;
    let mut all = Vec::new();
    disc.list(&root, 0, &mut all)?;
    for e in &all {
        let Some(to) = to else {
            println!("{}\t{}", e.name, e.size);
            continue;
        };
        let to = Path::new(to).join(&e.name);
        std::fs::create_dir_all(to.parent().unwrap_or(&to))?;
        std::fs::write(&to, disc.read(e.at, e.size)?)?;
    }
    println!("{} files", all.len());
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(image) = args.first() else {
        eprintln!("dh2-extract IMAGE FOLDER takes the files out of a .iso or .bin image of a CD. Without FOLDER it lists them");
        std::process::exit(2);
    };
    if let Err(e) = run(image, args.get(1)) {
        eprintln!("{image}: {e}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn entry(name: &[u8], at: u32, size: u32, folder: bool) -> Vec<u8> {
        let mut e = vec![0; 33];
        e[2..6].copy_from_slice(&at.to_le_bytes());
        e[10..14].copy_from_slice(&size.to_le_bytes());
        e[25] = if folder { 2 } else { 0 };
        e[32] = name.len() as u8;
        e.extend(name);
        e.resize(e.len().next_multiple_of(2), 0);
        e[0] = e.len() as u8;
        e
    }

    /// A disc with a folder and two files, with short names and, if `long`, with Windows' too.
    fn disc(long: bool) -> Vec<Vec<u8>> {
        let mut all = vec![vec![0; SIZE]; 26];
        let mut put = |at: usize, from: usize, b: &[u8]| all[at][from..from + b.len()].copy_from_slice(b);
        let wide = |s: &str| s.encode_utf16().flat_map(u16::to_be_bytes).collect::<Vec<_>>();
        put(16, 0, b"\x01CD001");
        put(16, 156, &entry(&[0], 20, 2048, true));
        put(17, 0, if long { b"\x02CD001" } else { b"\xffCD001" });
        put(17, 88, b"%/E");
        put(17, 156, &entry(&[0], 21, 2048, true));
        put(18, 0, b"\xffCD001");
        put(20, 0, &[entry(&[0], 20, 2048, true), entry(&[1], 20, 2048, true), entry(b"DEER_HUN.EXE;1", 24, 3000, false), entry(b"SOUND", 22, 2048, true)].concat());
        put(21, 0, &[entry(&[0], 21, 2048, true), entry(&wide("Deer Hunter 2.exe;1"), 24, 3000, false), entry(&wide("Sound"), 22, 2048, true)].concat());
        put(22, 0, &if long { entry(&wide("a b.wav"), 23, 3, false) } else { entry(b"A.WAV;1", 23, 3, false) });
        put(23, 0, b"abc");
        all[24].fill(7);
        all[25].fill(8);
        all
    }

    fn files(image: Vec<u8>) -> Vec<(String, Vec<u8>)> {
        let (mut d, root) = Disc::open(Cursor::new(image)).unwrap();
        let mut all = Vec::new();
        d.list(&root, 0, &mut all).unwrap();
        all.into_iter().map(|e| (e.name, d.read(e.at, e.size).unwrap())).collect()
    }

    #[test]
    fn all_layouts_give_the_same_files() {
        for long in [false, true] {
            let sectors = disc(long);
            let got = files(sectors.concat());
            let names = if long { ["Deer Hunter 2.exe", "Sound/a b.wav"] } else { ["DEER_HUN.EXE", "SOUND/A.WAV"] };
            assert_eq!([&got[0].0, &got[1].0], names);
            assert_eq!((got[0].1.len(), got[0].1[2047], got[0].1[2048], &got[1].1[..]), (3000, 7, 8, &b"abc"[..]));
            for (before, after) in [(16, 288), (24, 280), (8, 280)] {
                let raw = sectors.iter().flat_map(|s| [vec![0xaa; before], s.clone(), vec![0xbb; after]].concat()).collect();
                assert_eq!(files(raw), got);
            }
        }
    }

    #[test]
    fn something_else_is_refused() {
        assert!(Disc::open(Cursor::new(vec![0; 100_000])).is_err());
        assert!(Disc::open(Cursor::new(b"short".to_vec())).is_err());
        let mut d = disc(false);
        d[20][0] = 20;
        let (mut d, root) = Disc::open(Cursor::new(d.concat())).unwrap();
        assert!(d.list(&root, 0, &mut Vec::new()).is_err());
    }
}
