//! Draws the menus as the original does.

use crate::assets::{Any, Assets};
use crate::font::Align;
use crate::picture::{Picture, Rect, shifted};
use crate::{ACTIONS, CARET_MS, DIALOG_AT, EQUIPMENT, KEYS, LABELS, Menu, PINS, Placed, Screen, TOOLTIP_MS, VALUES, WEAPONS};
use dh2_formats::catalog::Control;
use dh2_formats::saves::{Hunter, Trophy};

pub const WIDTH: i32 = 640;
pub const HEIGHT: i32 = 480;
const TOOLTIP: [u8; 3] = [222, 186, 128];
/// Where the weapon and equipment screens put a name and a description (0x411d20, 0x40ed30).
/// Which pixel of the mouse pointer points, measured in pictures of the original.
pub const POINT: [i32; 2] = [3, 4];
const NAME: Rect = [57, 98, 311, 117];
const ABOUT: Rect = [72, 217, 292, 320];
/// The same on the location screen (0x4116b0). In the new version they are where controls with
/// the numbers `TITLE_AT` and `ABOUT_AT` are.
const PLACE_NAME: Rect = [422, 86, 589, 105];
const PLACE_ABOUT: Rect = [430, 130, 580, 210];
const TITLE_AT: u32 = 90;
const ABOUT_AT: u32 = 91;

unsafe extern "C" {
    fn _localtime64_s(to: *mut [i32; 9], time: *const i64) -> i32;
}

/// Month, day and year, where the PC is.
fn date(time: u32) -> [i32; 3] {
    let mut tm = [0; 9];
    // SAFETY: `tm` has the nine numbers of C's `struct tm`.
    unsafe { _localtime64_s(&mut tm, &(time as i64)) };
    [tm[4] + 1, tm[3], tm[5] + 1900]
}

fn percent(part: u32, of: u32) -> u32 {
    if of == 0 { 0 } else { (part as f64 / of as f64 * 100.0) as u32 }
}

/// The lines of the Choose Hunter screen, from control 201 on (0x410490).
fn hunter_lines(h: &Hunter) -> [String; 9] {
    [
        h.name.clone(),
        format!("Hours Played: {}", h.hours as i64),
        format!("Number of Hunts: {}", h.hunts),
        format!("Shots Fired: {}", h.shots),
        format!("Deer Hits: {}", h.deer_hits),
        format!("Hunting Accuracy: {}%", percent(h.deer_hits, h.shots)),
        format!("Target Shots Fired: {}", h.target_shots),
        format!("Target Hits: {}", h.target_hits),
        format!("Target Accuracy: {}%", percent(h.target_hits, h.target_shots)),
    ]
}

/// The lines of the trophy room and where they go (0x44c7f0).
fn trophy_lines(hunter: &str, t: &Trophy) -> Vec<(String, Rect)> {
    let [month, day, year] = date(t.time);
    let what = if t.firearm == 0 { "Archery" } else { "Firearm" };
    let score = if t.score < 0 { "Cheated!".into() } else { t.score.to_string() };
    let animal = match t.picture {
        1 => "Doe".into(),
        16 => "Fox".into(),
        17 => "Crow".into(),
        _ => format!("{} Point Buck", t.points),
    };
    let lines = [
        (format!("Hunter: {hunter}"), false),
        (format!("Date: {month}/{day}/{year}"), false),
        (format!("Location: {}", t.location), true),
        (format!("Weapon: {}", t.weapon), true),
        (format!("Type: {animal}"), false),
        (format!("{what} Score: {score}"), false),
    ];
    let mut y = 145;
    let place = |(text, may_wrap): (String, bool)| {
        let height = if may_wrap && text.len() >= 29 { 40 } else { 20 };
        y += height;
        (text, [75, y - height, 300, y])
    };
    lines.into_iter().map(place).collect()
}

