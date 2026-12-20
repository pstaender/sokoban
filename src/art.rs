//! Pixel art for a 320x200 screen: 16x12 tiles and a 5x7 pixel font.
//! Purple brick walls standing up from a sky-blue floor, grey crates, white goal diamonds.
//! All sprites are original and defined here as pixel maps.

use boxworks::level::Dir;
use macroquad::prelude::*;

pub const SCREEN_W: f32 = 320.0;
pub const SCREEN_H: f32 = 200.0;

pub const CGA_BLACK: Color = Color::new(0.0, 0.0, 0.0, 1.0);
pub const CGA_CYAN: Color = Color::new(0.333, 1.0, 1.0, 1.0);
pub const CGA_MAGENTA: Color = Color::new(1.0, 0.333, 1.0, 1.0);
pub const CGA_WHITE: Color = Color::new(1.0, 1.0, 1.0, 1.0);

const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::new(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, 1.0)
}

/// The status bar along the bottom of the playfield.
pub const BAR_PAPER: Color = rgb(0xF4, 0xEE, 0xDC);
pub const BAR_INK: Color = rgb(0x1A, 0x10, 0x22);

const OUTLINE: Color = rgb(0x1A, 0x08, 0x30);
/// The walls' faces: light falls from the upper left, so the front is lit and the right side is dark.
/// Each face has a highlight, a body and a shade colour, like the bricks on top.
const BRICK_FRONT: [Color; 3] = [rgb(0xC0, 0x58, 0xE4), rgb(0x9A, 0x34, 0xC4), rgb(0x74, 0x20, 0x9A)];
const BRICK_RIGHT: [Color; 3] = [rgb(0x96, 0x3C, 0xBC), rgb(0x64, 0x18, 0x8C), rgb(0x4E, 0x10, 0x72)];
const BRICK_JOINT: Color = rgb(0x30, 0x08, 0x48);
/// See-through shadow cast on the floor.
const SHADOW: Color = Color::new(0.02, 0.04, 0.22, 0.55);

pub const TILE_W: f32 = 16.0;
pub const TILE_H: f32 = 12.0;
const TW: usize = 16;
const TH: usize = 12;

/// How far walls stand up from the floor: their faces show below and to the right,
/// slanting down-right like an oblique projection.
pub const WALL_DEPTH: f32 = 4.0;
const DEPTH: usize = WALL_DEPTH as usize;
/// How far a crate stands up from the floor.
const CRATE_DEPTH: usize = 2;

/// Pixel map of palette letters (see [`palette`]); `.` is transparent.
type Pixels = [[u8; TW]; TH];
const CLEAR: u8 = b'.';

/// Colour of a palette letter.
fn palette(b: u8) -> Color {
    match b {
        b'K' => OUTLINE,
        b'H' => rgb(0xF4, 0xA8, 0xFF), // brick highlight
        b'L' => rgb(0xD6, 0x66, 0xF0), // brick light
        b'M' => rgb(0xA8, 0x36, 0xCE), // brick / suit purple
        b'S' => rgb(0x7C, 0x1E, 0xA0), // brick shade
        b'D' => rgb(0x4C, 0x0E, 0x68), // mortar, boots
        b'W' => rgb(0xF8, 0xF8, 0xFF), // white
        b'G' => rgb(0xC6, 0xD0, 0xE8), // pale steel
        b'g' => rgb(0x8C, 0x98, 0xC6), // steel
        b'b' => rgb(0x34, 0x40, 0x7E), // sunken panel
        b'F' => rgb(0x7A, 0x86, 0xBC), // crate front
        b'r' => rgb(0x4C, 0x58, 0x90), // crate right side
        b'P' => rgb(0xF0, 0xA6, 0xD6), // pink
        _ => panic!("unknown palette letter {:?}", b as char),
    }
}

/// The top face of a wall: two courses of bricks with a light upper edge and dark mortar.
const WALL: [&str; TH] = [
    "HHHHHHHDHHHHHHHD",
    "LMMMMMMDLMMMMMMD",
    "MMMMMMMDMMMMMMMD",
    "MMMMMMMDMMMMMMMD",
    "SSSSSSSDSSSSSSSD",
    "DDDDDDDDDDDDDDDD",
    "HHHDHHHHHHHDHHHH",
    "MMMDLMMMMMMDLMMM",
    "MMMDMMMMMMMDMMMM",
    "MMMDMMMMMMMDMMMM",
    "SSSDSSSSSSSDSSSS",
    "DDDDDDDDDDDDDDDD",
];

/// A goal: a small white diamond, set low and right in its tile, where the faces of walls
/// above and to the left leave the floor in view.
const GOAL: [&str; TH] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    ".........WW.....",
    "........WWWW....",
    ".......WW..WW...",
    ".......WW..WW...",
    "........WWWW....",
    ".........WW.....",
];

