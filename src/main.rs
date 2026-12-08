//! Boxworks: a CGA-style box-pushing puzzle game.
//!
//! Usage: boxworks [LEVEL_FILE] [--config FILE] [--level N] [--moves UDLR...] [--screen NAME] [--screenshot OUT.png]
//! Without LEVEL_FILE it looks for `levels.sok` in the current folder and its parent.
//! Settings (background colour, gamepad buttons) live in `boxworks.cfg` unless --config names another file;
//! best scores live in `boxworks.scores` next to it.

mod art;
mod config;
mod input;
mod scores;
mod sound;

use std::path::PathBuf;

use art::*;
use boxworks::level::{Dir, Game, Level, Step, Tile, parse_collection};
use config::{Action, BACKGROUNDS, Settings, button_name};
use gilrs::Button;
use input::{Controls, Input};
use scores::{NAME_LEN, Score, Scores, clean_name};
use macroquad::prelude::*;
use sound::{Sounds, play};

/// The playfield holds up to 19x16 cells, above a one-line status bar.
const GRID_W: usize = 19;
const MAP_X: f32 = (SCREEN_W - GRID_W as f32 * TILE_W) / 2.0;
/// Top of the status bar; the playfield is centred in the space above it.
const BAR_Y: f32 = 191.0;

/// 320x200 pixels shown square, on a 16:10 screen.
const DISPLAY_ASPECT: f32 = 16.0 / 10.0;

const SELECT_COLS: usize = 10;

/// Depth and underline of the title.
const TITLE_SHADE: Color = Color::new(0.45, 0.10, 0.62, 1.0);

fn settings_path(opts: &Options) -> PathBuf {
    opts.config.clone().unwrap_or_else(|| "boxworks.cfg".into())
}

