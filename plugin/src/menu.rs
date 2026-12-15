//! The settings menu (F1, Home, or both sticks pressed in) and the keys that go with it. The same pages also open
//! inside the game's own Settings screen; `native.rs` draws them there.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use kirikae_rt::games::Overlay;
use kirikae_rt::input::{self, PadState, STICK_MAX, button};
use kirikae_rt::process::Process;
use kirikae_rt::{display, settings};
use winit::keyboard::KeyCode;

use crate::{badge, config};
use crate::{native, pictures};
use crate::text::{self, Canvas, mix};

const NAVY: u32 = 0x18284a;
const LIGHT: u32 = 0x22365f;
const WHITE: u32 = 0xffffff;
const GREY: u32 = 0x9fb0cf;
const ORANGE: u32 = 0xff8a1f;
const TEAL: u32 = 0x35d0c0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Row {
    Fullscreen,
    Fps,
    Resolution,
    Textures,
    Shadows,
    Contact,
    Picture,
    Shape,
    Motion,
    ShowFps,
    Volume,
    Rumble,
    Graphics,
    Controller,
    Close,
    Pictures,
    SwapAb,
    DeadZone,
    Buttons,
    Reset,
    Back,
    Exit,
    Stay,
    Quit,
    Button(usize),
}

const MAIN: &[Row] =
    &[Row::Fullscreen, Row::Fps, Row::Resolution, Row::Graphics, Row::Volume, Row::Rumble, Row::Controller, Row::ShowFps, Row::Exit, Row::Close];
const GRAPHICS: &[Row] = &[Row::Picture, Row::Shape, Row::Textures, Row::Shadows, Row::Contact, Row::Motion, Row::Back];
/// "Keep playing" comes first: pressing twice by accident must not end a level.
const EXIT: &[Row] = &[Row::Stay, Row::Quit];
const CONTROLLER: &[Row] = &[Row::Pictures, Row::SwapAb, Row::DeadZone, Row::Buttons, Row::Reset, Row::Back];

/// What the game's own sounds are for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sound {
    Move,
    Submit,
    Back,
}

/// The open page as the game's Settings screen shows it.
pub struct View {
    pub title: &'static str,
    pub rows: Vec<ViewRow>,
    pub cursor: usize,
    /// Another number whenever something is different.
    pub version: u64,
}

pub struct ViewRow {
    pub label: String,
    pub value: String,
    /// Left and right change it.
    pub arrows: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Page {
    Main,
    Graphics,
    Controller,
    Buttons,
    Exit,
}

impl Page {
    /// In the game's Settings screen (`native`) "Exit Game" has a row of its own outside these pages.
    fn rows(self, native: bool) -> Vec<Row> {
        match self {
            Page::Main => MAIN.iter().copied().filter(|r| !native || *r != Row::Exit).collect(),
            Page::Exit => EXIT.to_vec(),
            Page::Graphics => GRAPHICS.to_vec(),
            Page::Controller => CONTROLLER.to_vec(),
            Page::Buttons => (0..input::MAPPABLE.len()).map(Row::Button).chain([Row::Back]).collect(),
        }
    }

    fn title(self) -> &'static str {
        match self {
            Page::Main => "Settings",
            Page::Graphics => "Graphics",
            Page::Controller => "Controller",
            Page::Buttons => "Buttons",
            Page::Exit => "Exit Game?",
        }
    }
}

/// The controls the menu understands.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Press {
    Up,
    Down,
    Left,
    Right,
    Accept,
    Back,
}

struct Menu {
    page: Option<Page>,
    /// The page is in the game's Settings screen, not over the picture.
    native: bool,
    /// The program is to end.
    quit: bool,
    /// For the game's Settings screen to play.
    sound: Option<Sound>,
    accept_held: bool,
    cursor: usize,
    /// Waiting for a controller button for this entry of `MAPPABLE`.
    /// The button being chosen, since when, and whether the press that started it is over.
    choosing: Option<(usize, Instant, bool)>,
    /// Menu closed, but the game gets no input until everything is let go.
    draining: bool,
    /// Controls held at the last tick, and when a held direction repeats.
    held: Vec<Press>,
    open_held: bool,
    repeat_at: Instant,
    drawn: Option<(u64, u32, u32, Arc<Overlay>)>,
    /// Counts changes, to draw only when something is different.
    version: u64,
    alt: bool,
    escape: bool,
}

