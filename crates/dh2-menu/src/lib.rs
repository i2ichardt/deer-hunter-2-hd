//! The menus of Deer Hunter II, from the main menu to the start of a hunt.
//!
//! [`Menu`] is told what the mouse and keyboard do and what time it is. It says what should
//! happen through [`Event`]s and draws itself. `docs/MENUS.md` says where the rules come from.

pub mod assets;
pub mod draw;
pub mod font;
pub mod picture;
pub mod sounds;
pub mod strings;
pub mod window;

use dh2_formats::catalog::{Catalog, Control, Resource};
use dh2_formats::saves::{Hunter, Hunters};
use picture::{Rect, contains, shifted};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Screen {
    Main,
    Help,
    Credits,
    Hunters,
    Trophies,
    Lodge,
    Location,
    Weapon,
    Equipment,
    /// Only the new version has these two.
    Settings,
    Controls,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Dialog {
    NewHunter,
    SameName,
    DeleteHunter,
    DeleteTrophy,
}

/// What the rest of the game has to do.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Event {
    /// Play a sound, by its number in the game (`dh2-sound`).
    Sound(u32),
    /// Stop these voices: their screen is gone.
    Silence(&'static [u32]),
    /// Write `Hunter.cfg`.
    Save,
    /// Print the trophy.
    Print,
    Range,
    Hunt,
    /// Change between the new version and the original.
    OtherVersion,
    /// The setting in this row goes up or down.
    Setting(usize, i32),
    /// The key in this row of the controls page is to be changed.
    ChangeKey(usize),
    /// All keys are to be as they were at first.
    UsualKeys,
    Quit,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Key {
    Enter,
    Escape,
    Backspace,
    Left,
    Right,
    Other,
}

/// A map one can hunt on.
#[derive(Debug, Clone, PartialEq)]
pub struct Location {
    pub file: String,
    pub name: String,
    pub about: String,
    /// Where it is on the map of the country.
    pub pin: [i32; 2],
}

/// What is on each screen, and the names of weapons and equipment.
pub struct Screens {
    screens: HashMap<Screen, Control>,
    dialogs: HashMap<Dialog, Control>,
    strings: HashMap<u32, String>,
}

pub const HOVER: u32 = 6;
pub const CLICK: u32 = 3;
const HUNTER_DELETED: [u32; 2] = [86, 87];
const TROPHY_DELETED: [u32; 2] = [88, 89];
/// Where the wide picture of the main menu stops.
const SCROLL_END: i32 = 640;
/// Where dialogs are.
const DIALOG_AT: [i32; 2] = [121, 93];
/// The first pin on the map of the country.
const PINS: u32 = 600;
const PIN: u32 = 13;
/// How much more to each side the pictures beside a screen have.
pub const SIDE: i32 = 107;
/// The settings page: its texts, its values, and the arrows beside them, by row.
const LABELS: u32 = 800;
const ARROWS: u32 = 810;
const VALUES: u32 = 830;
const SETTINGS_DONE: u32 = 860;
const USUAL_KEYS: u32 = 862;
/// The tabs of the settings.
const TO_SETTINGS: u32 = 863;
const TO_CONTROLS: u32 = 864;
/// The controls page: what is done, the buttons to change its key, and the key, by row. All keys
/// for what is in the pack are in one text on the help page.
const ACTIONS: u32 = 900;
const CHANGE: u32 = 930;
const KEYS: u32 = 960;
const PLAY_ORIGINAL: u32 = 861;
/// The decoy and the tree stand when they are packed: they take two slots each.
const BIG_DECOY: u32 = 15;
const BIG_STAND: u32 = 16;
const DECOY: u32 = 5;
const STAND: u32 = 9;
/// The line where one types shows and hides this often: the usual setting of Windows.
const CARET_MS: u32 = 530;
/// The longest name of a hunter (0x410184).
const NAME_LETTERS: usize = 16;
/// Tooltips wait this long.
const TOOLTIP_MS: u32 = 500;

/// Weapons in the order of the weapon screen, by their name in the string table. The next two
/// numbers are the description and a tooltip.
const WEAPONS: [u32; 9] = [11030, 11020, 11000, 11010, 11050, 11040, 11060, 11070, 11080];
/// Equipment from 1 on.
const EQUIPMENT: [u32; 13] =
    [10070, 10030, 10110, 10120, 10040, 10000, 10010, 10020, 10060, 10090, 10100, 10080, 10050];

impl Screens {
    pub fn from_catalog(c: &Catalog, strings: HashMap<u32, String>) -> assets::Any<Screens> {
        let find = |name: &str| match c.find(name).map(|i| &i.resource) {
            Some(Resource::Control(k)) => Ok(k.clone()),
            _ => Err(format!("{name} isn't in the catalog")),
        };
        let screens = [
            (Screen::Main, "IntroScreen-Intro--14-0"),
            (Screen::Help, "HelpScreen-Help--14-0"),
            (Screen::Credits, "GameCreditsScreen-gc--14-0"),
            (Screen::Hunters, "ChooseHunterScreen-ch--14-0"),
            (Screen::Trophies, "TrophyRoomScreen-tr--14-0"),
            (Screen::Lodge, "HuntingLodgeScreen-hl--14-0"),
            (Screen::Location, "ChooseLocationScreen-cl--14-0"),
            (Screen::Weapon, "ChooseWeaponScreen-cw--14-0"),
            (Screen::Equipment, "ChooseEquipmentScreen-ce--14-0"),
        ];
        let dialogs = [
            (Dialog::NewHunter, "CreateHunterDialog-nh--11-0"),
            (Dialog::SameName, "IdenticalHunterDialog-ih--11-0"),
            (Dialog::DeleteHunter, "DeleteHunterDialog-dh--11-0"),
            (Dialog::DeleteTrophy, "DeleteTrophyDialog-dt--11-0"),
        ];
        let mut screens = screens.iter().map(|(s, n)| Ok((*s, find(n)?))).collect::<Result<HashMap<_, _>, String>>()?;
        if let Ok(settings) = find("SettingsScreen-st--14-0") {
            screens.insert(Screen::Settings, settings);
        }
        if let Ok(controls) = find("ControlsScreen-co--14-0") {
            screens.insert(Screen::Controls, controls);
        }
        Ok(Screens {
            screens,
            dialogs: dialogs.iter().map(|(d, n)| Ok((*d, find(n)?))).collect::<Result<_, String>>()?,
            strings,
        })
    }
}

/// What can still be speaking when a screen is left, and stops then.
fn silenced(s: Screen) -> &'static [u32] {
    match s {
        Screen::Hunters => &HUNTER_DELETED,
        Screen::Trophies => &[156, 88, 157, 89],
        _ => voices(s),
    }
}

/// The voices of a screen, one of which speaks when it opens.
fn voices(s: Screen) -> &'static [u32] {
    match s {
        Screen::Main => &[92, 93, 94, 95],
        Screen::Location => &[84, 85],
        Screen::Equipment => &[140, 141],
        Screen::Weapon => &[142, 143],
        Screen::Trophies => &[156, 157],
        _ => &[],
    }
}

