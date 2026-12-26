//! `DH2.cat`: the list of everything in the game's art, by name.
//!
//! Maps and program code refer to things as `Georgia-G_Tree_Med--5-0`: group, name, type and a
//! variation. The file is an MFC object archive, read by SCatalogItem::Serialize (0x46d7a0).

use crate::read::{Reader, Result};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub group: String,
    pub name: String,
    /// Where the source art was, and which program folder it went to.
    pub folders: [String; 2],
    pub kind: u32,
    pub resource: Resource,
    /// Indices in [`Catalog::items`] of what this one is made from.
    pub parts: Vec<usize>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Resource {
    /// Types 1 (picture) and 2 (sound): the program finds the file by name.
    File,
    Texture(Texture),
    Mesh { file: String },
    Model(Vec<Frame>),
    Sprite { sheet: String, frames: Vec<SpriteFrame> },
    /// A screen, dialog or control and what's on it.
    Control(Control),
    Font { file: String },
    Sound(Sound),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Texture {
    /// File in `Resources` and where in it the picture starts.
    pub file: String,
    pub offset: u32,
    /// Plants grow between `min` and `max`, times `scale`: see [`crate::forest`].
    pub scale: f32,
    pub min: f32,
    pub max: f32,
    /// Where a plant is in its picture, from 0 to 1: its top, the left of the trunk, its base,
    /// the right of the trunk. Shots and hunters are stopped by the trunk.
    pub outline: [f32; 4],
    /// How far an animal's feet are from the picture's middle (to the side) and from its lower
    /// edge, as parts of its size. 0 for plants.
    pub feet: [f32; 2],
}

/// A sound effect: SSoundResource, 0x455020.
#[derive(Debug, Clone, PartialEq, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Sound {
    pub files: Vec<String>,
    /// Birds and other sounds of the woods: how likely one is, in percent, each time its
    /// `every` (in units of 0.8 seconds) has passed.
    pub chance: u32,
    pub every: u32,
    pub order: u32,
    /// 0: ambience, 1: menus, 2: weapons, 3: at a place in the world, 4: voice.
    pub kind: u32,
    /// Full volume up to `near`, silent from `far`.
    pub near: f32,
    pub far: f32,
}

/// One picture or mesh of a model, by catalog name.
#[derive(Debug, Clone, PartialEq)]
pub struct Frame {
    pub item: String,
    /// `3drep static`, `skin`, `2drep alert1`...
    pub role: String,
    pub scale: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SpriteFrame {
    pub name: String,
    /// Left, top, right, bottom in the sheet.
    pub rect: [i32; 4],
    pub hot_spot: [i32; 2],
}

#[derive(Debug, Clone, PartialEq, Default, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Control {
    pub class: String,
    pub rect: [i32; 4],
    /// Texts: 1 in the middle, 2 on the right. Buttons: 2 stays in when pressed.
    pub style: u32,
    pub text: String,
    pub id: u32,
    pub pictures: Vec<String>,
    pub children: Vec<Control>,
}

pub struct Catalog {
    pub items: Vec<Item>,
    by_name: HashMap<String, usize>,
}

impl Default for Sound {
    fn default() -> Sound {
        Sound { files: Vec::new(), chance: 100, every: 0, order: 0, kind: 0, near: 0.0, far: 0.0 }
    }
}

impl Catalog {
    pub fn new(items: Vec<Item>) -> Catalog {
        let mut by_name = HashMap::new();
        for (i, item) in items.iter().enumerate() {
            by_name.entry(item.full_name().to_lowercase()).or_insert(i);
        }
        Catalog { items, by_name }
    }

    /// Looks up a full name such as `Georgia-G_Tree_Med--5-0`, in any case.
    pub fn find(&self, name: &str) -> Option<&Item> {
        self.by_name.get(&name.to_lowercase()).map(|&i| &self.items[i])
    }
}

impl Item {
    pub fn full_name(&self) -> String {
        format!("{}-{}--{}-0", self.group, self.name, self.kind)
    }
}

enum Seen {
    Class(String, u16),
    Item(usize),
    Other,
}

struct Archive<'a> {
    r: Reader<'a>,
    /// Everything so far, numbered from 1: later objects refer back to it.
    seen: Vec<Seen>,
    items: Vec<Option<Item>>,
}