/// Top of a crate: a thin steel rim, lit along the top, around a dark panel crossed by a white X.
/// With square pixels it is nearly square, so a crate stands taller than its tile is high.
const CRATE_TOP: [&str; 11] = [
    "WWWWWWWWWWWG",
    "GWWbbbbbbWWg",
    "GbWWbbbbWWbg",
    "GbbWWbbWWbbg",
    "GbbbWWWWbbbg",
    "GbbbbWWbbbbg",
    "GbbbWWWWbbbg",
    "GbbWWbbWWbbg",
    "GbWWbbbbWWbg",
    "GWWbbbbbbWWg",
    "Gggggggggggg",
];
/// Top of a crate on a goal: the goal's diamond in the panel.
const CRATE_TOP_ON_GOAL: [&str; 11] = [
    "WWWWWWWWWWWG",
    "GbbbbWWbbbbg",
    "GbbbWbbWbbbg",
    "GbbWbbbbWbbg",
    "GbWbbbbbbWbg",
    "GWbbbbbbbbWg",
    "GbWbbbbbbWbg",
    "GbbWbbbbWbbg",
    "GbbbWbbWbbbg",
    "GbbbbWWbbbbg",
    "Gggggggggggg",
];

const CRATE_TW: usize = 12;
const CRATE_TH: usize = 11;
/// The whole crate picture: its top in an outline, plus the faces below and to the right.
const CRATE_W: usize = CRATE_TW + 2 + CRATE_DEPTH;
const CRATE_H: usize = CRATE_TH + 2 + CRATE_DEPTH;
/// How far a crate reaches up into the tile above: its top starts at the top of its tile, and
/// its faces reach past the bottom of the tile like a wall's.
const CRATE_RISE: f32 = (CRATE_H - TH) as f32 - 3.0;
/// How far the worker leans sideways when pushing left or right, so the hand meets what is ahead:
/// a crate sits [`CRATE_SHIFT`] right of its tile, and a wall's outline reaches one pixel left of
/// its tile while its right face reaches into the next tile.
pub fn push_lean(dir: Dir, crate_ahead: bool) -> f32 {
    match (dir, crate_ahead) {
        (Dir::Right, true) => 3.0,
        (Dir::Left, _) => 1.0,
        _ => 0.0,
    }
}

/// How far a crate sits right of its tile's left edge, matching the walls' lean to the lower right.
/// Walls are drawn over crates, so where they meet, the crate is behind the wall.
const CRATE_SHIFT: f32 = 2.0;

/// The worker's poses: standing, and a stride of [`STRIDE`] frames each for walking and for
/// leaning into a crate. The frame number counts on through the stride and wraps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pose {
    Stand,
    Walk(usize),
    Push(usize),
    /// Standing with the eyes shut, while waiting.
    Blink,
    /// Standing with a foot lifted, while waiting.
    Tap,
}

impl Pose {
    pub fn is_push(self) -> bool {
        matches!(self, Pose::Push(_))
    }

    fn index(self) -> usize {
        match self {
            Pose::Stand => 0,
            Pose::Walk(f) => 1 + f % STRIDE,
            Pose::Push(f) => 1 + STRIDE + f % STRIDE,
            Pose::Blink => 1 + 2 * STRIDE,
            Pose::Tap => 2 + 2 * STRIDE,
        }
    }
}

/// Frames in one stride.
pub const STRIDE: usize = 7;
const POSES: usize = 3 + 2 * STRIDE;

/// The worker stands on the bottom of the tile and reaches this far into the tile above.
const PLAYER_RISE: usize = 2;
const BODY_ROWS: usize = 10;
const LEG_ROWS: usize = TH + PLAYER_RISE - BODY_ROWS;

