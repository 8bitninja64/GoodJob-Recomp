//! The settings menu (F1, Home, or both sticks pressed in) and the keys that go with it. It has the launcher's
//! sections, with the same names and values, and its look (`look.rs`). The same pages also open inside the game's
//! own Settings screen; `native.rs` draws them there.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use kirikae_rt::games::{Mouse, Overlay};
use kirikae_rt::input::{self, KEY_USES, PadState, STICK_MAX, button};
use kirikae_rt::process::Process;
use kirikae_rt::{display, settings};
use winit::keyboard::KeyCode;

use crate::look::{self, Place};
use crate::{badge, config, launcher};
use crate::{native, pictures};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Row {
    /// A page in the list at the side.
    Section(Page),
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
    Pictures,
    SwapAb,
    DeadZone,
    Buttons,
    Keys,
    Reset,
    Cores,
    Launcher,
    Link(usize),
    Browse(usize),
    Close,
    Back,
    Exit,
    Stay,
    Leave,
    Quit,
    Button(usize),
    Key(usize),
}

const SECTIONS: &[Page] = &[Page::Display, Page::Graphics, Page::Audio, Page::Controls, Page::Game];
const DISPLAY: &[Row] = &[Row::Fullscreen, Row::Fps, Row::Resolution, Row::Picture, Row::Shape, Row::Motion, Row::ShowFps];
const GRAPHICS: &[Row] = &[Row::Textures, Row::Shadows, Row::Contact];
const CONTROLS: &[Row] = &[Row::Rumble, Row::Pictures, Row::SwapAb, Row::DeadZone, Row::Buttons, Row::Keys, Row::Reset];

pub struct Link {
    pub label: &'static str,
    pub url: &'static str,
    pub note: &'static str,
    /// The address as a QR code: a row per value, the leftmost module in the highest of `look::QR` bits.
    pub qr: [u32; look::QR],
}

/// The launcher's two buttons. Either shows its address first; only `Row::Browse` opens it.
pub const LINKS: [Link; 2] = [
    Link {
        label: "Join 8bitninja64 on Discord",
        url: "https://discord.gg/sQuA4pDQE3",
        note: "The developer's Discord server.",
        qr: [
            0x1FDAEE7F, 0x10492141, 0x175B8A5D, 0x174C395D, 0x1749385D, 0x1053D541, 0x1FD5557F, 0x00008000, 0x1462B225, 0x0A2A1563,
            0x01D2DE0D, 0x112B72C8, 0x0367CA61, 0x062BC3E3, 0x10CE2AC1, 0x0D0E8340, 0x114FB941, 0x06071667, 0x1B5ADE59, 0x04137710,
            0x195ECBFA, 0x0014C11D, 0x1FDB2951, 0x104D8712, 0x174AB7F8, 0x1747171E, 0x175F1593, 0x104575C8, 0x1FD19D99,
        ],
    },
    Link {
        label: "Buy me a coffee",
        url: "https://ko-fi.com/8bitninja64",
        note: "Voluntary: the game is complete without it.",
        qr: [
            0x1FD0E47F, 0x1051EB41, 0x1753C75D, 0x1744685D, 0x1754A65D, 0x1047CD41, 0x1FD5557F, 0x00014300, 0x13F5F897, 0x180E4E36,
            0x065641E4, 0x1BB46ED9, 0x07D3C3E1, 0x002C0C7F, 0x12E36E35, 0x06B2D525, 0x0F632228, 0x1A810E36, 0x1AF0DEC9, 0x180AB0EC,
            0x1DC78DFE, 0x001C9118, 0x1FD0B358, 0x10539D13, 0x1751B7F8, 0x175F5182, 0x174D11B7, 0x1047A4AD, 0x1FDE4F60,
        ],
    },
];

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
pub enum Page {
    Main,
    Display,
    Graphics,
    Audio,
    Controls,
    Game,
    Buttons,
    Keys,
    Link(usize),
    Launcher,
    Exit,
}

