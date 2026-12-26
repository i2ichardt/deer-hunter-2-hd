//! What the game keeps: `Dh2.cfg` with the settings and `Hunter.cfg` with the hunters and
//! their trophies. Writing what was read gives the same bytes.

use crate::read::{Reader, Result};
use crate::write::Writer;

/// `Dh2.cfg`: CConfigData::Serialize, 0x401e90.
#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    pub title: String,
    pub copyright: String,
    pub version: String,
    /// CSystemData, 0x401480: six numbers, not worked out.
    pub system: [u32; 6],
    pub graphics: Graphics,
    pub sound: SoundSettings,
    pub controls: Controls,
    /// How fast the PC is, 1 to 5.
    pub pc_class: u32,
}

/// CGraphicsData, 0x4016d0. The names are the offsets in the game's object, where the use
/// isn't known.
#[derive(Debug, Clone, PartialEq)]
pub struct Graphics {
    /// +28: how much of the forest is drawn, 1 to 5.
    pub plants: u32,
    /// +2c, +30, +34, +38, +3c, +44, +40, +08, +0c, +04
    pub other: [u32; 10],
    /// +20: 1 for 256 colours and the game's own renderer, 0 for 16-bit.
    pub colours_256: u32,
    /// +24: 1 for the main display, 0 for the one named by `display`.
    pub main_display: u32,
    pub display: [u8; 16],
    /// +48: how far one sees: 6000, 8000 or 10000.
    pub view_distance: u32,
    pub last: u32,
}

/// CSoundData, 0x401ae0; used in 0x447860.
#[derive(Debug, Clone, PartialEq)]
pub struct SoundSettings {
    pub on: u32,
    /// Animals sound from where they are, through DirectSound's 3D.
    pub placed: u32,
    /// Let the sound card do that.
    pub in_hardware: u32,
    /// Mix in 16 bit, 22050 Hz, stereo.
    pub good_quality: u32,
    pub driver: String,
    /// How often places are looked at again, 1 to 100: every 5050 - 50 × this milliseconds.
    pub updates: u32,
}

impl SoundSettings {
    pub fn update_every_ms(&self) -> u32 {
        5050u32.saturating_sub(self.updates.saturating_mul(50))
    }
}

/// SInputTranslationTable, 0x42eda0. For each of the 34 things one can do, the DirectInput code
/// of a key or a button, or `u32::MAX` for none.
#[derive(Debug, Clone, PartialEq)]
pub struct Controls {
    pub lists: [[u32; 34]; 3],
    /// Mouse and joystick settings, as they are in the file.
    pub rest: Vec<u8>,
}

fn numbers<const N: usize>(r: &mut Reader) -> Result<[u32; N]> {
    let mut a = [0; N];
    for v in &mut a {
        *v = r.u32()?;
    }
    Ok(a)
}

impl Settings {
    pub fn read(data: &[u8]) -> Result<Settings> {
        let mut r = Reader::new(data);
        let (title, copyright, version) = (r.string()?, r.string()?, r.string()?);
        let system = numbers(&mut r)?;
        let graphics = Graphics {
            plants: r.u32()?,
            other: numbers(&mut r)?,
            colours_256: r.u32()?,
            main_display: r.u32()?,
            display: r.bytes(16)?.try_into().unwrap(),
            view_distance: r.u32()?,
            last: r.u32()?,
        };
        let sound = SoundSettings {
            on: r.u32()?,
            placed: r.u32()?,
            in_hardware: r.u32()?,
            good_quality: r.u32()?,
            driver: r.string()?,
            updates: r.u32()?,
        };
        let lists = [numbers(&mut r)?, numbers(&mut r)?, numbers(&mut r)?];
        if r.left() < 4 {
            return r.fail("the file ends too early");
        }
        let rest = r.bytes(r.left() - 4)?.to_vec();
        let pc_class = r.u32()?;
        r.end()?;
        Ok(Settings { title, copyright, version, system, graphics, sound, controls: Controls { lists, rest }, pc_class })
    }

