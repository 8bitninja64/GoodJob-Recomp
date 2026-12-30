//! How F1 looks: the launcher's colours for this game, its round shapes, the game's logo and a list at the side.
//! `place` finds what is under the mouse with the same measures that `draw` uses.

use std::sync::OnceLock;

use kirikae_rt::games::Overlay;

use crate::menu::{self, LINKS, Page, Row};
use crate::text::{self, Canvas};

// The palette that the launcher makes from [theme] in recomp-hub.toml.
const BG: u32 = 0x0a2236;
const SURFACE: u32 = 0x182f42;
const SURFACE_2: u32 = 0x263b4d;
const FOCUS_SURFACE: u32 = 0x335068;
const BORDER: u32 = 0x394c5d;
const TEXT: u32 = 0xf3f5f8;
const MUTED: u32 = 0xadb6be;
const ACCENT: u32 = 0xffb02e;
const ON_ACCENT: u32 = 0x10141c;
const WHITE: u32 = 0xffffff;
const DISCORD: u32 = 0x5865f2;

/// Modules on a side of the QR codes.
pub const QR: usize = 29;

/// Ko-fi's mug (see docs/THIRD_PARTY.md): one frame of its animated picture, RGBA.
static MUG: &[u8] = include_bytes!("mug.rgba");
const MUG_SIDE: usize = 72;

type Rect = (f32, f32, f32, f32);

/// Something under the mouse.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Place {
    /// An entry of the list at the side.
    Side(usize),
    /// A row of the page, and its arrow to the left (-1) or right (1).
    Row(usize, i32),
}

/// Measures for a window: everything is in units of `u`, at which the menu is 1000 by 620.
struct Shape {
    u: f32,
    x: u32,
    y: u32,
    width: u32,
    height: u32,
}

const WIDTH: f32 = 1000.0;
const HEIGHT: f32 = 620.0;
const SIDE: f32 = 270.0;
const CARD: Rect = (290.0, 76.0, 690.0, 476.0);
const LINE: f32 = 46.0;
/// Rows that fit on the card.
const ROWS: usize = 10;
/// The box of a row's value with its two arrows.
const VALUE: f32 = 270.0;
const ARROW: f32 = 40.0;

impl Shape {
    fn new(width: u32, height: u32) -> Shape {
        // Larger than this it would take long to draw, and is large enough to read.
        let u = (height as f32 / 700.0).min(width as f32 / 1060.0).min(2.4);
        let (w, h) = (((WIDTH * u) as u32).clamp(1, width), ((HEIGHT * u) as u32).clamp(1, height));
        Shape { u, x: (width - w) / 2, y: (height - h) / 2, width: w, height: h }
    }

    fn scaled(&self, r: Rect) -> Rect {
        (r.0 * self.u, r.1 * self.u, r.2 * self.u, r.3 * self.u)
    }
}

/// The page beside the list: that of the selected section while the list is in use.
fn beside(page: Page, cursor: usize) -> Option<Page> {
    match (page, page.rows(false)[cursor]) {
        (Page::Main, Row::Section(p)) => Some(p),
        (Page::Main, _) => None,
        _ => Some(page),
    }
}

/// Pages with a few large buttons instead of a list of settings.
fn is_question(page: Page) -> bool {
    matches!(page, Page::Launcher | Page::Exit | Page::Link(_))
}

fn side_rows(rows: &[Row]) -> Vec<Rect> {
    let mut y = 118.0;
    let mut out = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        if i > 0 && !matches!(row, Row::Section(_)) && matches!(rows[i - 1], Row::Section(_)) {
            y += 14.0;
        }
        out.push((14.0, y, SIDE - 28.0, 42.0));
        y += 46.0;
    }
    out
}

