//! Levels in the common plain-text format, and the rules of play.
//!
//! Map characters: `#` wall, ` `/`-`/`_` floor, `.` goal, `$` box, `*` box on goal,
//! `@` player, `+` player on goal. Blank or non-map lines separate levels; a
//! line just before a level (`; name` or a header such as `Level 7`) names it.

use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Dir {
    Up,
    Down,
    Left,
    Right,
}

impl Dir {
    pub const ALL: [Dir; 4] = [Dir::Up, Dir::Down, Dir::Left, Dir::Right];

    pub fn delta(self) -> (i32, i32) {
        match self {
            Dir::Up => (0, -1),
            Dir::Down => (0, 1),
            Dir::Left => (-1, 0),
            Dir::Right => (1, 0),
        }
    }

    pub fn from_char(c: char) -> Option<Dir> {
        match c.to_ascii_lowercase() {
            'u' => Some(Dir::Up),
            'd' => Some(Dir::Down),
            'l' => Some(Dir::Left),
            'r' => Some(Dir::Right),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tile {
    /// Not part of the playfield (outside the walls).
    Outside,
    Wall,
    Floor,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    /// 1-based position of the level in the file.
    pub level: usize,
    pub message: String,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "level {}: {}", self.level, self.message)
    }
}

impl std::error::Error for ParseError {}

#[derive(Clone, Debug)]
pub struct Level {
    pub name: String,
    pub width: usize,
    pub height: usize,
    tiles: Vec<Tile>,
    goals: Vec<bool>,
    pub start_player: usize,
    pub start_boxes: Vec<usize>,
}

const MAP_CHARS: &str = "#@+$*. -_";

fn is_map_row(line: &str) -> bool {
    let line = line.trim_end();
    !line.is_empty() && line.contains('#') && line.chars().all(|c| MAP_CHARS.contains(c))
}

impl Level {
    /// Parses one level from its map rows.
    pub fn parse(name: &str, rows: &[&str]) -> Result<Level, String> {
        let height = rows.len();
        let width = rows.iter().map(|r| r.trim_end().chars().count()).max().unwrap_or(0);
        if width == 0 || height == 0 {
            return Err("empty map".into());
        }

        let n = width * height;
        let mut wall = vec![false; n];
        let mut goals = vec![false; n];
        let mut boxes = Vec::new();
        let mut player = None;

        for (y, row) in rows.iter().enumerate() {
            for (x, c) in row.trim_end().chars().enumerate() {
                let i = y * width + x;
                match c {
                    '#' => wall[i] = true,
                    '.' => goals[i] = true,
                    '$' => boxes.push(i),
                    '*' => {
                        boxes.push(i);
                        goals[i] = true;
                    }
                    '@' | '+' => {
                        if player.replace(i).is_some() {
                            return Err("more than one player".into());
                        }
                        goals[i] = c == '+';
                    }
                    ' ' | '-' | '_' => {}
                    other => return Err(format!("unexpected character {other:?}")),
                }
            }
        }

        let player = player.ok_or("no player (@ or +)")?;

        // The playfield is everything the player could ever walk on.
        let mut tiles: Vec<Tile> =
            wall.iter().map(|&w| if w { Tile::Wall } else { Tile::Outside }).collect();
        let mut stack = vec![player];
        tiles[player] = Tile::Floor;
        while let Some(i) = stack.pop() {
            let (x, y) = (i % width, i / width);
            if x == 0 || y == 0 || x == width - 1 || y == height - 1 {
                return Err("map is not enclosed by walls".into());
            }
            for j in [i - 1, i + 1, i - width, i + width] {
                if tiles[j] == Tile::Outside {
                    tiles[j] = Tile::Floor;
                    stack.push(j);
                }
            }
        }

        let goal_outside = goals.iter().zip(&tiles).any(|(&g, &t)| g && t != Tile::Floor);
        if goal_outside || boxes.iter().any(|&i| tiles[i] != Tile::Floor) {
            return Err("a box or goal lies outside the walls".into());
        }
        let goal_count = goals.iter().filter(|&&g| g).count();
        if boxes.is_empty() {
            return Err("no boxes".into());
        }
        if boxes.len() != goal_count {
            return Err(format!("{} boxes but {} goals", boxes.len(), goal_count));
        }

        Ok(Level {
            name: name.to_string(),
            width,
            height,
            tiles,
            goals,
            start_player: player,
            start_boxes: boxes,
        })
    }

    pub fn tile(&self, x: i32, y: i32) -> Tile {
        self.index(x, y).map_or(Tile::Outside, |i| self.tiles[i])
    }

