//! Letters of the settings menu, drawn into 0x00RRGGBB pixels. `font.bin` is made by `tools/make_font.py`.

static FONT: &[u8] = include_bytes!("font.bin");
const ENTRY: usize = 14;
const HEADER: usize = 6;
/// Where the middle of a capital letter is, in line heights from the top.
pub const CAPITALS_MIDDLE: f32 = 0.4825;

fn u16_at(at: usize) -> usize {
    u16::from_le_bytes([FONT[at], FONT[at + 1]]) as usize
}

struct Glyph {
    width: usize,
    height: usize,
    left: f32,
    top: f32,
    advance: f32,
    coverage: &'static [u8],
}

fn glyph(c: char) -> Option<Glyph> {
    let count = u16_at(0);
    let mut data = HEADER + count * ENTRY;
    for at in (0..count).map(|i| HEADER + i * ENTRY) {
        let (width, height) = (u16_at(at + 4), u16_at(at + 6));
        if FONT[at..at + 4] == (c as u32).to_le_bytes() {
            let signed = |at: usize| u16_at(at) as u16 as i16 as f32;
            return Some(Glyph { width, height, left: signed(at + 8), top: signed(at + 10), advance: u16_at(at + 12) as f32, coverage: &FONT[data..data + width * height] });
        }
        data += width * height;
    }
    None
}

pub struct Canvas {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u32>,
}

impl Canvas {
    pub fn new(width: usize, height: usize, color: u32) -> Self {
        Canvas { width, height, pixels: vec![color; width * height] }
    }

    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: u32) {
        let (x0, x1) = (x.max(0) as usize, (x + w).clamp(0, self.width as i32) as usize);
        for row in y.max(0)..(y + h).min(self.height as i32) {
            if x0 < x1 {
                self.pixels[row as usize * self.width + x0..row as usize * self.width + x1].fill(color);
            }
        }
    }

    /// Lays `color` over the box as much as `coverage` says for each pixel's middle. Only the edges ask: `inside`
    /// further in than `r` everything is `color`, or nothing changes.
    fn paint(&mut self, (x, y, w, h): (f32, f32, f32, f32), r: f32, color: u32, inside: bool, coverage: impl Fn(f32, f32) -> f32) {
        let span = |a: f32, n: f32, max: usize| (a.floor().max(0.0) as usize, ((a + n).ceil().max(0.0) as usize).min(max));
        let ((x0, x1), (y0, y1)) = (span(x, w, self.width), span(y, h, self.height));
        let (from, to) = ((x + r + 1.0).ceil().max(0.0) as usize, ((x + w - r - 1.0).max(0.0) as usize).min(self.width));
        for py in y0..y1 {
            let row = &mut self.pixels[py * self.width..][..self.width];
            let middle = py as f32 + 0.5;
            let whole = from < to && (middle - y).min(y + h - middle) > r + 1.0;
            if whole && inside {
                row[from..to].fill(color);
            }
            let (left, right) = if whole { (x0..from, to..x1) } else { (x0..x1, 0..0) };
            for px in left.chain(right) {
                let a = coverage(px as f32 + 0.5, middle);
                if a > 0.0 {
                    row[px] = mix(row[px], color, a.min(1.0));
                }
            }
        }
    }

    /// A box with round corners.
    pub fn round(&mut self, b: (f32, f32, f32, f32), r: f32, color: u32) {
        let r = r.min(b.2 / 2.0).min(b.3 / 2.0);
        self.paint(b, r, color, true, |px, py| 0.5 - edge(px, py, b, r));
    }

    /// The outline of such a box, `line` wide, inside its edge.
    pub fn outline(&mut self, b: (f32, f32, f32, f32), r: f32, line: f32, color: u32) {
        let r = r.min(b.2 / 2.0).min(b.3 / 2.0);
        self.paint(b, r.max(line), color, false, |px, py| {
            let d = edge(px, py, b, r);
            (0.5 - d).min(d + line + 0.5)
        });
    }

    /// A picture of RGBA bytes, `w` wide on the canvas.
    pub fn picture(&mut self, rgba: &[u8], (pw, ph): (usize, usize), x: f32, y: f32, w: f32) {
        let scale = pw as f32 / w;
        let h = ph as f32 / scale;
        for py in y.max(0.0) as usize..((y + h) as usize).min(self.height) {
            for px in x.max(0.0) as usize..((x + w) as usize).min(self.width) {
                // The mean over the pixel's square in the picture, one source pixel at least.
                let from = |v: f32, max: usize| (v.max(0.0) as usize).min(max - 1);
                let (x0, y0) = (from((px as f32 - x) * scale, pw), from((py as f32 - y) * scale, ph));
                let (x1, y1) = (from((px as f32 + 1.0 - x) * scale, pw).max(x0 + 1).min(pw), from((py as f32 + 1.0 - y) * scale, ph).max(y0 + 1).min(ph));
                let (mut c, mut opaque) = ([0u32; 3], 0u32);
                for sy in y0..y1 {
                    for s in rgba[(sy * pw + x0) * 4..(sy * pw + x1) * 4].chunks_exact(4) {
                        opaque += s[3] as u32;
                        for k in 0..3 {
                            c[k] += s[k] as u32 * s[3] as u32;
                        }
                    }
                }
                if opaque > 0 {
                    let color = c.iter().fold(0, |o, c| o << 8 | c / opaque);
                    let p = &mut self.pixels[py * self.width + px];
                    *p = mix(*p, color, opaque as f32 / (255 * (x1 - x0) * (y1 - y0)) as f32);
                }
            }
        }
    }

    /// Text with its top left at (x, y); `size` is the line height in pixels. Returns the width.
    pub fn text(&mut self, text: &str, x: f32, y: f32, size: f32, color: u32) -> f32 {
        let scale = size / u16_at(4) as f32;
        let mut pen = x;
        for g in text.chars().filter_map(|c| glyph(c).or_else(|| glyph('?'))) {
            self.glyph(&g, pen + g.left * scale, y + g.top * scale, scale, color);
            pen += g.advance * scale;
        }
        pen - x
    }

    fn glyph(&mut self, g: &Glyph, x: f32, y: f32, scale: f32, color: u32) {
        let (x0, y0) = (x.floor().max(0.0) as usize, y.floor().max(0.0) as usize);
        let (x1, y1) = (((x + g.width as f32 * scale).ceil().max(0.0) as usize).min(self.width), ((y + g.height as f32 * scale).ceil().max(0.0) as usize).min(self.height));
        for py in y0..y1 {
            for px in x0..x1 {
                let a = coverage(g, (px as f32 - x) / scale, (py as f32 - y) / scale, 1.0 / scale);
                if a > 0.0 {
                    let p = &mut self.pixels[py * self.width + px];
                    *p = mix(*p, color, a);
                }
            }
        }
    }
}

