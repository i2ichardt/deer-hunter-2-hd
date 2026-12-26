//! What the player can set, kept in `Settings.txt` next to the hunters. Both versions of the game
//! use the same.

use crate::keys::Keys;
use dh2_preview::render::Quality;
use std::path::{Path, PathBuf};

const FILE: &str = "Settings.txt";
/// How far the view turns for each step of the mouse, at the middle of the ten speeds.
const TURN: f32 = 0.002;
const VIEWS: [f32; 6] = [50.0, 56.0, dh2_preview::render::FOV, 68.0, 74.0, 80.0];

#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    file: PathBuf,
    /// From 1 to 10.
    pub mouse: i32,
    pub inverted: bool,
    /// Which of [`VIEWS`].
    pub view: i32,
    /// How the woods are drawn. None finds out what this PC can do.
    pub quality: Option<Quality>,
    /// From 0 to 10.
    pub loudness: i32,
    pub full_screen: bool,
    /// Whether a new weapon has to be sighted in on the range first, as in the original.
    pub sighting: bool,
    pub keys: Keys,
}

/// Lines of `name = number`. What isn't understood is left out.
fn read(text: &str) -> impl Iterator<Item = (&str, i32)> {
    text.lines().filter_map(|l| l.split_once('=')).filter_map(|(n, v)| Some((n.trim(), v.trim().parse().ok()?)))
}

impl Settings {
    pub fn beside(hunters: &Path) -> Settings {
        let file = hunters.with_file_name(FILE);
        let text = std::fs::read_to_string(&file).unwrap_or_default();
        let mut s = Settings { file, mouse: 5, inverted: false, view: 2, quality: None, loudness: 10, full_screen: true, sighting: false, keys: Keys::read(&text) };
        for (name, v) in read(&text) {
            match name {
                "mouse speed" => s.mouse = v.clamp(1, 10),
                "mouse inverted" => s.inverted = v != 0,
                "view" => s.view = v.clamp(0, VIEWS.len() as i32 - 1),
                "quality" => s.quality = v.checked_sub(1).and_then(|i| Quality::ALL.get(i as usize).copied()),
                "loudness" => s.loudness = v.clamp(0, 10),
                "full screen" => s.full_screen = v != 0,
                "sighting in" => s.sighting = v != 0,
                _ => (),
            }
        }
        s
    }

    /// 0 is automatic.
    fn quality_number(&self) -> i32 {
        self.quality.map_or(0, |q| q as i32 + 1)
    }

    fn text(&self) -> String {
        let all = [
            ("mouse speed", self.mouse),
            ("mouse inverted", self.inverted as i32),
            ("view", self.view),
            ("quality", self.quality_number()),
            ("loudness", self.loudness),
            ("full screen", self.full_screen as i32),
            ("sighting in", self.sighting as i32),
        ];
        all.iter().map(|(n, v)| format!("{n} = {v}\r\n")).chain([self.keys.text()]).collect()
    }

    pub fn write(&self) -> Result<(), String> {
        std::fs::write(&self.file, self.text()).map_err(|e| format!("The settings can't be saved in {}: {e}", self.file.display()))
    }

    /// The rows of the settings page: what it is, and how it is set.
    pub fn rows(&self) -> Vec<(String, String)> {
        let either = |b: bool, yes: &str, no: &str| if b { yes.to_string() } else { no.to_string() };
        let all = [
            ("Mouse speed", self.mouse.to_string()),
            ("Mouse up and down", either(self.inverted, "Inverted", "Normal")),
            ("Field of view", format!("{} degrees", self.fov())),
            ("Graphics quality", self.quality.map_or("Automatic", Quality::name).into()),
            ("Loudness", if self.loudness == 0 { "Off".into() } else { format!("{} %", self.loudness * 10) }),
            ("Full screen", either(self.full_screen, "On", "Off")),
            ("New weapons", either(self.sighting, "Need sighting in", "Shoot straight")),
        ];
        all.map(|(n, v)| (n.to_string(), v)).into()
    }

    /// Turns the setting in a row up or down.
    pub fn change(&mut self, row: usize, by: i32) {
        match row {
            0 => self.mouse = (self.mouse + by).clamp(1, 10),
            1 => self.inverted = !self.inverted,
            2 => self.view = (self.view + by).clamp(0, VIEWS.len() as i32 - 1),
            3 => {
                let n = (self.quality_number() + by).clamp(0, Quality::ALL.len() as i32);
                self.quality = (n > 0).then(|| Quality::ALL[n as usize - 1]);
            }
            4 => self.loudness = (self.loudness + by).clamp(0, 10),
            5 => self.full_screen = !self.full_screen,
            6 => self.sighting = !self.sighting,
            _ => (),
        }
    }

    pub fn fov(&self) -> f32 {
        VIEWS[self.view as usize]
    }

    /// How far the view turns for each step of the mouse to the side, and down.
    pub fn turn(&self) -> [f32; 2] {
        let t = TURN * 1.25f32.powi(self.mouse - 5);
        [t, if self.inverted { -t } else { t }]
    }

    /// What all sounds are multiplied with. Half as loud to the ear is a third of the pressure.
    pub fn gain(&self) -> f32 {
        (self.loudness as f32 / 10.0).powf(1.6)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_come_back_as_they_were_written() {
        let folder = std::env::temp_dir().join(format!("dh2-settings-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let hunters = folder.join("Hunter.cfg");
        let mut s = Settings::beside(&hunters);
        assert_eq!((s.turn(), s.fov(), s.gain()), ([0.002, 0.002], dh2_preview::render::FOV, 1.0));
        for row in 0..7 {
            s.change(row, if row == 3 { 1 } else { -1 });
        }
        s.keys.set(3, crate::keys::Bound::key(winit::keyboard::KeyCode::KeyX).unwrap());
        s.write().unwrap();
        assert_eq!(Settings::beside(&hunters), s);
        assert_eq!(s.quality, Some(Quality::Low));
        assert!(s.inverted && s.sighting && !s.full_screen && s.turn()[1] < 0.0 && s.gain() < 1.0);
        for _ in 0..20 {
            s.change(0, 1);
            s.change(2, 1);
            s.change(4, -1);
        }
        assert_eq!((s.mouse, s.fov(), s.gain()), (10, 80.0, 0.0));
        std::fs::write(folder.join(FILE), "view = 99\nmouse speed = fast\nnothing").unwrap();
        assert_eq!((Settings::beside(&hunters).view, Settings::beside(&hunters).mouse), (5, 5));
        std::fs::remove_dir_all(folder).unwrap();
    }
}
