//! Game controllers. What they do is decided in game.rs.

use crate::game::{Game, Input};
use crate::keys::Pad;
use gilrs::{Axis, Button, EventType, GamepadId, Gilrs};

/// Sony's number among the makers of USB devices.
const SONY: u16 = 0x054c;
const DISPLAY_IS_USED: u32 = 2;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn SetThreadExecutionState(what: u32) -> u32;
}

pub struct Pads {
    all: Gilrs,
    /// The one that was used last.
    used: Option<GamepadId>,
    /// Pictures until the display is told again that somebody plays.
    awake: u32,
}

impl Pads {
    /// None where Windows can't tell of any. Then there are the mouse and the keyboard.
    pub fn open() -> Option<Pads> {
        Gilrs::new().inspect_err(|e| eprintln!("No game controllers: {e}")).ok().map(|all| Pads { all, used: None, awake: 0 })
    }

    /// Tells the game what was pressed since the last picture, and where the sticks are.
    pub fn read(&mut self, game: &mut Game, front: bool) {
        while let Some(e) = self.all.next_event() {
            let (button, down) = match e.event {
                EventType::ButtonPressed(b, _) => (b, true),
                EventType::ButtonReleased(b, _) => (b, false),
                // Its batteries are empty, for example: the deer wait.
                EventType::Disconnected if self.used == Some(e.id) => {
                    self.used = None;
                    game.input(Input::Sticks([0.0; 4]));
                    if game.takes_mouse() && game.settings.keys.has_pad() {
                        game.input(Input::Left);
                    }
                    continue;
                }
                EventType::AxisChanged(_, v, _) => {
                    if v.abs() > 0.5 {
                        self.used = Some(e.id);
                    }
                    continue;
                }
                _ => continue,
            };
            let Some(pad) = named(button).filter(|_| front) else { continue };
            self.used = Some(e.id);
            game.sony = self.all.gamepad(e.id).vendor_id() == Some(SONY);
            game.input(Input::Pad(pad, down));
        }
        let Some(pad) = self.used.and_then(|id| self.all.connected_gamepad(id)) else { return };
        let sticks = [Axis::LeftStickX, Axis::LeftStickY, Axis::RightStickX, Axis::RightStickY].map(|a| if front { pad.value(a) } else { 0.0 });
        game.input(Input::Sticks(sticks));
        // Windows only knows that somebody is there when the mouse or a key moves.
        self.awake = self.awake.saturating_sub(1);
        if self.awake == 0 && game.settings.keys.has_pad() && front {
            self.awake = 1000;
            // SAFETY: only a number.
            unsafe { SetThreadExecutionState(DISPLAY_IS_USED) };
        }
    }
}

fn named(b: Button) -> Option<Pad> {
    Some(match b {
        Button::South => Pad::A,
        Button::East => Pad::B,
        Button::West => Pad::X,
        Button::North => Pad::Y,
        Button::LeftTrigger => Pad::Lb,
        Button::RightTrigger => Pad::Rb,
        Button::LeftTrigger2 => Pad::Lt,
        Button::RightTrigger2 => Pad::Rt,
        Button::LeftThumb => Pad::Ls,
        Button::RightThumb => Pad::Rs,
        Button::Select => Pad::View,
        Button::Start => Pad::Start,
        Button::DPadUp => Pad::Up,
        Button::DPadDown => Pad::Down,
        Button::DPadLeft => Pad::West,
        Button::DPadRight => Pad::East,
        _ => return None,
    })
}
