//! The game's files, from either version: the player's own copy of Deer Hunter II, or our new
//! assets. The two are never mixed. `docs/ASSETS.md` describes the folder of the new ones.
//!
//! Whatever reads the game's folder should do it through here, so that it works with both.

use crate::animal::{self, Species};
use crate::catalog::{self, Catalog, Control, Frame, Item, Resource, Sound, SpriteFrame};
use crate::texture::Texture;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

type Any<T> = Result<T, Box<dyn std::error::Error>>;

/// Only a folder with new assets has this file.
pub const MARK: &str = "pack.json";

pub fn is_new(dir: &Path) -> bool {
    dir.join(MARK).is_file()
}

static PROBLEMS: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// Everything that was wrong with files since the last call, with their whole paths and what
/// exactly it was. For a log, since players are told less.
pub fn problems() -> Vec<String> {
    std::mem::take(&mut PROBLEMS.lock().unwrap_or_else(|e| e.into_inner()))
}

/// What to tell a player about a file: its name with the folder it is in, and one word.
fn trouble(path: &Path, word: &str, e: &dyn std::fmt::Display) -> String {
    let mut all = PROBLEMS.lock().unwrap_or_else(|e| e.into_inner());
    // Something that is tried again and again needs no more lines.
    if all.len() < 200 {
        all.push(format!("{} {word}: {e}", path.display()).replace('\0', " "));
    }
    let parts: Vec<_> = path.iter().rev().take(2).map(|p| p.to_string_lossy()).collect();
    format!("The file {} {word}", parts.into_iter().rev().collect::<Vec<_>>().join("\\"))
}

/// Reads a whole file. The error is a sentence for the player, without its full stop.
pub fn bytes(path: &Path) -> Any<Vec<u8>> {
    std::fs::read(path).map_err(|e| {
        let word = if e.kind() == std::io::ErrorKind::NotFound { "is missing" } else { "can't be read" };
        trouble(path, word, &e).into()
    })
}

/// Reads a file and makes something of it.
pub fn file<T, E: std::fmt::Display>(path: &Path, make: impl FnOnce(&[u8]) -> Result<T, E>) -> Any<T> {
    make(&bytes(path)?).map_err(|e| trouble(path, "is damaged", &e).into())
}

/// `world.json`: textures and models by their catalog names, and the animals.
#[derive(Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
struct World {
    textures: BTreeMap<String, Picture>,
    models: BTreeMap<String, Thing>,
    animals: HashMap<String, Animal>,
    /// How many pictures each movement of an animal has, which is what times it.
    clips: HashMap<String, Vec<i32>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Picture {
    file: String,
    /// For plants: see [`catalog::Texture`].
    #[serde(default)]
    size: [f32; 2],
    #[serde(default = "whole")]
    outline: [f32; 4],
}

fn whole() -> [f32; 4] {
    [0.0, 0.0, 1.0, 1.0]
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Thing {
    /// Without one it is an upright picture, like the targets.
    mesh: Option<String>,
    skin: String,
    #[serde(default = "one")]
    scale: f32,
    /// Other models that belong to it, such as the wheels of a truck.
    #[serde(default)]
    parts: Vec<Part>,
    /// How high the lower edge and the ridge of a roof are that one can stand under.
    #[serde(default)]
    roof: Option<[f32; 2]>,
    /// The lowest x and y and the highest of a tunnel in it, when the roof is over that only.
    #[serde(default)]
    tunnel: Option<[f32; 4]>,
    #[serde(default)]
    light: Option<Light>,
    /// Stairs and platforms to climb: flat pieces with four corners each.
    #[serde(default)]
    decks: Vec<[[f32; 3]; 4]>,
    /// Rails and sills to lay a weapon on: the middle, which way one looks over it, and half of how
    /// far one can move along it.
    #[serde(default)]
    rests: Vec<[f32; 5]>,
}

/// What lights the inside of a building.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Light {
    /// Windows, doors and cracks between boards that the sun shines through, for the walls at the
    /// lowest x, the highest x, the lowest y and the highest y: how far along the wall and how high
    /// the middle is, and half of how wide and high it is.
    pub holes: [Vec<[f32; 4]>; 4],
    /// Flames: where they are, and how bright.
    pub lamps: Vec<[f32; 4]>,
}

/// A model that is a part of another one, and can turn around its own middle.
#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Part {
    pub model: String,
    /// Where its middle is, in the world's units from the middle of the whole.
    pub at: [f32; 3],
    /// How far it is turned around the upright, in radians.
    #[serde(default)]
    pub turn: f32,
    /// Whether snow lies on it in winter.
    #[serde(default)]
    pub snow: bool,
    /// Whether it is the inside of a building. Its skin says in the alpha channel how light it is.
    #[serde(default)]
    pub inside: bool,
    /// Whether one can see through it.
    #[serde(default)]
    pub glass: bool,
    /// What the wind does with it: 1 turns it like a vane, with its -y into the wind, and 2 also
    /// around its own y like the wheel of a windmill.
    #[serde(default)]
    pub wind: u8,
}