static MENU: Mutex<Option<Menu>> = Mutex::new(None);

fn with<R>(f: impl FnOnce(&mut Menu) -> R) -> R {
    f(MENU.lock().unwrap().get_or_insert_with(|| Menu {
        page: None,
        native: false,
        quit: false,
        sound: None,
        accept_held: false,
        cursor: 0,
        choosing: None,
        draining: false,
        held: Vec::new(),
        open_held: false,
        repeat_at: Instant::now(),
        drawn: None,
        version: 0,
        alt: false,
        escape: false,
    }))
}

const FPS: &[i32] = &[30, 60, 90, 120];
const RESOLUTIONS: &[i32] = &[1, 2, 3, 4];
const SHADOWS: &[i32] = &[1, 2, 4];
const CONTACT: &[i32] = &[0, 50, 100];
const TEXTURES: &[i32] = &[0, 2, 4, 8, 16];

/// The next choice in a list; a value set by hand that is not in it counts as the nearest one.
fn step(list: &[i32], now: i32, by: i32) -> i32 {
    let at = (0..list.len()).min_by_key(|&i| (list[i] - now).abs()).unwrap_or(0) as i32;
    list[(at + by).clamp(0, list.len() as i32 - 1) as usize]
}

fn button_name(i: usize) -> &'static str {
    ["A", "B", "X", "Y", "L", "R", "ZL", "ZR", "+", "–", "Left stick", "Right stick"][i]
}

/// What a button of the player's controller is called.
fn source_name(i: usize) -> &'static str {
    badge::name(input::pad_family(), i)
}

/// Names in `goodjob.cfg`.
pub const KEYS: [&str; 12] = ["a", "b", "x", "y", "l", "r", "zl", "zr", "plus", "minus", "lstick", "rstick"];

fn mapping_text() -> String {
    let changed: Vec<String> = (0..KEYS.len()).filter(|&i| input::mapping(i) != i).map(|i| format!("{}:{}", KEYS[i], KEYS[input::mapping(i)])).collect();
    changed.join(" ")
}

/// Reads `buttons = a:l l:a` (game button : controller button).
pub fn load_mapping(text: &str) {
    let find = |k: &str| KEYS.iter().position(|n| n.eq_ignore_ascii_case(k.trim()));
    for pair in text.split_whitespace() {
        match pair.split_once(':').and_then(|(a, b)| Some((find(a)?, find(b)?))) {
            Some((i, from)) => input::set_mapping(i, from),
            None => eprintln!("goodjob: buttons: {pair:?} ignored"),
        }
    }
}

fn value(row: Row) -> String {
    let on = |b: bool| if b { "On" } else { "Off" }.to_string();
    match row {
        Row::Fullscreen => on(settings::FULLSCREEN.on()),
        Row::Fps => format!("{} fps", crate::fps()),
        Row::Resolution => match settings::RES_SCALE.get() {
            1 => "1080p (original)".into(),
            2 => "4K (2×)".into(),
            n => format!("{n}× ({}p)", n * 1080),
        },
        Row::Textures => match settings::ANISOTROPY.get() {
            0 | 1 => "Original".into(),
            n => format!("{n}×"),
        },
        Row::Shadows => ["Original", "Sharper", "Sharpest"][SHADOWS.iter().position(|s| *s == settings::SHADOW_SCALE.get()).unwrap_or(1)].into(),
        Row::Contact => match settings::CONTACT_SHADING.get() {
            0 => "Off (original)".into(),
            50 => "Soft".into(),
            100 => "Strong".into(),
            n => format!("{n} %"),
        },
        Row::Picture => {
            let name = crate::PICTURES[crate::picture()].0;
            if crate::picture() == crate::started_picture() { name.into() } else { format!("{name} (next start)") }
        }
        Row::Shape => if settings::KEEP_ASPECT.on() { "Black bars" } else { "Stretched" }.into(),
        Row::Motion => if settings::FRAME_QUEUE.on() { "Smoothest" } else { "Less delay" }.into(),
        Row::ShowFps => on(crate::show_fps()),
        Row::Volume => format!("{} %", settings::VOLUME.get()),
        Row::Rumble => match settings::RUMBLE.get() {
            0 => "Off".into(),
            n => format!("{n} %"),
        },
        Row::Pictures => pictures::CHOICES[pictures::choice()].1.into(),
        Row::SwapAb => on(settings::SWAP_AB.on()),
        Row::DeadZone => format!("{} %", settings::DEAD_ZONE.get()),
        Row::Button(i) => source_name(input::source(i)).into(),
        Row::Graphics | Row::Controller | Row::Close | Row::Buttons | Row::Reset | Row::Back | Row::Exit | Row::Stay | Row::Quit => String::new(),
    }
}