/// The page's rows that show, by their numbers.
fn page_rows(page: Page, cursor: usize) -> Vec<(usize, Rect)> {
    let n = page.rows(false).len();
    if is_question(page) {
        let y = CARD.1 + if matches!(page, Page::Link(_)) { 350.0 } else { 110.0 };
        return (0..n).map(|i| (i, (CARD.0 + 30.0 + 320.0 * i as f32, y, 300.0, 52.0))).collect();
    }
    let shown = n.min(ROWS);
    let first = cursor.saturating_sub(shown / 2).min(n - shown);
    (first..first + shown).map(|i| (i, (CARD.0 + 8.0, CARD.1 + 8.0 + LINE * (i - first) as f32, CARD.2 - 16.0, LINE - 2.0))).collect()
}

pub fn place(page: Page, cursor: usize, width: u32, height: u32, (x, y): (f64, f64)) -> Option<Place> {
    let s = Shape::new(width.max(1), height.max(1));
    let (x, y) = ((x as f32 - s.x as f32) / s.u, (y as f32 - s.y as f32) / s.u);
    let inside = |r: &Rect| (r.0..r.0 + r.2).contains(&x) && (r.1..r.1 + r.3).contains(&y);
    if let Some(i) = side_rows(&Page::Main.rows(false)).iter().position(inside) {
        return Some(Place::Side(i));
    }
    let page = beside(page, cursor)?;
    let cursor = if menu_has_focus(page, cursor) { cursor } else { 0 };
    let (i, r) = page_rows(page, cursor).into_iter().find(|(_, r)| inside(r))?;
    let right = r.0 + r.2;
    let by = match menu::changes(page.rows(false)[i]) {
        true if x >= right - ARROW => 1,
        true if (right - VALUE..right - VALUE + ARROW).contains(&x) => -1,
        _ => 0,
    };
    Some(Place::Row(i, by))
}

/// `cursor` counts rows of this page, not of the list at the side.
fn menu_has_focus(page: Page, cursor: usize) -> bool {
    cursor < page.rows(false).len()
}

/// Text no wider than `room`, its middle at `y`.
fn fitted(c: &mut Canvas, words: &str, x: f32, y: f32, size: f32, room: f32, align: f32, color: u32) {
    let size = size * (room / text::width(words, size)).min(1.0);
    c.text(words, x + (room - text::width(words, size)) * align, y - size * text::CAPITALS_MIDDLE, size, color);
}