fn window_conf() -> Conf {
    // The window opens before main runs, so read the configured title here.
    let title = parse_args().map(|o| Settings::load_quiet(&settings_path(&o)).title).unwrap_or_default();
    Conf {
        window_title: if title.is_empty() { config::DEFAULT_TITLE.to_owned() } else { title },
        window_width: 1280,
        window_height: 800,
        high_dpi: false,
        ..Default::default()
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Screen {
    Title,
    Select,
    Playing,
    Paused,
    Solved,
    AllSolved,
    Options,
    /// Asking for the player's name after a solved level.
    EnterName,
    /// The best-score table of the level under the select cursor.
    Scores,
}

const TITLE_MENU: [&str; 4] = ["START GAME", "BEST SCORES", "OPTIONS", "QUIT"];
const PAUSE_MENU: [&str; 3] = ["RESUME", "RESTART LEVEL", "LEVEL MENU"];
const SOLVED_MENU: [&str; 3] = ["NEXT LEVEL", "PLAY AGAIN", "LEVEL MENU"];

/// Characters a gamepad cycles through when entering a name.
const NAME_CHARS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789.-! ";

/// Rows of the options screen: background, one per action, reset, back.
const OPTION_ROWS: usize = Action::ALL.len() + 3;
const ROW_RESET: usize = OPTION_ROWS - 2;
const ROW_BACK: usize = OPTION_ROWS - 1;

#[derive(Default)]
struct Options {
    file: Option<PathBuf>,
    config: Option<PathBuf>,
    level: Option<usize>,
    moves: String,
    screen: Option<String>,
    screenshot: Option<PathBuf>,
}

fn parse_args() -> Result<Options, String> {
    let mut opts = Options::default();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut value = |name: &str| args.next().ok_or(format!("{name} needs a value"));
        match arg.as_str() {
            "--level" => {
                let n: usize = value("--level")?.parse().map_err(|_| "--level needs a number")?;
                opts.level = Some(n.max(1) - 1);
            }
            "--config" => opts.config = Some(value("--config")?.into()),
            "--moves" => opts.moves = value("--moves")?,
            "--screen" => opts.screen = Some(value("--screen")?),
            "--screenshot" => opts.screenshot = Some(value("--screenshot")?.into()),
            _ if arg.starts_with("--") => return Err(format!("unknown option {arg}")),
            _ => opts.file = Some(arg.into()),
        }
    }
    Ok(opts)
}

fn load_levels(file: Option<PathBuf>) -> Result<(String, Vec<Level>), String> {
    let candidates = match file {
        Some(f) => vec![f],
        None => vec!["levels.sok".into(), "../levels.sok".into()],
    };
    let Some(path) = candidates.iter().find(|p| p.is_file()) else {
        return Err(format!("LEVEL FILE NOT FOUND: {}", candidates[0].display()));
    };
    let text = std::fs::read_to_string(path).map_err(|e| format!("CANNOT READ {}: {e}", path.display()))?;
    let levels = parse_collection(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    if levels.is_empty() {
        return Err(format!("NO LEVELS IN {}", path.display()));
    }
    let name = path.file_name().map_or("LEVELS".into(), |n| n.to_string_lossy().to_uppercase());
    Ok((name, levels))
}

/// Seconds without a move before the worker stands still again.
/// Longer than the 0.25 s key-repeat delay, so held keys keep the walk going.
const IDLE_AFTER: f32 = 0.3;

/// Direction actions with typematic repeat while held.
#[derive(Default)]
struct Repeat {
    held: Option<Action>,
    timer: f32,
}

const DIR_ACTIONS: [(Action, Dir); 4] = [
    (Action::Up, Dir::Up),
    (Action::Down, Dir::Down),
    (Action::Left, Dir::Left),
    (Action::Right, Dir::Right),
];

impl Repeat {
    fn poll(&mut self, input: &Input, dt: f32) -> Option<Dir> {
        for (action, dir) in DIR_ACTIONS {
            if input.pressed(action) {
                self.held = Some(action);
                self.timer = 0.25;
                return Some(dir);
            }
        }
        let action = self.held?;
        if !input.held(action) {
            self.held = None;
            return None;
        }
        self.timer -= dt;
        if self.timer > 0.0 {
            return None;
        }
        self.timer += 0.075;
        DIR_ACTIONS.iter().find(|(a, _)| *a == action).map(|(_, d)| *d)
    }
}

struct App {
    file_name: String,
    levels: Vec<Level>,
    solved: Vec<bool>,
    cursor: usize,
    current: usize,
    game: Option<Game>,
    screen: Screen,
    elapsed: f32,
    sound_on: bool,
    repeat: Repeat,
    /// What the last move did and how long ago, for the worker's pose.
    last_step: Step,
    since_step: f32,
    sprites: Sprites,
    sounds: Option<Sounds>,
    settings: Settings,
    /// Where settings are saved; `None` leaves the file alone.
    settings_path: Option<PathBuf>,
    option_row: usize,
    /// The action waiting for a gamepad button on the options screen.
    rebinding: Option<Action>,
    pad_name: Option<String>,
    scores: Scores,
    /// The name being typed on the name screen.
    entry: String,
    /// Place of the result just entered in its level's table.
    last_place: Option<usize>,
    /// Highlighted entry of the current screen's menu.
    menu: usize,
    /// The screen `menu` belongs to; another screen starts at the first entry.
    menu_screen: Screen,
    /// Where the best-score table returns to.
    scores_back: Screen,
}

impl App {
    fn beep(&self, pick: fn(&Sounds) -> &macroquad::audio::Sound) {
        if let (true, Some(s)) = (self.sound_on, &self.sounds) {
            play(pick(s));
        }
    }

    fn bg(&self) -> Color {
        self.settings.background_color()
    }

    fn set_background(&mut self, index: usize) {
        self.settings.background = index;
    }

    fn open_options(&mut self) {
        self.option_row = 0;
        self.rebinding = None;
        self.repeat = Repeat::default();
        self.screen = Screen::Options;
    }

    fn close_options(&mut self) {
        if let Some(path) = &self.settings_path {
            self.settings.save(path);
        }
        self.repeat = Repeat::default();
        self.screen = Screen::Title;
    }

    fn start(&mut self, index: usize) {
        self.current = index;
        self.cursor = index;
        self.game = Some(Game::new(self.levels[index].clone()));
        self.elapsed = 0.0;
        self.repeat = Repeat::default();
        self.screen = Screen::Playing;
    }

    /// Returns false when the player quits.
    fn update(&mut self, input: &Input, dt: f32) -> bool {
        if self.menu_screen != self.screen {
            self.menu = 0;
            self.menu_screen = self.screen;
            self.repeat = Repeat::default();
        }
        match self.screen {
            Screen::Title => {
                if input.pressed(Action::Back) {
                    return false;
                }
                let choice = if input.pressed(Action::Options) {
                    Some(2)
                } else if input.pressed(Action::Scores) {
                    Some(1)
                } else {
                    self.menu_choice(input, dt, TITLE_MENU.len())
                };
                match choice {
                    Some(0) => self.screen = Screen::Select,
                    Some(1) => self.open_scores(),
                    Some(2) => self.open_options(),
                    Some(_) => return false,
                    None => {}
                }
            }
            Screen::Select => {
                let n = self.levels.len();
                if let Some(dir) = self.repeat.poll(input, dt) {
                    let c = self.cursor;
                    self.cursor = match dir {
                        Dir::Left => c.saturating_sub(1),
                        Dir::Right => (c + 1).min(n - 1),
                        Dir::Up => c.checked_sub(SELECT_COLS).unwrap_or(c),
                        Dir::Down => if c + SELECT_COLS < n { c + SELECT_COLS } else { c },
                    };
                }
                if input.pressed(Action::Confirm) {
                    self.start(self.cursor);
                } else if input.pressed(Action::Scores) {
                    self.open_scores();
                } else if input.pressed(Action::Back) {
                    self.screen = Screen::Title;
                }
            }
            Screen::Playing => self.update_playing(input, dt),
            Screen::Paused => {
                if input.pressed(Action::Back) || input.pressed(Action::Pause) {
                    self.screen = Screen::Playing;
                    return true;
                }
                match self.menu_choice(input, dt, PAUSE_MENU.len()) {
                    Some(0) => self.screen = Screen::Playing,
                    Some(1) => self.start(self.current),
                    Some(_) => self.screen = Screen::Select,
                    None => {}
                }
            }
            Screen::EnterName => self.update_name(input, dt),
            Screen::Scores => {
                let n = self.levels.len();
                match self.repeat.poll(input, dt) {
                    Some(Dir::Left | Dir::Up) => self.cursor = (self.cursor + n - 1) % n,
                    Some(Dir::Right | Dir::Down) => self.cursor = (self.cursor + 1) % n,
                    None => {}
                }
                if input.pressed(Action::Back) || input.pressed(Action::Scores) {
                    self.screen = self.scores_back;
                } else if input.pressed(Action::Confirm) {
                    self.start(self.cursor);
                }
            }
            Screen::Solved => {
                if input.pressed(Action::Back) {
                    self.screen = Screen::Select;
                    return true;
                }
                match self.menu_choice(input, dt, SOLVED_MENU.len()) {
                    Some(0) => match (self.current + 1..self.levels.len()).find(|&i| !self.solved[i]) {
                        Some(next) => self.start(next),
                        None if self.solved.iter().all(|&s| s) => self.screen = Screen::AllSolved,
                        None => self.screen = Screen::Select,
                    },
                    Some(1) => self.start(self.current),
                    Some(_) => self.screen = Screen::Select,
                    None => {}
                }
            }
            Screen::AllSolved => {
                if input.pressed(Action::Confirm) || input.pressed(Action::Back) {
                    self.screen = Screen::Select;
                }
            }
            Screen::Options => self.update_options(input, dt),
        }
        true
    }

    /// Moves the menu highlight with up/down; returns the entry chosen with Enter.
    fn menu_choice(&mut self, input: &Input, dt: f32, len: usize) -> Option<usize> {
        match self.repeat.poll(input, dt) {
            Some(Dir::Up) => self.menu = (self.menu + len - 1) % len,
            Some(Dir::Down) => self.menu = (self.menu + 1) % len,
            _ => {}
        }
        input.pressed(Action::Confirm).then_some(self.menu)
    }

    /// Menu entries as panel lines, the highlighted one marked.
    fn menu_lines(&self, items: &[&str]) -> Vec<(String, Color)> {
        items
            .iter()
            .enumerate()
            .map(|(i, item)| if i == self.menu { (format!("> {item} <"), CGA_WHITE) } else { (item.to_string(), CGA_CYAN) })
            .collect()
    }

    fn open_scores(&mut self) {
        self.scores_back = self.screen;
        self.screen = Screen::Scores;
    }

    fn update_name(&mut self, input: &Input, dt: f32) {
        if input.pressed(Action::Confirm) {
            let name = clean_name(&self.entry);
            let g = self.game.as_ref().expect("a solved level has a game");
            let score = Score { name: name.clone(), moves: g.moves, pushes: g.pushes, seconds: self.elapsed as u32 };
            self.last_place = self.scores.add(&g.level().fingerprint(), score);
            if self.settings.name != name {
                self.settings.name = name;
                if let Some(path) = &self.settings_path {
                    self.settings.save(path);
                }
            }
            self.screen = Screen::Solved;
            return;
        }
        if input.escape {
            // Leave without recording.
            self.last_place = None;
            self.screen = Screen::Solved;
            return;
        }
        if input.backspace {
            self.entry.pop();
        }
        for c in &input.chars {
            let c = c.to_ascii_uppercase();
            if self.entry.len() < NAME_LEN && NAME_CHARS.contains(c) {
                self.entry.push(c);
            }
        }
        // Arcade-style entry for gamepads: up/down change the last letter, right adds one, left removes one.
        let step = |c: char, by: usize| {
            let chars: Vec<char> = NAME_CHARS.chars().collect();
            let i = chars.iter().position(|&x| x == c).unwrap_or(0);
            chars[(i + by) % chars.len()]
        };
        let len = NAME_CHARS.len();
        match self.repeat.poll(input, dt) {
            Some(Dir::Up | Dir::Down) if self.entry.is_empty() => self.entry.push('A'),
            Some(dir @ (Dir::Up | Dir::Down)) => {
                let last = self.entry.pop().unwrap_or('A');
                self.entry.push(step(last, if dir == Dir::Up { 1 } else { len - 1 }));
            }
            Some(Dir::Right) if self.entry.len() < NAME_LEN => self.entry.push('A'),
            Some(Dir::Left) => {
                self.entry.pop();
            }
            _ => {}
        }
    }

    fn update_options(&mut self, input: &Input, dt: f32) {
        if let Some(action) = self.rebinding {
            if let Some(button) = input.button {
                self.settings.bind(action, button);
                self.rebinding = None;
            } else if input.escape {
                self.rebinding = None;
            }
            return;
        }
        let backgrounds = BACKGROUNDS.len();
        match self.repeat.poll(input, dt) {
            Some(Dir::Up) => self.option_row = (self.option_row + OPTION_ROWS - 1) % OPTION_ROWS,
            Some(Dir::Down) => self.option_row = (self.option_row + 1) % OPTION_ROWS,
            Some(Dir::Left) if self.option_row == 0 => {
                self.set_background((self.settings.background + backgrounds - 1) % backgrounds)
            }
            Some(Dir::Right) if self.option_row == 0 => self.set_background((self.settings.background + 1) % backgrounds),
            _ => {}
        }
        if input.pressed(Action::Back) {
            self.close_options();
        } else if input.pressed(Action::Confirm) {
            match self.option_row {
                0 => self.set_background((self.settings.background + 1) % backgrounds),
                ROW_RESET => self.settings.pad = Settings::default_pad(),
                ROW_BACK => self.close_options(),
                row => self.rebinding = Some(Action::ALL[row - 1]),
            }
        } else if input.backspace && (1..ROW_RESET).contains(&self.option_row) {
            self.settings.pad[self.option_row - 1] = None;
        }
    }

    fn update_playing(&mut self, input: &Input, dt: f32) {
        let before = self.elapsed as u32;
        self.elapsed += dt;
        if self.elapsed as u32 != before {
            self.beep(|s| &s.tick);
        }

        if input.pressed(Action::Back) {
            self.screen = Screen::Select;
            return;
        }
        if input.pressed(Action::Pause) {
            self.screen = Screen::Paused;
            return;
        }
        if input.pressed(Action::Sound) {
            self.sound_on = !self.sound_on;
        }
        let Some(game) = self.game.as_mut() else { return };
        self.since_step += dt;
        if input.pressed(Action::Restart) {
            game.restart();
            self.elapsed = 0.0;
            self.since_step = IDLE_AFTER;
            return;
        }
        if input.pressed(Action::Undo) {
            game.undo();
            self.since_step = IDLE_AFTER;
            return;
        }
        if let Some(dir) = self.repeat.poll(input, dt) {
            let step = game.step(dir);
            if step != Step::Blocked {
                self.last_step = step;
                self.since_step = 0.0;
            }
            let solved = game.is_solved();
            match step {
                Step::Pushed => self.beep(|s| &s.push),
                Step::Walked => self.beep(|s| &s.step),
                Step::Blocked => {}
            }
            if solved {
                self.solved[self.current] = true;
                self.entry = self.settings.name.clone();
                self.last_place = None;
                self.repeat = Repeat::default();
                self.screen = Screen::EnterName;
                self.beep(|s| &s.solved);
            }
        }
    }

    fn draw(&self) {
        let bg = self.bg();
        // Menus are drawn on black; the background colour belongs to the playfield.
        let playing = matches!(self.screen, Screen::Playing | Screen::Paused | Screen::Solved | Screen::EnterName);
        clear_background(if playing { bg } else { CGA_BLACK });
        match self.screen {
            Screen::Title => self.draw_title(),
            Screen::Select => self.draw_select(),
            Screen::Playing | Screen::Paused | Screen::Solved | Screen::EnterName => {
                self.draw_map();
                self.draw_status();
                match self.screen {
                    Screen::Paused => {
                        let menu = self.menu_lines(&PAUSE_MENU);
                        let mut lines = vec![("PAUSED", CGA_MAGENTA), ("", CGA_WHITE)];
                        lines.extend(menu.iter().map(|(t, c)| (t.as_str(), *c)));
                        draw_panel(bg, &lines);
                    }
                    Screen::EnterName => {
                        let g = self.game.as_ref().expect("solved implies a game");
                        let stats = format!("MOVES {}  PUSHES {}  TIME {}", g.moves, g.pushes, clock(self.elapsed));
                        let cursor = if (get_time() * 3.0) as i64 % 2 == 0 { "_" } else { " " };
                        let field = format!("{:<width$}", format!("{}{cursor}", self.entry), width = NAME_LEN + 1);
                        let keys = self.hint(&[("ENTER", Action::Confirm)], ": SAVE   ESC: SKIP");
                        let pad_help = "PAD: UP/DOWN LETTER  RIGHT/LEFT ADD/DEL";
                        let mut lines = vec![
                            ("LEVEL COMPLETE!", CGA_MAGENTA),
                            (stats.as_str(), CGA_WHITE),
                            ("", CGA_WHITE),
                            ("ENTER YOUR NAME:", CGA_CYAN),
                            (field.as_str(), CGA_WHITE),
                            ("", CGA_WHITE),
                            (keys.as_str(), CGA_CYAN),
                        ];
                        if self.pad_name.is_some() {
                            lines.push((pad_help, CGA_CYAN));
                        }
                        draw_panel(bg, &lines);
                    }
                    Screen::Solved => {
                        let g = self.game.as_ref().expect("solved implies a game");
                        let stats = format!("MOVES {}  PUSHES {}  TIME {}", g.moves, g.pushes, clock(self.elapsed));
                        let menu = self.menu_lines(&SOLVED_MENU);
                        let table = self.score_lines(&g.level().fingerprint(), 5);
                        let place = match self.last_place {
                            Some(p) => format!("BEST SCORES - YOU ARE #{}", p + 1),
                            None => "BEST SCORES".to_string(),
                        };
                        let mut lines = vec![
                            ("LEVEL COMPLETE!", CGA_MAGENTA),
                            (stats.as_str(), CGA_WHITE),
                            ("", CGA_WHITE),
                            (place.as_str(), CGA_MAGENTA),
                        ];
                        lines.extend(table.iter().map(|(t, c)| (t.as_str(), *c)));
                        lines.push(("", CGA_WHITE));
                        lines.extend(menu.iter().map(|(t, c)| (t.as_str(), *c)));
                        draw_panel(bg, &lines);
                    }
                    _ => {}
                }
            }
            Screen::AllSolved => {
                draw_text_centered("ALL LEVELS SOLVED!", 80.0, 2.0, CGA_MAGENTA);
                draw_text_centered(&format!("PRESS {}", self.hint(&[("ENTER", Action::Confirm)], "")), 120.0, 1.0, CGA_WHITE);
            }
            Screen::Options => self.draw_options(),
            Screen::Scores => self.draw_scores(),
        }
    }

    /// A header and up to `rows` records, the latest entry highlighted.
    fn score_lines(&self, id: &str, rows: usize) -> Vec<(String, Color)> {
        let top = self.scores.top(id);
        let mut lines = vec![(format!("    {:<10} {:>5} {:>5} {:>6}", "NAME", "MOVES", "PUSH", "TIME"), CGA_CYAN)];
        if top.is_empty() {
            lines.push(("NO SCORES YET".to_string(), CGA_WHITE));
        }
        for (i, s) in top.iter().take(rows).enumerate() {
            let line = format!("{:>2}. {:<10} {:>5} {:>5} {:>6}", i + 1, s.name, s.moves, s.pushes, clock(s.seconds as f32));
            let latest = self.screen == Screen::Solved && self.last_place == Some(i);
            lines.push((line, if latest { CGA_MAGENTA } else { CGA_WHITE }));
        }
        lines
    }

    fn draw_scores(&self) {
        draw_text_centered("BEST SCORES", 6.0, 2.0, CGA_MAGENTA);
        let level = &self.levels[self.cursor];
        let title = format!("LEVEL {:02}  {}", self.cursor + 1, level.name.to_uppercase());
        let title: String = title.chars().take(52).collect();
        draw_text_centered(&title, 30.0, 1.0, CGA_CYAN);
        let lines = self.score_lines(&level.fingerprint(), scores::KEEP);
        // Left-align the table so the columns line up.
        let x = ((SCREEN_W - text_width(&lines[0].0, 1.0)) / 2.0).floor();
        for (i, (text, color)) in lines.iter().enumerate() {
            draw_text_px(text, x, 48.0 + i as f32 * 11.0, 1.0, *color);
        }
        let keys = self.hint(&[("ENTER", Action::Confirm)], ": PLAY  ") + &self.hint(&[("ESC", Action::Back)], ": BACK");
        draw_text_centered(&format!("ARROWS: LEVEL  {keys}"), 184.0, 1.0, CGA_WHITE);
    }

    /// Key names, followed by the gamepad buttons when a pad is connected: "ENTER/A" + suffix.
    fn hint(&self, keys: &[(&str, Action)], suffix: &str) -> String {
        let names: Vec<String> = keys
            .iter()
            .map(|(key, action)| match (&self.pad_name, self.settings.button(*action)) {
                (Some(_), Some(b)) => format!("{key}/{}", button_name(Some(b))),
                _ => key.to_string(),
            })
            .collect();
        names.join(" ") + suffix
    }

    fn draw_title(&self) {
        let title = &self.settings.title;
        // Shrink long titles to fit the 320-pixel line.
        let scale = [4.0, 3.0, 2.0, 1.0].into_iter().find(|&s| text_width(title, s) <= SCREEN_W - 16.0).unwrap_or(1.0);
        let y = 20.0 + (4.0 - scale) * 7.0 / 2.0;
        // A raised title, its depth falling down-right like the walls'.
        let x = ((SCREEN_W - text_width(title, scale)) / 2.0).floor();
        let depth = (scale / 2.0).max(1.0);
        for k in (1..=depth as i32).rev() {
            draw_text_px(title, x + k as f32, y + k as f32, scale, TITLE_SHADE);
        }
        draw_text_px(title, x, y, scale, CGA_MAGENTA);
        let rule_y = (y + 7.0 * scale + 6.0).max(52.0);
        draw_rectangle(40.0, rule_y, SCREEN_W - 80.0, 1.0, TITLE_SHADE);
        let help = [
            ("ARROWS", Action::Up, "MOVE / PUSH"),
            ("U", Action::Undo, "UNDO LAST MOVE"),
            ("F1", Action::Restart, "RESTART LEVEL"),
            ("F2", Action::Sound, "SOUND ON / OFF"),
            ("P", Action::Pause, "PAUSE"),
            ("ESC", Action::Back, "BACK TO MENU"),
        ];
        let pad = self.pad_name.is_some();
        let (key_right, what_x) = if pad { (110.0, 182.0) } else { (150.0, 162.0) };
        for (i, (key, action, what)) in help.iter().enumerate() {
            let y = 64.0 + i as f32 * 9.0;
            draw_text_px(key, key_right - text_width(key, 1.0), y, 1.0, CGA_CYAN);
            if pad {
                let button = if *action == Action::Up {
                    let dpad = self.settings.button(Action::Up) == Some(Button::DPadUp);
                    if dpad { "D-PAD" } else { "STICK" }
                } else {
                    button_name(self.settings.button(*action))
                };
                draw_text_px(button, 122.0, y, 1.0, CGA_MAGENTA);
            }
            draw_text_px(what, what_x, y, 1.0, CGA_WHITE);
        }
        let info = match &self.pad_name {
            Some(name) => format!("GAMEPAD: {}", name.to_uppercase()),
            None => format!("{} LEVELS FROM {}", self.levels.len(), self.file_name),
        };
        let info: String = info.chars().take(52).collect();
        for (i, item) in TITLE_MENU.iter().enumerate() {
            let y = 128.0 + i as f32 * 12.0;
            let selected = i == self.menu;
            if selected {
                draw_rectangle(110.0, y - 2.0, 100.0, 11.0, CGA_MAGENTA);
            }
            draw_text_centered(item, y, 1.0, if selected { CGA_WHITE } else { CGA_CYAN });
        }
        draw_text_centered(&info, 186.0, 1.0, CGA_MAGENTA);
    }

    fn draw_options(&self) {
        draw_text_centered("OPTIONS", 6.0, 2.0, CGA_MAGENTA);
        let (label_x, value_x, y0, step) = (70.0, 190.0, 26.0, 9.5);
        for row in 0..OPTION_ROWS {
            let y = y0 + row as f32 * step + if row >= ROW_RESET { 4.0 } else { 0.0 };
            let selected = row == self.option_row;
            if selected {
                draw_rectangle(label_x - 6.0, y - 2.0, SCREEN_W - 2.0 * (label_x - 6.0), 11.0, CGA_MAGENTA);
            }
            let (label, value) = match row {
                0 => ("BACKGROUND", format!("< {} >", self.settings.background_name())),
                ROW_RESET => ("RESET GAMEPAD BUTTONS", String::new()),
                ROW_BACK => ("SAVE AND RETURN", String::new()),
                r => {
                    let action = Action::ALL[r - 1];
                    let value = if self.rebinding == Some(action) {
                        "PRESS...".to_string()
                    } else {
                        button_name(self.settings.button(action)).to_string()
                    };
                    (action.label(), value)
                }
            };
            draw_text_px(label, label_x, y, 1.0, if selected { CGA_WHITE } else { CGA_CYAN });
            draw_text_px(&value, value_x, y, 1.0, CGA_WHITE);
        }
        let hint = if self.rebinding.is_some() {
            "PRESS A GAMEPAD BUTTON   ESC: CANCEL"
        } else {
            "ENTER: CHANGE   DEL: CLEAR   ESC: SAVE"
        };
        draw_text_centered(hint, 176.0, 1.0, CGA_WHITE);
        let pad = match &self.pad_name {
            Some(name) => format!("GAMEPAD: {}", name.to_uppercase()),
            None => "NO GAMEPAD CONNECTED".to_string(),
        };
        let pad: String = pad.chars().take(52).collect();
        draw_text_centered(&pad, 188.0, 1.0, CGA_MAGENTA);
    }

    fn draw_select(&self) {
        draw_text_centered("SELECT LEVEL", 10.0, 2.0, CGA_MAGENTA);
        let (cell_w, cell_h) = (28.0, 16.0);
        let x0 = (SCREEN_W - SELECT_COLS as f32 * cell_w) / 2.0;
        let y0 = 40.0;
        for i in 0..self.levels.len() {
            let x = x0 + (i % SELECT_COLS) as f32 * cell_w;
            let y = y0 + (i / SELECT_COLS) as f32 * cell_h;
            if i == self.cursor {
                draw_rectangle(x + 2.0, y, cell_w - 4.0, cell_h - 4.0, CGA_MAGENTA);
            }
            let label = format!("{:02}", i + 1);
            let color = if i == self.cursor { CGA_WHITE } else if self.solved[i] { CGA_CYAN } else { CGA_WHITE };
            draw_text_px(&label, x + (cell_w - text_width(&label, 1.0)) / 2.0, y + 2.0, 1.0, color);
        }
        let level = &self.levels[self.cursor];
        let info = format!("{}  {}X{}", level.name, level.width, level.height);
        draw_text_centered(&info.to_uppercase(), 148.0, 1.0, CGA_CYAN);
        let best = match self.scores.top(&level.fingerprint()).first() {
            Some(s) => format!("BEST: {}  {} MOVES  {} PUSHES  {}", s.name, s.moves, s.pushes, clock(s.seconds as f32)),
            None => "BEST: NOT SOLVED YET".to_string(),
        };
        draw_text_centered(&best, 160.0, 1.0, CGA_WHITE);
        let keys = self.hint(&[("ENTER", Action::Confirm)], ": PLAY  ") + &self.hint(&[("ESC", Action::Back)], ": BACK");
        draw_text_centered(&format!("ARROWS: CHOOSE  {keys}"), 176.0, 1.0, CGA_WHITE);
        let scores = self.hint(&[("S", Action::Scores)], ": BEST SCORES");
        draw_text_centered(&scores, 188.0, 1.0, CGA_CYAN);
    }

    fn draw_status(&self) {
        let Some(g) = &self.game else { return };
        let s = self.elapsed as u32;
        let mut fields = vec![
            format!("{:02}", self.current + 1),
            format!("moves: {:04}", g.moves),
            format!("pushes: {:04}", g.pushes),
            format!("time: {}:{:02}:{:02}", (s / 3600).min(9), s / 60 % 60, s % 60),
        ];
        if !self.sound_on {
            fields.insert(1, "mute".to_string());
        }
        draw_rectangle(0.0, BAR_Y, SCREEN_W, SCREEN_H - BAR_Y, BAR_PAPER);
        // Spread the fields across the bar, the first flush left and the last flush right.
        let margin = 4.0;
        let used: f32 = fields.iter().map(|f| text_width(f, 1.0)).sum();
        let gap = ((SCREEN_W - 2.0 * margin - used) / (fields.len() - 1) as f32).floor();
        let mut x = margin;
        for field in &fields {
            draw_text_mixed(field, x, BAR_Y + 1.0, 1.0, BAR_INK);
            x += text_width(field, 1.0) + gap;
        }
    }

    /// Leaning into a crate after a push, alternating steps while walking,
    /// standing once the keys have been still for a moment.
    fn pose(&self) -> Pose {
        let Some(g) = &self.game else { return Pose::Stand };
        if self.since_step >= IDLE_AFTER {
            return Pose::Stand;
        }
        match self.last_step {
            Step::Pushed => Pose::Push,
            _ if g.moves % 2 == 1 => Pose::StepA,
            _ => Pose::StepB,
        }
    }

    fn draw_map(&self) {
        let Some(g) = &self.game else { return };
        let level = g.level();
        let ox = MAP_X + ((GRID_W.saturating_sub(level.width)) as f32 * TILE_W / 2.0).floor();
        // Centre the map and the walls' raised edge above the status bar; the tallest levels
        // tuck their last pixels under it.
        let map_h = level.height as f32 * TILE_H + WALL_DEPTH;
        let oy = ((BAR_Y - map_h) / 2.0).floor().max(0.0);
        let s = &self.sprites;
        let at = |i: usize| {
            let (cx, cy) = level.pos(i);
            vec2(ox + cx as f32 * TILE_W, oy + cy as f32 * TILE_H)
        };
        let floor: Vec<usize> = (0..level.cells()).filter(|&i| level.tile_at(i) == Tile::Floor).collect();
        let walls: Vec<usize> = (0..level.cells()).filter(|&i| level.tile_at(i) == Tile::Wall).collect();
        // Shadows lie on the floor, and the goals over them so they stay bright.
        let mut shadows = Shadows::new();
        walls.iter().for_each(|&i| shadows.wall(at(i)));
        floor.iter().filter(|&&i| g.has_box(i)).for_each(|&i| shadows.crate_(at(i)));
        shadows.draw();
        for &i in floor.iter().filter(|&&i| level.is_goal(i) && !g.has_box(i)) {
            draw_sprite(&s.goal, at(i).x, at(i).y);
        }
        // Walls lean down-right, so what lies further down or right stands in front: draw row by
        // row, left to right. A crate covers the faces of walls above and left of it, and walls
        // below and right of it cover the crate.
        for i in 0..level.cells() {
            let Vec2 { x, y } = at(i);
            let (cx, cy) = level.pos(i);
            match level.tile_at(i) {
                Tile::Wall => {
                    let neighbors = NEIGHBORS.iter().enumerate().fold(0u8, |m, (b, &(dx, dy))| {
                        if level.tile(cx + dx, cy + dy) == Tile::Wall { m | 1 << b } else { m }
                    });
                    s.draw_wall(neighbors, x, y);
                }
                Tile::Floor if g.has_box(i) => s.draw_crate(level.is_goal(i), x, y),
                _ => {}
            }
            if g.player() == i {
                s.draw_player(g.facing, self.pose(), x, y);
            }
        }
    }
}

fn clock(seconds: f32) -> String {
    let s = seconds as u32;
    format!("{:02}:{:02}", (s / 60).min(99), s % 60)
}

fn draw_panel(bg: Color, lines: &[(&str, Color)]) {
    let w = lines.iter().map(|(t, _)| text_width(t, 1.0)).fold(0.0, f32::max) + 24.0;
    let h = lines.len() as f32 * 12.0 + 14.0;
    let (x, y) = (((SCREEN_W - w) / 2.0).floor(), ((SCREEN_H - h) / 2.0).floor());
    draw_rectangle(x, y, w, h, bg);
    draw_frame(x + 1.0, y + 1.0, w - 2.0, h - 2.0, CGA_WHITE);
    draw_frame(x + 3.0, y + 3.0, w - 6.0, h - 6.0, CGA_MAGENTA);
    for (i, (text, color)) in lines.iter().enumerate() {
        draw_text_centered(text, y + 8.0 + i as f32 * 12.0, 1.0, *color);
    }
}

/// A one-pixel outline on whole pixels.
fn draw_frame(x: f32, y: f32, w: f32, h: f32, color: Color) {
    draw_rectangle(x, y, w, 1.0, color);
    draw_rectangle(x, y + h - 1.0, w, 1.0, color);
    draw_rectangle(x, y, 1.0, h, color);
    draw_rectangle(x + w - 1.0, y, 1.0, h, color);
}

fn draw_error(message: &str) {
    clear_background(CGA_BLACK);
    draw_text_centered("BOXWORKS", 40.0, 2.0, CGA_MAGENTA);
    let upper = message.to_uppercase();
    let max_chars = 50;
    let chars: Vec<char> = upper.chars().collect();
    for (i, chunk) in chars.chunks(max_chars).enumerate() {
        let line: String = chunk.iter().collect();
        draw_text_centered(&line, 80.0 + i as f32 * 10.0, 1.0, CGA_WHITE);
    }
    draw_text_centered("USAGE: BOXWORKS [LEVEL FILE]", 150.0, 1.0, CGA_CYAN);
    draw_text_centered("PRESS ESC TO QUIT", 170.0, 1.0, CGA_CYAN);
}

/// Shows the 320x200 frame on a 4:3 area centred in the window.
fn present(target: &RenderTarget) {
    set_default_camera();
    clear_background(BLACK);
    let (sw, sh) = (screen_width(), screen_height());
    let (w, h) = if sw / sh > DISPLAY_ASPECT { (sh * DISPLAY_ASPECT, sh) } else { (sw, sw / DISPLAY_ASPECT) };
    draw_texture_ex(
        &target.texture,
        ((sw - w) / 2.0).floor(),
        ((sh - h) / 2.0).floor(),
        WHITE,
        // Render targets are stored bottom row first; flip them back upright.
        DrawTextureParams { dest_size: Some(vec2(w, h)), flip_y: true, ..Default::default() },
    );
}

#[macroquad::main(window_conf)]
async fn main() {
    let opts = match parse_args() {
        Ok(o) => o,
        Err(e) => {
            eprintln!("boxworks: {e}");
            std::process::exit(2);
        }
    };

    let target = render_target(SCREEN_W as u32, SCREEN_H as u32);
    target.texture.set_filter(FilterMode::Nearest);
    let mut camera = Camera2D::from_display_rect(Rect::new(0.0, 0.0, SCREEN_W, SCREEN_H));
    camera.render_target = Some(target.clone());

    let settings_path = settings_path(&opts);
    let settings = Settings::load(&settings_path);
    let mut controls = Controls::new();
    // Screenshot runs never write files.
    let saving = opts.screenshot.is_none();
    let scores_path = settings_path.with_extension("scores");

    let mut app = match load_levels(opts.file.clone()) {
        Ok((file_name, levels)) => Ok(App {
            file_name,
            solved: Vec::new(),
            levels,
            cursor: 0,
            current: 0,
            game: None,
            screen: Screen::Title,
            elapsed: 0.0,
            sound_on: true,
            repeat: Repeat::default(),
            last_step: Step::Blocked,
            since_step: IDLE_AFTER,
            sprites: Sprites::new(),
            sounds: Sounds::new().await,
            // Screenshot runs never write the settings file.
            settings_path: saving.then_some(settings_path),
            scores: Scores::load(scores_path, saving),
            entry: String::new(),
            last_place: None,
            menu: 0,
            menu_screen: Screen::Title,
            scores_back: Screen::Select,
            settings,
            option_row: 0,
            rebinding: None,
            pad_name: None,
        }),
        Err(e) => Err(e),
    };

    if let Ok(app) = app.as_mut() {
        // Levels with a recorded score count as solved.
        app.solved = app.levels.iter().map(|l| !app.scores.top(&l.fingerprint()).is_empty()).collect();
        if let Some(n) = opts.level {
            app.start(n.min(app.levels.len() - 1));
            for c in opts.moves.chars() {
                if let (Some(dir), Some(g)) = (Dir::from_char(c), app.game.as_mut()) {
                    let step = g.step(dir);
                    if step != Step::Blocked {
                        // Screenshots freeze the pose of the last move.
                        app.last_step = step;
                        app.since_step = 0.0;
                    }
                }
            }
        }
        match opts.screen.as_deref() {
            Some("title") => app.screen = Screen::Title,
            Some("select") => app.screen = Screen::Select,
            Some("pause") => app.screen = Screen::Paused,
            Some("solved") => app.screen = Screen::Solved,
            Some("options") => app.screen = Screen::Options,
            Some("name") => {
                app.entry = "ANNA".into();
                app.screen = Screen::EnterName;
            }
            Some("scores") => app.screen = Screen::Scores,
            _ => {}
        }
    }

    let mut frame = 0u32;
    loop {
        let dt = get_frame_time().min(0.1);
        match app.as_mut() {
            Ok(app) => {
                let input = controls.poll(&app.settings);
                app.pad_name = controls.pad_name();
                if opts.screenshot.is_none() && !app.update(&input, dt) {
                    break;
                }
            }
            Err(_) => {
                if is_key_pressed(KeyCode::Escape) {
                    break;
                }
            }
        }

        set_camera(&camera);
        match &app {
            Ok(app) => app.draw(),
            Err(message) => draw_error(message),
        }
        present(&target);

        frame += 1;
        if let Some(path) = &opts.screenshot {
            if frame == 3 {
                get_screen_data().export_png(&path.to_string_lossy());
                break;
            }
        }
        next_frame().await;
    }
}