impl Page {
    /// In the game's Settings screen (`native`) "Exit Game" has a row of its own outside these pages, links do
    /// not fit, and a row leads back. F1 has the list at the side for that.
    pub fn rows(self, native: bool) -> Vec<Row> {
        let section = |rows: &[Row]| rows.iter().copied().chain(native.then_some(Row::Back)).collect();
        match self {
            Page::Main => {
                let mut rows: Vec<Row> = SECTIONS.iter().copied().map(Row::Section).collect();
                rows.extend(launcher::available().then_some(Row::Launcher));
                if !native {
                    rows.extend([Row::Link(0), Row::Link(1), Row::Exit]);
                }
                rows.push(Row::Close);
                rows
            }
            Page::Display => section(DISPLAY),
            Page::Graphics => section(GRAPHICS),
            Page::Audio => section(&[Row::Volume]),
            Page::Controls => section(CONTROLS),
            Page::Game => section(&[Row::Cores]),
            // What does nothing comes first: pressing twice by accident must not end a level.
            Page::Launcher => vec![Row::Stay, Row::Leave],
            Page::Exit => vec![Row::Stay, Row::Quit],
            Page::Link(i) => vec![Row::Back, Row::Browse(i)],
            Page::Buttons => (0..input::MAPPABLE.len()).map(Row::Button).chain([Row::Back]).collect(),
            Page::Keys => (0..KEY_USES).map(Row::Key).chain([Row::Back]).collect(),
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Page::Main => "Settings",
            Page::Display => "Display",
            Page::Graphics => "Graphics",
            Page::Audio => "Audio",
            Page::Controls => "Controls",
            Page::Game => "Game",
            Page::Buttons => "Controller buttons",
            Page::Keys => "Keyboard keys",
            Page::Link(i) => LINKS[i].label,
            Page::Launcher => "Open the launcher?",
            Page::Exit => "Exit Game?",
        }
    }