pub struct Menu {
    pub hunters: Hunters,
    /// Which hunter plays.
    pub current: usize,
    pub screen: Screen,
    pub dialog: Option<Dialog>,
    /// The rows of the settings page: what it is, and how it is set.
    pub settings: Vec<(String, String)>,
    /// The rows of the controls page: what is done, and with which key.
    pub keys: Vec<(String, String)>,
    /// The list in How to Play: what is done, and with which key.
    pub help: Vec<(String, String)>,
    /// Without its buttons, for a picture to keep.
    pub bare: bool,
    /// Where one goes from the settings.
    back: Screen,
    screens: Screens,
    pub locations: Vec<Location>,
    /// The name being typed, and how many letters are before the caret.
    name: String,
    caret: usize,
    caret_since: u32,
    changed: bool,
    trophy: usize,
    place: usize,
    season: u32,
    time: u32,
    /// The weapon and the piece of equipment being looked at.
    weapon: u32,
    item: u32,
    /// After how many milliseconds the main menu starts to scroll by itself.
    pub scrolls_after: u32,
    scroll: i32,
    scrolling: bool,
    scroll_step: u32,
    opened: u32,
    mouse: [i32; 2],
    hover: Option<u32>,
    hover_since: u32,
    pressed: Option<u32>,
    /// The button that was pressed last on the screen. It stays lit while its dialog is open.
    opener: Option<u32>,
    now: u32,
    random: u32,
    events: Vec<Event>,
}

/// A control that is on the screen now, where it is now.
pub struct Placed<'a> {
    pub control: &'a Control,
    pub id: u32,
    pub rect: Rect,
}

impl Menu {
    pub fn new(screens: Screens, locations: Vec<Location>, hunters: Hunters, now: u32) -> Menu {
        let mut m = Menu {
            hunters,
            current: 0,
            screen: Screen::Main,
            dialog: None,
            settings: Vec::new(),
            keys: Vec::new(),
            help: Vec::new(),
            back: Screen::Main,
            screens,
            locations,
            name: String::new(),
            caret: 0,
            caret_since: now,
            changed: false,
            trophy: 0,
            place: 0,
            season: 0,
            time: 0,
            weapon: 0,
            item: 1,
            // 100 ticks of a timer of 0.1 seconds, and then one more.
            scrolls_after: 10_000,
            scroll: 0,
            bare: false,
            scrolling: false,
            scroll_step: now,
            opened: now,
            mouse: [-1, -1],
            hover: None,
            hover_since: now,
            pressed: None,
            opener: None,
            now,
            random: now,
            events: Vec::new(),
        };
        m.enter();
        m
    }

    /// What happened since the last call.
    pub fn events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    pub fn hunter(&self) -> Option<&Hunter> {
        self.hunters.list.get(self.current)
    }

    fn hunter_mut(&mut self) -> Option<&mut Hunter> {
        self.hunters.list.get_mut(self.current)
    }

    fn say_one_of(&mut self, voices: &[u32]) {
        self.random = self.random.wrapping_mul(214013).wrapping_add(2531011);
        if !voices.is_empty() {
            let i = (self.random >> 16) as usize % voices.len();
            self.events.push(Event::Sound(voices[i]));
        }
    }