/// The roofs that one can stand under, by model: how high the lower edge and the ridge are.
pub fn roofs(dir: &Path) -> Any<BTreeMap<String, [f32; 2]>> {
    if !is_new(dir) {
        return Ok(BTreeMap::new());
    }
    let world: World = list(dir, "world.json")?;
    Ok(world.models.into_iter().filter_map(|(n, t)| Some((n, t.roof?))).collect())
}

/// The tunnels of the models that have one.
pub fn tunnels(dir: &Path) -> Any<BTreeMap<String, [f32; 4]>> {
    if !is_new(dir) {
        return Ok(BTreeMap::new());
    }
    let world: World = list(dir, "world.json")?;
    Ok(world.models.into_iter().filter_map(|(n, t)| Some((n, t.tunnel?))).collect())
}

/// What lights the inside of every building that has one.
pub fn lights(dir: &Path) -> Any<BTreeMap<String, Light>> {
    if !is_new(dir) {
        return Ok(BTreeMap::new());
    }
    let world: World = list(dir, "world.json")?;
    Ok(world.models.into_iter().filter_map(|(n, t)| Some((n, t.light?))).collect())
}

/// The stairs and platforms of every model that has some.
pub fn decks(dir: &Path) -> Any<BTreeMap<String, Vec<[[f32; 3]; 4]>>> {
    if !is_new(dir) {
        return Ok(BTreeMap::new());
    }
    let world: World = list(dir, "world.json")?;
    Ok(world.models.into_iter().filter(|(_, t)| !t.decks.is_empty()).map(|(n, t)| (n, t.decks)).collect())
}

/// The rails and sills to lay a weapon on of every model that has some.
pub fn rests(dir: &Path) -> Any<BTreeMap<String, Vec<[f32; 5]>>> {
    if !is_new(dir) {
        return Ok(BTreeMap::new());
    }
    let world: World = list(dir, "world.json")?;
    Ok(world.models.into_iter().filter(|(_, t)| !t.rests.is_empty()).map(|(n, t)| (n, t.rests)).collect())
}

/// The parts of every model that has some.
pub fn parts(dir: &Path) -> Any<BTreeMap<String, Vec<Part>>> {
    if !is_new(dir) {
        return Ok(BTreeMap::new());
    }
    let world: World = list(dir, "world.json")?;
    Ok(world.models.into_iter().filter(|(_, t)| !t.parts.is_empty()).map(|(n, t)| (n, t.parts)).collect())
}