    /// The row of the main page that leads here, over the pages between.
    pub fn section(self) -> Row {
        match self {
            Page::Buttons | Page::Keys => Row::Section(Page::Controls),
            Page::Link(i) => Row::Link(i),
            Page::Launcher => Row::Launcher,
            Page::Exit => Row::Exit,
            Page::Main => Row::Close,
            _ => Row::Section(self),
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

/// What the next press of a button or key is for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Choosing {
    Button(usize),
    Key(usize),
}

struct Menu {
    page: Option<Page>,
    /// The page is in the game's Settings screen, not over the picture.
    native: bool,
    /// The program is to end, and to open the launcher.
    quit: bool,
    launcher: bool,
    /// For the game's Settings screen to play.
    sound: Option<Sound>,
    accept_held: bool,
    cursor: usize,
    /// What is being chosen, since when, and whether the press that started it is over.
    choosing: Option<(Choosing, Instant, bool)>,
    /// The mouse, in window pixels, and the window's size when the menu was last drawn.
    mouse: (f64, f64),
    window: (u32, u32),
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
}

static MENU: Mutex<Option<Menu>> = Mutex::new(None);

fn with<R>(f: impl FnOnce(&mut Menu) -> R) -> R {
    f(MENU.lock().unwrap().get_or_insert_with(|| Menu {
        page: None,
        native: false,
        quit: false,
        launcher: false,
        sound: None,
        accept_held: false,
        cursor: 0,
        choosing: None,
        mouse: (0.0, 0.0),
        window: (0, 0),
        draining: false,
        held: Vec::new(),
        open_held: false,
        repeat_at: Instant::now(),
        drawn: None,
        version: 0,
        alt: false,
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
    ["A", "B", "X", "Y", "L", "R", "ZL", "ZR", "+", "-", "Left stick", "Right stick"][i]
}

/// What a button of the player's controller is called.
fn source_name(i: usize) -> &'static str {
    badge::name(input::pad_family(), i)
}

/// Names in `goodjob.cfg`: `pad_a=b` puts the game's A button on the controller's B, by the names and places of a
/// Nintendo controller. `key_a=Z` is the same for the keyboard.
pub const KEYS: [&str; 12] = ["a", "b", "x", "y", "l", "r", "zl", "zr", "plus", "minus", "lstick", "rstick"];

fn mapping_values() -> Vec<(String, String)> {
    let pads = (0..KEYS.len()).map(|i| (format!("pad_{}", KEYS[i]), KEYS[input::mapping(i)].to_string()));
    pads.chain((0..KEY_USES).map(|i| (format!("key_{}", input::key_use_name(i)), input::key_of(i).to_string()))).collect()
}

fn pad_button(name: &str) -> Option<usize> {
    KEYS.iter().position(|n| n.eq_ignore_ascii_case(name.trim()))
}

/// Reads the buttons and keys, with `value` looking a setting up.
pub fn load_mapping(value: impl Fn(&str) -> Option<String>) {
    // Until version 0.1.0 all buttons were in one line, `buttons = a:l l:a`.
    for pair in value("buttons").unwrap_or_default().split_whitespace() {
        match pair.split_once(':').and_then(|(a, b)| Some((pad_button(a)?, pad_button(b)?))) {
            Some((i, from)) => input::load_mapping(i, from),
            None => eprintln!("goodjob: buttons: {pair:?} ignored"),
        }
    }
    for i in 0..KEYS.len() {
        let key = format!("pad_{}", KEYS[i]);
        if let Some(v) = value(&key) {
            match pad_button(&v) {
                Some(from) => input::load_mapping(i, from),
                None => eprintln!("goodjob: {key}: {v:?} is not a button"),
            }
        }
    }
    for i in 0..KEY_USES {
        let key = format!("key_{}", input::key_use_name(i));
        if let Some(v) = value(&key)
            && !input::key_named(&v).is_some_and(|code| input::load_key(i, code))
        {
            eprintln!("goodjob: {key}: {v:?} is not a key");
        }
    }
}

/// What the keyboard's uses are called, in the order of `input::key_use_name`.
const KEY_LABELS: [&str; KEY_USES] = [
    "Move up", "Move down", "Move left", "Move right", "A button", "B button", "X button", "Y button", "L button", "R button", "ZL button", "ZR button",
    "Plus button", "Minus button", "Left stick press", "Right stick press", "Right stick up", "Right stick down", "Right stick left", "Right stick right",
    "D-pad up", "D-pad down", "D-pad left", "D-pad right",
];

pub fn value(row: Row) -> String {
    let on = |b: bool| if b { "On" } else { "Off" }.to_string();
    match row {
        Row::Fullscreen => on(settings::FULLSCREEN.on()),
        Row::Fps => match crate::fps() {
            30 => "30 (original)".into(),
            n => n.to_string(),
        },
        Row::Resolution => match settings::RES_SCALE.get() {
            1 => "1080p (original)".into(),
            2 => "4K (2x)".into(),
            n => format!("{}p ({n}x)", n * 1080),
        },
        Row::Textures => match settings::ANISOTROPY.get() {
            0 | 1 => "Original".into(),
            n => format!("{n}x"),
        },
        Row::Shadows => ["Original", "Sharper", "Sharpest"][SHADOWS.iter().position(|s| *s == settings::SHADOW_SCALE.get()).unwrap_or(1)].into(),
        Row::Contact => match settings::CONTACT_SHADING.get() {
            0 => "Off (original)".into(),
            50 => "Soft".into(),
            100 => "Strong".into(),
            n => format!("{n}%"),
        },
        Row::Picture => {
            let name = crate::PICTURES[crate::picture()].0;
            if crate::picture() == crate::started_picture() { name.into() } else { format!("{name} (next start)") }
        }
        Row::Shape => if settings::KEEP_ASPECT.on() { "Black bars" } else { "Stretched" }.into(),
        Row::Motion => if settings::FRAME_QUEUE.on() { "Smoothest" } else { "Less delay" }.into(),
        Row::ShowFps => on(crate::show_fps()),
        Row::Volume => format!("{}%", settings::VOLUME.get()),
        Row::Rumble => format!("{}%", settings::RUMBLE.get()),
        Row::Pictures => pictures::CHOICES[pictures::choice()].1.into(),
        Row::SwapAb => on(settings::SWAP_AB.on()),
        Row::DeadZone => format!("{}%", settings::DEAD_ZONE.get()),
        Row::Cores => {
            let name = if crate::one_per_core() { "One thread each" } else { "All threads" };
            if crate::one_per_core() == crate::started_one_per_core() { name.into() } else { format!("{name} (next start)") }
        }
        Row::Button(i) => source_name(input::source(i)).into(),
        Row::Key(i) => input::key_of(i).into(),
        _ => String::new(),
    }
}

pub fn label(row: Row) -> String {
    match row {
        Row::Section(page) => page.title(),
        Row::Fullscreen => "Fullscreen",
        Row::Fps => "Frame rate",
        Row::Resolution => "Resolution",
        Row::Textures => "Texture sharpness",
        Row::Shadows => "Shadows",
        Row::Contact => "Contact shading",
        Row::Picture => "Picture shape",
        Row::Shape => "Other window shapes",
        Row::Motion => "Motion",
        Row::ShowFps => "Show frame rate",
        Row::Volume => "Volume",
        Row::Rumble => "Rumble strength",
        Row::Pictures => "Button pictures",
        Row::SwapAb => "Swap A/B and X/Y",
        Row::DeadZone => "Stick dead zone",
        Row::Buttons => "Controller buttons",
        Row::Keys => "Keyboard keys",
        Row::Reset => "Reset controls to defaults",
        Row::Cores => "Processor cores",
        Row::Launcher => "Open launcher",
        Row::Link(0) => "Discord",
        Row::Link(_) => "Buy me a coffee",
        Row::Browse(_) => "Open in your browser",
        Row::Close => "Resume",
        Row::Back => "Back",
        Row::Exit => "Exit Game",
        Row::Stay => "Keep playing",
        Row::Leave => "Open the launcher",
        Row::Quit => "Exit Game",
        Row::Button(i) => KEY_LABELS[i + 4],
        Row::Key(i) => KEY_LABELS[i],
    }
    .into()
}

/// One line about the selected row: the help texts of recomp-hub.toml.
pub fn hint(row: Row) -> &'static str {
    match row {
        Row::Fullscreen => "Off plays in a window. F11 and Alt+Enter also switch.",
        Row::Fps => "30 is the Switch's. Higher needs a faster processor.",
        Row::Resolution => "Higher is sharper and needs a faster graphics card.",
        Row::Textures => "Clearer floors and walls seen at an angle.",
        Row::Shadows => "Cleaner shadow edges.",
        Row::Contact => "Soft darkening in corners and under objects.",
        Row::Picture => "21:9 and 32:9 show more at the sides. Applies at the next start.",
        Row::Shape => "When the window does not have the picture's shape.",
        Row::Motion => "Smoothest hides short hitches, one frame later.",
        Row::ShowFps => "In the top left corner.",
        Row::Volume => "Of the game's own loudness.",
        Row::Rumble => "Strength of the controller's vibration. 0% is off.",
        Row::Pictures => "Automatic follows the controller or keyboard you use.",
        Row::SwapAb => "On top of the buttons chosen below.",
        Row::DeadZone => "Raise it if the character moves on its own.",
        Row::Reset => "Buttons, keys, swapping and the dead zone.",
        Row::Cores => "One thread each can help processors with few cores. Applies at the next start.",
        Row::Launcher | Row::Leave => "Closes the game. A level that is not finished starts again.",
        Row::Quit | Row::Exit => "Closes the program. A level that is not finished starts again.",
        Row::Buttons | Row::Button(_) => "Select one, then press the button to use.",
        Row::Keys | Row::Key(_) => "Select one, then press the key to use.",
        _ => "",
    }
}

/// Every setting, as `goodjob.cfg` has it.
fn all_values() -> Vec<(String, String)> {
    let n = |s: &settings::Setting| s.get().to_string();
    let own = [
        ("fullscreen", n(&settings::FULLSCREEN)),
        ("fps", crate::fps().to_string()),
        ("resolution_scale", n(&settings::RES_SCALE)),
        ("picture", crate::PICTURES[crate::picture()].0.to_string()),
        ("keep_aspect", n(&settings::KEEP_ASPECT)),
        ("frame_queue", n(&settings::FRAME_QUEUE)),
        ("show_fps", (crate::show_fps() as u32).to_string()),
        ("anisotropy", n(&settings::ANISOTROPY)),
        ("shadows", n(&settings::SHADOW_SCALE)),
        ("contact_shading", n(&settings::CONTACT_SHADING)),
        ("volume", n(&settings::VOLUME)),
        ("rumble", n(&settings::RUMBLE)),
        ("button_pictures", pictures::CHOICES[pictures::choice()].0.to_string()),
        ("swap_ab", n(&settings::SWAP_AB)),
        ("dead_zone", n(&settings::DEAD_ZONE)),
        ("one_thread_per_core", (crate::one_per_core() as u32).to_string()),
    ];
    own.into_iter().map(|(k, v)| (k.to_string(), v)).chain(mapping_values()).collect()
}

/// Keys of older versions that `load_mapping` has turned into others.
const OLD_KEYS: &[&str] = &["buttons"];

fn save() {
    config::store(&all_values(), OLD_KEYS);
}

/// Writes the settings that are not in the file yet, as they are now.
pub fn complete_settings() {
    config::complete(&all_values(), OLD_KEYS);
}

fn toggle_fullscreen() {
    display::set_fullscreen(!settings::FULLSCREEN.on());
    config::store(&[("fullscreen".into(), settings::FULLSCREEN.get().to_string())], &[]);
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
        if !native {
            display::show_cursor(true);
        }
    }

    fn close(&mut self) {
        if self.page.take().is_some() {
            self.draining = true;
            self.choosing = None;
            self.version += 1;
            if !self.native {
                display::show_cursor(false);
            }
            save();
        }
    }

    fn go(&mut self, page: Page, row: Row) {
        self.page = Some(page);
        self.cursor = page.rows(self.native).iter().position(|r| *r == row).unwrap_or(0);
    }

    fn back(&mut self) {
        match self.page {
            Some(Page::Buttons) => self.go(Page::Controls, Row::Buttons),
            Some(Page::Keys) => self.go(Page::Controls, Row::Keys),
            Some(Page::Main) | None => self.close(),
            // Opened from the game's own "Exit Game" row.
            Some(Page::Exit) if self.native => self.close(),
            Some(page) => self.go(Page::Main, page.section()),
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
            // From the list at the side to the page beside it.
            Press::Right if !self.native && matches!(row, Row::Section(_)) => self.accept(row),
            Press::Left => change(row, -1, false),
            Press::Right => change(row, 1, false),
            Press::Back => self.back(),
            Press::Accept => self.accept(row),
        }
    }

    fn accept(&mut self, row: Row) {
        match row {
            Row::Section(page) => self.go(page, page.rows(self.native)[0]),
            Row::Buttons => self.go(Page::Buttons, Row::Button(0)),
            Row::Keys => self.go(Page::Keys, Row::Key(0)),
            Row::Link(i) => self.go(Page::Link(i), Row::Back),
            Row::Browse(i) => launcher::browse(LINKS[i].url),
            Row::Close => self.close(),
            Row::Back => self.back(),
            Row::Launcher => self.go(Page::Launcher, Row::Stay),
            Row::Exit => self.go(Page::Exit, Row::Stay),
            Row::Stay => self.close(),
            Row::Leave | Row::Quit => {
                self.close();
                self.quit = true;
                self.launcher = row == Row::Leave;
            }
            Row::Button(i) => {
                input::take_pressed();
                self.choosing = Some((Choosing::Button(i), Instant::now(), false));
            }
            Row::Key(i) => self.choosing = Some((Choosing::Key(i), Instant::now(), false)),
            _ => change(row, 1, true),
        }
    }

    fn mouse(&mut self, m: Mouse) {
        let Some(page) = self.page.filter(|_| !self.native) else { return };
        if let Mouse::Move(x, y) = m {
            self.mouse = (x, y);
        }
        if self.choosing.is_some() {
            // A click gives up choosing.
            if m == Mouse::Press(true) {
                self.choosing = None;
                self.version += 1;
            }
            return;
        }
        let at = look::place(page, self.cursor, self.window.0, self.window.1, self.mouse);
        match (m, at) {
            (Mouse::Move(..), Some(Place::Row(i, _))) if i != self.cursor && !(page == Page::Main) => {
                self.cursor = i;
                self.version += 1;
            }
            (Mouse::Move(..), Some(Place::Side(i))) if i != self.cursor && page == Page::Main => {
                self.cursor = i;
                self.version += 1;
            }
            (Mouse::Press(true), Some(Place::Side(i))) => {
                let row = Page::Main.rows(false)[i];
                self.page = Some(Page::Main);
                self.cursor = i;
                self.version += 1;
                self.accept(row);
            }
            (Mouse::Press(true), Some(Place::Row(i, by))) => {
                // Beside the list the page of the selected section shows: a click goes there.
                if page == Page::Main
                    && let Row::Section(p) = page.rows(false)[self.cursor]
                {
                    self.page = Some(p);
                }
                self.cursor = i;
                self.press(match by {
                    -1 => Press::Left,
                    1 => Press::Right,
                    _ => Press::Accept,
                });
            }
            (Mouse::Wheel(lines), _) if lines != 0.0 => {
                let last = page.rows(false).len() - 1;
                self.cursor = if lines > 0.0 { self.cursor.saturating_sub(1) } else { (self.cursor + 1).min(last) };
                self.version += 1;
            }
            _ => {}
        }
    }

    /// A key pressed while the menu is open; the keys here work whatever is chosen for the game.
    fn key(&mut self, code: KeyCode, repeat: bool) -> bool {
        if let Some((Choosing::Key(i), ..)) = self.choosing {
            if !repeat && (code == KeyCode::Escape || input::set_key(i, code)) {
                self.choosing = None;
                self.version += 1;
            }
            return true;
        }
        let press = match code {
            KeyCode::ArrowUp => Press::Up,
            KeyCode::ArrowDown => Press::Down,
            KeyCode::ArrowLeft => Press::Left,
            KeyCode::ArrowRight => Press::Right,
            KeyCode::Enter | KeyCode::NumpadEnter | KeyCode::Space if !repeat => Press::Accept,
            KeyCode::Escape | KeyCode::Backspace if !repeat => Press::Back,
            KeyCode::Enter | KeyCode::NumpadEnter | KeyCode::Space | KeyCode::Escape | KeyCode::Backspace => return true,
            _ => return false,
        };
        if self.choosing.take().is_some() {
            self.version += 1;
        } else {
            self.press(press);
        }
        true
    }

    /// Chooses a button: the accepting press must be over first.
    fn choose(&mut self, s: &PadState) {
        let Some((what, since, ready)) = self.choosing.as_mut() else { return };
        let (what, since) = (*what, *since);
        let mut pressed = input::take_pressed();
        if !*ready {
            *ready = s.buttons == 0;
            pressed = 0;
        }
        let from = input::MAPPABLE.iter().position(|b| pressed & b != 0);
        match (what, from) {
            (Choosing::Button(i), Some(from)) => input::set_source(i, from),
            // A controller gives up choosing a key; else it takes one (`key`), or ends after a while.
            (Choosing::Key(_), Some(_)) => {}
            _ if since.elapsed() < Duration::from_secs(6) => return,
            _ => {}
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
            let now = presses(s);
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
        Row::Cores => crate::set_one_per_core(!crate::one_per_core()),
        Row::Reset if wrap => {
            settings::SWAP_AB.set(0);
            settings::DEAD_ZONE.set(20);
            input::reset_mapping();
            input::reset_keys();
        }
        _ => {}
    }
}

pub fn controls(p: &Process, s: &PadState) -> bool {
    let (ours, quit, open) = with(|m| (m.controls(s), std::mem::take(&mut m.quit), std::mem::take(&mut m.launcher)));
    if quit && (!open || launcher::open()) {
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
        _ if m.page.is_some() && pressed => m.key(code, repeat),
        KeyCode::Escape => true,
        _ => false,
    })
}

pub fn mouse(_p: &Process, m: Mouse) {
    with(|menu| menu.mouse(m));
}

const WAITING: &str = "Press one...";

fn waits(row: Row, choosing: Option<(Choosing, Instant, bool)>) -> bool {
    match (row, choosing.map(|c| c.0)) {
        (Row::Button(k), Some(Choosing::Button(c))) | (Row::Key(k), Some(Choosing::Key(c))) => k == c,
        _ => false,
    }
}

/// Left and right change the row's value.
pub fn changes(row: Row) -> bool {
    !value(row).is_empty() && !matches!(row, Row::Button(_) | Row::Key(_))
}

/// The open page, if it belongs in the game's Settings screen.
pub fn view() -> Option<View> {
    with(|m| {
        let page = m.page.filter(|_| m.native)?;
        let rows = page.rows(true);
        let rows = rows.iter().map(|&row| {
            let waiting = waits(row, m.choosing);
            let value = if waiting { WAITING.into() } else { value(row) };
            ViewRow { label: native_label(row), arrows: changes(row), value }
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
        Row::Rumble => "Rumble".into(),
        Row::ShowFps => "Show fps".into(),
        Row::Close => "Back".into(),
        Row::Textures => "Textures".into(),
        Row::Shape => "Other windows".into(),
        Row::SwapAb => "Swap A/B, X/Y".into(),
        Row::DeadZone => "Dead zone".into(),
        Row::Buttons => "Buttons".into(),
        Row::Keys => "Keyboard".into(),
        Row::Reset => "Reset controls".into(),
        Row::Cores => "Processor".into(),
        Row::Leave => "Open launcher".into(),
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
        let waiting = page.rows(false).iter().position(|r| waits(*r, m.choosing));
        let o = Arc::new(look::draw(page, m.cursor, waiting.map(|i| (i, WAITING)), width, height));
        m.window = (width, height);
        m.drawn = Some((m.version, width, height, o.clone()));
        Some(o)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGES: [Page; 12] = [
        Page::Main, Page::Display, Page::Graphics, Page::Audio, Page::Controls, Page::Game, Page::Buttons, Page::Keys, Page::Link(0), Page::Link(1), Page::Launcher,
        Page::Exit,
    ];

    /// One test for everything that changes the runtime's settings: tests run at the same time.
    #[test]
    fn saved_buttons_and_keys_load_again() {
        let load = |saved: &[(String, String)]| load_mapping(|k| saved.iter().find(|(key, _)| key == k).map(|v| v.1.clone()));
        // Three buttons in a ring, the case where one assignment moves another.
        for (i, from) in [(0, 4), (4, 1), (1, 0)] {
            input::set_mapping(i, from);
        }
        assert!(input::set_key(4, KeyCode::Space));
        let saved = mapping_values();
        for (k, v) in [("pad_a", "l"), ("pad_b", "a"), ("pad_l", "b"), ("pad_x", "x"), ("key_a", "Space"), ("key_up", "W")] {
            assert!(saved.contains(&(k.into(), v.into())), "{k}: {saved:?}");
        }
        input::reset_mapping();
        input::reset_keys();
        load(&saved);
        assert_eq!(mapping_values(), saved);
        input::reset_mapping();
        input::reset_keys();
        // The one line of older versions, and words that mean nothing.
        load(&[("buttons".into(), "a:l l:a".into()), ("pad_x".into(), "nose".into()), ("key_a".into(), "nose".into())]);
        assert_eq!((input::mapping(0), input::mapping(4), input::mapping(2), input::key_of(4)), (4, 0, 2, "Z"));
        input::reset_mapping();
    }

    /// The launcher shows the same names, help texts and choices, and starts from the same values.
    #[test]
    fn the_launcher_has_the_same_settings() {
        let manifest = include_str!("../../recomp-hub.toml");
        let part = |id: &str| {
            let from = manifest.find(&format!("[[options.categories.rows]]\nid = \"{id}\"\n")).unwrap_or_else(|| panic!("{id} is missing"));
            manifest[from..].split("\n[[options.").next().unwrap()
        };
        let rows = [DISPLAY, GRAPHICS, &[Row::Volume], CONTROLS, &[Row::Cores]].concat();
        let rows = rows.into_iter().filter(|r| !matches!(r, Row::Buttons | Row::Keys | Row::Reset));
        let keys: Vec<String> = all_values().into_iter().map(|(k, _)| k).collect();
        assert_eq!(manifest.matches("[[options.categories.rows]]").count(), keys.len());
        for (row, key) in rows.zip(&keys) {
            let part = part(key);
            for line in [format!("label = \"{}\"", label(row)), format!("help = \"{}\"", hint(row))] {
                assert!(part.contains(&line), "{key}: {line}");
            }
            // `load` starts these two differently from the runtime.
            let value = match key.as_str() {
                "keep_aspect" | "frame_queue" => "1".into(),
                _ => all_values().into_iter().find(|(k, _)| k == key).unwrap().1,
            };
            if part.contains("choices = [") {
                let id: String = value.to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect();
                assert!(part.contains(&format!("default = \"{id}\"")), "{key}={value}");
                assert!(part.contains(&format!("{key} = \"{value}\"")), "{key}={value}");
            } else {
                assert!(part.contains(&format!("default = \"{value}\"")), "{key}={value}");
            }
        }
        for i in 0..KEYS.len() {
            assert!(part(&format!("pad_{}", KEYS[i])).contains(&format!("label = \"{}\"", label(Row::Button(i)))));
        }
        for i in 0..KEY_USES {
            assert!(part(&format!("key_{}", input::key_use_name(i))).contains(&format!("label = \"{}\"", label(Row::Key(i)))));
        }
    }

    #[test]
    fn leaving_needs_a_second_choice() {
        for native in [false, true] {
            assert_eq!(Page::Exit.rows(native), [Row::Stay, Row::Quit]);
            assert_eq!(Page::Launcher.rows(native), [Row::Stay, Row::Leave]);
            assert_eq!(Page::Main.rows(native).contains(&Row::Exit), !native);
        }
        for i in 0..LINKS.len() {
            assert_eq!(Page::Link(i).rows(false)[0], Row::Back, "the address shows before anything opens");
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
        for (w, h) in [(320, 180), (640, 480), (1280, 720), (3840, 1600), (3840, 2160)] {
            for page in PAGES {
                let started = Instant::now();
                let last = page.rows(false).len() - 1;
                for cursor in [0, last] {
                    let o = look::draw(page, cursor, None, w, h);
                    assert!(o.x + o.width <= w && o.y + o.height <= h, "{page:?} {w}x{h}");
                    assert_eq!(o.pixels.len(), (o.width * o.height) as usize);
                    // Every pixel under the mouse finds the row that is drawn there, the selected one too.
                    let hit = (0..h).step_by((h / 90) as usize).any(|y| {
                        let at = |x: u32| look::place(page, cursor, w, h, (x as f64, y as f64));
                        (0..w).step_by((w / 80) as usize).any(|x| at(x) == Some(if page == Page::Main { Place::Side(cursor) } else { Place::Row(cursor, 0) }))
                    });
                    assert!(hit, "{page:?} {cursor} {w}x{h}");
                }
                println!("{page:?} {w}x{h}: {:?}", started.elapsed() / 2);
                // GOODJOB_PAGES=<folder>: the pages as raw pictures, to look at.
                if let Some(dir) = std::env::var_os("GOODJOB_PAGES").filter(|_| (w, h) == (1280, 720)) {
                    let o = look::draw(page, last.min(1), None, w, h);
                    let name = format!("{page:?}-{}x{}.bgra", o.width, o.height).replace(['(', ')'], "");
                    std::fs::write(std::path::Path::new(&dir).join(name), o.pixels.iter().flat_map(|p| (p | 0xff00_0000).to_le_bytes()).collect::<Vec<u8>>()).unwrap();
                }
            }
        }
    }
}
