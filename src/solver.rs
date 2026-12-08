//! Breadth-first solver that finds the fewest pushes for a level.
//! Used by `boxworks --check` to validate level files.

use std::collections::{HashSet, VecDeque};

use crate::level::{Dir, Level};

#[derive(Debug, PartialEq, Eq)]
pub enum Verdict {
    Solvable { pushes: usize },
    Unsolvable,
    /// The search hit its state limit before deciding.
    TooHard,
}

/// Cells from which a lone box could still be pushed onto some goal.
fn live_cells(level: &Level) -> Vec<bool> {
    let mut live = vec![false; level.cells()];
    let mut queue: VecDeque<usize> = (0..level.cells()).filter(|&i| level.is_goal(i)).collect();
    for &g in &queue {
        live[g] = true;
    }
    while let Some(t) = queue.pop_front() {
        for dir in Dir::ALL {
            // A box reaches `t` by a push in `dir` from `c`, with the player at `p`.
            let back = opposite(dir);
            let Some(c) = level.neighbor(t, back) else { continue };
            let Some(p) = level.neighbor(c, back) else { continue };
            if level.is_floor(c) && level.is_floor(p) && !live[c] {
                live[c] = true;
                queue.push_back(c);
            }
        }
    }
    live
}

fn opposite(dir: Dir) -> Dir {
    match dir {
        Dir::Up => Dir::Down,
        Dir::Down => Dir::Up,
        Dir::Left => Dir::Right,
        Dir::Right => Dir::Left,
    }
}

/// Marks the cells the player can walk to without pushing.
fn reachable(level: &Level, from: usize, boxes: &[bool]) -> Vec<bool> {
    let mut seen = vec![false; level.cells()];
    let mut stack = vec![from];
    seen[from] = true;
    while let Some(i) = stack.pop() {
        for dir in Dir::ALL {
            if let Some(j) = level.neighbor(i, dir) {
                if !seen[j] && level.is_floor(j) && !boxes[j] {
                    seen[j] = true;
                    stack.push(j);
                }
            }
        }
    }
    seen
}

pub fn solve(level: &Level, max_states: usize) -> Verdict {
    let live = live_cells(level);
    let n = level.cells();

    let mut start: Vec<u32> = level.start_boxes.iter().map(|&b| b as u32).collect();
    start.sort_unstable();

    let key = |boxes: &[u32], player: usize, box_grid: &[bool]| -> Vec<u32> {
        let reach = reachable(level, player, box_grid);
        let canonical = reach.iter().position(|&r| r).unwrap_or(player) as u32;
        let mut k = boxes.to_vec();
        k.push(canonical);
        k
    };

    let grid_of = |boxes: &[u32]| {
        let mut g = vec![false; n];
        for &b in boxes {
            g[b as usize] = true;
        }
        g
    };

    let mut seen = HashSet::new();
    seen.insert(key(&start, level.start_player, &grid_of(&start)));
    let mut queue = VecDeque::from([(start, level.start_player, 0usize)]);

    while let Some((boxes, player, pushes)) = queue.pop_front() {
        if boxes.iter().all(|&b| level.is_goal(b as usize)) {
            return Verdict::Solvable { pushes };
        }
        let grid = grid_of(&boxes);
        let reach = reachable(level, player, &grid);
        for (bi, &b) in boxes.iter().enumerate() {
            let b = b as usize;
            for dir in Dir::ALL {
                let (Some(p), Some(t)) = (level.neighbor(b, opposite(dir)), level.neighbor(b, dir))
                else {
                    continue;
                };
                if !reach[p] || !level.is_floor(t) || grid[t] || !live[t] {
                    continue;
                }
                let mut next = boxes.clone();
                next[bi] = t as u32;
                next.sort_unstable();
                let next_grid = grid_of(&next);
                if seen.insert(key(&next, b, &next_grid)) {
                    if seen.len() > max_states {
                        return Verdict::TooHard;
                    }
                    queue.push_back((next, b, pushes + 1));
                }
            }
        }
    }
    Verdict::Unsolvable
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::parse_collection;

    fn verdict(map: &str) -> Verdict {
        solve(&parse_collection(map).unwrap()[0], 100_000)
    }

    #[test]
    fn counts_minimum_pushes() {
        assert_eq!(verdict("######\n#@$ .#\n######\n"), Verdict::Solvable { pushes: 2 });
        assert_eq!(
            verdict("#######\n#.    #\n# $$  #\n#  @ .#\n#######\n"),
            Verdict::Solvable { pushes: 5 }
        );
    }

    #[test]
    fn detects_dead_positions() {
        // The box sits in a corner away from the goal.
        assert_eq!(verdict("######\n#$  .#\n#   @#\n######\n"), Verdict::Unsolvable);
    }

    #[test]
    fn already_solved() {
        assert_eq!(verdict("#####\n#@* #\n#####\n"), Verdict::Solvable { pushes: 0 });
    }
}