type Body = [&'static str; BODY_ROWS];
type Legs = [&'static str; LEG_ROWS];

/// The worker facing the viewer: white helmet, purple visor and suit.
const BODY_DOWN: Body = [
    "......KKKK......",
    "....KKWWWWKK....",
    "...KWWWWWWWPK...",
    "...KWWWWWWPPK...",
    "...KMMMMMMMMK...",
    "...KMWMMMMWMK...",
    "....KMPPPPMK....",
    "...KKMMMMMMKK...",
    "..KPKMMMMMMKPK..",
    "...KKMMSSMMKK...",
];
/// Row 5 of [`BODY_DOWN`] with the eyes shut.
const EYES_SHUT: &str = "...KMDMMMMDMK...";
/// Facing the viewer with both hands forward, against a crate.
const BODY_DOWN_PUSH: Body = [
    "......KKKK......",
    "....KKWWWWKK....",
    "...KWWWWWWWPK...",
    "...KWWWWWWPPK...",
    "...KMMMMMMMMK...",
    "...KMWMMMMWMK...",
    "....KMPPPPMK....",
    "...KKMMMMMMKK...",
    "...KMMMMMMMMK...",
    "...KPPMMMMPPK...",
];
/// The worker seen from behind.
const BODY_UP: Body = [
    "......KKKK......",
    "....KKWWWWKK....",
    "...KWWWWWWWPK...",
    "...KWWWWWWWPK...",
    "...KWWWWWWPPK...",
    "...KPWWWWWPPK...",
    "....KPPPPPPK....",
    "...KKMMMMMMKK...",
    "..KPKMMMMMMKPK..",
    "...KKMMSSMMKK...",
];
const BODY_UP_PUSH: Body = [
    "......KKKK......",
    "....KKWWWWKK....",
    "...KWWWWWWWPK...",
    "...KWWWWWWWPK...",
    "..KKWWWWWWPPKK..",
    "..KPKWWWWWPKPK..",
    "...KKPPPPPPKK...",
    "...KMMMMMMMMK...",
    "...KKMMMMMMKK...",
    "....KMMSSMMK....",
];
/// The worker facing right; facing left is drawn mirrored.
const BODY_RIGHT: Body = [
    ".....KKKK.......",
    "...KKWWWWKK.....",
    "..KWWWWWWWWK....",
    "..KWWWWWWMMMK...",
    "..KWWWWWMMWMK...",
    "..KPWWWWMMMMK...",
    "...KPPPPPPPK....",
    "....KKMMMMK.....",
    "....KMMPPK......",
    "....KMMMMK......",
];
/// Facing right with the arm straight out, against a crate.
const BODY_RIGHT_PUSH: Body = [
    ".....KKKK.......",
    "...KKWWWWKK.....",
    "..KWWWWWWWWK....",
    "..KWWWWWWMMMK...",
    "..KWWWWWMMWMK...",
    "..KPWWWWMMMMK...",
    "...KPPPPPPPK....",
    "....KKMMMMKKKKK.",
    "....KMMMMPPPPPK.",
    "....KMMMMKKKKKK.",
];

/// Legs seen from the front or back: standing, and the left or right foot lifted.
const LEGS_STAND: Legs = [".....DMMMMD.....", ".....DD..DD.....", ".....DD..DD.....", "....KKK..KKK...."];
const LEGS_LIFT_LEFT: Legs = [".....DMMMMD.....", ".....DD..DD.....", "....KKK..DD.....", ".........KKK...."];
const LEGS_LIFT_RIGHT: Legs = [".....DMMMMD.....", ".....DD..DD.....", ".....DD..KKK....", "....KKK........."];
/// One stride seen from the front or back, a foot at a time.
const LEGS_FRONT: [&Legs; STRIDE] =
    [&LEGS_LIFT_LEFT, &LEGS_LIFT_LEFT, &LEGS_STAND, &LEGS_LIFT_RIGHT, &LEGS_LIFT_RIGHT, &LEGS_STAND, &LEGS_STAND];
/// One stride from the side, walking right: the front foot planted and the back one kicked up,
/// the back leg swinging through under the body, and over again.
const LEGS_SIDE: [Legs; STRIDE] = [
    [".....DMMMMDD....", "...KKDDDD.DD....", "...KK.....DD....", "..........KKKK.."],
    ["......MMMMDD....", "....DDDDD.DD....", "...KKDD...DD....", "...KK.....KKKK.."],
    ["......MMMM......", "......DDDD......", "....KKDDDD......", "....KK..KKKK...."],
    ["......MMMM......", "......DDDDDD....", "......DDDDDD....", "......KKKK......"],
    ["......MMMM......", "......DDDDDD....", "......DDDDDD....", ".....KKKKKKK...."],
    ["......MMMMDD....", "....DDDDD.DD....", "...KKDD...DD....", "...KK.....KKKK.."],
    ["....DDMMMMDD....", "...KK......DD...", "...KK......DD...", "...........KKKK."],
];
/// Legs from the side, standing.
const LEGS_SIDE_STAND: Legs = ["......MMMM......", "......DDDD......", "......DDDD......", "......KKKKKK...."];

/// One frame of the worker: `body` standing on `legs`.
fn worker(body: &Body, legs: &Legs) -> Vec<Vec<u8>> {
    body.iter()
        .chain(legs)
        .enumerate()
        .map(|(y, row)| {
            assert_eq!(row.len(), TW, "worker row {y} must be {TW} pixels wide");
            row.bytes().collect()
        })
        .collect()
}

/// Every pose of the worker in [`Pose::index`] order: `body` standing and walking, `push` pushing,
/// `blink` with its eyes shut and `tap` with a foot lifted while waiting.
fn worker_poses(
    body: &Body,
    push: &Body,
    blink: &Body,
    stand: &Legs,
    tap: &Legs,
    stride: [&Legs; STRIDE],
) -> Vec<Vec<Vec<u8>>> {
    let mut frames = Vec::with_capacity(POSES);
    frames.push(worker(body, stand));
    frames.extend(stride.iter().map(|legs| worker(body, legs)));
    frames.extend(stride.iter().map(|legs| worker(push, legs)));
    frames.push(worker(blink, stand));
    frames.push(worker(body, tap));
    frames
}

/// The worker facing the viewer, who blinks and taps a foot while waiting.
fn worker_down() -> Vec<Vec<Vec<u8>>> {
    let mut blink = BODY_DOWN;
    blink[5] = EYES_SHUT;
    worker_poses(&BODY_DOWN, &BODY_DOWN_PUSH, &blink, &LEGS_STAND, &LEGS_LIFT_LEFT, LEGS_FRONT)
}

fn worker_up() -> Vec<Vec<Vec<u8>>> {
    worker_poses(&BODY_UP, &BODY_UP_PUSH, &BODY_UP, &LEGS_STAND, &LEGS_STAND, LEGS_FRONT)
}

fn worker_right() -> Vec<Vec<Vec<u8>>> {
    let (body, stand) = (&BODY_RIGHT, &LEGS_SIDE_STAND);
    worker_poses(body, &BODY_RIGHT_PUSH, body, stand, stand, LEGS_SIDE.each_ref())
}

fn from_rows(rows: &[&str; TH]) -> Pixels {
    let mut px = [[CLEAR; TW]; TH];
    for (y, row) in rows.iter().enumerate() {
        assert_eq!(row.len(), TW, "sprite row {y} must be {TW} pixels wide");
        for (x, b) in row.bytes().enumerate() {
            px[y][x] = b;
        }
    }
    px
}

/// A crate standing up from the floor: `top` raised by [`CRATE_DEPTH`], with its front and right
/// faces slanting down-right like the walls, all in a dark outline. On a goal it turns purple.
fn crate_pixels(top: &[&str; CRATE_TH], on_goal: bool) -> Vec<Vec<u8>> {
    let (tw, th) = (CRATE_TW, CRATE_TH);
    let mut px = vec![vec![CLEAR; CRATE_W]; CRATE_H];
    let mut fill = |x0: usize, y0: usize, w: usize, h: usize, b: u8| {
        for row in px.iter_mut().skip(y0).take(h) {
            row[x0..x0 + w].fill(b);
        }
    };
    for k in 0..=CRATE_DEPTH {
        fill(k, k, tw + 2, th + 2, b'K');
    }
    for k in 1..=CRATE_DEPTH {
        fill(tw + k, 1 + k, 1, th, b'r');
    }
    for k in 1..=CRATE_DEPTH {
        fill(1 + k, th + k, tw, 1, if k == 1 { b'F' } else { b'r' });
    }
    for (y, row) in top.iter().enumerate() {
        for (x, b) in row.bytes().enumerate() {
            px[1 + y][1 + x] = b;
        }
    }
    if on_goal {
        for b in px.iter_mut().flatten() {
            *b = match *b {
                b'W' => b'H',
                b'G' => b'L',
                b'g' => b'M',
                b'b' | b'r' => b'D',
                b'F' => b'S',
                other => other,
            };
        }
    }
    px
}

/// Collects shadows as a pixel mask, so overlapping shadows darken the floor only once.
pub struct Shadows {
    /// The area covered, in drawing coordinates.
    x0: i32,
    y0: i32,
    w: usize,
    h: usize,
    mask: Vec<bool>,
}

impl Shadows {
    /// Shadows for the `w` by `h` pixels from (`x0`, `y0`).
    pub fn new(x0: f32, y0: f32, w: usize, h: usize) -> Shadows {
        Shadows { x0: x0.floor() as i32, y0: y0.floor() as i32, w, h, mask: vec![false; w * h] }
    }

    fn rect(&mut self, x: f32, y: f32, w: usize, h: usize) {
        let (x, y) = (x as i32 - self.x0, y as i32 - self.y0);
        for py in y.max(0)..(y + h as i32).min(self.h as i32) {
            for px in x.max(0)..(x + w as i32).min(self.w as i32) {
                self.mask[py as usize * self.w + px as usize] = true;
            }
        }
    }

    /// The shadow a wall at `p` casts down and to the right, beyond its own slanted faces.
    pub fn wall(&mut self, p: Vec2) {
        for k in 0..=DEPTH + 1 {
            self.rect(p.x + k as f32, p.y + k as f32, TW + 1, TH + 1);
        }
    }

    /// The shadow of a crate whose tile is at `p`.
    pub fn crate_(&mut self, p: Vec2) {
        for k in 0..=CRATE_DEPTH + 2 {
            let k = k as f32;
            self.rect(p.x + CRATE_SHIFT + k, p.y - CRATE_RISE + k, CRATE_TW + 2, CRATE_TH + 2);
        }
    }

    pub fn draw(&self) {
        for y in 0..self.h {
            let row = &self.mask[y * self.w..(y + 1) * self.w];
            let mut x = 0;
            while x < self.w {
                if !row[x] {
                    x += 1;
                    continue;
                }
                let start = x;
                while x < self.w && row[x] {
                    x += 1;
                }
                let (px, py) = ((self.x0 + start as i32) as f32, (self.y0 + y as i32) as f32);
                draw_rectangle(px, py, (x - start) as f32, 1.0, SHADOW);
            }
        }
    }
}

/// The eight neighbours of a wall, as offsets in tiles; bit `i` of a neighbour mask is set when
/// there is a wall at `NEIGHBORS[i]`.
pub const NEIGHBORS: [(i32, i32); 8] = [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)];

/// Whether pixel (`x`, `y`), relative to a wall's top-left corner, lies in the wall: its top pushed
/// down-right by up to [`DEPTH`] pixels.
fn in_wall_block(x: i32, y: i32) -> bool {
    (0..=DEPTH as i32).any(|k| (k..k + TW as i32).contains(&x) && (k..k + TH as i32).contains(&y))
}

/// A whole wall as one picture, one pixel larger than its block on every side for the outline:
/// the brick top, its front and right faces carrying the brick courses of the top round the
/// edges, and the outline. The block only reaches into tiles further down or right, which are drawn
/// later: a wall there covers the faces it hides, and where two walls meet in an inside corner
/// this wall's faces fill the fold between theirs. The outline stops where the blocks of
/// neighbouring walls (`neighbors`, see [`NEIGHBORS`]) begin, so it never cuts into a wall drawn
/// earlier; walls can be drawn one by one, in order with the crates and the worker.
fn wall_picture(neighbors: u8) -> Texture2D {
    let (w, h) = (TW + DEPTH + 2, TH + DEPTH + 2);
    // Inside a neighbouring wall's block.
    let in_neighbor = |x: i32, y: i32| {
        NEIGHBORS.iter().enumerate().any(|(i, &(dx, dy))| {
            neighbors & (1 << i) != 0 && in_wall_block(x - dx * TW as i32, y - dy * TH as i32)
        })
    };
    let mut img = Image::gen_image_color(w as u16, h as u16, Color::new(0.0, 0.0, 0.0, 0.0));
    let top = from_rows(&WALL);
    for py in 0..h {
        for px in 0..w {
            let (x, y) = (px as i32 - 1, py as i32 - 1);
            let color = if (0..TW as i32).contains(&x) && (0..TH as i32).contains(&y) {
                Some(palette(top[y as usize][x as usize]))
            } else if in_wall_block(x, y) {
                // Front face: row TH - 1 + k, shifted k right. Right face: column TW - 1 + k.
                let k_front = y - (TH as i32 - 1);
                let k_right = x - (TW as i32 - 1);
                if (1..=DEPTH as i32).contains(&k_front) && (k_front..k_front + TW as i32).contains(&x) {
                    let i = x - k_front;
                    // Two thin courses split by a mortar line: the upper one carries on the
                    // joints of the lower course on top, the lower one is laid half a brick over.
                    let joints = if k_front <= 2 { [3, 11] } else { [7, 15] };
                    Some(if k_front == 3 || joints.contains(&i) {
                        BRICK_JOINT
                    } else if k_front == 1 {
                        BRICK_FRONT[0]
                    } else if k_front == 2 {
                        BRICK_FRONT[1]
                    } else {
                        BRICK_FRONT[2]
                    })
                } else if (1..=DEPTH as i32).contains(&k_right) {
                    let j = y - k_right;
                    Some(match j % 6 {
                        0 => BRICK_RIGHT[0],
                        4 => BRICK_RIGHT[2],
                        5 => BRICK_JOINT,
                        // An upright joint down the middle, splitting each course in two.
                        _ if k_right == 2 => BRICK_JOINT,
                        _ => BRICK_RIGHT[1],
                    })
                } else {
                    None
                }
            } else {
                let touches = (-1..=1).any(|dy| (-1..=1).any(|dx| in_wall_block(x + dx, y + dy)));
                (touches && !in_neighbor(x, y)).then_some(OUTLINE)
            };
            if let Some(c) = color {
                img.set_pixel(px as u32, py as u32, c);
            }
        }
    }
    let tex = Texture2D::from_image(&img);
    tex.set_filter(FilterMode::Nearest);
    tex
}

fn texture(px: &Pixels) -> Texture2D {
    texture_of(px.iter().map(|row| row.as_slice()))
}

fn rows_texture(rows: &[Vec<u8>]) -> Texture2D {
    texture_of(rows.iter().map(|row| row.as_slice()))
}

fn texture_of<'a>(rows: impl Iterator<Item = &'a [u8]>) -> Texture2D {
    let px: Vec<&[u8]> = rows.collect();
    let mut img = Image::gen_image_color(px[0].len() as u16, px.len() as u16, Color::new(0.0, 0.0, 0.0, 0.0));
    for (y, row) in px.iter().enumerate() {
        for (x, &b) in row.iter().enumerate() {
            if b != CLEAR {
                img.set_pixel(x as u32, y as u32, palette(b));
            }
        }
    }
    let tex = Texture2D::from_image(&img);
    tex.set_filter(FilterMode::Nearest);
    tex
}

