//! Player settings: background colour and gamepad buttons, kept in a small text file.
//!
//! ```text
//! background = blue
//! pad.up = UP
//! pad.undo = X
//! pad.options = none
//! ```

use std::path::Path;

use gilrs::Button;
use macroquad::color::Color;

/// Everything the player can do. Keys are fixed (as in the original); gamepad buttons are configurable.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    Up,
    Down,
    Left,
    Right,
    Confirm,
    Back,
    Undo,
    Restart,
    Sound,
    Pause,
    Options,
    Scores,
}

pub const ACTION_COUNT: usize = 12;

impl Action {
    pub const ALL: [Action; ACTION_COUNT] = [
        Action::Up,
        Action::Down,
        Action::Left,
        Action::Right,
        Action::Confirm,
        Action::Back,
        Action::Undo,
        Action::Restart,
        Action::Sound,
        Action::Pause,
        Action::Options,
        Action::Scores,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    /// Name used in the settings file.
    pub fn key(self) -> &'static str {
        match self {
            Action::Up => "up",
            Action::Down => "down",
            Action::Left => "left",
            Action::Right => "right",
            Action::Confirm => "confirm",
            Action::Back => "back",
            Action::Undo => "undo",
            Action::Restart => "restart",
            Action::Sound => "sound",
            Action::Pause => "pause",
            Action::Options => "options",
            Action::Scores => "scores",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Action::Up => "MOVE UP",
            Action::Down => "MOVE DOWN",
            Action::Left => "MOVE LEFT",
            Action::Right => "MOVE RIGHT",
            Action::Confirm => "ENTER / OK",
            Action::Back => "ESC / BACK",
            Action::Undo => "UNDO",
            Action::Restart => "RESTART",
            Action::Sound => "SOUND",
            Action::Pause => "PAUSE",
            Action::Options => "OPTIONS",
            Action::Scores => "BEST SCORES",
        }
    }
}

/// Gamepad buttons by their on-screen and settings-file names (Xbox-style face buttons).
pub const BUTTONS: [(Button, &str); 19] = [
    (Button::South, "A"),
    (Button::East, "B"),
    (Button::West, "X"),
    (Button::North, "Y"),
    (Button::C, "C"),
    (Button::Z, "Z"),
    (Button::LeftTrigger, "L1"),
    (Button::LeftTrigger2, "L2"),
    (Button::RightTrigger, "R1"),
    (Button::RightTrigger2, "R2"),
    (Button::Select, "SELECT"),
    (Button::Start, "START"),
    (Button::Mode, "MODE"),
    (Button::LeftThumb, "L3"),
    (Button::RightThumb, "R3"),
    (Button::DPadUp, "UP"),
    (Button::DPadDown, "DOWN"),
    (Button::DPadLeft, "LEFT"),
    (Button::DPadRight, "RIGHT"),
];

pub fn button_name(button: Option<Button>) -> &'static str {
    match button {
        None => "NONE",
        Some(b) => BUTTONS.iter().find(|(x, _)| *x == b).map_or("?", |(_, n)| n),
    }
}

/// `Some(None)` is an explicit "none"; `None` means the name is not known.
fn parse_button(name: &str) -> Option<Option<Button>> {
    let name = name.trim().to_ascii_uppercase();
    if name == "NONE" || name.is_empty() {
        return Some(None);
    }
    BUTTONS.iter().find(|(_, n)| *n == name).map(|(b, _)| Some(*b))
}

const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::new(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, 1.0)
}

/// Background colours: sky blue first, then the CGA colours.
/// Light cyan, light magenta and white are left out: the sprites and text use them.
pub const BACKGROUNDS: [(&str, Color); 14] = [
    ("SKY BLUE", rgb(0x1E, 0x9C, 0xDA)),
    ("BLACK", rgb(0x00, 0x00, 0x00)),
    ("BLUE", rgb(0x00, 0x00, 0xAA)),
    ("GREEN", rgb(0x00, 0xAA, 0x00)),
    ("CYAN", rgb(0x00, 0xAA, 0xAA)),
    ("RED", rgb(0xAA, 0x00, 0x00)),
    ("MAGENTA", rgb(0xAA, 0x00, 0xAA)),
    ("BROWN", rgb(0xAA, 0x55, 0x00)),
    ("LIGHT GRAY", rgb(0xAA, 0xAA, 0xAA)),
    ("DARK GRAY", rgb(0x55, 0x55, 0x55)),
    ("LIGHT BLUE", rgb(0x55, 0x55, 0xFF)),
    ("LIGHT GREEN", rgb(0x55, 0xFF, 0x55)),
    ("LIGHT RED", rgb(0xFF, 0x55, 0x55)),
    ("YELLOW", rgb(0xFF, 0xFF, 0x55)),
];

fn parse_background(name: &str) -> Option<usize> {
    let norm = |s: &str| s.chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>().to_ascii_uppercase();
    let want = norm(name);
    BACKGROUNDS.iter().position(|(n, _)| norm(n) == want)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    /// Index into [`BACKGROUNDS`].
    pub background: usize,
    /// Gamepad button per action, indexed by [`Action::index`].
    pub pad: [Option<Button>; ACTION_COUNT],
    /// The name offered when a level is solved.
    pub name: String,
    /// The game's name on the title screen and window.
    pub title: String,
}

pub const DEFAULT_TITLE: &str = "BOXWORKS";
const TITLE_LEN: usize = 24;

impl Default for Settings {
    fn default() -> Self {
        Settings { background: 0, pad: Settings::default_pad(), name: String::new(), title: DEFAULT_TITLE.to_string() }
    }
}