    pub fn write(&self) -> Vec<u8> {
        let mut w = Writer::default();
        w.string(&self.title);
        w.string(&self.copyright);
        w.string(&self.version);
        w.u32s(&self.system);
        let g = &self.graphics;
        w.u32(g.plants);
        w.u32s(&g.other);
        w.u32s(&[g.colours_256, g.main_display]);
        w.0.extend_from_slice(&g.display);
        w.u32s(&[g.view_distance, g.last]);
        let s = &self.sound;
        w.u32s(&[s.on, s.placed, s.in_hardware, s.good_quality]);
        w.string(&s.driver);
        w.u32(s.updates);
        self.controls.lists.iter().for_each(|l| w.u32s(l));
        w.0.extend_from_slice(&self.controls.rest);
        w.u32(self.pc_class);
        w.0
    }
}

/// `Hunter.cfg`: SHunterList::Serialize, 0x42d230.
#[derive(Debug, Clone, PartialEq)]
pub struct Hunters {
    pub list: Vec<Hunter>,
    /// STrophyRoomHeader: "Deer Hunter II" and 1.
    pub header: (String, u32),
}

/// SHunterInfo, 0x42cce0.
#[derive(Debug, Clone, PartialEq)]
pub struct Hunter {
    pub name: String,
    pub hunts: u32,
    pub hours: f64,
    /// +48, not worked out.
    pub unknown: u32,
    /// 0 to 8, in the order of the weapon screen.
    pub weapon: u32,
    /// The six slots of the pack, 0 for empty. The decoy (5) and the tree stand (9) fill two.
    pub equipment: [u32; 6],
    pub map_file: String,
    pub map_name: String,
    /// 0: pre rut, 1: rut, 2: post rut.
    pub season: u32,
    /// 0: morning, 1: midday, 2: afternoon.
    pub time: u32,
    pub shots: u32,
    pub deer_hits: u32,
    pub target_shots: u32,
    pub target_hits: u32,
    /// Three numbers for each weapon: how far off it is out of the box (a random amount, new
    /// for each hunter), and as it is now, after sighting it in on the range. Which of the two
    /// is which still has to be checked.
    pub sights: [[[f64; 3]; 9]; 2],
    pub trophies: Vec<Trophy>,
}

/// STrophyInfo, 0x42c6f0.
#[derive(Debug, Clone, PartialEq)]
pub struct Trophy {
    pub location: String,
    pub weapon: String,
    /// The picture in the trophy room: 1 is a doe, 16 a fox, 17 a crow, the others are bucks.
    pub picture: u32,
    pub unknown: u32,
    /// Seconds since 1970.
    pub time: u32,
    /// Below 0 if the hunter cheated.
    pub score: i32,
    pub points: u32,
    /// 0 for a bow.
    pub firearm: u32,
}

impl Hunter {
    /// A new hunter as the game makes one (0x42ca50), with sights that are spot on.
    pub fn new(name: &str) -> Hunter {
        Hunter {
            name: name.into(),
            hunts: 0,
            hours: 0.0,
            unknown: 0,
            weapon: 0,
            equipment: [0; 6],
            map_file: String::new(),
            map_name: "No Location Chosen".into(),
            season: 0,
            time: 0,
            shots: 0,
            deer_hits: 0,
            target_shots: 0,
            target_hits: 0,
            sights: [[[0.0; 3]; 9]; 2],
            trophies: Vec::new(),
        }
    }
}

/// Reads the tag of an object that must be a `class`. `known` is the number that class got in
/// this file, and `next` the number the next new thing gets.
fn object(r: &mut Reader, class: &str, known: &mut Option<u16>, next: &mut u16) -> Result<()> {
    let tag = r.u16()?;
    if tag == 0xffff && known.is_none() {
        let schema = r.u16()?;
        let n = r.u16()? as usize;
        let name = r.text(n)?;
        if name != class || schema != 1 {
            return r.fail(format!("{name} version {schema} where {class} 1 was expected"));
        }
        *known = Some(*next);
        *next += 1;
    } else if known.is_none_or(|k| tag != 0x8000 | k) {
        return r.fail(format!("tag {tag:#x} where a {class} was expected"));
    }
    *next += 1;
    Ok(())
}