impl Menu {
    /// Which picture of a control is shown.
    fn picture_of(&self, p: &Placed, front: bool) -> usize {
        if p.control.class == "SButton" {
            let chosen = match (self.screen, p.id) {
                (Screen::Location, 6003..=6005) => p.id - 6003 == self.season,
                (Screen::Location, 6006..=6008) => p.id - 6006 == self.time,
                (Screen::Location, PINS..6000) => (p.id - PINS) as usize == self.place,
                _ => false,
            };
            let hover = front && self.hover == Some(p.id);
            return match () {
                _ if chosen || front && self.pressed == Some(p.id) => 1,
                _ if !front && self.opener == Some(p.id) => 2,
                _ if hover => 2,
                _ => 0,
            };
        }
        let Some(h) = self.hunter() else { return 0 };
        let slot = |first: u32| h.equipment[(p.id - first) as usize];
        (match (self.screen, p.id) {
            (Screen::Lodge, 4006) | (Screen::Weapon, 7003) | (Screen::Equipment, 5005) => h.weapon,
            (Screen::Lodge, 4008) | (Screen::Weapon, 7005) | (Screen::Equipment, 5007) => h.season,
            (Screen::Lodge, 4015) | (Screen::Weapon, 7013) | (Screen::Equipment, 5015) => h.time,
            (Screen::Lodge, 4009..=4014) => slot(4009),
            (Screen::Weapon, 7006..=7011) => slot(7006),
            (Screen::Equipment, 5008..=5013) => slot(5008),
            (Screen::Weapon, 12) => self.weapon,
            (Screen::Equipment, 5014) => self.item,
            (Screen::Trophies, 17) => h.trophies.get(self.trophy).map_or(0, |t| t.picture),
            _ => 0,
        }) as usize
    }

    fn text_of(&self, c: &Control) -> String {
        if self.screen == Screen::Settings {
            let row = |first: u32| self.settings.get(c.id.checked_sub(first)? as usize);
            return if c.id < VALUES { row(LABELS).map(|r| r.0.clone()) } else { row(VALUES).map(|r| r.1.clone()) }.unwrap_or_default();
        }
        if matches!(self.screen, Screen::Controls | Screen::Help) {
            let rows = if self.screen == Screen::Help { &self.help } else { &self.keys };
            let row = |first: u32| rows.get(c.id.checked_sub(first)? as usize);
            return match c.id {
                KEYS.. => row(KEYS).map_or(String::new(), |r| r.1.clone()),
                _ => row(ACTIONS).map_or(String::new(), |r| r.0.clone()),
            };
        }
        let Some(h) = self.hunter() else { return String::new() };
        match (self.screen, c.id) {
            (Screen::Hunters, 201..=209) => hunter_lines(h)[c.id as usize - 201].clone(),
            (Screen::Lodge, 4007) | (Screen::Weapon, 7004) | (Screen::Equipment, 5006) => h.map_name.clone(),
            _ => String::new(),
        }
    }

    /// Texts that aren't controls in the catalog.
    fn more_texts(&self) -> Vec<(String, Rect)> {
        let string = |n: u32| self.screens.strings.get(&n).cloned().unwrap_or_default();
        let at = |id: u32, usual: Rect| {
            let own = self.screens.screens[&self.screen].children.iter().find(|c| c.id == id && c.class == "STextCtrl");
            own.map_or(usual, |c| c.rect)
        };
        match self.screen {
            Screen::Weapon => {
                let n = WEAPONS[(self.weapon as usize).min(WEAPONS.len() - 1)];
                vec![(string(n), at(TITLE_AT, NAME)), (string(n + 1), at(ABOUT_AT, ABOUT))]
            }
            Screen::Equipment => {
                let n = EQUIPMENT[self.item as usize - 1];
                vec![(string(n), at(TITLE_AT, NAME)), (string(n + 1), at(ABOUT_AT, ABOUT))]
            }
            Screen::Location => self.locations.get(self.place).map_or(Vec::new(), |l| {
                vec![(l.name.clone(), at(TITLE_AT, PLACE_NAME)), (l.about.clone(), at(ABOUT_AT, PLACE_ABOUT))]
            }),
            // The original leaves these pages empty.
            Screen::Hunters if self.has_settings() && self.hunter().is_none() => {
                vec![("Nobody hunts here yet.".into(), [66, 150, 304, 170]), ("Click New Hunter and give your hunter a name.".into(), [66, 180, 304, 240])]
            }
            Screen::Trophies if self.has_settings() && self.hunter().is_some_and(|h| h.trophies.is_empty()) => {
                vec![("No trophies yet.".into(), [72, 160, 314, 180]), ("Take a deer and walk up to it to tag it. Then it hangs here.".into(), [72, 190, 314, 270])]
            }
            Screen::Trophies => self.hunter().map_or(Vec::new(), |h| {
                h.trophies.get(self.trophy).map_or(Vec::new(), |t| trophy_lines(&h.name, t))
            }),
            _ => Vec::new(),
        }
    }