impl Settings {
    pub fn default_pad() -> [Option<Button>; ACTION_COUNT] {
        Action::ALL.map(|a| {
            Some(match a {
                Action::Up => Button::DPadUp,
                Action::Down => Button::DPadDown,
                Action::Left => Button::DPadLeft,
                Action::Right => Button::DPadRight,
                Action::Confirm => Button::South,
                Action::Back => Button::East,
                Action::Undo => Button::West,
                Action::Restart => Button::North,
                Action::Sound => Button::Select,
                Action::Pause => Button::Start,
                Action::Options => Button::RightTrigger,
                Action::Scores => Button::LeftTrigger,
            })
        })
    }

    pub fn background_color(&self) -> Color {
        BACKGROUNDS[self.background].1
    }

    pub fn background_name(&self) -> &'static str {
        BACKGROUNDS[self.background].0
    }

    pub fn button(&self, action: Action) -> Option<Button> {
        self.pad[action.index()]
    }

    /// Gives `action` the button; an action that had it before gets `action`'s old button.
    pub fn bind(&mut self, action: Action, button: Button) {
        let old = self.pad[action.index()];
        for slot in self.pad.iter_mut() {
            if *slot == Some(button) {
                *slot = old;
            }
        }
        self.pad[action.index()] = Some(button);
    }

    /// Reads settings text. Unknown or bad lines are reported and skipped.
    pub fn parse(text: &str) -> (Settings, Vec<String>) {
        let mut s = Settings::default();
        let mut problems = Vec::new();
        for (n, line) in text.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
                continue;
            }
            let Some((key, value)) = line.split_once('=') else {
                problems.push(format!("line {}: expected key = value", n + 1));
                continue;
            };
            let (key, value) = (key.trim().to_ascii_lowercase(), value.trim());
            if key == "title" {
                let title: String = value.trim().to_ascii_uppercase().chars().take(TITLE_LEN).collect();
                s.title = if title.is_empty() { DEFAULT_TITLE.to_string() } else { title };
            } else if key == "name" {
                s.name = crate::scores::clean_name(value);
            } else if key == "background" {
                match parse_background(value) {
                    Some(i) => s.background = i,
                    None => problems.push(format!("line {}: unknown background {value:?}", n + 1)),
                }
            } else if let Some(name) = key.strip_prefix("pad.") {
                match (Action::ALL.iter().find(|a| a.key() == name), parse_button(value)) {
                    (Some(a), Some(b)) => s.pad[a.index()] = b,
                    (None, _) => problems.push(format!("line {}: unknown action {name:?}", n + 1)),
                    (_, None) => problems.push(format!("line {}: unknown button {value:?}", n + 1)),
                }
            } else {
                problems.push(format!("line {}: unknown setting {key:?}", n + 1));
            }
        }
        (s, problems)
    }

    pub fn to_text(&self) -> String {
        let mut out = String::from("# Boxworks settings\n");
        out += &format!("# game name shown on the title screen and window (up to {TITLE_LEN} characters)\ntitle = {}\n", self.title);
        out += &format!("# background: {}\n", BACKGROUNDS.map(|(n, _)| n.to_lowercase()).join(", "));
        out += &format!("background = {}\n", self.background_name().to_lowercase());
        if !self.name.is_empty() {
            out += &format!("# name offered for the best-score table\nname = {}\n", self.name);
        }
        out += "\n";
        out += &format!("# gamepad buttons: {}, none\n", BUTTONS.map(|(_, n)| n).join(", "));
        out += "# the left stick always moves as well\n";
        for a in Action::ALL {
            out += &format!("pad.{} = {}\n", a.key(), button_name(self.button(a)));
        }
        out
    }

    /// Loads `path`; a missing file gives `fallback` (settings baked into the executable), else the defaults.
    pub fn load(path: &Path, fallback: Option<&str>) -> Settings {
        let (text, source) = match std::fs::read_to_string(path) {
            Ok(text) => (text, path.display().to_string()),
            Err(_) => match fallback {
                Some(text) => (text.to_string(), "built-in settings".to_string()),
                None => return Settings::default(),
            },
        };
        let (settings, problems) = Settings::parse(&text);
        for p in problems {
            eprintln!("boxworks: {source}: {p}");
        }
        settings
    }

    /// Like [`Settings::load`] without reporting problems.
    pub fn load_quiet(path: &Path, fallback: Option<&str>) -> Settings {
        match std::fs::read_to_string(path) {
            Ok(text) => Settings::parse(&text).0,
            Err(_) => fallback.map(|t| Settings::parse(t).0).unwrap_or_default(),
        }
    }

    pub fn save(&self, path: &Path) {
        if let Err(e) = std::fs::write(path, self.to_text()) {
            eprintln!("boxworks: cannot save {}: {e}", path.display());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let mut s = Settings::default();
        s.background = 1;
        s.pad[Action::Undo.index()] = Some(Button::LeftTrigger2);
        s.pad[Action::Options.index()] = None;
        s.name = "ANNA".into();
        s.title = "BOX PUSHER".into();
        let (back, problems) = Settings::parse(&s.to_text());
        assert!(problems.is_empty(), "{problems:?}");
        assert_eq!(back, s);
    }

    #[test]
    fn parses_loose_names_and_reports_errors() {
        let (s, problems) = Settings::parse("background = Light_Blue\npad.pause = start\npad.jump = A\nbackground = pink\n");
        assert_eq!(s.background_name(), "LIGHT BLUE");
        assert_eq!(s.button(Action::Pause), Some(Button::Start));
        assert_eq!(problems.len(), 2);
    }

    #[test]
    fn binding_swaps_buttons() {
        let mut s = Settings::default();
        s.bind(Action::Undo, Button::South); // A belonged to confirm, undo had X
        assert_eq!(s.button(Action::Undo), Some(Button::South));
        assert_eq!(s.button(Action::Confirm), Some(Button::West));
    }
}
