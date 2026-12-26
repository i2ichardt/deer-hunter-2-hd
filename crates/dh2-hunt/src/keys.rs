//! Which key, button of the mouse or button of a game controller does what. The player changes it on the controls page of the new
//! version; `Settings.txt` keeps it.

use winit::event::MouseButton;
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::platform::scancode::PhysicalKeyExtScancode;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Forward,
    Back,
    Left,
    Right,
    Run,
    Crouch,
    /// As long as it is held.
    Duck,
    Aim,
    Shoot,
    Reload,
    Binoculars,
    Map,
    Tag,
    /// What is in this slot of the pack.
    Item(usize),
    Picture,
    /// Says what is in view.
    Look,
    ZoomIn,
    ZoomOut,
    /// Only in the new version.
    Jump,
    /// Marks the place on the GPS.
    Mark,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Bound {
    Key(KeyCode),
    Mouse(MouseButton),
    /// The wheel, turned away from the hand or towards it.
    Wheel(bool),
    Pad(Pad),
}

/// The buttons of a game controller, with the names they have on one for the Xbox.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Pad {
    A,
    B,
    X,
    Y,
    Lb,
    Rb,
    Lt,
    Rt,
    /// The sticks can be pressed.
    Ls,
    Rs,
    View,
    Up,
    Down,
    West,
    East,
    /// Always pauses.
    Start,
}

/// Each with its name on a controller for the Xbox, and for the PlayStation.
const PADS: [(Pad, &str, &str); 16] = [
    (Pad::A, "A", "Cross"),
    (Pad::B, "B", "Circle"),
    (Pad::X, "X", "Square"),
    (Pad::Y, "Y", "Triangle"),
    (Pad::Lb, "LB", "L1"),
    (Pad::Rb, "RB", "R1"),
    (Pad::Lt, "LT", "L2"),
    (Pad::Rt, "RT", "R2"),
    (Pad::Ls, "LS", "L3"),
    (Pad::Rs, "RS", "R3"),
    (Pad::View, "View", "Share"),
    (Pad::Up, "D-pad up", "D-pad up"),
    (Pad::Down, "D-pad down", "D-pad down"),
    (Pad::West, "D-pad left", "D-pad left"),
    (Pad::East, "D-pad right", "D-pad right"),
    (Pad::Start, "Start", "Options"),
];

/// The usual buttons. Marks are set on the map, too, and new hunters have the binoculars in
/// their first pocket.
const USUAL: [(Action, Pad); 15] = [
    (Run, Pad::Ls),
    (Crouch, Pad::B),
    (Aim, Pad::Lt),
    (Shoot, Pad::Rt),
    (Reload, Pad::X),
    (Binoculars, Pad::Y),
    (Map, Pad::View),
    (Tag, Pad::Lb),
    (Item(1), Pad::Rb),
    (Item(2), Pad::West),
    (Item(3), Pad::East),
    (Look, Pad::Rs),
    (ZoomIn, Pad::Up),
    (ZoomOut, Pad::Down),
    (Jump, Pad::A),
];

/// What the player holds, for the names of keys on the screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Holds {
    #[default]
    Keyboard,
    Xbox,
    PlayStation,
}

impl Pad {
    pub fn name(self, holds: Holds) -> &'static str {
        PADS.iter().find(|p| p.0 == self).map_or("", |p| if holds == Holds::PlayStation { p.2 } else { p.1 })
    }
}

use Action::*;
use Bound::{Key, Mouse, Wheel};

