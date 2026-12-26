//! What the menus need from the game's folder.

use crate::font::Font;
use crate::picture::Picture;
use crate::{Location, Screens, strings};
use dh2_formats::{map, pack};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub type Any<T> = Result<T, Box<dyn std::error::Error>>;

pub struct Assets {
    folder: PathBuf,
    scale: i32,
    pub font: Font,
    pub cursor: Picture,
    pictures: HashMap<String, Picture>,
}

fn read_picture(folder: &Path, name: &str, scale: i32) -> Any<Picture> {
    let path = folder.join(name);
    if path.extension().is_some_and(|e| e == "png") {
        let (w, h, p) = pack::png(&path)?;
        return Ok(Picture::from_rgba([w, h], &p, scale));
    }
    pack::file(&path, Picture::read)
}

impl Assets {
    pub fn open(game: &Path) -> Any<Assets> {
        let folder = pack::pictures(game);
        let [letters, cursor] = if pack::is_new(game) { ["menus/letters.png", "menus/cursor.png"] } else { ["letters master.bmp", "cursor.bmp"] };
        let scale = pack::menu_scale(game)?;
        let font = Font::new(read_picture(&folder, letters, scale)?);
        let cursor = read_picture(&folder, cursor, scale)?;
        Ok(Assets { folder, scale, font, cursor, pictures: HashMap::new() })
    }

    /// Reads a picture the first time it is asked for.
    pub fn load(&mut self, name: &str) -> Any<()> {
        if !self.pictures.contains_key(name) {
            let p = read_picture(&self.folder, name, self.scale)?;
            self.pictures.insert(name.to_string(), p);
        }
        Ok(())
    }

    pub fn picture(&self, name: &str) -> Option<&Picture> {
        self.pictures.get(name)
    }
}

/// Reads the screens, the names of weapons and equipment, and the places one can hunt.
pub fn read_screens(game: &Path) -> Any<Screens> {
    Screens::from_catalog(&pack::catalog(game)?, strings::open(game)?)
}

/// Every map except the target range (0x410dd0). One that is damaged is left out.
pub fn read_locations(game: &Path) -> Any<Vec<Location>> {
    let mut files: Vec<String> = std::fs::read_dir(game)
        .map_err(|e| format!("The game's folder can't be read: {e}"))?
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| n.to_uppercase().ends_with(".GMX") && !n.to_uppercase().contains("RANGE"))
        .collect();
    files.sort_by_key(|n| n.to_uppercase());
    let read = |file: String| -> Any<Location> {
        let m = pack::file(&game.join(&file), map::read)?;
        let text = |name| m.property(name).unwrap_or_default().to_string();
        let number = |name| text(name).trim().parse().unwrap_or(0);
        let pin = [number("DH2-MapX"), number("DH2-MapY")];
        Ok(Location { name: text("DH2-MapName"), about: text("DH2-MapDesc"), pin, file })
    };
    let mut why = None;
    let all: Vec<Location> = files.into_iter().filter_map(|f| read(f).map_err(|e| why = Some(e)).ok()).collect();
    match why {
        Some(e) if all.is_empty() => Err(e),
        None if all.is_empty() => Err("The game's maps (.gmx) are missing".into()),
        _ => Ok(all),
    }
}