    /// Goes to a screen, saving what was chosen on the last one.
    pub fn go(&mut self, to: Screen) {
        let from = self.screen;
        let (season, time) = (self.season, self.time);
        let place = self.locations.get(self.place).map(|l| (l.file.clone(), l.name.clone()));
        match from {
            Screen::Location => {
                if let (Some(h), Some(place)) = (self.hunter_mut(), place) {
                    (h.map_file, h.map_name) = place;
                    (h.season, h.time) = (season, time);
                }
                self.events.push(Event::Save);
            }
            Screen::Weapon | Screen::Equipment => self.events.push(Event::Save),
            Screen::Trophies if self.hunter().is_some() => self.events.push(Event::Save),
            Screen::Hunters if self.changed => self.events.push(Event::Save),
            _ => (),
        }
        self.changed = false;
        if to == Screen::Settings && from != Screen::Controls {
            self.back = from;
        }
        if !silenced(from).is_empty() {
            self.events.push(Event::Silence(silenced(from)));
        }
        self.screen = to;
        self.enter();
    }

    /// A button that is under the mouse already only notices when the mouse moves.
    fn enter(&mut self) {
        self.hover = None;
        self.opened = self.now;
        self.trophy = 0;
        if let Some(h) = self.hunters.list.get(self.current) {
            (self.season, self.time) = (h.season, h.time);
            let place = self.locations.iter().position(|l| l.file == h.map_file);
            self.place = place.unwrap_or(0);
            if self.screen == Screen::Weapon {
                self.weapon = h.weapon;
            }
        }
        self.say_one_of(voices(self.screen));
    }

    /// The dialog if there is one, else the screen, and where it is.
    fn front(&self) -> (&Control, [i32; 2]) {
        match self.dialog {
            Some(d) => (&self.screens.dialogs[&d], DIALOG_AT),
            None => (&self.screens.screens[&self.screen], [-self.scrolled(), 0]),
        }
    }

    /// The picture that goes on beside the screen in a wide window, if there is one, and where
    /// the page is on it. The new version keeps its name in the text of the screen.
    pub fn beside(&self) -> Option<(&str, i32)> {
        let name = &self.screens.screens[&self.screen].text;
        name.ends_with(".png").then_some((name, SIDE + self.scrolled()))
    }

    /// How far the main menu has scrolled, of 640.
    pub fn scrolled(&self) -> i32 {
        if self.screen == Screen::Main { self.scroll } else { 0 }
    }