/// In the order of the controls page: what it is there, its name in `Settings.txt` and in
/// messages, and the usual key.
pub const ALL: [(Action, &str, &str, Bound); 25] = [
    (Forward, "Walk forward", "forward", Key(KeyCode::KeyW)),
    (Back, "Walk back", "back", Key(KeyCode::KeyS)),
    (Left, "Walk left", "left", Key(KeyCode::KeyA)),
    (Right, "Walk right", "right", Key(KeyCode::KeyD)),
    (Run, "Run, hold breath", "run", Key(KeyCode::ShiftLeft)),
    (Crouch, "Crouch, stand up", "crouch", Key(KeyCode::KeyC)),
    (Duck, "Crouch while held", "duck", Key(KeyCode::ControlLeft)),
    (Aim, "Aim", "aim", Mouse(MouseButton::Right)),
    (Shoot, "Shoot", "shoot", Mouse(MouseButton::Left)),
    (Reload, "Reload", "reload", Key(KeyCode::KeyR)),
    (Binoculars, "Binoculars", "binoculars", Key(KeyCode::KeyB)),
    (Map, "Map", "map", Key(KeyCode::KeyM)),
    (Tag, "Tag a deer", "tag", Key(KeyCode::KeyE)),
    (Item(0), "Accessory 1", "item1", Key(KeyCode::Digit1)),
    (Item(1), "Accessory 2", "item2", Key(KeyCode::Digit2)),
    (Item(2), "Accessory 3", "item3", Key(KeyCode::Digit3)),
    (Item(3), "Accessory 4", "item4", Key(KeyCode::Digit4)),
    (Item(4), "Accessory 5", "item5", Key(KeyCode::Digit5)),
    (Item(5), "Accessory 6", "item6", Key(KeyCode::Digit6)),
    (Picture, "Save a picture", "picture", Key(KeyCode::F12)),
    (Look, "Say what you see", "look", Key(KeyCode::KeyQ)),
    (ZoomIn, "Zoom in", "zoomin", Wheel(true)),
    (ZoomOut, "Zoom out", "zoomout", Wheel(false)),
    (Jump, "Jump", "jump", Key(KeyCode::Space)),
    (Mark, "Mark on the GPS", "mark", Key(KeyCode::KeyG)),
];

/// The first rows are for walking, which a controller does with its stick.
pub const WALKING: usize = 4;

/// The keys that can be chosen, with their names on an American keyboard. Escape, F11 and the
/// Windows key always do the same.
#[rustfmt::skip]
const NAMES: [(KeyCode, &str); 96] = {
    use KeyCode::*;
    [
        (KeyA, "A"), (KeyB, "B"), (KeyC, "C"), (KeyD, "D"), (KeyE, "E"), (KeyF, "F"), (KeyG, "G"), (KeyH, "H"), (KeyI, "I"),
        (KeyJ, "J"), (KeyK, "K"), (KeyL, "L"), (KeyM, "M"), (KeyN, "N"), (KeyO, "O"), (KeyP, "P"), (KeyQ, "Q"), (KeyR, "R"),
        (KeyS, "S"), (KeyT, "T"), (KeyU, "U"), (KeyV, "V"), (KeyW, "W"), (KeyX, "X"), (KeyY, "Y"), (KeyZ, "Z"),
        (Digit0, "0"), (Digit1, "1"), (Digit2, "2"), (Digit3, "3"), (Digit4, "4"), (Digit5, "5"), (Digit6, "6"), (Digit7, "7"),
        (Digit8, "8"), (Digit9, "9"), (Minus, "-"), (Equal, "="), (BracketLeft, "["), (BracketRight, "]"), (Backslash, "\\"),
        (Semicolon, ";"), (Quote, "'"), (Comma, ","), (Period, "."), (Slash, "/"), (Backquote, "`"), (IntlBackslash, "<"),
        (ShiftLeft, "Shift"), (ControlLeft, "Ctrl"), (AltLeft, "Alt"), (Space, "Space"), (Tab, "Tab"), (Enter, "Enter"),
        (Backspace, "Backspace"), (CapsLock, "Caps Lock"), (ArrowUp, "Up"), (ArrowDown, "Down"), (ArrowLeft, "Left"),
        (ArrowRight, "Right"), (Insert, "Insert"), (Delete, "Delete"), (Home, "Home"), (End, "End"), (PageUp, "Page Up"),
        (PageDown, "Page Down"), (F1, "F1"), (F2, "F2"), (F3, "F3"), (F4, "F4"), (F5, "F5"), (F6, "F6"), (F7, "F7"),
        (F8, "F8"), (F9, "F9"), (F10, "F10"), (F12, "F12"), (Numpad0, "Num 0"), (Numpad1, "Num 1"), (Numpad2, "Num 2"),
        (Numpad3, "Num 3"), (Numpad4, "Num 4"), (Numpad5, "Num 5"), (Numpad6, "Num 6"), (Numpad7, "Num 7"), (Numpad8, "Num 8"),
        (Numpad9, "Num 9"), (NumpadAdd, "Num +"), (NumpadSubtract, "Num -"), (NumpadMultiply, "Num *"),
        (NumpadDivide, "Num /"), (NumpadDecimal, "Num ."), (NumpadEnter, "Num Enter"), (Pause, "Pause"), (ScrollLock, "Scroll Lock"),
        (PrintScreen, "Print"),
    ]
};