fn label(row: Row) -> String {
    match row {
        Row::Fullscreen => "Full screen",
        Row::Fps => "Frame rate",
        Row::Resolution => "Resolution",
        Row::Textures => "Texture sharpness",
        Row::Graphics => "More graphics...",
        Row::Shadows => "Shadows",
        Row::Contact => "Contact shading",
        Row::Picture => "Picture shape",
        Row::Shape => "Other window shapes",
        Row::Motion => "Motion",
        Row::ShowFps => "Show frame rate",
        Row::Volume => "Volume",
        Row::Rumble => "Rumble",
        Row::Controller => "Controller...",
        Row::Close => "Close",
        Row::Pictures => "Button pictures",
        Row::SwapAb => "Swap A/B and X/Y",
        Row::DeadZone => "Stick dead zone",
        Row::Buttons => "Change buttons...",
        Row::Reset => "Reset controller settings",
        Row::Back => "Back",
        Row::Exit => "Exit Game...",
        Row::Stay => "Keep playing",
        Row::Quit => "Exit Game",
        Row::Button(i) => return format!("Game button {}", button_name(i)),
    }
    .into()
}

/// One line about the selected row.
fn hint(row: Row) -> &'static str {
    match row {
        Row::Fullscreen => "Also F11 or Alt+Enter",
        Row::Fps => "The Switch runs at 30. Higher needs a faster CPU",
        Row::Resolution => "Higher is sharper and needs more graphics power",
        Row::Textures => "Clearer floors and walls seen at an angle",
        Row::Shadows => "Cleaner shadow edges",
        Row::Contact => "Soft darkening in corners and under objects",
        Row::Picture => "21:9 and 32:9 show more. Starts with the next launch",
        Row::Shape => "When the window is not the picture's shape",
        Row::Motion => "Smoothest hides short hitches, one frame later",
        Row::Rumble => "Strength of the controller's vibration",
        Row::Pictures => "Automatic follows the controller you use",
        Row::SwapAb => "For controllers with Xbox-style labels",
        Row::DeadZone => "Raise it if the character moves on its own",
        Row::Quit => "Closes the program",
        Row::Buttons | Row::Button(_) => "Select one, then press the button to use",
        _ => "",
    }
}

fn save() {
    let n = |s: &settings::Setting| s.get().to_string();
    config::store(&[
        ("fps", crate::fps().to_string()),
        ("fullscreen", n(&settings::FULLSCREEN)),
        ("resolution_scale", n(&settings::RES_SCALE)),
        ("anisotropy", n(&settings::ANISOTROPY)),
        ("shadows", n(&settings::SHADOW_SCALE)),
        ("contact_shading", n(&settings::CONTACT_SHADING)),
        ("picture", crate::PICTURES[crate::picture()].0.to_string()),
        ("keep_aspect", n(&settings::KEEP_ASPECT)),
        ("frame_queue", n(&settings::FRAME_QUEUE)),
        ("show_fps", (crate::show_fps() as u32).to_string()),
        ("volume", n(&settings::VOLUME)),
        ("rumble", n(&settings::RUMBLE)),
        ("swap_ab", n(&settings::SWAP_AB)),
        ("dead_zone", n(&settings::DEAD_ZONE)),
        ("button_pictures", pictures::CHOICES[pictures::choice()].0.to_string()),
        ("buttons", mapping_text()),
    ]);
}