    fn draw_controls(&self, a: &mut Assets, to: &mut Picture, on: &Control, at: [i32; 2], front: bool) -> Any<()> {
        if let Some(name) = on.pictures.first() {
            a.load(name)?;
            let p = a.picture(name).unwrap();
            to.draw(p, p.whole(), shifted(p.whole(), at[0], at[1]));
        }
        for p in self.placed(on, at) {
            let c = p.control;
            match c.class.as_str() {
                "STextCtrl" => {
                    // The trophy room's heading is the only text that is in the catalog.
                    let text = if c.id == 65535 { c.text.clone() } else { self.text_of(c) };
                    // The place next to the weapon is in the middle, though the catalog doesn't say so.
                    let align = if matches!(c.id, 4007 | 7004 | 5006) { Align::Middle } else { Align::of(c.style) };
                    a.font.text(to, &text, p.rect, align);
                }
                // 0x46ae00
                "SEditBox" => {
                    let [x, top, _, bottom] = p.rect;
                    a.font.line(to, &self.name, x + 3, top + 3);
                    if (self.now.wrapping_sub(self.caret_since) / CARET_MS).is_multiple_of(2) {
                        let x = x + 3 + a.font.width(&self.name[..self.caret]);
                        to.fill([x, top + 4, x + 1, bottom - 4], [0; 3]);
                    }
                }
                "SButton" if self.bare => (),
                _ => {
                    let i = self.picture_of(&p, front);
                    if let Some(name) = c.pictures.get(i).or(c.pictures.first()) {
                        a.load(name)?;
                        let picture = a.picture(name).unwrap();
                        to.draw(picture, picture.whole(), p.rect);
                    }
                }
            }
        }
        Ok(())
    }

    /// The whole screen, with the mouse pointer if asked.
    pub fn draw(&self, a: &mut Assets, pointer: bool) -> Any<Picture> {
        let mut to = Picture::scaled(WIDTH, HEIGHT, a.font.scale());
        let screen = &self.screens.screens[&self.screen];
        // Buttons that are partly on the picture beside the screen can't light up yet.
        let still = self.beside().is_none() || self.screen != Screen::Main || self.scroll >= crate::SCROLL_END;
        self.draw_controls(a, &mut to, screen, [-self.scrolled(), 0], self.dialog.is_none() && still)?;
        for (text, rect) in self.more_texts() {
            a.font.text(&mut to, &text, rect, Align::Left);
        }
        if let Some(d) = self.dialog {
            self.draw_controls(a, &mut to, &self.screens.dialogs[&d], DIALOG_AT, true)?;
        }
        self.draw_tooltip(a, &mut to);
        if pointer {
            let [x, y] = self.mouse;
            to.draw(&a.cursor, a.cursor.whole(), shifted(a.cursor.whole(), x - POINT[0], y - POINT[1]));
        }
        Ok(to)
    }

    /// 0x46ab10
    fn draw_tooltip(&self, a: &Assets, to: &mut Picture) {
        let Some(id) = self.hover.filter(|_| self.dialog.is_none()) else { return };
        let Some(text) = self.tooltip(id) else { return };
        if self.now.wrapping_sub(self.hover_since) < TOOLTIP_MS {
            return;
        }
        let (on, at) = self.front();
        let Some(r) = self.placed(on, at).iter().find(|p| p.id == id).map(|p| p.rect) else { return };
        let (w, h) = (a.font.width(text), a.font.height());
        let mut b = [r[2] - w, r[3], r[2] + 4, r[3] + 2 + h];
        if b[3] >= HEIGHT {
            b[3] = HEIGHT - 1;
            b[1] = b[3] - h;
        }
        to.fill(b, [0; 3]);
        to.fill([b[0] + 1, b[1] + 1, b[2] - 1, b[3] - 1], TOOLTIP);
        a.font.line(to, text, b[0] + 2, b[1] + 2);
    }
}