/// Of keys that are there twice, either one is as good.
fn same(k: KeyCode) -> KeyCode {
    match k {
        KeyCode::ShiftRight => KeyCode::ShiftLeft,
        KeyCode::ControlRight => KeyCode::ControlLeft,
        KeyCode::AltRight => KeyCode::AltLeft,
        k => k,
    }
}

impl Bound {
    /// What was pressed, if it can be chosen.
    pub fn key(k: KeyCode) -> Option<Bound> {
        let k = same(k);
        NAMES.iter().any(|n| n.0 == k).then_some(Key(k))
    }

    pub fn button(b: MouseButton) -> Option<Bound> {
        (!matches!(b, MouseButton::Other(_))).then_some(Mouse(b))
    }

    /// As it is on the player's keyboard.
    pub fn name(self) -> String {
        match self {
            Key(k) => typed(k).or_else(|| Some(NAMES.iter().find(|n| n.0 == k)?.1.into())).unwrap_or_default(),
            Mouse(MouseButton::Left) => "Left button".into(),
            Mouse(MouseButton::Right) => "Right button".into(),
            Mouse(MouseButton::Middle) => "Wheel button".into(),
            Mouse(MouseButton::Back) => "Mouse 4".into(),
            Mouse(MouseButton::Forward) => "Mouse 5".into(),
            Mouse(MouseButton::Other(n)) => format!("Mouse {n}"),
            Wheel(true) => "Wheel up".into(),
            Wheel(false) => "Wheel down".into(),
            Bound::Pad(p) => p.name(Holds::Xbox).into(),
        }
    }

    fn written(self) -> String {
        match self {
            Key(k) => format!("{k:?}"),
            Mouse(b) => format!("Mouse{b:?}"),
            Wheel(up) => if up { "WheelUp" } else { "WheelDown" }.into(),
            Bound::Pad(p) => format!("{p:?}"),
        }
    }

    fn read(text: &str) -> Option<Bound> {
        use MouseButton::*;
        let mouse = [Left, Right, Middle, Back, Forward].map(Mouse);
        NAMES.iter().map(|n| Key(n.0)).chain(mouse).chain([Wheel(true), Wheel(false)]).find(|b| b.written() == text)
    }
}

#[link(name = "user32")]
unsafe extern "system" {
    fn MapVirtualKeyW(code: u32, kind: u32) -> u32;
}

/// The letter that a key types: a French keyboard has Z where others have W.
fn typed(k: KeyCode) -> Option<String> {
    let usual = NAMES.iter().find(|n| n.0 == k)?.1;
    if usual.len() != 1 {
        return None;
    }
    let scan = PhysicalKey::Code(k).to_scancode()?;
    // From the place of the key to its number, and from that to its letter. SAFETY: only numbers.
    let c = unsafe { MapVirtualKeyW(MapVirtualKeyW(scan, 3), 2) };
    char::from_u32(c & 0xffff).filter(|c| ('!'..='~').contains(c)).map(String::from)
}