    /// Everything on a screen in the order it is drawn.
    fn placed<'a>(&self, on: &'a Control, at: [i32; 2]) -> Vec<Placed<'a>> {
        let mut all = Vec::new();
        for c in &on.children {
            let mut rect = shifted(c.rect, at[0], at[1]);
            if self.dialog.is_none() {
                match (self.screen, c.id) {
                    // A page with room for more keys than there are.
                    (Screen::Controls, ACTIONS..990) if (c.id - ACTIONS) as usize % 30 >= self.keys.len() => continue,
                    // Not in the middle of a hunt.
                    (Screen::Settings, PLAY_ORIGINAL) if self.back != Screen::Main => continue,
                    (Screen::Location, PIN) => {
                        let (w, h) = (c.rect[2] - c.rect[0], c.rect[3] - c.rect[1]);
                        for (i, l) in self.locations.iter().enumerate() {
                            let (x, y) = (l.pin[0] + 0x23, l.pin[1] + 0x79);
                            all.push(Placed { control: c, id: PINS + i as u32, rect: [x, y, x + w, y + h] });
                        }
                        continue;
                    }
                    (Screen::Lodge | Screen::Weapon | Screen::Equipment, BIG_DECOY) => {
                        if self.packed()[3] != DECOY {
                            continue;
                        }
                        rect = [421, 294, 534, 349];
                    }
                    (Screen::Lodge | Screen::Weapon | Screen::Equipment, BIG_STAND) => {
                        if self.packed()[2] != STAND {
                            continue;
                        }
                        rect = [537, 236, 592, 349];
                    }
                    _ => (),
                }
            }
            all.push(Placed { control: c, id: c.id, rect });
        }
        all
    }

    fn packed(&self) -> [u32; 6] {
        self.hunter().map_or([0; 6], |h| h.equipment)
    }

    /// The control under the mouse that can be pressed. What is drawn last is on top.
    fn under_mouse(&self) -> Option<u32> {
        let (on, at) = self.front();
        let slots = self.dialog.is_none() && self.screen == Screen::Equipment;
        // The decoy and the stand are only pictures over their slots.
        let pressable = |p: &&Placed| match p.id {
            BIG_DECOY | BIG_STAND => false,
            5008..5014 if slots => true,
            _ => p.control.class == "SButton",
        };
        let all = self.placed(on, at);
        all.iter().rev().filter(pressable).find(|p| contains(p.rect, self.mouse[0], self.mouse[1])).map(|p| p.id)
    }

    /// The middle of a control that is on the screen now, for tests that click.
    pub fn place(&self, id: u32) -> Option<[i32; 2]> {
        let (on, at) = self.front();
        self.placed(on, at).iter().find(|p| p.id == id).map(|p| [(p.rect[0] + p.rect[2]) / 2, (p.rect[1] + p.rect[3]) / 2])
    }

    /// Where the buttons and other things to click are.
    pub fn buttons(&self) -> Vec<Rect> {
        let (on, at) = self.front();
        self.placed(on, at).iter().filter(|p| p.control.class != "STextCtrl" && self.is_button(p.id)).map(|p| p.rect).collect()
    }

    fn is_button(&self, id: u32) -> bool {
        !(self.dialog.is_none() && self.screen == Screen::Equipment && (5008..5014).contains(&id))
    }

    pub fn mouse_move(&mut self, x: i32, y: i32) {
        self.mouse = [x, y];
        self.mouse_moved();
    }

    fn mouse_moved(&mut self) {
        let under = self.under_mouse();
        if under != self.hover {
            self.hover = under;
            self.hover_since = self.now;
            if under.is_some_and(|id| self.is_button(id)) {
                self.events.push(Event::Sound(HOVER));
            }
        }
    }

    /// Buttons work when they are pressed, not when they are let go.
    pub fn mouse_down(&mut self) {
        if self.skip_scroll() {
            return;
        }
        let Some(id) = self.under_mouse() else {
            self.click_name();
            return;
        };
        self.pressed = Some(id);
        if self.is_button(id) {
            self.events.push(Event::Sound(CLICK));
        }
        match self.dialog {
            Some(d) => self.answer(d, id == 1),
            None => {
                self.opener = Some(id);
                self.press(id);
            }
        }
    }

    /// Puts the caret where the name is clicked, as if every letter were 6 wide (0x46b2d0).
    fn click_name(&mut self) {
        let (on, at) = self.front();
        let all = self.placed(on, at);
        let Some(r) = all.iter().find(|p| p.control.class == "SEditBox").map(|p| p.rect) else { return };
        if contains(r, self.mouse[0], self.mouse[1]) {
            let x = (self.mouse[0] - r[0]) as usize;
            self.caret = if x < 5 { 0 } else { (x / 6 + 1).min(self.name.len()) };
        }
    }

    pub fn mouse_up(&mut self) {
        self.pressed = None;
    }

    pub fn key(&mut self, key: Key) {
        if self.skip_scroll() {
            return;
        }
        if key == Key::Escape && self.in_settings() {
            return self.go(self.back);
        }
        // The other dialogs only listen to the mouse.
        if self.dialog != Some(Dialog::NewHunter) {
            return;
        }
        match key {
            Key::Enter => self.answer(Dialog::NewHunter, true),
            Key::Escape => self.answer(Dialog::NewHunter, false),
            Key::Backspace if self.caret > 0 => {
                self.caret -= 1;
                self.name.remove(self.caret);
            }
            Key::Left => self.caret = self.caret.saturating_sub(1),
            Key::Right => self.caret = (self.caret + 1).min(self.name.len()),
            _ => (),
        }
    }

    /// Back to where one came from, for a game controller. Whatever is asked is answered with no.
    pub fn leave(&mut self) {
        if self.skip_scroll() {
            return;
        }
        if let Some(d) = self.dialog {
            self.events.push(Event::Sound(CLICK));
            return self.answer(d, false);
        }
        let id = match self.screen {
            Screen::Main => return,
            Screen::Help | Screen::Credits => 1,
            Screen::Hunters => 2003,
            Screen::Trophies => 3001,
            Screen::Lodge => 4004,
            Screen::Location => 6000,
            Screen::Weapon => 7000,
            Screen::Equipment => 5002,
            Screen::Settings | Screen::Controls => SETTINGS_DONE,
        };
        self.events.push(Event::Sound(CLICK));
        self.press(id);
    }

    /// Offers a name to someone who has no keyboard at hand: the first free one of "Hunter 1" and
    /// so on.
    pub fn offer_name(&mut self) {
        if self.dialog == Some(Dialog::NewHunter) && self.name.is_empty() {
            let name = (1..).map(|n| format!("Hunter {n}")).find(|n| self.hunters.list.iter().all(|h| h.name != *n));
            self.name = name.unwrap_or_default();
            self.caret = self.name.len();
        }
    }

    /// A letter of a new hunter's name.
    pub fn letter(&mut self, c: char) {
        let typing = self.dialog == Some(Dialog::NewHunter);
        if typing && (' '..='~').contains(&c) && self.name.len() < NAME_LETTERS {
            self.name.insert(self.caret, c);
            self.caret += 1;
        }
    }

    /// The main menu starts with a wide picture that scrolls to the buttons. Something pressed
    /// starts it, or once it moves, ends it (0x435860).
    fn skip_scroll(&mut self) -> bool {
        if self.screen != Screen::Main || self.dialog.is_some() || self.scroll >= SCROLL_END {
            return false;
        }
        if self.scroll > 0 {
            self.scroll = SCROLL_END;
            self.scrolling = false;
        } else {
            self.scrolling = true;
        }
        true
    }

    /// Whether the mouse is on the key in this row of the controls page.
    pub fn on_key(&self, row: usize) -> bool {
        self.hover == Some(CHANGE + row as u32)
    }

    pub fn in_settings(&self) -> bool {
        matches!(self.screen, Screen::Settings | Screen::Controls)
    }

    pub fn has_settings(&self) -> bool {
        self.screens.screens.contains_key(&Screen::Settings)
    }

    /// The time it was told last.
    pub fn now(&self) -> u32 {
        self.now
    }

    /// Goes on to the time `now`, in milliseconds.
    pub fn tick(&mut self, now: u32) {
        self.now = now;
        if self.screen != Screen::Main {
            return;
        }
        if self.scroll == 0 && now.wrapping_sub(self.opened) > self.scrolls_after {
            self.scrolling = true;
        }
        if now.wrapping_sub(self.scroll_step) > 10 {
            self.scroll_step = now;
            if self.scrolling {
                self.scroll = (self.scroll + 3).min(SCROLL_END);
                self.scrolling = self.scroll < SCROLL_END;
                self.mouse_moved();
            }
        }
    }

    fn answer(&mut self, d: Dialog, yes: bool) {
        self.dialog = None;
        if !yes {
            return;
        }
        match d {
            Dialog::SameName => (),
            Dialog::NewHunter => {
                let name = std::mem::take(&mut self.name);
                if name.is_empty() {
                    return;
                }
                if self.hunters.list.iter().any(|h| h.name == name) {
                    self.dialog = Some(Dialog::SameName);
                    return;
                }
                self.hunters.list.insert(0, Hunter::new(&name));
                self.current = 0;
                self.changed = true;
            }
            Dialog::DeleteHunter => {
                self.say_one_of(&HUNTER_DELETED);
                self.hunters.list.remove(self.current);
                self.current = wrapped(self.current, 0, self.hunters.list.len());
                self.changed = true;
            }
            Dialog::DeleteTrophy => {
                self.say_one_of(&TROPHY_DELETED);
                let i = self.trophy;
                if let Some(h) = self.hunter_mut() {
                    h.trophies.remove(i);
                    self.trophy = wrapped(i, 0, self.trophies());
                }
            }
        }
    }

    fn ask_name(&mut self) {
        self.name.clear();
        (self.caret, self.caret_since) = (0, self.now);
        self.dialog = Some(Dialog::NewHunter);
    }

    fn trophies(&self) -> usize {
        self.hunter().map_or(0, |h| h.trophies.len())
    }

    fn press(&mut self, id: u32) {
        let hunters = self.hunters.list.len();
        match (self.screen, id) {
            (Screen::Main, 1000) => {
                self.go(Screen::Hunters);
                if hunters == 0 && self.has_settings() {
                    self.ask_name();
                }
            }
            (Screen::Main, 1001) => self.go(Screen::Help),
            (Screen::Main, 1002) if self.has_settings() => self.go(Screen::Settings),
            (Screen::Main, 1003) => self.go(Screen::Credits),
            (Screen::Main, 1004) => self.events.push(Event::Quit),
            (Screen::Help | Screen::Credits, 1) => self.go(Screen::Main),

            (Screen::Hunters, 2000) => self.ask_name(),
            // In the original nothing happens.
            (Screen::Hunters, 2004) if hunters == 0 && self.has_settings() => self.ask_name(),
            (Screen::Hunters, 2001) if hunters > 0 => self.dialog = Some(Dialog::DeleteHunter),
            (Screen::Hunters, 2002) if hunters > 0 => self.go(Screen::Trophies),
            (Screen::Hunters, 2003) => self.go(Screen::Main),
            (Screen::Hunters, 2004) if hunters > 0 => self.go(Screen::Lodge),
            (Screen::Hunters, 2005) => self.current = wrapped(self.current, 1, hunters),
            (Screen::Hunters, 2006) => self.current = wrapped(self.current, -1, hunters),

            (Screen::Trophies, 3000) if self.trophies() > 0 => self.dialog = Some(Dialog::DeleteTrophy),
            (Screen::Trophies, 3001) => self.go(Screen::Hunters),
            (Screen::Trophies, 3002) if self.trophies() > 0 => self.events.push(Event::Print),
            (Screen::Trophies, 3003) => self.trophy = wrapped(self.trophy, 1, self.trophies()),
            (Screen::Trophies, 3004) => self.trophy = wrapped(self.trophy, -1, self.trophies()),

            (Screen::Lodge, 4000) => self.events.push(Event::Range),
            (Screen::Lodge, 4001) => self.go(Screen::Weapon),
            (Screen::Lodge, 4002) => self.go(Screen::Location),
            (Screen::Lodge, 4003) => self.go(Screen::Equipment),
            (Screen::Lodge, 4004) => self.go(Screen::Main),
            (Screen::Lodge, 4005) => {
                let file = self.hunter().map(|h| h.map_file.to_uppercase());
                if self.locations.iter().any(|l| Some(l.file.to_uppercase()) == file) {
                    self.events.push(Event::Hunt);
                } else {
                    self.go(Screen::Location);
                }
            }

            (Screen::Location, 6000) => self.go(Screen::Lodge),
            (Screen::Location, 6001) => self.place = wrapped(self.place, 1, self.locations.len()),
            (Screen::Location, 6002) => self.place = wrapped(self.place, -1, self.locations.len()),
            (Screen::Location, 6003..=6005) => self.season = id - 6003,
            (Screen::Location, 6006..=6008) => self.time = id - 6006,
            (Screen::Location, PINS..6000) => self.place = (id - PINS) as usize,

            (Screen::Weapon, 7000) => self.go(Screen::Lodge),
            (Screen::Weapon, 7001) => self.weapon = wrapped(self.weapon as usize, -1, WEAPONS.len()) as u32,
            (Screen::Weapon, 7002) => self.weapon = wrapped(self.weapon as usize, 1, WEAPONS.len()) as u32,
            (Screen::Weapon, 7012) => {
                let w = self.weapon;
                if let Some(h) = self.hunter_mut() {
                    h.weapon = w;
                }
            }

            (Screen::Equipment, 5000) => {
                let i = self.item;
                if let Some(h) = self.hunter_mut() {
                    pack(&mut h.equipment, i);
                }
            }
            (Screen::Equipment, 5001) => self.unpack(self.item),
            (Screen::Equipment, 5002) => self.go(Screen::Lodge),
            (Screen::Equipment, 5003) => {
                self.item = wrapped(self.item as usize - 1, -1, EQUIPMENT.len()) as u32 + 1;
            }
            (Screen::Equipment, 5004) => {
                self.item = wrapped(self.item as usize - 1, 1, EQUIPMENT.len()) as u32 + 1;
            }
            (Screen::Equipment, 5008..=5013) => self.unpack(self.packed()[id as usize - 5008]),

            (Screen::Settings | Screen::Controls, SETTINGS_DONE) => self.go(self.back),
            (Screen::Settings, TO_CONTROLS) => self.go(Screen::Controls),
            (Screen::Controls, TO_SETTINGS) => self.go(Screen::Settings),
            (Screen::Controls, USUAL_KEYS) => self.events.push(Event::UsualKeys),
            (Screen::Controls, CHANGE..KEYS) => self.events.push(Event::ChangeKey((id - CHANGE) as usize)),
            (Screen::Settings, PLAY_ORIGINAL) => self.events.push(Event::OtherVersion),
            (Screen::Settings, ARROWS..VALUES) => {
                let (row, up) = ((id - ARROWS) / 2, (id - ARROWS) % 2 == 1);
                self.events.push(Event::Setting(row as usize, if up { 1 } else { -1 }));
            }
            _ => (),
        }
    }

    /// Takes something out of every slot it is in (0x40f8a0).
    fn unpack(&mut self, item: u32) {
        if let Some(h) = self.hunter_mut() {
            h.equipment.iter_mut().filter(|e| **e == item).for_each(|e| *e = 0);
        }
    }

    fn tooltip(&self, id: u32) -> Option<&'static str> {
        Some(match (self.screen, id) {
            (Screen::Hunters, 2005 | 2006) => "Select Hunter",
            (Screen::Lodge, 4005) => "Go Hunt",
            (Screen::Location, 6001) => "Show Next",
            (Screen::Location, 6002) => "Show Previous",
            (Screen::Location, 6003..=6005) => "Deer Behavior",
            (Screen::Location, 6006..=6008) => "Time Of Day",
            (Screen::Weapon, 7012) => "Click To Use",
            (Screen::Equipment, 5008..=5013) => "Click to remove.",
            _ => return None,
        })
    }
}