fn toggle_fullscreen() {
    display::set_fullscreen(!settings::FULLSCREEN.on());
    config::store(&[("fullscreen", settings::FULLSCREEN.get().to_string())]);
}

impl Menu {
    fn open(&mut self, page: Page, native: bool) {
        self.native = native;
        self.page = Some(page);
        self.cursor = 0;
        self.draining = false;
        self.version += 1;
        // Ignore what is held now: it opened the menu.
        self.held = vec![Press::Up, Press::Down, Press::Left, Press::Right, Press::Accept, Press::Back];
        self.repeat_at = Instant::now() + Duration::from_millis(400);
    }

    fn close(&mut self) {
        if self.page.take().is_some() {
            self.draining = true;
            self.choosing = None;
            self.version += 1;
            save();
        }
    }

    fn go(&mut self, page: Page, row: Row) {
        self.page = Some(page);
        self.cursor = page.rows(self.native).iter().position(|r| *r == row).unwrap_or(0);
    }

    fn back(&mut self) {
        match self.page {
            Some(Page::Buttons) => self.go(Page::Controller, Row::Buttons),
            Some(Page::Graphics) => self.go(Page::Main, Row::Graphics),
            Some(Page::Controller) => self.go(Page::Main, Row::Controller),
            Some(Page::Exit) if !self.native => self.go(Page::Main, Row::Exit),
            _ => self.close(),
        }
    }

    fn press(&mut self, press: Press) {
        let Some(page) = self.page else { return };
        let rows = page.rows(self.native);
        let row = rows[self.cursor.min(rows.len() - 1)];
        self.version += 1;
        self.sound = self.native.then_some(match press {
            Press::Back => Sound::Back,
            Press::Accept if matches!(row, Row::Back | Row::Close | Row::Stay) => Sound::Back,
            Press::Accept => Sound::Submit,
            _ => Sound::Move,
        });
        match press {
            Press::Up => self.cursor = (self.cursor + rows.len() - 1) % rows.len(),
            Press::Down => self.cursor = (self.cursor + 1) % rows.len(),
            Press::Left => change(row, -1, false),
            Press::Right => change(row, 1, false),
            Press::Back => self.back(),
            Press::Accept => match row {
                Row::Graphics => self.go(Page::Graphics, Row::Picture),
                Row::Controller => self.go(Page::Controller, Row::Pictures),
                Row::Buttons => self.go(Page::Buttons, Row::Button(0)),
                Row::Close | Row::Back => self.back(),
                Row::Exit => self.go(Page::Exit, Row::Stay),
                Row::Stay => self.close(),
                Row::Quit => {
                    self.close();
                    self.quit = true;
                }
                Row::Button(i) => {
                    input::take_pressed();
                    self.choosing = Some((i, Instant::now(), false));
                }
                _ => change(row, 1, true),
            },
        }
    }

    /// Chooses a button: the accepting press must be over first.
    fn choose(&mut self, s: &PadState) {
        let Some((i, since, ready)) = self.choosing.as_mut() else { return };
        let (i, since) = (*i, *since);
        let mut pressed = input::take_pressed();
        if !*ready {
            *ready = s.buttons == 0;
            pressed = 0;
        }
        if let Some(from) = input::MAPPABLE.iter().position(|b| pressed & b != 0) {
            input::set_source(i, from);
        } else if since.elapsed() < Duration::from_secs(6) && !self.escape {
            return;
        }
        self.choosing = None;
        self.version += 1;
        self.held = presses(s);
        self.held.extend([Press::Accept, Press::Back]);
    }