#[derive(Debug, Clone, PartialEq)]
pub struct Keys {
    own: [Bound; ALL.len()],
    /// The buttons of a controller. Its left stick walks, and it has too few for everything else.
    pads: [Option<Pad>; ALL.len()],
    /// Whose names are shown.
    pub holds: Holds,
}

impl Default for Keys {
    fn default() -> Keys {
        Keys { own: ALL.map(|a| a.3), pads: ALL.map(|a| USUAL.iter().find(|u| u.0 == a.0).map(|u| u.1)), holds: Holds::Keyboard }
    }
}

impl Keys {
    /// What a key does. The arrow keys walk, and = and - zoom, unless they have been given something else to do.
    pub fn action(&self, b: Bound) -> Option<Action> {
        if let Bound::Pad(p) = b {
            return self.pads.iter().position(|&o| o == Some(p)).map(|i| ALL[i].0);
        }
        let own = self.own.iter().position(|&o| o == b).map(|i| ALL[i].0);
        own.or(match b {
            Key(KeyCode::ArrowUp) => Some(Forward),
            Key(KeyCode::ArrowDown) => Some(Back),
            Key(KeyCode::ArrowLeft) => Some(Left),
            Key(KeyCode::ArrowRight) => Some(Right),
            Key(KeyCode::Equal) => Some(ZoomIn),
            Key(KeyCode::Minus) => Some(ZoomOut),
            _ => None,
        })
    }

    pub fn name(&self, a: Action) -> String {
        ALL.iter().position(|o| o.0 == a).map_or(String::new(), |i| self.shown(i))
    }

    /// The name of the key or button of a row, for whatever the player holds.
    fn shown(&self, row: usize) -> String {
        match self.holds {
            Holds::Keyboard => self.own[row].name(),
            _ if row < WALKING => "Left stick".into(),
            h => self.pads[row].map_or("-", |p| p.name(h)).into(),
        }
    }

    pub fn has_pad(&self) -> bool {
        self.holds != Holds::Keyboard
    }