pub struct Sprites {
    /// A wall for each neighbour mask (see [`NEIGHBORS`]).
    walls: Vec<Texture2D>,
    pub goal: Texture2D,
    crate_: Texture2D,
    crate_on_goal: Texture2D,
    /// Indexed by `Pose`; left is the right frames mirrored.
    player_down: Vec<Texture2D>,
    player_up: Vec<Texture2D>,
    player_right: Vec<Texture2D>,
}

impl Sprites {
    pub fn new() -> Sprites {
        let t = texture;
        Sprites {
            walls: (0..=255).map(wall_picture).collect(),
            goal: t(&from_rows(&GOAL)),
            crate_: texture_of(crate_pixels(&CRATE_TOP, false).iter().map(|r| r.as_slice())),
            crate_on_goal: texture_of(crate_pixels(&CRATE_TOP_ON_GOAL, true).iter().map(|r| r.as_slice())),
            player_down: worker_down().iter().map(|f| rows_texture(f)).collect(),
            player_up: worker_up().iter().map(|f| rows_texture(f)).collect(),
            player_right: worker_right().iter().map(|f| rows_texture(f)).collect(),
        }
    }

    /// The wall whose tile is at `x`, `y`, with walls around it as in `neighbors`.
    /// Draw walls, crates and the worker row by row, left to right: what lies further down or
    /// to the right stands in front.
    pub fn draw_wall(&self, neighbors: u8, x: f32, y: f32) {
        draw_sprite(&self.walls[neighbors as usize], x - 1.0, y - 1.0);
    }