    fn controls(&mut self, s: &PadState) -> bool {
        let opening = s.buttons & button::GUIDE != 0 || s.buttons & (button::STICK_L | button::STICK_R) == button::STICK_L | button::STICK_R;
        let opened = opening && !self.open_held;
        self.open_held = opening;
        let accept = presses(s).contains(&Press::Accept);
        let accepted = accept && !self.accept_held;
        self.accept_held = accept;
        if opened && self.choosing.is_none() {
            if self.page.is_some() { self.close() } else { self.open(Page::Main, false) }
        } else if accepted && self.page.is_none() && !self.draining && let Some(entry) = native::on_entry() {
            self.open(if entry == native::Entry::Exit { Page::Exit } else { Page::Main }, true);
            self.sound = Some(Sound::Submit);
        } else if self.choosing.is_some() {
            self.choose(s);
        } else if self.page.is_some() {
            let mut now = presses(s);
            if self.escape {
                now.push(Press::Back);
            }
            let due = Instant::now() >= self.repeat_at;
            for p in &now {
                let fresh = !self.held.contains(p);
                let repeats = !matches!(p, Press::Accept | Press::Back);
                if fresh || repeats && due {
                    self.repeat_at = Instant::now() + Duration::from_millis(if fresh { 400 } else { 110 });
                    self.press(*p);
                }
            }
            self.held = now;
        }
        self.escape = false;
        if self.draining && self.page.is_none() && s.buttons == 0 {
            self.draining = false;
        }
        self.page.is_some() || self.draining
    }
}

fn presses(s: &PadState) -> Vec<Press> {
    let half = STICK_MAX / 2;
    let on = |b: u64| s.buttons & b != 0;
    let mut v = Vec::new();
    for (held, p) in [
        (on(button::UP) || s.left.1 > half, Press::Up),
        (on(button::DOWN) || s.left.1 < -half, Press::Down),
        (on(button::LEFT) || s.left.0 < -half, Press::Left),
        (on(button::RIGHT) || s.left.0 > half, Press::Right),
        (on(button::A) || on(button::PLUS), Press::Accept),
        (on(button::B), Press::Back),
    ] {
        if held {
            v.push(p);
        }
    }
    v
}

/// Changes a setting by one step; `wrap` (the accept button) goes round at the end.
fn change(row: Row, by: i32, wrap: bool) {
    let list = |s: &settings::Setting, l: &[i32]| {
        let next = step(l, s.get(), by);
        s.set(if wrap && next == s.get() { l[0] } else { next });
    };
    let flip = |s: &settings::Setting| s.set(!s.on() as i32);
    let tens = |s: &settings::Setting, unit: i32, max: i32| {
        let next = (s.get() / unit + by) * unit;
        s.set(if next > max && wrap { 0 } else { next.clamp(0, max) });
    };
    match row {
        Row::Fullscreen => display::set_fullscreen(!settings::FULLSCREEN.on()),
        Row::Fps => {
            let next = step(FPS, crate::fps() as i32, by);
            crate::set_fps(if wrap && next == crate::fps() as i32 { FPS[0] } else { next } as u32);
        }
        Row::Resolution => list(&settings::RES_SCALE, RESOLUTIONS),
        Row::Textures => list(&settings::ANISOTROPY, TEXTURES),
        Row::Shadows => list(&settings::SHADOW_SCALE, SHADOWS),
        Row::Contact => list(&settings::CONTACT_SHADING, CONTACT),
        Row::Picture => {
            let (now, n) = (crate::picture() as i32, crate::PICTURES.len() as i32);
            let next = now + by;
            crate::set_picture(if wrap { next % n } else { next.clamp(0, n - 1) } as usize);
        }
        Row::Shape => flip(&settings::KEEP_ASPECT),
        Row::Motion => flip(&settings::FRAME_QUEUE),
        Row::ShowFps => crate::set_show_fps(!crate::show_fps()),
        Row::Volume => tens(&settings::VOLUME, 10, 100),
        Row::Rumble => tens(&settings::RUMBLE, 10, 200),
        Row::Pictures => {
            let (now, n) = (pictures::choice() as i32, pictures::CHOICES.len() as i32);
            pictures::set_choice(if wrap { (now + by) % n } else { (now + by).clamp(0, n - 1) } as usize);
        }
        Row::SwapAb => flip(&settings::SWAP_AB),
        Row::DeadZone => tens(&settings::DEAD_ZONE, 5, 60),
        Row::Reset if wrap => {
            settings::SWAP_AB.set(0);
            settings::DEAD_ZONE.set(20);
            input::reset_mapping();
        }
        _ => {}
    }
}