    pub fn tile_at(&self, i: usize) -> Tile {
        self.tiles[i]
    }

    pub fn is_floor(&self, i: usize) -> bool {
        self.tiles[i] == Tile::Floor
    }

    pub fn is_goal(&self, i: usize) -> bool {
        self.goals[i]
    }

    pub fn cells(&self) -> usize {
        self.tiles.len()
    }

    pub fn index(&self, x: i32, y: i32) -> Option<usize> {
        (x >= 0 && y >= 0 && (x as usize) < self.width && (y as usize) < self.height)
            .then(|| y as usize * self.width + x as usize)
    }

    pub fn pos(&self, i: usize) -> (i32, i32) {
        ((i % self.width) as i32, (i / self.width) as i32)
    }

    pub fn neighbor(&self, i: usize, dir: Dir) -> Option<usize> {
        let (x, y) = self.pos(i);
        let (dx, dy) = dir.delta();
        self.index(x + dx, y + dy)
    }

    /// A short id of the layout (not the name), so records follow a level when files are reordered.
    pub fn fingerprint(&self) -> String {
        let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
        let mut feed = |v: usize| {
            for b in (v as u64).to_le_bytes() {
                hash = (hash ^ b as u64).wrapping_mul(0x100_0000_01b3);
            }
        };
        feed(self.width);
        feed(self.height);
        for i in 0..self.cells() {
            feed(self.tiles[i] as usize * 2 + self.goals[i] as usize);
        }
        feed(self.start_player);
        for &b in &self.start_boxes {
            feed(b);
        }
        format!("{hash:016x}")
    }
}

/// Parses every level in a level file.
pub fn parse_collection(text: &str) -> Result<Vec<Level>, ParseError> {
    let mut levels = Vec::new();
    let mut rows: Vec<&str> = Vec::new();
    let mut pending_name: Option<String> = None;

    let finish = |rows: &mut Vec<&str>, name: &mut Option<String>, levels: &mut Vec<Level>| {
        if rows.is_empty() {
            return Ok(());
        }
        let number = levels.len() + 1;
        let name = name.take().unwrap_or_else(|| format!("Level {number}"));
        let level = Level::parse(&name, rows)
            .map_err(|message| ParseError { level: number, message })?;
        levels.push(level);
        rows.clear();
        Ok(())
    };

    for line in text.lines() {
        if is_map_row(line) {
            rows.push(line);
            continue;
        }
        finish(&mut rows, &mut pending_name, &mut levels)?;
        // `; name` comments and bare header lines such as `Level 7` name the next map.
        let header = line.trim();
        let header = header.strip_prefix(';').unwrap_or(header).trim();
        if !header.is_empty() && !header.contains(':') {
            pending_name = Some(header.to_string());
        }
    }
    finish(&mut rows, &mut pending_name, &mut levels)?;
    Ok(levels)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Blocked,
    Walked,
    Pushed,
}

/// A level being played.
/// The position just before a push, and where that box went.
#[derive(Clone, Copy, Debug)]
struct Snapshot {
    player: usize,
    box_from: usize,
    box_to: usize,
    moves: u32,
    pushes: u32,
    facing: Dir,
}

#[derive(Clone, Debug)]
pub struct Game {
    level: Level,
    player: usize,
    box_at: Vec<bool>,
    /// Undo goes back to just before the last box push, whatever walking followed it.
    last_push: Option<Snapshot>,
    pub moves: u32,
    pub pushes: u32,
    pub facing: Dir,
}

impl Game {
    pub fn new(level: Level) -> Game {
        let mut box_at = vec![false; level.cells()];
        for &b in &level.start_boxes {
            box_at[b] = true;
        }
        Game {
            player: level.start_player,
            level,
            box_at,
            last_push: None,
            moves: 0,
            pushes: 0,
            // Facing the viewer until the first move.
            facing: Dir::Down,
        }
    }

    pub fn level(&self) -> &Level {
        &self.level
    }

    pub fn player(&self) -> usize {
        self.player
    }

    pub fn has_box(&self, i: usize) -> bool {
        self.box_at[i]
    }

    pub fn step(&mut self, dir: Dir) -> Step {
        self.facing = dir;
        let Some(next) = self.level.neighbor(self.player, dir) else {
            return Step::Blocked;
        };
        if !self.level.is_floor(next) {
            return Step::Blocked;
        }
        let pushed = self.box_at[next];
        if pushed {
            match self.level.neighbor(next, dir) {
                Some(beyond) if self.level.is_floor(beyond) && !self.box_at[beyond] => {
                    self.last_push = Some(Snapshot {
                        player: self.player,
                        box_from: next,
                        box_to: beyond,
                        moves: self.moves,
                        pushes: self.pushes,
                        // Facing the box, as when the push began.
                        facing: dir,
                    });
                    self.box_at[next] = false;
                    self.box_at[beyond] = true;
                }
                _ => return Step::Blocked,
            }
        }
        self.player = next;
        self.moves += 1;
        if pushed {
            self.pushes += 1;
            Step::Pushed
        } else {
            Step::Walked
        }
    }