/// How far a point is outside a box with round corners; negative inside.
fn edge(px: f32, py: f32, (x, y, w, h): (f32, f32, f32, f32), r: f32) -> f32 {
    let (qx, qy) = ((px - x - w / 2.0).abs() - w / 2.0 + r, (py - y - h / 2.0).abs() - h / 2.0 + r);
    qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - r
}

/// Mean coverage (0-1) of the glyph over the `size`-wide square at (x, y), in glyph pixels.
fn coverage(g: &Glyph, x: f32, y: f32, size: f32) -> f32 {
    let mut sum = 0.0;
    for gy in y.floor().max(0.0) as usize..((y + size).ceil().max(0.0) as usize).min(g.height) {
        let wy = (y + size).min(gy as f32 + 1.0) - y.max(gy as f32);
        for gx in x.floor().max(0.0) as usize..((x + size).ceil().max(0.0) as usize).min(g.width) {
            let wx = (x + size).min(gx as f32 + 1.0) - x.max(gx as f32);
            sum += g.coverage[gy * g.width + gx] as f32 * wx * wy;
        }
    }
    (sum / 255.0 / (size * size)).clamp(0.0, 1.0)
}

pub fn mix(a: u32, b: u32, t: f32) -> u32 {
    let c = |s: u32| {
        let (a, b) = ((a >> s & 255) as f32, (b >> s & 255) as f32);
        ((a + (b - a) * t + 0.5) as u32) << s
    };
    c(16) | c(8) | c(0)
}

pub fn width(text: &str, size: f32) -> f32 {
    let scale = size / u16_at(4) as f32;
    text.chars().filter_map(|c| glyph(c).or_else(|| glyph('?'))).map(|g| g.advance * scale).sum()
}