enum Object {
    Null,
    Again(usize),
    New(String, u16),
}

impl Archive<'_> {
    fn string(&mut self) -> Result<String> {
        self.r.string()
    }
    fn count(&mut self) -> Result<usize> {
        self.r.archive_count()
    }
    fn list<T>(&mut self, mut one: impl FnMut(&mut Self) -> Result<T>) -> Result<Vec<T>> {
        (0..self.count()?).map(|_| one(self)).collect()
    }
    fn strings(&mut self) -> Result<Vec<String>> {
        self.list(Self::string)
    }
    fn skip(&mut self, words: usize) -> Result<()> {
        self.r.bytes(4 * words).map(|_| ())
    }
    fn i32s<const N: usize>(&mut self) -> Result<[i32; N]> {
        let mut a = [0; N];
        for v in &mut a {
            *v = self.r.u32()? as i32;
        }
        Ok(a)
    }

    /// Reads which object comes next: MFC's tags.
    fn object(&mut self) -> Result<Object> {
        let short = self.r.u16()?;
        let (is_class, index) = match short {
            0 => return Ok(Object::Null),
            0xffff => {
                let schema = self.r.u16()?;
                let n = self.r.u16()? as usize;
                let name = self.r.text(n)?;
                self.seen.push(Seen::Class(name.clone(), schema));
                return Ok(Object::New(name, schema));
            }
            0x7fff => {
                let long = self.r.u32()?;
                (long & 0x8000_0000 != 0, (long & 0x7fff_ffff) as usize)
            }
            _ => (short & 0x8000 != 0, (short & 0x7fff) as usize),
        };
        match self.seen.get(index) {
            Some(Seen::Class(name, schema)) if is_class => Ok(Object::New(name.clone(), *schema)),
            Some(_) if !is_class => Ok(Object::Again(index)),
            _ => self.r.fail(format!("a reference to object {index}, which isn't there")),
        }
    }

    fn items(&mut self) -> Result<Vec<usize>> {
        self.list(Self::item)
    }

    fn item(&mut self) -> Result<usize> {
        let schema = match self.object()? {
            Object::New(class, schema) if class == "SCatalogItem" => schema,
            Object::Again(i) => match self.seen[i] {
                Seen::Item(n) => return Ok(n),
                _ => return self.r.fail("a catalog item was expected"),
            },
            _ => return self.r.fail("a catalog item was expected"),
        };
        if schema != 3 {
            return self.r.fail(format!("version {schema} of the catalog isn't known"));
        }
        let index = self.items.len();
        self.items.push(None);
        self.seen.push(Seen::Item(index));
        self.skip(1)?;
        let kind = self.r.u32()?;
        let (group, name) = (self.string()?, self.string()?);
        let folders = [self.string()?, self.string()?];
        self.skip(2)?;
        self.string()?;
        self.skip(1)?;
        let resource = self.resource(kind)?;
        self.strings()?;
        let parts = self.items()?;
        self.items[index] = Some(Item { group, name, folders, kind, resource, parts });
        Ok(index)
    }

    fn resource(&mut self, kind: u32) -> Result<Resource> {
        if !matches!(kind, 1 | 2 | 17) && !(8..=14).contains(&kind) && kind != 18 {
            self.skip(1)?; // the resource's own version
        }
        Ok(match kind {
            1 | 2 => Resource::File,
            3 => {
                let sheet = self.string()?;
                self.skip(8)?;
                let frames = self.list(|a| {
                    a.nested(&["SFrame"])?;
                    a.skip(1)?;
                    let name = a.string()?;
                    a.skip(1)?;
                    let (rect, hot_spot) = (a.i32s()?, a.i32s()?);
                    a.skip(5)?;
                    a.string()?;
                    Ok(SpriteFrame { name, rect, hot_spot })
                })?;
                Resource::Sprite { sheet, frames }
            }
            4 => {
                self.skip(1)?;
                let file = self.string()?.trim_end_matches('.').to_string();
                self.string()?;
                self.r.bytes(3)?; // colour in the map editor
                self.skip(5)?;
                Resource::Mesh { file }
            }
            5 => {
                self.r.bytes(768)?; // the palette, which the picture has as well
                self.skip(4)?;
                self.string()?;
                self.skip(1)?;
                self.r.bytes(3)?; // colour in the map editor
                let (scale, min, max) = (self.r.f32()?, self.r.f32()?, self.r.f32()?);
                self.skip(1)?;
                let file = self.string()?;
                let feet = [self.r.f32()?, self.r.f32()?];
                let outline = [self.r.f32()?, self.r.f32()?, self.r.f32()?, self.r.f32()?];
                let offset = self.r.u32()?;
                self.strings()?;
                Resource::Texture(Texture { file, offset, scale, min, max, outline, feet })
            }
            17 => {
                let file = self.string()?;
                self.skip(1)?;
                Resource::Font { file }
            }
            19 => {
                self.string()?;
                self.r.bytes(3)?;
                self.skip(4)?;
                Resource::Model(self.list(|a| {
                    a.nested(&["SModelFrame"])?;
                    let (item, role) = (a.string()?, a.string()?);
                    let scale = a.r.f32()?;
                    a.skip(4)?;
                    Ok(Frame { item, role, scale })
                })?)
            }
            20 => {
                let mut raw = [0; 13];
                for v in &mut raw {
                    *v = self.r.u32()?;
                }
                Resource::Sound(Sound {
                    every: raw[7],
                    order: raw[8],
                    chance: raw[9],
                    kind: raw[10],
                    near: f32::from_bits(raw[11]),
                    far: f32::from_bits(raw[12]),
                    files: self.strings()?,
                })
            }
            11 | 14 => Resource::Control(self.control(String::new())?),
            9 => Resource::Control(self.control("SButton".into())?),
            _ => return self.r.fail(format!("unknown catalog type {kind}")),
        })
    }

    /// Reads the start of an object that must be new and of one of these classes.
    fn nested(&mut self, classes: &[&str]) -> Result<String> {
        match self.object()? {
            Object::New(class, _) if classes.contains(&class.as_str()) => {
                self.seen.push(Seen::Other);
                Ok(class)
            }
            Object::New(class, _) => self.r.fail(format!("an unexpected {class}")),
            _ => self.r.fail("an object was expected"),
        }
    }

    fn control(&mut self, class: String) -> Result<Control> {
        self.skip(1)?;
        let rect = self.i32s()?;
        let style = self.r.u32()?;
        let text = self.string()?;
        let id = self.r.u32()?;
        let children = self.list(|a| {
            let class = a.nested(&["SButton", "STextCtrl", "SMultiImage", "SEditBox", "SAnimation"])?;
            a.control(class)
        })?;
        let pictures = self.strings()?;
        if class == "SButton" || class == "SAnimation" {
            self.skip(1)?;
        }
        Ok(Control { class, rect, style, text, id, pictures, children })
    }
}