    /// Puts the last pushed box back and the player where they stood before that push,
    /// dropping any walking done since. Only the last push can be undone.
    pub fn undo(&mut self) -> bool {
        let Some(snap) = self.last_push.take() else {
            return false;
        };
        self.box_at[snap.box_to] = false;
        self.box_at[snap.box_from] = true;
        self.player = snap.player;
        self.moves = snap.moves;
        self.pushes = snap.pushes;
        self.facing = snap.facing;
        true
    }

    pub fn restart(&mut self) {
        *self = Game::new(self.level.clone());
    }

    pub fn is_solved(&self) -> bool {
        (0..self.level.cells()).all(|i| !self.level.is_goal(i) || self.box_at[i])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TWO: &str = "Practice\n#######\n#.$@$.#\n#######\n\n#####\n#@$.#\n#####\n";

    #[test]
    fn parses_collection_with_names() {
        let levels = parse_collection(TWO).unwrap();
        assert_eq!(levels.len(), 2);
        assert_eq!(levels[0].name, "Practice");
        assert_eq!(levels[1].name, "Level 2");
        assert_eq!(levels[0].start_boxes.len(), 2);
    }

    #[test]
    fn rejects_bad_levels() {
        let open = parse_collection("#####\n#@$. \n#####\n").unwrap_err();
        assert_eq!(open.message, "map is not enclosed by walls");
        let counts = parse_collection("#####\n#@$$.#\n######\n").unwrap_err();
        assert_eq!(counts.message, "2 boxes but 1 goals");
        assert!(parse_collection("#####\n#$..#\n#####\n").is_err());
    }

    #[test]
    fn push_undo_and_win() {
        let level = parse_collection("######\n#@$ .#\n######\n").unwrap().remove(0);
        let mut g = Game::new(level);
        assert_eq!(g.step(Dir::Up), Step::Blocked);
        assert_eq!(g.step(Dir::Right), Step::Pushed);
        assert!(!g.is_solved());
        assert_eq!(g.step(Dir::Right), Step::Pushed);
        assert!(g.is_solved());
        assert_eq!(g.step(Dir::Right), Step::Blocked, "box against wall");
        assert_eq!((g.moves, g.pushes), (2, 2));
        assert!(g.undo());
        assert!(!g.undo(), "only the last push can be undone");
        assert_eq!((g.moves, g.pushes), (1, 1));
        g.restart();
        assert_eq!(g.player(), g.level().start_player);
        assert!(g.has_box(g.level().start_boxes[0]));
        assert_eq!((g.moves, g.pushes), (0, 0));
    }

    #[test]
    fn undo_reverts_the_last_push_and_later_walking() {
        let level = parse_collection("#######\n#@$  .#\n#     #\n#######\n").unwrap().remove(0);
        let mut g = Game::new(level);
        let start = g.player();
        let box_start = g.level().start_boxes[0];
        assert_eq!(g.step(Dir::Down), Step::Walked);
        assert_eq!(g.step(Dir::Up), Step::Walked);
        assert_eq!(g.step(Dir::Right), Step::Pushed);
        assert_eq!(g.step(Dir::Down), Step::Walked);
        assert_eq!(g.step(Dir::Left), Step::Walked);
        assert!(g.undo());
        assert_eq!(g.player(), start, "player back where the push started");
        assert!(g.has_box(box_start) && !g.has_box(box_start + 1));
        assert_eq!((g.moves, g.pushes), (2, 0));
        assert!(!g.undo());
        // Walking alone gives nothing to undo.
        assert_eq!(g.step(Dir::Down), Step::Walked);
        assert!(!g.undo());
    }

    #[test]
    fn cannot_push_two_boxes() {
        let level = parse_collection("#######\n#@$$..#\n#######\n").unwrap().remove(0);
        let mut g = Game::new(level);
        assert_eq!(g.step(Dir::Right), Step::Blocked);
    }

    #[test]
    fn player_and_box_on_goal() {
        let level = parse_collection("#####\n#+*$#\n#   #\n#####\n").unwrap();
        assert_eq!(level[0].start_boxes.len(), 2);
    }
}