fn one() -> f32 {
    1.0
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Animal {
    weight: [i32; 2],
    males: i32,
    crowding: i32,
    senses: f64,
    walk_mph: f64,
    run_mph: f64,
    #[serde(default)]
    fly_mph: f64,
    turning: f64,
}

/// How a plant of the new version is built: see `plants.json`.
#[derive(Deserialize, Clone, Copy, PartialEq, Debug, Default)]
#[serde(rename_all = "lowercase")]
pub enum Form {
    Spruce,
    Pine,
    /// Without leaves.
    Bare,
    Shrub,
    /// Limbs that show, with loose leaves at their ends.
    Open,
    /// Pine with its boughs in rings, and gaps between them.
    Rings,
    /// Pine with a high crown: a few crooked limbs that carry their needles in tufts at the ends.
    Tall,
    /// A fallen trunk, and what is left of a tree that was cut.
    Log,
    Stump,
    /// Bald cypress: a trunk with a wide, fluted foot, and boughs in flat layers with moss below them.
    Cypress,
    /// A live oak, whose heavy limbs reach far to all sides.
    Sprawl,
    /// The knees that the roots of a cypress send up, several of them.
    Knees,
    /// Fans on long stems, straight from the ground.
    Palm,
    /// Brush: several crooked stems that spread from one root, thin and thorny.
    Thorn,
    /// Prickly pear: pads that grow out of each other.
    Pear,
    #[default]
    Leafy,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct Grown {
    pub form: Form,
    /// The sheet of boughs or leaves in `cards/`, and the one for snowy places.
    pub cards: String,
    pub snowy: Option<String>,
    pub tint: [f32; 3],
    pub bark: [f32; 3],
    pub birch: bool,
    /// Its usual height, which says how large a bough is next to it.
    pub feet: f32,
    pub droop: f32,
    pub spread: f32,
    pub stems: u32,
    /// How many leaves it still has.
    pub full: f32,
    /// The sheet with pictures of bark, and which of its four this one has.
    pub wood: Option<(String, usize)>,
    /// Half as thick as its trunk is at the foot, in feet, and where its crown begins, how wide that
    /// is to one side, and how much its trunks lean, next to its height.
    pub girth: f32,
    pub clear: f32,
    pub wide: f32,
    pub lean: f32,
    /// How much its boughs hang, as those of firs under snow: 0 for a pine, whose boughs rise.
    pub hang: f32,
    /// How long a card is, in feet.
    pub long: f32,
    /// Neither stops shots nor gets in the way.
    pub soft: bool,
    /// The sheet with the moss that hangs from its limbs, and how much of it there is.
    pub drape: Option<(String, f32)>,
    /// How much thicker its foot is than the trunk above, for trees that stand in water.
    pub flare: f32,
    /// Between which heights over the water its ground may be, in feet.
    pub wet: Option<[f32; 2]>,
}

impl Default for Grown {
    fn default() -> Grown {
        Grown { form: Form::Leafy, cards: String::new(), snowy: None, tint: [1.0; 3], bark: [0.1, 0.075, 0.055], birch: false, feet: 40.0, droop: 0.2, spread: 1.0, stems: 1, full: 1.0, wood: None, girth: 0.6, clear: 0.35, wide: 0.25, lean: 0.0, hang: 0.0, long: 5.2, soft: false, drape: None, flare: 0.0, wet: None }
    }
}

/// How the plants are built, by their catalog names. The original version has none.
pub fn plants(dir: &Path) -> Any<HashMap<String, Grown>> {
    if is_new(dir) { list(dir, "plants.json") } else { Ok(HashMap::new()) }
}

/// `weapons.json`: the pictures of each sequence, and the pixel of each that belongs in the
/// middle of the screen.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Shown {
    file: String,
    aim: [i32; 2],
}

/// Reads one of the lists. One that isn't there yet is empty.
fn list<T: DeserializeOwned + Default>(dir: &Path, name: &str) -> Any<T> {
    let path = dir.join(name);
    if !path.exists() {
        return Ok(T::default());
    }
    file(&path, |d| serde_json::from_slice(d))
}

/// Takes `Group-Name--5-0` apart.
fn item(full: &str, resource: Resource) -> Any<Item> {
    let bad = || format!("{full} isn't a name like Group-Name--5-0");
    let (name, kind) = full.split_once("--").ok_or_else(bad)?;
    let (group, name) = name.split_once('-').ok_or_else(bad)?;
    let kind = kind.strip_suffix("-0").and_then(|k| k.parse().ok()).ok_or_else(bad)?;
    Ok(Item { group: group.into(), name: name.into(), folders: Default::default(), kind, resource, parts: Vec::new() })
}

fn new_catalog(dir: &Path) -> Any<Catalog> {
    // Much would be missing without a word if one of these were.
    for name in ["world.json", "menus.json", "texts.json", "weapons.json", "weapons/moves.json", "sounds.json", "plants.json"] {
        bytes(&dir.join(name))?;
    }
    let world: World = list(dir, "world.json")?;
    let mut all = Vec::new();
    for (name, p) in world.textures {
        let [min, max] = p.size;
        all.push(item(&name, Resource::Texture(catalog::Texture { file: p.file, offset: 0, scale: 1.0, min, max, outline: p.outline, feet: [0.0; 2] }))?);
    }
    for (name, t) in world.models {
        // As in the original's catalog, a model names its mesh, which is an item too.
        let frame = |item: String, role: &str, scale| Frame { item, role: role.into(), scale };
        let mut frames = Vec::new();
        if let Some(file) = t.mesh {
            let mesh = item(&name.replace("--19-", "--4-"), Resource::Mesh { file })?;
            frames.push(frame(mesh.full_name(), "3drep static", t.scale));
            all.push(mesh);
        }
        frames.push(frame(t.skin, "skin", 1.0));
        all.push(item(&name, Resource::Model(frames))?);
    }
    let weapons: BTreeMap<String, Vec<Shown>> = list(dir, "weapons.json")?;
    for (name, frames) in weapons {
        let frames = frames.into_iter().map(|f| SpriteFrame { name: f.file, rect: [0; 4], hot_spot: f.aim }).collect();
        all.push(item(&format!("Weapon-{name}--3-0"), Resource::Sprite { sheet: String::new(), frames })?);
    }
    let sounds: BTreeMap<String, Sound> = list(dir, "sounds.json")?;
    for (name, s) in sounds {
        all.push(item(&name, Resource::Sound(s))?);
    }
    let menus: BTreeMap<String, Control> = list(dir, "menus.json")?;
    for (name, c) in menus {
        all.push(item(&name, Resource::Control(c))?);
    }
    Ok(Catalog::new(all))
}

pub fn catalog(dir: &Path) -> Any<Catalog> {
    if is_new(dir) { new_catalog(dir) } else { file(&dir.join("DH2.cat"), catalog::read) }
}

/// Where the files of the sounds are.
pub fn sounds(dir: &Path) -> PathBuf {
    dir.join(if is_new(dir) { "sounds" } else { "Sound" })
}

/// In a download, one file has all sounds, because the terms of ElevenLabs don't allow to share them
/// as loose files: `D2SP`, how many there are, and for each the length of its name, the name, where
/// it starts and how long it is. `tools/package/sounds.py` makes it.
const SOUNDS: &str = "sounds.dat";

/// A file of a sound in the folder that `sounds` gave: a loose one, or a part of `sounds.dat`
/// beside that folder.
pub fn sound(folder: &Path, name: &str) -> Any<Vec<u8>> {
    let name = name.trim_start_matches('\\');
    let path = folder.join(name);
    let all = folder.with_file_name(SOUNDS);
    if path.exists() || !all.exists() {
        return bytes(&path);
    }
    match packed(&all, name) {
        Ok(Some(b)) => Ok(b),
        Ok(None) => Err(trouble(&path, "is missing", &"it isn't in sounds.dat").into()),
        Err(e) => Err(trouble(&all, "is damaged", &e).into()),
    }
}

fn packed(all: &Path, name: &str) -> std::io::Result<Option<Vec<u8>>> {
    use std::io::{Error, ErrorKind, Read, Seek, SeekFrom};
    let mut f = std::io::BufReader::new(std::fs::File::open(all)?);
    let whole = f.get_ref().metadata()?.len();
    let mut take = |size: u32, at: Option<u32>| {
        if at.unwrap_or(0) as u64 + size as u64 > whole {
            return Err(Error::from(ErrorKind::InvalidData));
        }
        if let Some(at) = at {
            f.seek(SeekFrom::Start(at.into()))?;
        }
        let mut b = vec![0; size as usize];
        f.read_exact(&mut b).map(|_| b)
    };
    let number = |b: Vec<u8>| u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
    if take(4, None)? != b"D2SP" {
        return Err(ErrorKind::InvalidData.into());
    }
    for _ in 0..number(take(4, None)?) {
        let long = number(take(4, None)?);
        let this = take(long, None)?;
        let (at, size) = (number(take(4, None)?), number(take(4, None)?));
        if this.eq_ignore_ascii_case(name.as_bytes()) {
            return take(size, Some(at)).map(Some);
        }
    }
    Ok(None)
}

/// Where the pictures are that the catalog names.
pub fn pictures(dir: &Path) -> PathBuf {
    if is_new(dir) { dir.into() } else { dir.join("Graphics") }
}

/// How many pixels the menus' pictures have, across and down, for each of the original's.
pub fn menu_scale(dir: &Path) -> Any<i32> {
    #[derive(Deserialize, Default)]
    #[serde(default)]
    struct Pack {
        menu_scale: Option<i32>,
    }
    let scale = list::<Pack>(dir, MARK)?.menu_scale.unwrap_or(1);
    if (1..=4).contains(&scale) { Ok(scale) } else { Err(format!("menu_scale can't be {scale}").into()) }
}

/// The texts of `texts.json`, by the numbers they have in the original program's string table.
pub fn texts(dir: &Path) -> Any<HashMap<u32, String>> {
    list(dir, "texts.json")
}

/// An animal, by the name of its file without `.adf`.
pub fn species(dir: &Path, name: &str) -> Any<Species> {
    if !is_new(dir) {
        return file(&dir.join(name).with_extension("adf"), animal::read);
    }
    let mut world: World = list(dir, "world.json")?;
    let a = world.animals.remove(name).ok_or_else(|| format!("no animal is called {name}"))?;
    Ok(Species {
        weight: a.weight,
        males: a.males,
        crowding: a.crowding,
        senses: a.senses,
        walk: a.walk_mph * animal::MPH,
        run: a.run_mph * animal::MPH,
        other: a.fly_mph * animal::MPH,
        unknown: [0; 10],
        turning: a.turning,
    })
}

/// How many pictures each movement of an animal has, if this is the new version: there its
/// pictures themselves don't exist.
pub fn clips(dir: &Path, model: &str) -> Any<Option<Vec<i32>>> {
    if !is_new(dir) {
        return Ok(None);
    }
    let mut world: World = list(dir, "world.json")?;
    world.clips.remove(model).map(Some).ok_or_else(|| format!("{model} has no movements").into())
}

/// Reads a PNG of any kind: width, height, and red, green, blue, alpha.
pub fn png(path: &Path) -> Any<(u32, u32, Vec<u8>)> {
    let read = |data: &[u8]| -> Any<_> {
        let mut d = png::Decoder::new(std::io::Cursor::new(data));
        d.set_transformations(png::Transformations::normalize_to_color8() | png::Transformations::ALPHA);
        let mut r = d.read_info()?;
        let mut p = vec![0; r.output_buffer_size()];
        let info = r.next_frame(&mut p)?;
        p.truncate(info.buffer_size());
        let p = match info.color_type {
            png::ColorType::Rgba => p,
            png::ColorType::Rgb => p.chunks(3).flat_map(|c| [c[0], c[1], c[2], 255]).collect(),
            png::ColorType::GrayscaleAlpha => p.chunks(2).flat_map(|c| [c[0], c[0], c[0], c[1]]).collect(),
            _ => p.iter().flat_map(|&c| [c, c, c, 255]).collect(),
        };
        Ok((info.width, info.height, p))
    };
    file(path, read)
}

pub fn texture(path: &Path) -> Any<Texture> {
    let (width, height, p) = png(path)?;
    Ok(Texture { width, height, palette: Vec::new(), levels: Vec::new(), direct: Some(p) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sound_comes_from_its_own_file_or_from_the_one_with_all() {
        let dir = std::env::temp_dir().join(format!("dh2-sounds-{}", std::process::id()));
        let folder = dir.join("sounds");
        std::fs::create_dir_all(&folder).unwrap();
        assert!(sound(&folder, "a.wav").unwrap_err().to_string().ends_with("is missing"));
        let mut all = b"D2SP".to_vec();
        for n in [2u32, 5] {
            all.extend(n.to_le_bytes());
        }
        all.extend(b"a.wav");
        for n in [42u32, 3, 5] {
            all.extend(n.to_le_bytes());
        }
        all.extend(b"b.wav");
        for n in [45u32, 2] {
            all.extend(n.to_le_bytes());
        }
        assert_eq!(all.len(), 42);
        all.extend(b"onetw");
        std::fs::write(dir.join(SOUNDS), &all).unwrap();
        assert_eq!((sound(&folder, "\\A.wav").unwrap(), sound(&folder, "b.wav").unwrap()), (b"one".to_vec(), b"tw".to_vec()));
        assert!(sound(&folder, "c.wav").unwrap_err().to_string().ends_with("is missing"));
        std::fs::write(folder.join("b.wav"), "loose").unwrap();
        assert_eq!(sound(&folder, "b.wav").unwrap(), b"loose");
        std::fs::write(dir.join(SOUNDS), &all[..43]).unwrap();
        assert!(sound(&folder, "a.wav").unwrap_err().to_string().ends_with("is damaged"));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_new_folder_reads_like_the_games() {
        let dir = std::env::temp_dir().join(format!("dh2-pack-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        assert!(!is_new(&dir));
        let put = |name: &str, text: &str| std::fs::write(dir.join(name), text).unwrap();
        put(MARK, "{}");
        put(
            "world.json",
            r#"{"textures": {"New-Oak--5-0": {"file": "oak.png", "size": [8, 20], "outline": [0.1, 0.4, 0.9, 0.6]}, "New-Skin--5-0": {"file": "oak.png"}},
                "models": {"New-Truck_Model--19-0": {"mesh": "truck.d2m", "skin": "New-Skin--5-0", "scale": 2}},
                "animals": {"Deer": {"weight": [90, 200], "males": 50, "crowding": 3, "senses": 1, "walk_mph": 2, "run_mph": 30, "turning": 0.5}},
                "clips": {"Buck": [1, 2]}}"#,
        );
        put("weapons.json", r#"{"raise": [{"file": "a.png", "aim": [3, 4]}]}"#);
        put("sounds.json", r#"{"Sound-Click--20-0": {"files": ["click.wav"], "far": 9}}"#);
        put("menus.json", r#"{"Screen-Intro--14-0": {"rect": [0, 0, 640, 480], "children": [{"class": "SButton", "id": 7}]}}"#);
        put("texts.json", r#"{"11030": "Rifle"}"#);
        put("plants.json", "{}");
        let said = catalog(&dir).err().unwrap().to_string();
        assert!(said.ends_with("moves.json is missing"), "{said}");
        std::fs::create_dir_all(dir.join("weapons")).unwrap();
        put("weapons/moves.json", "{}");
        crate::export::png(&dir.join("oak.png"), 1, 2, &[1, 2, 3, 0, 4, 5, 6, 255]).unwrap();
        let mut d = b"D2MS".to_vec();
        d.extend([0; 8]);
        std::fs::write(dir.join("truck.d2m"), d).unwrap();

        let mut g = crate::export::Game::open(&dir).unwrap();
        assert_eq!(g.texture("New-Oak--5-0").unwrap().rgba(), [1, 2, 3, 0, 4, 5, 6, 255]);
        assert_eq!((g.model("New-Truck_Model--19-0").unwrap().1, g.catalog.items.len()), (2.0, 7));
        assert!(matches!(&g.catalog.find("weapon-RAISE--3-0").unwrap().resource, Resource::Sprite { frames, .. } if frames[0].hot_spot == [3, 4]));
        assert!(matches!(&g.catalog.find("Screen-Intro--14-0").unwrap().resource, Resource::Control(c) if c.children[0].id == 7));
        assert!(matches!(&g.catalog.find("Sound-Click--20-0").unwrap().resource, Resource::Sound(s) if s.far == 9.0 && s.chance == 100));
        assert_eq!(texts(&dir).unwrap()[&11030], "Rifle");
        assert_eq!(species(&dir, "Deer").unwrap().weight, [90, 200]);
        assert_eq!(clips(&dir, "Buck").unwrap(), Some(vec![1, 2]));
        put("weapons.json", r#"{"raise": [{"file": "a.png", "aims": [3, 4]}]}"#);
        assert!(catalog(&dir).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