pub fn draw(page: Page, cursor: usize, waiting: Option<(usize, &str)>, width: u32, height: u32) -> Overlay {
    let s = Shape::new(width, height);
    let u = s.u;
    let mut c = Canvas::new(s.width as usize, s.height as usize, BG);
    c.rect(0, 0, (SIDE * u) as i32, s.height as i32, SURFACE);

    match logo() {
        Some((size, pixels)) => {
            let w = 88.0 * size.0 as f32 / size.1 as f32;
            c.picture(pixels, *size, (SIDE - w) / 2.0 * u, 18.0 * u, w * u);
        }
        None => fitted(&mut c, "Good Job!", 20.0 * u, 62.0 * u, 34.0 * u, (SIDE - 40.0) * u, 0.5, WHITE),
    }
    let list = Page::Main.rows(false);
    let open = (page != Page::Main).then(|| page.section());
    for (i, (row, r)) in list.iter().zip(side_rows(&list)).enumerate() {
        let r = s.scaled(r);
        let focus = page == Page::Main && i == cursor;
        if focus {
            c.round(r, 14.0 * u, FOCUS_SURFACE);
            c.outline(r, 14.0 * u, 2.0 * u, WHITE);
        } else if open == Some(*row) {
            c.round(r, 14.0 * u, SURFACE_2);
        } else if !matches!(row, Row::Section(_)) {
            c.outline(r, 14.0 * u, 1.0 * u, BORDER);
        }
        let middle = r.1 + r.3 / 2.0;
        let icon = matches!(row, Row::Link(_));
        if icon {
            let (x, side) = (r.0 + 12.0 * u, 26.0 * u);
            if *row == Row::Link(0) { bubble(&mut c, x, middle - side / 2.0, side) } else { c.picture(MUG, (MUG_SIDE, MUG_SIDE), x, middle - side / 2.0, side) }
        }
        let left = r.0 + if icon { 48.0 } else { 16.0 } * u;
        fitted(&mut c, &menu::label(*row), left, middle, 20.0 * u, r.0 + r.2 - 10.0 * u - left, 0.0, if open == Some(*row) { ACCENT } else { TEXT });
    }

    let shown = beside(page, cursor);
    let (x, room) = (CARD.0 * u, CARD.2 * u);
    let title = shown.map_or_else(|| menu::label(list[cursor.min(list.len() - 1)]), |p| p.title().to_string());
    fitted(&mut c, &title, x + 8.0 * u, 42.0 * u, 30.0 * u, room - 16.0 * u, 0.0, WHITE);
    let card = s.scaled(CARD);
    c.round(card, 24.0 * u, SURFACE);
    let mut hint = menu::hint(page.rows(false)[cursor.min(page.rows(false).len() - 1)]);
    match shown {
        Some(p) if is_question(p) => {
            question(&mut c, p, u);
            hint = "";
        }
        _ => {}
    }
    if let Some(p) = shown {
        let rows = p.rows(false);
        let own = page != Page::Main;
        let visible = page_rows(p, if own { cursor } else { 0 });
        for (i, r) in &visible {
            let (row, r) = (rows[*i], s.scaled(*r));
            let focus = own && *i == cursor;
            let middle = r.1 + r.3 / 2.0;
            if is_question(p) {
                c.round(r, 26.0 * u, if focus { ACCENT } else { SURFACE_2 });
                if focus {
                    c.outline(r, 26.0 * u, 2.0 * u, WHITE);
                }
                fitted(&mut c, &menu::label(row), r.0 + 14.0 * u, middle, 20.0 * u, r.2 - 28.0 * u, 0.5, if focus { ON_ACCENT } else { TEXT });
                continue;
            }
            if focus {
                c.round(r, 14.0 * u, FOCUS_SURFACE);
                c.outline(r, 14.0 * u, 2.0 * u, WHITE);
            }
            let right = r.0 + r.2;
            fitted(&mut c, &menu::label(row), r.0 + 16.0 * u, middle, 20.0 * u, r.2 - (VALUE + 24.0) * u, 0.0, TEXT);
            let waits = waiting.filter(|w| own && w.0 == *i).map(|w| w.1);
            let value = waits.map_or_else(|| menu::value(row), str::to_string);
            if value.is_empty() {
                if matches!(row, Row::Buttons | Row::Keys) {
                    fitted(&mut c, "▶", right - ARROW * u, middle, 16.0 * u, ARROW * u, 0.5, MUTED);
                }
                continue;
            }
            fitted(&mut c, &value, right - (VALUE - ARROW) * u, middle, 20.0 * u, (VALUE - 2.0 * ARROW) * u, 0.5, if waits.is_some() { WHITE } else { ACCENT });
            if menu::changes(row) {
                let color = if focus { WHITE } else { MUTED };
                fitted(&mut c, "◀", right - VALUE * u, middle, 16.0 * u, ARROW * u, 0.5, color);
                fitted(&mut c, "▶", right - ARROW * u, middle, 16.0 * u, ARROW * u, 0.5, color);
            }
        }
        if !is_question(p) && rows.len() > ROWS {
            let track = (card.0 + card.2 - 7.0 * u, card.1 + 24.0 * u, 3.0 * u, card.3 - 48.0 * u);
            let part = track.3 / rows.len() as f32;
            c.round(track, 2.0 * u, SURFACE_2);
            c.round((track.0, track.1 + part * visible[0].0 as f32, track.2, part * ROWS as f32), 2.0 * u, MUTED);
        }
    } else {
        fitted(&mut c, hint, x + 24.0 * u, card.1 + 40.0 * u, 20.0 * u, room - 48.0 * u, 0.0, MUTED);
        hint = "";
    }
    fitted(&mut c, hint, x + 8.0 * u, 584.0 * u, 18.0 * u, room - 16.0 * u, 0.0, MUTED);
    Overlay { x: s.x, y: s.y, width: s.width, height: s.height, pixels: c.pixels, round: (24.0 * u) as u32 }
}

