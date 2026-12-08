//! Keyboard and gamepad input, merged into actions once per frame.

use gilrs::{Axis, Button, EventType, Gilrs};
use macroquad::prelude::*;

use crate::config::{ACTION_COUNT, Action, Settings};

/// The original game's keys.
const KEYS: [(KeyCode, Action); 13] = [
    (KeyCode::Up, Action::Up),
    (KeyCode::Down, Action::Down),
    (KeyCode::Left, Action::Left),
    (KeyCode::Right, Action::Right),
    (KeyCode::Enter, Action::Confirm),
    (KeyCode::KpEnter, Action::Confirm),
    (KeyCode::Escape, Action::Back),
    (KeyCode::U, Action::Undo),
    (KeyCode::F1, Action::Restart),
    (KeyCode::F2, Action::Sound),
    (KeyCode::P, Action::Pause),
    (KeyCode::O, Action::Options),
    (KeyCode::S, Action::Scores),
];

const STICK_ACTIONS: [Action; 4] = [Action::Up, Action::Down, Action::Left, Action::Right];

#[derive(Default)]
pub struct Input {
    pressed: [bool; ACTION_COUNT],
    held: [bool; ACTION_COUNT],
    /// Any key or button went down this frame.
    pub any: bool,
    /// The first gamepad button that went down this frame.
    pub button: Option<Button>,
    /// Escape was pressed on the keyboard (cancels button capture).
    pub escape: bool,
    pub backspace: bool,
    /// Characters typed this frame.
    pub chars: Vec<char>,
}

impl Input {
    pub fn pressed(&self, action: Action) -> bool {
        self.pressed[action.index()]
    }

    pub fn held(&self, action: Action) -> bool {
        self.held[action.index()]
    }
}

pub struct Controls {
    gilrs: Option<Gilrs>,
    stick: [bool; 4],
}

impl Controls {
    pub fn new() -> Controls {
        let gilrs = match Gilrs::new() {
            Ok(g) => Some(g),
            Err(e) => {
                eprintln!("boxworks: gamepads unavailable: {e}");
                None
            }
        };
        Controls { gilrs, stick: [false; 4] }
    }

    /// Name of the first connected gamepad.
    pub fn pad_name(&self) -> Option<String> {
        let gilrs = self.gilrs.as_ref()?;
        gilrs.gamepads().find(|(_, g)| g.is_connected()).map(|(_, g)| g.name().to_owned())
    }

    pub fn poll(&mut self, settings: &Settings) -> Input {
        let mut input = Input::default();
        for (key, action) in KEYS {
            input.pressed[action.index()] |= is_key_pressed(key);
            input.held[action.index()] |= is_key_down(key);
        }
        input.any = get_last_key_pressed().is_some();
        input.escape = is_key_pressed(KeyCode::Escape);
        while let Some(c) = get_char_pressed() {
            input.chars.push(c);
        }
        input.backspace = is_key_pressed(KeyCode::Backspace) || is_key_pressed(KeyCode::Delete);

        let Some(gilrs) = self.gilrs.as_mut() else { return input };
        while let Some(event) = gilrs.next_event() {
            if let EventType::ButtonPressed(button, _) = event.event {
                if button == Button::Unknown {
                    continue;
                }
                input.any = true;
                input.button.get_or_insert(button);
                for action in Action::ALL {
                    if settings.button(action) == Some(button) {
                        input.pressed[action.index()] = true;
                    }
                }
            }
        }

        let mut stick = [false; 4];
        for (_, pad) in gilrs.gamepads() {
            for action in Action::ALL {
                if settings.button(action).is_some_and(|b| pad.is_pressed(b)) {
                    input.held[action.index()] = true;
                }
            }
            // The left stick moves too, along its stronger axis.
            let (x, y) = (pad.value(Axis::LeftStickX), pad.value(Axis::LeftStickY));
            if x.abs().max(y.abs()) > 0.5 {
                let i = if y.abs() > x.abs() { if y > 0.0 { 0 } else { 1 } } else if x < 0.0 { 2 } else { 3 };
                stick[i] = true;
            }
        }
        for (i, action) in STICK_ACTIONS.into_iter().enumerate() {
            if stick[i] {
                input.held[action.index()] = true;
                if !self.stick[i] {
                    input.pressed[action.index()] = true;
                    input.any = true;
                }
            }
        }
        self.stick = stick;
        input
    }
}
