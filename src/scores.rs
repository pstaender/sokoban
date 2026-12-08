//! Best results per level, kept in a small text file.
//!
//! One record per line: `level id|name|moves|pushes|seconds`. The level id is
//! [`Level::fingerprint`](boxworks::level::Level::fingerprint), so records follow the layout.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Records kept per level.
pub const KEEP: usize = 10;
pub const NAME_LEN: usize = 10;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Score {
    pub name: String,
    pub moves: u32,
    pub pushes: u32,
    pub seconds: u32,
}

impl Score {
    /// Fewer moves is better, then fewer pushes, then less time.
    fn rank_key(&self) -> (u32, u32, u32) {
        (self.moves, self.pushes, self.seconds)
    }
}

/// Upper case letters, digits, spaces and a few marks; at most [`NAME_LEN`] characters.
pub fn clean_name(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| c.to_ascii_uppercase())
        .filter(|c| c.is_ascii_alphanumeric() || " .-!".contains(*c))
        .take(NAME_LEN)
        .collect();
    let trimmed = cleaned.trim();
    if trimmed.is_empty() { "PLAYER".to_string() } else { trimmed.to_string() }
}

#[derive(Default)]
pub struct Scores {
    by_level: HashMap<String, Vec<Score>>,
    path: Option<PathBuf>,
}

impl Scores {
    /// Reads `path`; a missing file is an empty table. New results are saved there only if `writable`.
    pub fn load(path: PathBuf, writable: bool) -> Scores {
        let mut scores = Scores::default();
        if let Ok(text) = std::fs::read_to_string(&path) {
            scores.parse(&text);
        }
        scores.path = writable.then_some(path);
        scores
    }

    fn parse(&mut self, text: &str) {
        for line in text.lines() {
            let fields: Vec<&str> = line.trim().split('|').collect();
            let [id, name, moves, pushes, seconds] = fields[..] else { continue };
            let (Ok(moves), Ok(pushes), Ok(seconds)) = (moves.parse(), pushes.parse(), seconds.parse()) else {
                continue;
            };
            self.insert(id, Score { name: clean_name(name), moves, pushes, seconds });
        }
    }

    fn to_text(&self) -> String {
        let mut ids: Vec<&String> = self.by_level.keys().collect();
        ids.sort();
        let mut out = String::from("# Boxworks best scores: level id|name|moves|pushes|seconds\n");
        for id in ids {
            for s in &self.by_level[id] {
                out += &format!("{id}|{}|{}|{}|{}\n", s.name, s.moves, s.pushes, s.seconds);
            }
        }
        out
    }

    /// Adds a result; returns its place (0 = best) if it made the table.
    fn insert(&mut self, id: &str, score: Score) -> Option<usize> {
        let list = self.by_level.entry(id.to_string()).or_default();
        // Equal results keep the older one first.
        let place = list.iter().position(|s| score.rank_key() < s.rank_key()).unwrap_or(list.len());
        if place >= KEEP {
            return None;
        }
        list.insert(place, score);
        list.truncate(KEEP);
        Some(place)
    }

    /// Records a result and saves the file.
    pub fn add(&mut self, id: &str, score: Score) -> Option<usize> {
        let place = self.insert(id, score);
        if place.is_some() {
            if let Some(path) = &self.path {
                save(path, &self.to_text());
            }
        }
        place
    }

    pub fn top(&self, id: &str) -> &[Score] {
        self.by_level.get(id).map_or(&[], |v| v.as_slice())
    }
}

fn save(path: &Path, text: &str) {
    if let Err(e) = std::fs::write(path, text) {
        eprintln!("boxworks: cannot save {}: {e}", path.display());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn score(name: &str, moves: u32, pushes: u32, seconds: u32) -> Score {
        Score { name: name.into(), moves, pushes, seconds }
    }

    #[test]
    fn ranks_by_moves_then_pushes_then_time() {
        let mut t = Scores::default();
        assert_eq!(t.add("a", score("ANN", 50, 10, 60)), Some(0));
        assert_eq!(t.add("a", score("BOB", 40, 12, 90)), Some(0));
        assert_eq!(t.add("a", score("CY", 50, 9, 99)), Some(1));
        assert_eq!(t.add("a", score("DEE", 50, 10, 60)), Some(3)); // ties go after
        let names: Vec<&str> = t.top("a").iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names, ["BOB", "CY", "ANN", "DEE"]);
        assert!(t.top("b").is_empty());
    }

    #[test]
    fn keeps_only_the_best() {
        let mut t = Scores::default();
        for m in 0..KEEP as u32 {
            t.add("a", score("X", 10 + m, 0, 0));
        }
        assert_eq!(t.add("a", score("LATE", 99, 0, 0)), None);
        assert_eq!(t.add("a", score("FAST", 1, 0, 0)), Some(0));
        assert_eq!(t.top("a").len(), KEEP);
    }

    #[test]
    fn round_trip_and_clean_names() {
        let mut t = Scores::default();
        t.add("abc", score(&clean_name("Philipp the great|x"), 12, 3, 45));
        t.add("def", score(&clean_name("   "), 1, 1, 1));
        let mut back = Scores::default();
        back.parse(&t.to_text());
        assert_eq!(back.top("abc")[0].name, "PHILIPP TH");
        assert_eq!(back.top("def")[0].name, "PLAYER");
        assert_eq!(back.top("abc"), t.top("abc"));
    }
}