fn question(c: &mut Canvas, page: Page, u: f32) {
    let (x, y, room) = ((CARD.0 + 30.0) * u, CARD.1 * u, (CARD.2 - 60.0) * u);
    let Page::Link(i) = page else {
        let rows = page.rows(false);
        return fitted(c, menu::hint(rows[1]), x, y + 56.0 * u, 20.0 * u, room, 0.0, TEXT);
    };
    let link = &LINKS[i];
    fitted(c, link.note, x, y + 40.0 * u, 20.0 * u, room, 0.0, TEXT);
    fitted(c, link.url, x, y + 78.0 * u, 22.0 * u, room, 0.0, ACCENT);
    // Black on white with the standard's border of four modules, on whole pixels: phone cameras read that best.
    let module = (224.0 * u / (QR + 8) as f32).floor().max(1.0) as i32;
    let (x, y) = (x as i32, (y + 108.0 * u) as i32);
    let side = module * (QR as i32 + 8);
    c.rect(x, y, side, side, WHITE);
    for (row, bits) in link.qr.iter().enumerate() {
        for column in (0..QR).filter(|k| bits >> (QR - 1 - k) & 1 != 0) {
            c.rect(x + module * (column as i32 + 4), y + module * (row as i32 + 4), module, module, 0);
        }
    }
    fitted(c, "Or scan this with a phone.", (x + side) as f32 + 24.0 * u, y as f32 + side as f32 / 2.0, 18.0 * u, room - side as f32 - 24.0 * u, 0.0, MUTED);
}

/// A speech bubble for the chat; not Discord's logo.
fn bubble(c: &mut Canvas, x: f32, y: f32, side: f32) {
    let k = side / 32.0;
    c.round((x + 2.0 * k, y + 4.0 * k, 28.0 * k, 20.0 * k), 6.0 * k, DISCORD);
    for i in 0..7 {
        // The tail, a row at a time.
        c.round((x + 9.0 * k, y + (22.0 + i as f32) * k, (8.0 - i as f32) * k, 1.5 * k), 0.0, DISCORD);
    }
    for i in 0..3 {
        c.round((x + (8.2 + 6.0 * i as f32) * k, y + 12.0 * k, 3.8 * k, 3.8 * k), 2.0 * k, WHITE);
    }
}

type Picture = ((usize, usize), Vec<u8>);

/// The game's logo that the setup made from the player's copy.
fn logo() -> Option<&'static Picture> {
    static LOGO: OnceLock<Option<Picture>> = OnceLock::new();
    LOGO.get_or_init(|| {
        let file = std::path::PathBuf::from(std::env::var_os("GOODJOB_ART")?).join("logo.rgba");
        let bytes = std::fs::read(file).ok()?;
        let number = |at: usize| Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?) as usize);
        let size = (number(0)?, number(4)?);
        (size.0 > 0 && size.1 > 0 && size.0 < 4096 && size.1 < 4096 && bytes.len() == 8 + size.0 * size.1 * 4).then(|| (size, bytes[8..].to_vec()))
    })
    .as_ref()
}

/// A short line in the top left corner: how to open the menu, or the frame rate.
pub fn label_overlay(words: &str, width: u32, height: u32) -> Overlay {
    let u = (height as f32 / 720.0).min(width as f32 / 700.0);
    let size = 18.0 * u;
    let (w, h) = (((text::width(words, size) + 24.0 * u) as u32).clamp(1, width), ((size + 12.0 * u) as u32).clamp(1, height));
    let mut c = Canvas::new(w as usize, h as usize, BG);
    c.text(words, 12.0 * u, 6.0 * u, size, TEXT);
    let edge = (10.0 * u) as u32;
    Overlay { x: edge.min(width - w), y: edge.min(height - h), width: w, height: h, pixels: c.pixels, round: h / 2 }
}