    /// A crate in the tile at `x`, `y`, reaching a little into the tiles above and below.
    pub fn draw_crate(&self, on_goal: bool, x: f32, y: f32) {
        draw_sprite(if on_goal { &self.crate_on_goal } else { &self.crate_ }, x + CRATE_SHIFT, y - CRATE_RISE);
    }

    /// The player facing `dir` in `pose`, `lean` pixels right of the tile at `x`, `y`.
    pub fn draw_player(&self, dir: Dir, pose: Pose, lean: f32, x: f32, y: f32) {
        let (x, y) = (x + lean, y - PLAYER_RISE as f32);
        let i = pose.index();
        match dir {
            Dir::Up => draw_sprite(&self.player_up[i], x, y),
            Dir::Down => draw_sprite(&self.player_down[i], x, y),
            Dir::Right => draw_sprite_flipped(&self.player_right[i], x, y, false),
            Dir::Left => draw_sprite_flipped(&self.player_right[i], x, y, true),
        }
    }
}

pub fn draw_sprite(tex: &Texture2D, x: f32, y: f32) {
    draw_sprite_flipped(tex, x, y, false);
}

fn draw_sprite_flipped(tex: &Texture2D, x: f32, y: f32, flip_x: bool) {
    draw_texture_ex(tex, x, y, WHITE, DrawTextureParams { flip_x, ..Default::default() });
}