impl Hunters {
    pub fn read(data: &[u8]) -> Result<Hunters> {
        let mut r = Reader::new(data);
        let (mut hunter, mut trophy, mut next) = (None, None, 1);
        let mut list = Vec::new();
        for _ in 0..r.archive_count()? {
            object(&mut r, "SHunterInfo", &mut hunter, &mut next)?;
            let mut h = Hunter::new(&r.string()?);
            h.hunts = r.u32()?;
            h.hours = r.f64()?;
            h.unknown = r.u32()?;
            h.weapon = r.u32()?;
            h.equipment = numbers(&mut r)?;
            h.map_file = r.string()?;
            h.map_name = r.string()?;
            [h.season, h.time, h.shots, h.deer_hits, h.target_shots, h.target_hits] = numbers(&mut r)?;
            for v in h.sights.iter_mut().flatten().flatten() {
                *v = r.f64()?;
            }
            for _ in 0..r.archive_count()? {
                object(&mut r, "STrophyInfo", &mut trophy, &mut next)?;
                h.trophies.push(Trophy {
                    location: r.string()?,
                    weapon: r.string()?,
                    picture: r.u32()?,
                    unknown: r.u32()?,
                    time: r.u32()?,
                    score: r.u32()? as i32,
                    points: r.u32()?,
                    firearm: r.u32()?,
                });
            }
            list.push(h);
        }
        let header = (r.string()?, r.u32()?);
        r.end()?;
        Ok(Hunters { list, header })
    }

    pub fn write(&self) -> Vec<u8> {
        let mut w = Writer::default();
        let (mut hunter, mut trophy, mut next) = (None, None, 1u16);
        let mut object = |w: &mut Writer, class: &str, known: &mut Option<u16>| {
            w.object(*known, class, 1);
            if known.is_none() {
                *known = Some(next);
                next += 1;
            }
            next += 1;
        };
        w.count(self.list.len());
        for h in &self.list {
            object(&mut w, "SHunterInfo", &mut hunter);
            w.string(&h.name);
            w.u32(h.hunts);
            w.f64(h.hours);
            w.u32s(&[h.unknown, h.weapon]);
            w.u32s(&h.equipment);
            w.string(&h.map_file);
            w.string(&h.map_name);
            w.u32s(&[h.season, h.time, h.shots, h.deer_hits, h.target_shots, h.target_hits]);
            h.sights.iter().flatten().flatten().for_each(|&v| w.f64(v));
            w.count(h.trophies.len());
            for t in &h.trophies {
                object(&mut w, "STrophyInfo", &mut trophy);
                w.string(&t.location);
                w.string(&t.weapon);
                w.u32s(&[t.picture, t.unknown, t.time, t.score as u32, t.points, t.firearm]);
            }
        }
        w.string(&self.header.0);
        w.u32(self.header.1);
        w.0
    }
}

impl Default for Hunters {
    fn default() -> Self {
        Hunters { list: Vec::new(), header: ("Deer Hunter II".into(), 1) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn trophy() -> Trophy {
        Trophy {
            location: "Mancelona, MI".into(),
            weapon: "Longbow".into(),
            picture: 4,
            unknown: 0,
            time: 905_122_017,
            score: -1,
            points: 4,
            firearm: 0,
        }
    }

    #[test]
    fn hunters_come_back_as_they_were() {
        let mut a = Hunter::new("Ann");
        a.hours = 3.8;
        a.sights[1][8] = [0.25, -0.5, 1.0];
        a.trophies = vec![trophy(), trophy()];
        let mut b = Hunter::new(&"B".repeat(300));
        b.trophies = vec![trophy()];
        let all = Hunters { list: vec![a, b, Hunter::new("")], ..Default::default() };
        let bytes = all.write();
        assert_eq!(Hunters::read(&bytes).unwrap(), all);
        assert!(Hunters::read(&bytes[..bytes.len() - 1]).is_err());
        // The tags as MFC numbers them: the class is 1, the first hunter 2, the class of the
        // trophies 3, their first one 4.
        let tag = |t: u16| bytes.windows(2).any(|w| w == t.to_le_bytes());
        assert!(tag(0x8001) && tag(0x8003));
    }

    #[test]
    fn an_empty_list_is_what_the_game_starts_with() {
        assert_eq!(Hunters::default().write(), b"\0\0\x0eDeer Hunter II\x01\0\0\0");
    }
}
