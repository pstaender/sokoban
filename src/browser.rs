//! The folder listing behind the in-game "load levels" screen.

use std::path::{Path, PathBuf};

/// File extensions shown as level collections.
const LEVEL_EXTENSIONS: [&str; 3] = ["sok", "txt", "xsb"];

pub struct Entry {
    pub name: String,
    pub path: PathBuf,
    pub is_dir: bool,
}

pub struct Browser {
    pub dir: PathBuf,
    pub entries: Vec<Entry>,
    pub cursor: usize,
    /// First entry shown in the list.
    pub scroll: usize,
    /// Why the last load or listing failed.
    pub error: Option<String>,
}

impl Browser {
    /// Lists `dir`, the cursor on `select` when it is listed there.
    pub fn open(dir: &Path, select: Option<&Path>) -> Browser {
        let dir = std::fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
        let mut b = Browser { dir, entries: Vec::new(), cursor: 0, scroll: 0, error: None };
        b.refresh();
        if let Some(select) = select {
            let select = std::fs::canonicalize(select).unwrap_or_else(|_| select.to_path_buf());
            if let Some(i) = b.entries.iter().position(|e| e.path == select) {
                b.cursor = i;
            }
        }
        b
    }

    fn refresh(&mut self) {
        self.entries.clear();
        self.cursor = 0;
        self.scroll = 0;
        if let Some(parent) = self.dir.parent() {
            self.entries.push(Entry { name: "..".into(), path: parent.to_path_buf(), is_dir: true });
        }
        let read = match std::fs::read_dir(&self.dir) {
            Ok(r) => r,
            Err(e) => {
                self.error = Some(format!("CANNOT OPEN FOLDER: {e}"));
                return;
            }
        };
        let (mut dirs, mut files) = (Vec::new(), Vec::new());
        for entry in read.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') {
                continue;
            }
            let path = entry.path();
            // Follows links, so linked folders open too.
            if path.is_dir() {
                dirs.push(Entry { name, path, is_dir: true });
            } else if is_level_file(&path) {
                files.push(Entry { name, path, is_dir: false });
            }
        }
        let key = |e: &Entry| e.name.to_lowercase();
        dirs.sort_by_key(key);
        files.sort_by_key(key);
        self.entries.extend(dirs);
        self.entries.extend(files);
    }

    /// Opens another folder, the cursor on the one just left when going up.
    pub fn enter(&mut self, dir: PathBuf) {
        let from = std::mem::replace(&mut self.dir, dir);
        self.error = None;
        self.refresh();
        if let Some(i) = self.entries.iter().position(|e| e.path == from) {
            self.cursor = i;
        }
    }

    pub fn up(&mut self) {
        if let Some(parent) = self.dir.parent() {
            self.enter(parent.to_path_buf());
        }
    }

    /// Moves the cursor by `by` entries, keeping it within `rows` visible lines.
    pub fn move_by(&mut self, by: isize, rows: usize) {
        let n = self.entries.len();
        if n == 0 {
            return;
        }
        self.cursor = (self.cursor as isize + by).clamp(0, n as isize - 1) as usize;
        self.follow(rows);
    }

    /// Scrolls so the cursor is visible.
    pub fn follow(&mut self, rows: usize) {
        if self.cursor < self.scroll {
            self.scroll = self.cursor;
        } else if self.cursor >= self.scroll + rows {
            self.scroll = self.cursor + 1 - rows;
        }
    }
}

fn is_level_file(path: &Path) -> bool {
    path.extension().and_then(|e| e.to_str()).is_some_and(|e| LEVEL_EXTENSIONS.iter().any(|x| e.eq_ignore_ascii_case(x)))
}