    /// What pauses the game, and leaves a page.
    pub fn pause(&self) -> &'static str {
        if self.has_pad() { Pad::Start.name(self.holds) } else { "Esc" }
    }

    /// Gives the action in a row of the page another key. If that key did something already, that
    /// gets the old one, so that nothing is ever left without a key.
    pub fn set(&mut self, row: usize, b: Bound) {
        if row >= ALL.len() {
            return;
        }
        if let Bound::Pad(p) = b {
            if row >= WALKING && p != Pad::Start {
                if let Some(other) = self.pads.iter().position(|&o| o == Some(p)) {
                    self.pads[other] = self.pads[row];
                }
                self.pads[row] = Some(p);
            }
            return;
        }
        if let Some(other) = self.own.iter().position(|&o| o == b) {
            self.own[other] = self.own[row];
        }
        self.own[row] = b;
    }

    /// The rows of the controls page.
    pub fn rows(&self) -> Vec<(String, String)> {
        ALL.iter().enumerate().map(|(i, a)| (a.1.to_string(), self.shown(i))).collect()
    }

    /// The list in How to Play, without what has no button.
    pub fn help(&self) -> Vec<(String, String)> {
        let walk: &[(&str, &str)] = if self.has_pad() {
            &[("{forward}", "walk")]
        } else {
            &[("{forward}", "walk forward"), ("{back}", "walk back"), ("{left}", "walk left"), ("{right}", "walk right")]
        };
        let more = [
            ("{run}", "run, hold breath"),
            ("{crouch}", "crouch, or stand up"),
            ("{duck}", "crouch while held"),
            ("{jump}", "jump"),
            ("{aim}", "hold to aim"),
            ("{shoot}", "shoot"),
            ("{zoomin}", "zoom in"),
            ("{zoomout}", "zoom out"),
            ("{reload}", "reload"),
            ("{binoculars}", "binoculars"),
            ("{look}", "say what is in view"),
            ("{mark}", "set a GPS mark"),
            ("{item1} {item2} {item3} {item4} {item5} {item6}", "use what you packed"),
            ("{map}", "map"),
            ("{tag}", "tag a downed deer"),
            ("{picture}", "save a picture"),
            (if self.has_pad() { "-" } else { "F11" }, "full screen"),
            ("{pause}", "pause"),
        ];
        let all = [("{mouse}", "look around")].iter().chain(walk).chain(&more).map(|(k, what)| (what.to_string(), self.fill(k)));
        // The cross of arrows is only named once.
        all.filter(|r| r.1 != "-" && !r.1.is_empty()).map(|(what, k)| (what, if k.matches("D-pad").count() > 1 { k.replace("D-pad ", "").replacen(' ', " D-pad ", 1) } else { k })).collect()
    }

    fn wheel_zooms(&self) -> bool {
        [ZoomIn, ZoomOut].iter().zip([true, false]).all(|(&a, up)| self.action(Wheel(up)) == Some(a))
    }

    /// Puts the names of keys into a message, for {tag} and so on.
    pub fn fill(&self, text: &str) -> String {
        if !text.contains('{') {
            return text.into();
        }
        let mut text = text.replace("{mouse}", if self.has_pad() { "Right stick" } else { "Mouse" }).replace("{pause}", self.pause());
        if self.has_pad() {
            let items: Vec<String> = (13..19).filter(|&i| self.pads[i].is_some()).map(|i| self.shown(i)).collect();
            text = text.replace("{forward} {left} {back} {right}", "Left stick").replace("{item1} {item2} {item3} {item4} {item5} {item6}", &items.join(" "));
        }
        let text = text.replace("{zoom}", if !self.has_pad() && self.wheel_zooms() { "mouse wheel" } else { "{zoomin} and {zoomout}" });
        ALL.iter().enumerate().fold(text, |t, (i, a)| t.replace(&format!("{{{}}}", a.2), &self.shown(i)))
    }

    /// The lines for `Settings.txt`.
    pub fn text(&self) -> String {
        let keys = ALL.iter().zip(&self.own).map(|(a, b)| format!("key {} = {}\r\n", a.2, b.written()));
        let pads = ALL.iter().zip(&self.pads).skip(WALKING).map(|(a, p)| format!("controller {} = {}\r\n", a.2, p.map_or("None".into(), |p| format!("{p:?}"))));
        keys.chain(pads).collect()
    }

    /// From such lines. What isn't understood stays as usual.
    pub fn read(text: &str) -> Keys {
        let mut keys = Keys::default();
        for (name, b) in text.lines().filter_map(|l| l.split_once('=')) {
            let row = ALL.iter().position(|a| name.trim().strip_prefix("key ") == Some(a.2));
            if let (Some(row), Some(b)) = (row, Bound::read(b.trim())) {
                keys.set(row, b);
            }
            let Some(row) = ALL.iter().skip(WALKING).position(|a| name.trim().strip_prefix("controller ") == Some(a.2)) else { continue };
            let pad = PADS.iter().map(|p| p.0).find(|p| *p != Pad::Start && format!("{p:?}") == b.trim());
            if pad.is_some() || b.trim() == "None" {
                // Every button does one thing.
                keys.pads.iter_mut().filter(|p| pad.is_some() && **p == pad).for_each(|p| *p = None);
                keys.pads[row + WALKING] = pad;
            }
        }
        keys
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_key_does_one_thing() {
        let mut k = Keys::default();
        assert_eq!(k.action(Key(KeyCode::KeyW)), Some(Forward));
        assert_eq!(k.action(Key(KeyCode::ArrowUp)), Some(Forward));
        assert_eq!(k.action(Bound::key(KeyCode::ShiftRight).unwrap()), Some(Run));
        assert_eq!(Bound::key(KeyCode::Escape), None);
        // Reload on E: then tagging is on R.
        k.set(9, Key(KeyCode::KeyE));
        assert_eq!((k.action(Key(KeyCode::KeyE)), k.action(Key(KeyCode::KeyR))), (Some(Reload), Some(Tag)));
        k.set(11, Key(KeyCode::ArrowUp));
        assert_eq!((k.action(Key(KeyCode::ArrowUp)), k.action(Key(KeyCode::KeyM))), (Some(Map), None));
        k.set(8, Mouse(MouseButton::Back));
        assert_eq!(Keys::read(&k.text()), k);
        // The wheel is a key like others, and what it did gets the other one.
        assert_eq!((k.action(Wheel(true)), k.action(Key(KeyCode::Equal)), k.fill("{zoom}")), (Some(ZoomIn), Some(ZoomIn), "mouse wheel".into()));
        k.set(21, Key(KeyCode::PageUp));
        assert_eq!((k.action(Wheel(true)), k.action(Key(KeyCode::PageUp)), k.fill("{zoom}")), (None, Some(ZoomIn), "Page Up and Wheel down".into()));
        k.set(10, Wheel(false));
        assert_eq!((k.action(Wheel(false)), k.action(Key(KeyCode::KeyB))), (Some(Binoculars), Some(ZoomOut)));
        assert_eq!(Keys::read(&k.text()), k);
        for (i, b) in k.own.iter().enumerate() {
            assert!(!b.name().is_empty() && !k.own[..i].contains(b));
        }
    }

    #[test]
    fn broken_lines_leave_the_usual_keys() {
        assert_eq!(Keys::read("key tag = Escape\nkey = KeyT\nkey map\nview = 3\nkey fly = KeyJ"), Keys::default());
        // The same key twice: the later line wins and nothing is lost.
        let k = Keys::read("key map = KeyT\nkey tag = KeyT");
        assert_eq!(k.action(Key(KeyCode::KeyT)), Some(Tag));
        assert_eq!(k.action(Key(KeyCode::KeyE)), Some(Map));
    }

    #[test]
    fn a_controller_has_buttons_of_its_own() {
        let mut k = Keys::default();
        let does = |k: &Keys, p| k.action(Bound::Pad(p));
        assert_eq!((does(&k, Pad::Rt), does(&k, Pad::Start), k.action(Key(KeyCode::KeyR))), (Some(Shoot), None, Some(Reload)));
        // Marks get the button for looking, which then has none.
        k.set(24, Bound::Pad(Pad::Rs));
        assert_eq!((does(&k, Pad::Rs), k.action(Key(KeyCode::KeyQ))), (Some(Mark), Some(Look)));
        k.set(8, Bound::Pad(Pad::X));
        assert_eq!((does(&k, Pad::X), does(&k, Pad::Rt)), (Some(Shoot), Some(Reload)));
        k.set(0, Bound::Pad(Pad::A));
        k.set(5, Bound::Pad(Pad::Start));
        assert_eq!((does(&k, Pad::A), does(&k, Pad::B)), (Some(Jump), Some(Crouch)));
        assert_eq!(Keys::read(&k.text()), k);
        assert_eq!(Keys::read("controller jump = Start\ncontroller forward = A\ncontroller aim = Lever"), Keys::default());
        k.holds = Holds::PlayStation;
        assert_eq!(k.fill("{shoot}, {tag}, {look}, {mouse}, {pause}"), "Square, L1, -, Right stick, Options");
        assert_eq!((k.rows()[1].1.as_str(), k.rows()[11].1.as_str()), ("Left stick", "Share"));
        assert_eq!(k.fill("{item1} {item2} {item3} {item4} {item5} {item6}"), "R1 D-pad left D-pad right");
    }

    #[test]
    fn messages_name_the_key() {
        let mut k = Keys::default();
        k.set(8, Key(KeyCode::F5));
        assert_eq!(k.fill("Press {shoot} now"), "Press F5 now");
    }
}
