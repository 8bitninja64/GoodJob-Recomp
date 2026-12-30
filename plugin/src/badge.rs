//! Pictures of controller buttons and keys, drawn here: white shapes like the game's own, with the letters and
//! colours of the controller in use.

use kirikae_rt::input::{self, Family, MAPPABLE};

use crate::text::{self, Canvas, mix};

const INK: u32 = 0x1b2440;
const GREEN: u32 = 0x2f9e44;
const RED: u32 = 0xd6336c;
const ORANGE_RED: u32 = 0xe03131;
const BLUE: u32 = 0x1c6fd6;
const AMBER: u32 = 0xd98e04;
const TEAL: u32 = 0x0c9a83;

/// An entry of `input::MAPPABLE`: buttons of the game.
pub const A: usize = 0;
pub const B: usize = 1;
pub const X: usize = 2;
pub const Y: usize = 3;
pub const L: usize = 4;
pub const R: usize = 5;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Mark {
    Text(&'static str),
    Circle,
    Cross,
    Square,
    Triangle,
    /// The three lines of "Menu" and "Options".
    Lines,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Shape {
    Disc,
    Pill,
    Key,
}

/// What is printed on a button, and the button's outline.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Badge {
    shape: Shape,
    mark: Mark,
    color: u32,
}

/// What is printed on a key.
fn key_mark(name: &'static str) -> &'static str {
    match name {
        "LeftShift" | "RightShift" => "Shift",
        "LeftCtrl" | "RightCtrl" => "Ctrl",
        "Backspace" => "Back",
        "CapsLock" => "Caps",
        "Insert" => "Ins",
        "Delete" => "Del",
        "PageUp" => "PgUp",
        "PageDown" => "PgDn",
        "Comma" => ",",
        "Period" => ".",
        "Slash" => "/",
        "Semicolon" => ";",
        "Quote" => "'",
        "Backquote" => "`",
        _ => name,
    }
}

/// The keys to move with: up, left, down, right.
pub fn movement() -> [&'static str; 4] {
    [0, 2, 1, 3].map(|i| key_mark(input::key_of(i)))
}

/// The picture of what presses `MAPPABLE[button]` of the game, with the player's button choices.
pub fn badge(family: Family, button: usize) -> Badge {
    if family == Family::Keyboard {
        // The first uses of the keyboard are the four directions, then the buttons in this order.
        return Badge { shape: Shape::Key, mark: Mark::Text(key_mark(input::key_of(button + 4))), color: INK };
    }
    let from = input::source(button);
    let color = match (family, from) {
        (Family::Xbox, 0..4) => [ORANGE_RED, GREEN, AMBER, BLUE][from],
        (Family::PlayStation, 0..4) => [ORANGE_RED, BLUE, TEAL, RED][from],
        _ => INK,
    };
    let mark = match family {
        Family::PlayStation => [Mark::Circle, Mark::Cross, Mark::Triangle, Mark::Square, Mark::Text("L1"), Mark::Text("R1"), Mark::Text("L2"), Mark::Text("R2"), Mark::Lines, Mark::Text("–"), Mark::Text("L3"), Mark::Text("R3")][from],
        Family::Nintendo => Mark::Text(["A", "B", "X", "Y", "L", "R", "ZL", "ZR", "+", "–", "LS", "RS"][from]),
        _ => [Mark::Text("B"), Mark::Text("A"), Mark::Text("Y"), Mark::Text("X"), Mark::Text("LB"), Mark::Text("RB"), Mark::Text("LT"), Mark::Text("RT"), Mark::Lines, Mark::Text("–"), Mark::Text("LS"), Mark::Text("RS")][from],
    };
    Badge { shape: if (4..8).contains(&from) { Shape::Pill } else { Shape::Disc }, mark, color }
}

/// What a controller button is called, for the menus: an entry of `MAPPABLE`, by place.
pub fn name(family: Family, from: usize) -> &'static str {
    const XBOX: [&str; MAPPABLE.len()] = ["Right (B)", "Bottom (A)", "Top (Y)", "Left (X)", "LB", "RB", "LT", "RT", "Menu", "View", "Left stick", "Right stick"];
    const PLAYSTATION: [&str; MAPPABLE.len()] = ["Circle", "Cross", "Triangle", "Square", "L1", "R1", "L2", "R2", "Options", "Share", "L3", "R3"];
    const NINTENDO: [&str; MAPPABLE.len()] = ["A", "B", "X", "Y", "L", "R", "ZL", "ZR", "+", "–", "Left stick", "Right stick"];
    match family {
        Family::PlayStation => PLAYSTATION[from],
        Family::Nintendo => NINTENDO[from],
        _ => XBOX[from],
    }
}

/// A picture with opacity: 0xAARRGGBB, top row first.
#[derive(Clone)]
pub struct Image {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u32>,
}

/// A distance to an edge in pixels, negative inside, as coverage.
fn inside(d: f32) -> f32 {
    (0.5 - d).clamp(0.0, 1.0)
}

fn round_box(x: f32, y: f32, hw: f32, hh: f32, r: f32) -> f32 {
    let (qx, qy) = (x.abs() - hw + r, y.abs() - hh + r);
    qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - r
}

fn segment(x: f32, y: f32, a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let t = (((x - a.0) * dx + (y - a.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
    (x - a.0 - t * dx).hypot(y - a.1 - t * dy)
}

impl Image {
    pub fn new(width: usize, height: usize) -> Image {
        Image { width, height, pixels: vec![0x00ff_ffff; width * height] }
    }

    /// Lays `color` over the pixels, as much as `coverage` says for each pixel's middle.
    fn paint(&mut self, color: u32, coverage: impl Fn(f32, f32) -> f32) {
        for y in 0..self.height {
            for x in 0..self.width {
                let p = &mut self.pixels[y * self.width + x];
                let (cover, below) = (coverage(x as f32 + 0.5, y as f32 + 0.5), (*p >> 24) as f32 / 255.0);
                if cover > 0.0 {
                    let alpha = cover + below * (1.0 - cover);
                    *p = mix(*p & 0xff_ffff, color, cover / alpha) | ((alpha * 255.0 + 0.5) as u32) << 24;
                }
            }
        }
    }

    /// Draws a button in the middle of (`x`, `y`), `size` high.
    pub fn badge(&mut self, b: Badge, x: f32, y: f32, size: f32) {
        let h = size / 2.0;
        match b.shape {
            Shape::Disc => self.paint(0xff_ffff, |px, py| inside((px - x).hypot(py - y) - h)),
            Shape::Pill => self.paint(0xff_ffff, |px, py| inside(round_box(px - x, py - y, h, h * 0.74, h * 0.34))),
            Shape::Key => {
                self.paint(0xb9c3d9, |px, py| inside(round_box(px - x, py - y, h * 0.94, h * 0.94, h * 0.28)));
                self.paint(0xff_ffff, |px, py| inside(round_box(px - x, py - y + h * 0.08, h * 0.94, h * 0.86, h * 0.28)));
            }
        }
        let y = if b.shape == Shape::Key { y - h * 0.08 } else { y };
        let line = |d: f32| inside(d - h * 0.085);
        match b.mark {
            Mark::Text(t) => self.letters(t, x, y, if b.shape == Shape::Pill { size * 0.72 } else { size * 0.9 }, size * 0.78, b.color),
            Mark::Circle => self.paint(b.color, |px, py| line(((px - x).hypot(py - y) - h * 0.5).abs())),
            Mark::Square => self.paint(b.color, |px, py| line(round_box(px - x, py - y, h * 0.44, h * 0.44, 1.0).abs())),
            Mark::Cross => {
                let r = h * 0.44;
                self.paint(b.color, |px, py| line(segment(px - x, py - y, (-r, -r), (r, r)).min(segment(px - x, py - y, (-r, r), (r, -r)))));
            }
            Mark::Triangle => {
                let (a, b1, c) = ((0.0, -h * 0.6), (h * 0.54, h * 0.33), (-h * 0.54, h * 0.33));
                self.paint(b.color, |px, py| {
                    let (px, py) = (px - x, py - y);
                    line(segment(px, py, a, b1).min(segment(px, py, b1, c)).min(segment(px, py, c, a)))
                });
            }
            Mark::Lines => self.paint(b.color, |px, py| {
                let (px, py) = (px - x, py - y);
                line([-0.32, 0.0, 0.32].iter().map(|k| segment(px, py, (-h * 0.42, h * k), (h * 0.42, h * k))).fold(f32::MAX, f32::min))
            }),
        }
    }

    /// Words centred on (`x`, `y`), no wider than `room`. The pixels below must be opaque.
    fn letters(&mut self, words: &str, x: f32, y: f32, size: f32, room: f32, color: u32) {
        let size = size * (room / text::width(words, size)).min(1.0);
        let mut c = Canvas { width: self.width, height: self.height, pixels: self.pixels.iter().map(|p| p & 0xff_ffff).collect() };
        // A dash sits lower in its line than capitals do.
        let middle = if words == "–" { 0.649 } else { text::CAPITALS_MIDDLE };
        c.text(words, x - text::width(words, size) / 2.0, y - size * middle, size, color);
        for (p, c) in self.pixels.iter_mut().zip(c.pixels) {
            *p = *p & 0xff00_0000 | c;
        }
    }

    /// A ring around the picture's middle, `r` to its line's middle.
    pub fn ring(&mut self, color: u32, opacity: f32, r: f32, line: f32) {
        let (x, y) = (self.width as f32 / 2.0, self.height as f32 / 2.0);
        self.paint(color, |px, py| opacity * inside(((px - x).hypot(py - y) - r).abs() - line / 2.0));
    }

    /// Turned by quarters, counterclockwise.
    pub fn turned(self, quarters: usize) -> Image {
        (0..quarters % 4).fold(self, |i, _| Image {
            width: i.height,
            height: i.width,
            pixels: (0..i.width).flat_map(|y| (0..i.height).map(move |x| (x, y))).map(|(x, y)| i.pixels[x * i.width + i.width - 1 - y]).collect(),
        })
    }

    /// Half the size; transparent pixels do not darken their neighbours.
    fn half(&self) -> Image {
        let (width, height) = ((self.width / 2).max(1), (self.height / 2).max(1));
        let mut out = Image::new(width, height);
        for y in 0..height {
            for x in 0..width {
                let near = |d: usize| ((2 * x + d % 2).min(self.width - 1), (2 * y + d / 2).min(self.height - 1));
                let (mut sum, mut color) = (0, [0; 3]);
                for p in (0..4).map(near).map(|(x, y)| self.pixels[y * self.width + x]) {
                    let a = p >> 24;
                    sum += a;
                    for (i, c) in color.iter_mut().enumerate() {
                        *c += (p >> (8 * i) & 255) * a;
                    }
                }
                if sum > 0 {
                    out.pixels[y * width + x] = (sum + 2) / 4 << 24 | color.iter().enumerate().fold(0, |o, (i, c)| o | (c + sum / 2) / sum << (8 * i));
                }
            }
        }
        out
    }

    /// In the bottom left corner of a square whose side is a power of two, as textures of every size work.
    pub fn padded(&self) -> Image {
        let side = self.width.max(self.height).next_power_of_two();
        let mut out = Image::new(side, side);
        for (y, row) in self.pixels.chunks(self.width).enumerate() {
            let at = (side - self.height + y) * side;
            out.pixels[at..at + self.width].copy_from_slice(row);
        }
        out
    }

    /// RGBA bytes as Unity wants them: bottom row first, then every smaller size down to one pixel.
    pub fn texture(&self) -> Vec<u8> {
        let mut out = Vec::new();
        let mut level = self.clone();
        loop {
            for row in level.pixels.chunks(level.width).rev() {
                out.extend(row.iter().flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8, (p >> 24) as u8]));
            }
            if level.width == 1 && level.height == 1 {
                return out;
            }
            level = level.half();
        }
    }
}

/// The movement keys, in the shape they have on the keyboard.
pub fn movement_keys(keys: [&'static str; 4]) -> Image {
    let mut i = Image::new(216, 192);
    for (t, (x, y)) in keys.into_iter().zip([(108.0, 54.0), (37.0, 126.0), (108.0, 126.0), (179.0, 126.0)]) {
        i.badge(Badge { shape: Shape::Key, mark: Mark::Text(t), color: INK }, x, y, 72.0);
    }
    i
}

#[cfg(test)]
mod tests {
    use super::*;

    const FAMILIES: [Family; 4] = [Family::Keyboard, Family::Xbox, Family::PlayStation, Family::Nintendo];

    #[test]
    fn every_button_has_a_picture() {
        let mut sheet = Image::new(128 * MAPPABLE.len(), 128 * 4);
        for (k, f) in FAMILIES.into_iter().enumerate() {
            for b in 0..MAPPABLE.len() {
                let mut i = Image::new(128, 128);
                i.badge(badge(f, b), 64.0, 64.0, 124.0);
                let dark = i.pixels.iter().filter(|p| **p >> 24 == 255 && **p & 0xff_ffff != 0xff_ffff).count();
                assert!(i.pixels[0] >> 24 == 0 && dark > 200, "{f:?} {b}: {dark}");
                for (n, p) in i.pixels.iter().enumerate() {
                    sheet.pixels[(k * 128 + n / 128) * sheet.width + b * 128 + n % 128] = *p;
                }
            }
        }
        if let Some(path) = std::env::var_os("GOODJOB_BADGES") {
            std::fs::write(path, sheet.pixels.iter().flat_map(|p| p.to_le_bytes()).collect::<Vec<u8>>()).unwrap();
        }
    }

    #[test]
    fn the_same_place_has_each_makers_mark() {
        assert_eq!(badge(Family::Xbox, A).mark, Mark::Text("B"));
        assert_eq!(badge(Family::PlayStation, A).mark, Mark::Circle);
        assert_eq!(badge(Family::Nintendo, A).mark, Mark::Text("A"));
        assert_eq!(badge(Family::Keyboard, A).mark, Mark::Text("Z"));
    }

    #[test]
    fn textures_have_every_size() {
        assert_eq!(Image::new(4, 2).texture().len(), 4 * (8 + 2 + 1));
        let mut i = Image::new(2, 2);
        i.pixels = vec![0xff00_0001, 0, 0, 0xff00_0003];
        assert_eq!(i.texture()[..4], [0, 0, 0, 0], "the bottom row comes first");
        assert_eq!(i.half().pixels, [0x8000_0002], "only visible pixels count for the colour");
        assert_eq!(i.clone().turned(1).pixels, [0, 0xff00_0003, 0xff00_0001, 0]);
        assert_eq!(i.clone().turned(4).pixels, i.pixels);
        let wide = Image { width: 3, height: 1, pixels: vec![7, 8, 9] }.padded();
        assert_eq!((wide.width, &wide.pixels[12..]), (4, &[7, 8, 9, 0x00ff_ffff][..]), "the picture is the bottom row");
    }
}