// ---- 5x7 pixel font -------------------------------------------------------

/// Lower-case letters with a five-pixel x-height; g, j, p, q and y hang their tails in it.
fn lower_glyph(c: char) -> Option<[u8; 7]> {
    Some(match c {
        'a' => [0x00, 0x00, 0x0E, 0x01, 0x0F, 0x11, 0x0F],
        'b' => [0x10, 0x10, 0x16, 0x19, 0x11, 0x11, 0x1E],
        'c' => [0x00, 0x00, 0x0E, 0x10, 0x10, 0x11, 0x0E],
        'd' => [0x01, 0x01, 0x0D, 0x13, 0x11, 0x11, 0x0F],
        'e' => [0x00, 0x00, 0x0E, 0x11, 0x1F, 0x10, 0x0E],
        'f' => [0x06, 0x09, 0x08, 0x1C, 0x08, 0x08, 0x08],
        'g' => [0x00, 0x00, 0x0F, 0x11, 0x0F, 0x01, 0x0E],
        'h' => [0x10, 0x10, 0x16, 0x19, 0x11, 0x11, 0x11],
        'i' => [0x04, 0x00, 0x0C, 0x04, 0x04, 0x04, 0x0E],
        'j' => [0x02, 0x00, 0x06, 0x02, 0x02, 0x12, 0x0C],
        'k' => [0x10, 0x10, 0x12, 0x14, 0x18, 0x14, 0x12],
        'l' => [0x0C, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0E],
        'm' => [0x00, 0x00, 0x1A, 0x15, 0x15, 0x11, 0x11],
        'n' => [0x00, 0x00, 0x16, 0x19, 0x11, 0x11, 0x11],
        'o' => [0x00, 0x00, 0x0E, 0x11, 0x11, 0x11, 0x0E],
        'p' => [0x00, 0x00, 0x1E, 0x11, 0x1E, 0x10, 0x10],
        'q' => [0x00, 0x00, 0x0F, 0x11, 0x0F, 0x01, 0x01],
        'r' => [0x00, 0x00, 0x16, 0x19, 0x10, 0x10, 0x10],
        's' => [0x00, 0x00, 0x0F, 0x10, 0x0E, 0x01, 0x1E],
        't' => [0x08, 0x08, 0x1C, 0x08, 0x08, 0x09, 0x06],
        'u' => [0x00, 0x00, 0x11, 0x11, 0x11, 0x13, 0x0D],
        'v' => [0x00, 0x00, 0x11, 0x11, 0x11, 0x0A, 0x04],
        'w' => [0x00, 0x00, 0x11, 0x11, 0x15, 0x15, 0x0A],
        'x' => [0x00, 0x00, 0x11, 0x0A, 0x04, 0x0A, 0x11],
        'y' => [0x00, 0x00, 0x11, 0x11, 0x0F, 0x01, 0x0E],
        'z' => [0x00, 0x00, 0x1F, 0x02, 0x04, 0x08, 0x1F],
        _ => return None,
    })
}