pub fn controls(p: &Process, s: &PadState) -> bool {
    let (ours, quit) = with(|m| (m.controls(s), std::mem::take(&mut m.quit)));
    if quit {
        display::close(p);
    }
    ours
}

pub fn key(_p: &Process, code: KeyCode, pressed: bool, repeat: bool) -> bool {
    with(|m| match code {
        KeyCode::AltLeft | KeyCode::AltRight => {
            m.alt = pressed;
            false
        }
        KeyCode::F11 => {
            if pressed && !repeat {
                toggle_fullscreen();
                m.version += 1;
            }
            true
        }
        KeyCode::Enter if m.alt => {
            if pressed && !repeat {
                toggle_fullscreen();
                m.version += 1;
            }
            true
        }
        KeyCode::F1 => {
            if pressed && !repeat {
                if m.page.is_some() { m.close() } else { m.open(Page::Main, false) }
            }
            true
        }
        KeyCode::Escape => {
            if pressed && !repeat && m.page.is_some() {
                m.escape = true;
            }
            true
        }
        _ => false,
    })
}

/// The open page, if it belongs in the game's Settings screen.
pub fn view() -> Option<View> {
    with(|m| {
        let page = m.page.filter(|_| m.native)?;
        let rows = page.rows(true);
        let rows = rows.iter().map(|&row| {
            let waiting = matches!((row, m.choosing), (Row::Button(k), Some((c, ..))) if k == c);
            let value = if waiting { "Press a button...".into() } else { value(row).replace('×', "x") };
            ViewRow { label: native_label(row), arrows: !value.is_empty() && !matches!(row, Row::Button(_)), value }
        });
        let title = if page == Page::Main { "Recomp Options" } else { page.title() };
        Some(View { title, rows: rows.collect(), cursor: m.cursor, version: m.version })
    })
}

/// The game's Settings screen closed, whoever closed it.
pub fn leave_game_screen() {
    with(|m| {
        if m.native {
            m.close();
        }
    });
}

pub fn take_sound() -> Option<Sound> {
    with(|m| m.sound.take())
}

/// The game's list has large letters and little room.
fn native_label(row: Row) -> String {
    match row {
        Row::Graphics => "Graphics".into(),
        Row::Controller => "Controller".into(),
        Row::Rumble => "Rumble strength".into(),
        Row::ShowFps => "Show fps".into(),
        Row::Close => "Back".into(),
        Row::Textures => "Textures".into(),
        Row::Shape => "Other windows".into(),
        Row::SwapAb => "Swap A/B, X/Y".into(),
        Row::DeadZone => "Dead zone".into(),
        Row::Buttons => "Buttons".into(),
        Row::Reset => "Reset".into(),
        Row::Button(i) if i < 10 => format!("Button {}", ["A", "B", "X", "Y", "L", "R", "ZL", "ZR", "+", "-"][i]),
        Row::Button(i) => button_name(i).into(),
        _ => label(row),
    }
}

/// The menu for a window of this size.
pub fn overlay(width: u32, height: u32) -> Option<Arc<Overlay>> {
    with(|m| {
        let page = m.page.filter(|_| !m.native)?;
        if let Some((v, w, h, o)) = &m.drawn
            && (*v, *w, *h) == (m.version, width, height)
        {
            return Some(o.clone());
        }
        let o = Arc::new(draw(page, m.cursor, m.choosing.map(|c| c.0), width, height));
        m.drawn = Some((m.version, width, height, o.clone()));
        Some(o)
    })
}