/// One further or back in a list that goes round.
fn wrapped(at: usize, by: isize, len: usize) -> usize {
    if len == 0 { 0 } else { (at as isize + by).rem_euclid(len as isize) as usize }
}

/// Puts something into the pack (0x40f550). The decoy needs the two slots at the bottom left,
/// the tree stand the two on the right: what is there moves to the last free slot.
pub fn pack(slots: &mut [u32; 6], item: u32) {
    let pair = match item {
        DECOY => [3, 4],
        STAND => [2, 5],
        _ => {
            if !slots.contains(&item) {
                // Of the free slots, the first.
                if let Some(s) = slots.iter_mut().find(|s| **s == 0) {
                    *s = item;
                }
            }
            return;
        }
    };
    for from in pair {
        if slots[from] != 0
            && slots[from] != item
            && let Some(to) = (0..6).rev().find(|i| !pair.contains(i) && slots[*i] == 0)
        {
            slots[to] = slots[from];
            slots[from] = 0;
        }
    }
    if pair.iter().all(|&i| slots[i] == 0) {
        pair.iter().for_each(|&i| slots[i] = item);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dh2_formats::saves::Trophy;

    fn control(id: u32, x: i32) -> Control {
        Control {
            class: "SButton".into(),
            rect: [x, 0, x + 10, 10],
            style: 0,
            text: String::new(),
            id,
            pictures: Vec::new(),
            children: Vec::new(),
        }
    }

    /// A screen with these buttons in a row, 10 wide.
    fn screen(ids: &[u32]) -> Control {
        let children = ids.iter().zip(0..).map(|(id, i)| control(*id, i * 10)).collect();
        Control { children, ..control(0, 0) }
    }

    fn menu(names: &[&str]) -> Menu {
        let screens = [
            (Screen::Main, screen(&[1000, 1001, 1003, 1004])),
            (Screen::Help, screen(&[1])),
            (Screen::Credits, screen(&[1])),
            (Screen::Hunters, screen(&[2000, 2001, 2002, 2003, 2004, 2005, 2006])),
            (Screen::Trophies, screen(&[3000, 3001, 3002, 3003, 3004])),
            (Screen::Lodge, screen(&[4000, 4001, 4002, 4003, 4004, 4005])),
            (Screen::Location, screen(&[6000, 6001, 6002, 6003, 6004, 6005, 6006, 6007, 6008, PIN])),
            (Screen::Weapon, screen(&[7000, 7001, 7002, 7012])),
            (Screen::Equipment, screen(&[5000, 5001, 5002, 5003, 5004, 5008])),
        ];
        let dialogs =
            [Dialog::NewHunter, Dialog::SameName, Dialog::DeleteHunter, Dialog::DeleteTrophy];
        let screens = Screens {
            screens: screens.into_iter().collect(),
            dialogs: dialogs.into_iter().map(|d| (d, screen(&[1, 2]))).collect(),
            strings: HashMap::new(),
        };
        let place = |file: &str, x| Location {
            file: file.into(),
            name: format!("{file} name"),
            about: String::new(),
            pin: [x, 100],
        };
        let locations = vec![place("A.gmx", 0), place("B.gmx", 50)];
        let list = names.iter().map(|n| Hunter::new(n)).collect();
        let mut m = Menu::new(screens, locations, Hunters { list, ..Hunters::default() }, 0);
        m.events();
        m
    }

    /// Presses a control where it is now, and gives what happened without the sounds.
    fn press(m: &mut Menu, id: u32) -> Vec<Event> {
        let (on, at) = m.front();
        let r = m.placed(on, at).iter().find(|p| p.id == id).expect("no such control").rect;
        m.mouse_move(r[0] + 1, r[1] + 1);
        m.mouse_down();
        m.mouse_up();
        m.events().into_iter().filter(|e| !matches!(e, Event::Sound(_) | Event::Silence(_))).collect()
    }

    fn names(m: &Menu) -> Vec<&str> {
        m.hunters.list.iter().map(|h| h.name.as_str()).collect()
    }

    fn type_name(m: &mut Menu, name: &str) {
        press(m, 2000);
        name.chars().for_each(|c| m.letter(c));
        m.key(Key::Enter);
    }

    #[test]
    fn the_main_menu_scrolls_before_its_buttons_work() {
        let mut m = menu(&[]);
        m.mouse_move(1, 1);
        m.mouse_down();
        assert_eq!((m.screen, m.scroll), (Screen::Main, 0));
        m.tick(11);
        assert_eq!(m.scroll, 3);
        m.mouse_down();
        assert_eq!((m.screen, m.scroll), (Screen::Main, SCROLL_END));

        // Left alone, it starts by itself.
        let mut m = menu(&[]);
        m.tick(10_000);
        assert_eq!(m.scroll, 0);
        for i in 1..300 {
            m.tick(10_000 + i * 11);
        }
        assert_eq!((m.scroll, m.scrolling), (SCROLL_END, false));
    }

    #[test]
    fn buttons_sound_and_work_when_pressed() {
        let mut m = menu(&["Mike"]);
        m.go(Screen::Hunters);
        m.events();
        m.mouse_move(41, 1);
        m.mouse_move(42, 1);
        assert_eq!(m.events(), [Event::Sound(HOVER)]);
        m.mouse_down();
        assert_eq!(m.screen, Screen::Lodge);
        assert_eq!(m.events()[0], Event::Sound(CLICK));
    }

    #[test]
    fn a_voice_speaks_and_stops_with_its_screen() {
        let mut m = menu(&["Mike"]);
        m.go(Screen::Weapon);
        let e = m.events();
        assert_eq!(e[0], Event::Silence(&[92, 93, 94, 95]));
        assert!(matches!(e[1], Event::Sound(142 | 143)));
        m.go(Screen::Lodge);
        assert!(m.events().contains(&Event::Silence(&[142, 143])));
        // Also what is said about something deleted.
        m.go(Screen::Hunters);
        press(&mut m, 2001);
        press(&mut m, 1);
        m.go(Screen::Main);
        assert!(m.events().contains(&Event::Silence(&[86, 87])));
    }

    #[test]
    fn hunters_come_and_go() {
        let mut m = menu(&["Mike"]);
        m.go(Screen::Hunters);
        type_name(&mut m, "Annie Oakley");
        assert_eq!(names(&m), ["Annie Oakley", "Mike"]);
        assert_eq!(m.current, 0);
        type_name(&mut m, "");
        assert_eq!((names(&m).len(), m.dialog), (2, None));
        type_name(&mut m, "Mike");
        assert_eq!((names(&m).len(), m.dialog), (2, Some(Dialog::SameName)));
        // Only the mouse answers the other dialogs.
        m.key(Key::Enter);
        assert_eq!(m.dialog, Some(Dialog::SameName));
        press(&mut m, 1);

        press(&mut m, 2005);
        assert_eq!(m.current, 1);
        press(&mut m, 2005);
        assert_eq!(m.current, 0);
        press(&mut m, 2006);
        press(&mut m, 2001);
        press(&mut m, 2);
        assert_eq!(names(&m).len(), 2);
        press(&mut m, 2001);
        press(&mut m, 1);
        assert_eq!((names(&m), m.current), (vec!["Annie Oakley"], 0));
        assert_eq!(press(&mut m, 2003), [Event::Save]);

        m.go(Screen::Hunters);
        assert_eq!(press(&mut m, 2003), []);
    }

    #[test]
    fn a_name_can_be_changed_while_it_is_typed() {
        let mut m = menu(&[]);
        m.go(Screen::Hunters);
        press(&mut m, 2000);
        "Anie of the far West".chars().for_each(|c| m.letter(c));
        assert_eq!(m.name, "Anie of the far ");
        m.name.truncate(4);
        m.caret = 4;
        [Key::Left; 3].into_iter().for_each(|k| m.key(k));
        m.letter('n');
        assert_eq!((m.name.as_str(), m.caret), ("Annie", 2));
        m.key(Key::Backspace);
        assert_eq!((m.name.as_str(), m.caret), ("Anie", 1));
        for _ in 0..9 {
            m.key(Key::Right);
        }
        assert_eq!(m.caret, 4);
    }

    #[test]
    fn without_hunters_there_is_only_new_and_back() {
        let mut m = menu(&[]);
        m.go(Screen::Hunters);
        for id in [2001, 2002, 2004, 2005, 2006] {
            press(&mut m, id);
            assert_eq!((m.screen, m.dialog), (Screen::Hunters, None));
        }
    }

    #[test]
    fn a_hunt_needs_a_place() {
        let mut m = menu(&["Mike"]);
        m.go(Screen::Lodge);
        assert_eq!(press(&mut m, 4005), []);
        assert_eq!(m.screen, Screen::Location);
        press(&mut m, PINS + 1);
        press(&mut m, 6005);
        press(&mut m, 6007);
        assert_eq!(press(&mut m, 6000), [Event::Save]);
        let h = m.hunter().unwrap();
        assert_eq!((h.map_file.as_str(), h.map_name.as_str()), ("B.gmx", "B.gmx name"));
        assert_eq!((h.season, h.time), (2, 1));
        assert_eq!(press(&mut m, 4005), [Event::Hunt]);
        assert_eq!(press(&mut m, 4000), [Event::Range]);
    }

    #[test]
    fn a_weapon_is_taken_with_its_button() {
        let mut m = menu(&["Mike"]);
        m.go(Screen::Weapon);
        press(&mut m, 7001);
        assert_eq!(m.hunter().unwrap().weapon, 0);
        press(&mut m, 7012);
        assert_eq!(m.hunter().unwrap().weapon, 8);
        assert_eq!(press(&mut m, 7000), [Event::Save]);
    }

    #[test]
    fn equipment_goes_in_and_out() {
        let mut m = menu(&["Mike"]);
        m.go(Screen::Equipment);
        press(&mut m, 5000);
        press(&mut m, 5000);
        press(&mut m, 5004);
        press(&mut m, 5000);
        assert_eq!(m.packed(), [1, 2, 0, 0, 0, 0]);
        press(&mut m, 5008);
        assert_eq!(m.packed(), [0, 2, 0, 0, 0, 0]);
        press(&mut m, 5001);
        assert_eq!(m.packed(), [0; 6]);
        press(&mut m, 5003);
        press(&mut m, 5003);
        assert_eq!(m.item, 13);
    }

    #[test]
    fn big_things_move_the_others() {
        let mut s = [1, 2, 3, 4, 0, 0];
        pack(&mut s, DECOY);
        assert_eq!(s, [1, 2, 3, 5, 5, 4]);
        pack(&mut s, STAND);
        assert_eq!(s, [1, 2, 3, 5, 5, 4]);

        let mut s = [1, 0, 3, 0, 0, 0];
        pack(&mut s, STAND);
        assert_eq!(s, [1, 0, 9, 0, 3, 9]);
        pack(&mut s, 7);
        assert_eq!(s, [1, 7, 9, 0, 3, 9]);
    }

    #[test]
    fn trophies_can_be_deleted_and_printed() {
        let trophy = |score| Trophy {
            location: "Bedford, MI".into(),
            weapon: "Bow".into(),
            picture: 1,
            unknown: 0,
            time: 0,
            score,
            points: 0,
            firearm: 0,
        };
        let mut m = menu(&["Mike"]);
        m.go(Screen::Trophies);
        assert_eq!(press(&mut m, 3002), []);
        press(&mut m, 3000);
        assert_eq!(m.dialog, None);

        m.hunters.list[0].trophies = vec![trophy(1), trophy(2)];
        assert_eq!(press(&mut m, 3002), [Event::Print]);
        press(&mut m, 3003);
        press(&mut m, 3000);
        press(&mut m, 1);
        let left: Vec<i32> = m.hunters.list[0].trophies.iter().map(|t| t.score).collect();
        assert_eq!((left, m.trophy), (vec![1], 0));
        assert_eq!(press(&mut m, 3001), [Event::Save]);
    }

    #[test]
    fn a_tooltip_belongs_to_what_is_under_the_mouse() {
        let mut m = menu(&["Mike"]);
        m.go(Screen::Lodge);
        m.mouse_move(51, 1);
        assert_eq!(m.hover.and_then(|id| m.tooltip(id)), Some("Go Hunt"));
        m.mouse_move(1, 1);
        assert_eq!(m.hover.and_then(|id| m.tooltip(id)), None);
    }
}