fn glyph(c: char) -> [u8; 7] {
    match c.to_ascii_uppercase() {
        'A' => [0x0E, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        'B' => [0x1E, 0x11, 0x11, 0x1E, 0x11, 0x11, 0x1E],
        'C' => [0x0E, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0E],
        'D' => [0x1E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x1E],
        'E' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x1F],
        'F' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x10],
        'G' => [0x0E, 0x11, 0x10, 0x17, 0x11, 0x11, 0x0F],
        'H' => [0x11, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        'I' => [0x0E, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0E],
        'J' => [0x07, 0x02, 0x02, 0x02, 0x02, 0x12, 0x0C],
        'K' => [0x11, 0x12, 0x14, 0x18, 0x14, 0x12, 0x11],
        'L' => [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1F],
        'M' => [0x11, 0x1B, 0x15, 0x15, 0x11, 0x11, 0x11],
        'N' => [0x11, 0x11, 0x19, 0x15, 0x13, 0x11, 0x11],
        'O' => [0x0E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        'P' => [0x1E, 0x11, 0x11, 0x1E, 0x10, 0x10, 0x10],
        'Q' => [0x0E, 0x11, 0x11, 0x11, 0x15, 0x12, 0x0D],
        'R' => [0x1E, 0x11, 0x11, 0x1E, 0x14, 0x12, 0x11],
        'S' => [0x0F, 0x10, 0x10, 0x0E, 0x01, 0x01, 0x1E],
        'T' => [0x1F, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04],
        'U' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        'V' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x0A, 0x04],
        'W' => [0x11, 0x11, 0x11, 0x15, 0x15, 0x15, 0x0A],
        'X' => [0x11, 0x11, 0x0A, 0x04, 0x0A, 0x11, 0x11],
        'Y' => [0x11, 0x11, 0x11, 0x0A, 0x04, 0x04, 0x04],
        'Z' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x10, 0x1F],
        '0' => [0x0E, 0x11, 0x13, 0x15, 0x19, 0x11, 0x0E],
        '1' => [0x04, 0x0C, 0x04, 0x04, 0x04, 0x04, 0x0E],
        '2' => [0x0E, 0x11, 0x01, 0x02, 0x04, 0x08, 0x1F],
        '3' => [0x1F, 0x02, 0x04, 0x02, 0x01, 0x11, 0x0E],
        '4' => [0x02, 0x06, 0x0A, 0x12, 0x1F, 0x02, 0x02],
        '5' => [0x1F, 0x10, 0x1E, 0x01, 0x01, 0x11, 0x0E],
        '6' => [0x06, 0x08, 0x10, 0x1E, 0x11, 0x11, 0x0E],
        '7' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x08, 0x08],
        '8' => [0x0E, 0x11, 0x11, 0x0E, 0x11, 0x11, 0x0E],
        '9' => [0x0E, 0x11, 0x11, 0x0F, 0x01, 0x02, 0x0C],
        ':' => [0x00, 0x0C, 0x0C, 0x00, 0x0C, 0x0C, 0x00],
        '-' => [0x00, 0x00, 0x00, 0x1F, 0x00, 0x00, 0x00],
        '.' => [0x00, 0x00, 0x00, 0x00, 0x00, 0x0C, 0x0C],
        // A middle dot or bullet, centred between letters: SO•KO•BAN.
        '·' | '•' => [0x00, 0x00, 0x00, 0x06, 0x06, 0x00, 0x00],
        ',' => [0x00, 0x00, 0x00, 0x00, 0x0C, 0x04, 0x08],
        '!' => [0x04, 0x04, 0x04, 0x04, 0x04, 0x00, 0x04],
        '?' => [0x0E, 0x11, 0x01, 0x02, 0x04, 0x00, 0x04],
        '/' => [0x01, 0x01, 0x02, 0x04, 0x08, 0x10, 0x10],
        '\'' => [0x04, 0x04, 0x08, 0x00, 0x00, 0x00, 0x00],
        '(' => [0x02, 0x04, 0x08, 0x08, 0x08, 0x04, 0x02],
        ')' => [0x08, 0x04, 0x02, 0x02, 0x02, 0x04, 0x08],
        '<' => [0x02, 0x04, 0x08, 0x10, 0x08, 0x04, 0x02],
        '>' => [0x08, 0x04, 0x02, 0x01, 0x02, 0x04, 0x08],
        '#' => [0x0A, 0x0A, 0x1F, 0x0A, 0x1F, 0x0A, 0x0A],
        '_' => [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x1F],
        _ => [0; 7],
    }
}