pub fn read(data: &[u8]) -> Result<Catalog> {
    let mut a = Archive { r: Reader::new(data), seen: vec![Seen::Other], items: Vec::new() };
    a.skip(2)?;
    for _ in 0..4 {
        a.string()?; // the catalog's name, and the folders the art came from
    }
    a.items()?;
    a.r.end()?;
    Ok(Catalog::new(a.items.into_iter().flatten().collect()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sound_has_its_pause_before_its_chance() {
        let mut d = vec![0; 12];
        d.extend([1, 0, 0xff, 0xff, 3, 0, 12, 0]);
        d.extend(b"SCatalogItem");
        d.extend([0; 4]);
        d.extend(20u32.to_le_bytes());
        d.extend(b"\x05Woods\x04Horn");
        d.extend([0; 2 + 8 + 1 + 4 + 4]);
        let numbers = [0, 0, 0, 0, 0, 0, 0, 540, 30, 42, 0, 1f32.to_bits(), 9f32.to_bits()];
        d.extend(numbers.iter().flat_map(|n: &u32| n.to_le_bytes()));
        d.extend([0; 6]);
        let c = read(&d).unwrap();
        let Resource::Sound(s) = &c.find("Woods-Horn--20-0").unwrap().resource else { panic!("no sound") };
        assert_eq!((s.every, s.chance, s.order, s.near, s.far), (540, 42, 30, 1.0, 9.0));
    }
}