fn draw(page: Page, cursor: usize, choosing: Option<usize>, width: u32, height: u32) -> Overlay {
    // Sizes are for a 720 pixel high window; narrow windows shrink everything.
    let u = (height as f32 / 720.0).min(width as f32 / 700.0);
    let rows = page.rows(false);
    let (head, line, foot, pad) = (64.0 * u, 39.0 * u, 50.0 * u, 28.0 * u);
    let (w, h) = (640.0 * u, head + line * rows.len() as f32 + 12.0 * u + foot);
    let (w, h) = ((w as u32).min(width), (h as u32).min(height));
    let mut c = Canvas::new(w as usize, h as usize, NAVY);
    let wide = w as f32;
    c.rect(0, 0, w as i32, head as i32, LIGHT);
    c.rect(0, 0, (8.0 * u) as i32, head as i32, ORANGE);
    c.text(page.title(), pad, 16.0 * u, 32.0 * u, WHITE);
    let size = 23.0 * u;
    for (i, &row) in rows.iter().enumerate() {
        let y = head + 6.0 * u + line * i as f32;
        let selected = i == cursor;
        if selected {
            c.rect((12.0 * u) as i32, y as i32, (wide - 24.0 * u) as i32, line as i32, ORANGE);
        }
        let ty = y + (line - size) / 2.0;
        c.text(&label(row), pad, ty, size, WHITE);
        let waiting = matches!(row, Row::Button(k) if choosing == Some(k));
        let v = if waiting { "Press a button...".to_string() } else { value(row) };
        if !v.is_empty() {
            let v = if selected && !matches!(row, Row::Button(_)) { format!("◀ {v} ▶") } else { v };
            let x = wide - pad - text::width(&v, size);
            c.text(&v, x, ty, size, if selected { WHITE } else { TEAL });
        }
    }
    let y = h as f32 - foot;
    c.rect(0, y as i32, w as i32, foot as i32, mix(NAVY, 0, 0.25));
    let small = 18.0 * u;
    c.text(hint(rows[cursor.min(rows.len() - 1)]), pad, y + (foot - small) / 2.0, small, GREY);
    Overlay { x: (width - w) / 2, y: (height - h) / 2, width: w, height: h, pixels: c.pixels }
}

/// A short line in the top left corner: how to open the menu, or the frame rate.
pub fn label_overlay(words: &str, width: u32, height: u32) -> Overlay {
    let u = (height as f32 / 720.0).min(width as f32 / 700.0);
    let size = 18.0 * u;
    let (w, h) = (((text::width(words, size) + 20.0 * u) as u32).clamp(1, width), ((size + 10.0 * u) as u32).clamp(1, height));
    let mut c = Canvas::new(w as usize, h as usize, NAVY);
    c.text(words, 10.0 * u, 5.0 * u, size, WHITE);
    let edge = (10.0 * u) as u32;
    Overlay { x: edge.min(width - w), y: edge.min(height - h), width: w, height: h, pixels: c.pixels }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saved_buttons_load_again() {
        // Three buttons in a ring, the case where one assignment moves another.
        for (i, from) in [(0, 4), (4, 1), (1, 0)] {
            input::set_mapping(i, from);
        }
        let saved = mapping_text();
        assert_eq!(saved, "a:l b:a l:b");
        input::reset_mapping();
        load_mapping(&saved);
        assert_eq!(mapping_text(), saved);
        input::reset_mapping();
        assert_eq!(mapping_text(), "");
    }

    #[test]
    fn exit_needs_a_second_choice() {
        for native in [false, true] {
            let page = Page::Exit;
            assert_eq!(page.rows(native), [Row::Stay, Row::Quit]);
            assert_eq!(Page::Main.rows(native).contains(&Row::Exit), !native);
        }
    }

    #[test]
    fn steps_stay_in_the_list() {
        assert_eq!(step(FPS, 30, -1), 30);
        assert_eq!(step(TEXTURES, 4, 1), 8);
        assert_eq!(step(TEXTURES, 16, 1), 16);
        assert_eq!(step(RESOLUTIONS, 8, -1), 3);
    }

    #[test]
    fn every_page_fits_small_and_large_windows() {
        for (w, h) in [(320, 180), (640, 480), (1280, 720), (3840, 1600)] {
            for page in [Page::Main, Page::Graphics, Page::Controller, Page::Buttons, Page::Exit] {
                let o = draw(page, 0, None, w, h);
                assert!(o.x + o.width <= w && o.y + o.height <= h, "{page:?} {w}x{h}");
                assert_eq!(o.pixels.len(), (o.width * o.height) as usize);
            }
        }
    }
}