/// Width in pixels of `text` at `scale`.
pub fn text_width(text: &str, scale: f32) -> f32 {
    let n = text.chars().count() as f32;
    if n == 0.0 { 0.0 } else { (n * 6.0 - 1.0) * scale }
}

/// Draws `text` in capitals, whatever its case.
pub fn draw_text_px(text: &str, x: f32, y: f32, scale: f32, color: Color) {
    draw_glyphs(text, x, y, scale, color, false);
}

/// Draws `text` keeping its lower-case letters.
pub fn draw_text_mixed(text: &str, x: f32, y: f32, scale: f32, color: Color) {
    draw_glyphs(text, x, y, scale, color, true);
}

fn draw_glyphs(text: &str, x: f32, y: f32, scale: f32, color: Color, lower: bool) {
    for (i, c) in text.chars().enumerate() {
        let gx = x + i as f32 * 6.0 * scale;
        let bits = lower.then(|| lower_glyph(c)).flatten().unwrap_or_else(|| glyph(c));
        for (row, bits) in bits.iter().enumerate() {
            for col in 0..5 {
                if bits & (0x10 >> col) != 0 {
                    draw_rectangle(gx + col as f32 * scale, y + row as f32 * scale, scale, scale, color);
                }
            }
        }
    }
}

pub fn draw_text_centered(text: &str, y: f32, scale: f32, color: Color) {
    let x = ((SCREEN_W - text_width(text, scale)) / 2.0).floor();
    draw_text_px(text, x, y, scale, color);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sprite_maps_are_well_formed() {
        let mut maps: Vec<Vec<Vec<u8>>> =
            [&WALL, &GOAL].into_iter().map(|r| from_rows(r).iter().map(|row| row.to_vec()).collect()).collect();
        for frames in [worker_down(), worker_up(), worker_right()] {
            assert_eq!(frames.len(), POSES, "a frame for every pose");
            maps.extend(frames);
        }
        for top in [&CRATE_TOP, &CRATE_TOP_ON_GOAL] {
            assert!(top.iter().all(|row| row.len() == CRATE_TW), "crate tops are {CRATE_TW} pixels wide");
        }
        assert!(CRATE_W <= TW, "a crate fits the width of its tile");
        maps.push(crate_pixels(&CRATE_TOP, false));
        maps.push(crate_pixels(&CRATE_TOP_ON_GOAL, true));
        for px in maps {
            for b in px.iter().flatten().filter(|&&b| b != CLEAR) {
                palette(*b); // panics on an unknown letter
            }
        }
    }
}
