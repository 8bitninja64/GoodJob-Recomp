//! The settings inside the game's own Settings screen (main menu and pause menu): a row "Recomp Options" at the
//! end of the game's list opens a list that looks and moves like the game's, because it is made of copies of its
//! "Language" row. A row "Exit Game" below it opens such a list too, to confirm. What the rows are and do is `menu.rs`, the same as for F1.
//!
//! `patches/goodjob.words` puts calls into the game (`guest`): the window manager's update, every frame on the
//! game's main thread, and the Settings window showing and hiding. Only there may Unity be used. Two more tell
//! `pictures.rs` which images are visible.
//!
//! Pointers kept between frames are to components written in C#, which Unity keeps alive with their object; game
//! objects and transforms are looked up from them each time.

use std::sync::Mutex;
use std::sync::atomic::{AtomicU8, Ordering::Relaxed};

use kirikae_rt::cpu::Cpu;
use kirikae_rt::games;

use crate::menu::{self, Sound, View};
use crate::pictures;

/// The game's functions, as offsets in `main` (version 1.0.0).
mod at {
    pub const AUDIO_CONFIG: u64 = 0xae550;
    pub const CHILD: u64 = 0x1a74a80;
    pub const CHILD_COUNT: u64 = 0x1a74050;
    pub const CLONE: u64 = 0x6fd240;
    pub const COMPONENT: u64 = 0x6ddf30;
    pub const DESTROY: u64 = 0x6fd350;
    pub const FADE_LIST: u64 = 0x5a530;
    pub const FIND: u64 = 0x1a74390;
    pub const GAME_OBJECT: u64 = 0x614960;
    pub const INSTANCE_ID: u64 = 0x6fb8a0;
    pub const NAVIGATION: u64 = 0xb36f0;
    pub const NEW_STRING: u64 = 0x1440830;
    pub const OBJECT_TRANSFORM: u64 = 0x6dec60;
    pub const PLAY: u64 = 0x650c0;
    pub const SELECT: u64 = 0xaf390;
    pub const SELECTED: u64 = 0xb3ed0;
    pub const SET_ACTIVE: u64 = 0x6deeb0;
    pub const SET_NAME: u64 = 0x6fc120;
    pub const SET_TEXT: u64 = 0xc10;
    pub const SOUND_BACK: u64 = 0x2f8a0;
    pub const SOUND_MOVE: u64 = 0x2f880;
    pub const SOUND_SUBMIT: u64 = 0x2f860;
    pub const TRANSFORM: u64 = 0x6148f0;
    pub const TRANSLATE: u64 = 0x4140;
}

/// Field of a `TextGUI`: the key its words are looked up with; without one they stay as set.
const TEXT_KEY: u64 = 0xbd8;
/// Field of a `PopulateExplicitNavigation`: its neighbours are known.
const NAVIGATION_DONE: u64 = 0x38;

/// Rows on the screen at once; longer pages scroll.
const ROWS: usize = 7;

/// A copied row, by its components.
#[derive(Clone, Copy, Default)]
struct Row {
    body: u64,
    label: u64,
    value: u64,
    arrows: [u64; 2],
}

#[derive(Default)]
struct Screen {
    /// The Settings window these belong to, and whether it is open.
    window: u64,
    open: bool,
    /// The window's list changes with where it is opened (a level hides rows): look at it again.
    stale: bool,
    title: u64,
    /// The game's list and ours.
    lists: [u64; 2],
    /// Our rows in the game's list, as in `ENTRIES`, their objects' ids, and the one last selected.
    entries: [Row; 2],
    entry_ids: [u64; 2],
    used: usize,
    rows: Vec<Row>,
    /// The version of the menu that is shown, `None` while the game's list is.
    shown: Option<u64>,
}

static SCREEN: Mutex<Option<Screen>> = Mutex::new(None);
/// A row of ours in the game's list.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Entry {
    Options,
    Exit,
}

const ENTRIES: [(Entry, &str, &str); 2] = [(Entry::Options, "RecompOptions", "Recomp Options"), (Entry::Exit, "ExitGame", "Exit Game")];

/// Which of `ENTRIES` is the selected row, counted from 1; 0 for none.
static ON_ENTRY: AtomicU8 = AtomicU8::new(0);

pub fn on_entry() -> Option<Entry> {
    ENTRIES.get((ON_ENTRY.load(Relaxed) as usize).wrapping_sub(1)).map(|e| e.0)
}

/// The part of a page to show: its first row and how many.
fn visible(rows: usize, cursor: usize) -> (usize, usize) {
    let n = rows.min(ROWS);
    (cursor.saturating_sub(n / 2).min(rows - n), n)
}

pub struct Game<'a> {
    pub c: &'a mut Cpu,
    pub base: u64,
}

impl Game<'_> {
    pub fn call(&mut self, at: u64, args: &[u64]) -> u64 {
        // The last argument of a compiled C# method is a pointer it does not need.
        let mut a = [0; 8];
        a[..args.len()].copy_from_slice(args);
        games::call(self.c, self.base + at, &a)
    }

    /// Memory of the game that lasts until the garbage collector runs.
    pub fn buffer(&mut self, bytes: u64) -> u64 {
        self.call(at::NEW_STRING, &[bytes.div_ceil(2)]) + 0x14
    }

    fn string(&mut self, s: &str) -> u64 {
        let units: Vec<u16> = s.encode_utf16().collect();
        let p = self.call(at::NEW_STRING, &[units.len() as u64]);
        for (i, u) in units.iter().enumerate() {
            self.c.st16(p + 0x14 + 2 * i as u64, *u as u64);
        }
        p
    }

    /// A component of an object, 0 when it has none of that name.
    fn component(&mut self, object: u64, name: &str) -> u64 {
        let name = self.string(name);
        self.call(at::COMPONENT, &[object, name])
    }

    fn object(&mut self, component: u64) -> u64 {
        self.call(at::GAME_OBJECT, &[component])
    }

    fn find(&mut self, transform: u64, path: &str) -> u64 {
        let path = self.string(path);
        self.call(at::FIND, &[transform, path])
    }

    /// The component `name` of the object at `path` below `transform`.
    fn part(&mut self, transform: u64, path: &str, name: &str) -> Option<u64> {
        let t = self.find(transform, path);
        if t == 0 {
            return None;
        }
        let o = self.object(t);
        Some(self.component(o, name)).filter(|&c| c != 0)
    }

    fn show(&mut self, component: u64, on: bool) {
        let o = self.object(component);
        self.call(at::SET_ACTIVE, &[o, on as u64]);
    }

    fn words(&mut self, text: u64, words: &str) {
        let s = self.string(words);
        self.call(at::SET_TEXT, &[text, s]);
    }

    /// Copies an object, `name`d, to the end of `parent`.
    fn copy(&mut self, object: u64, parent: u64, name: &str) -> u64 {
        let o = self.call(at::CLONE, &[object, parent, 0]);
        let name = self.string(name);
        self.call(at::SET_NAME, &[o, name]);
        o
    }

    /// A row of ours: the language row without what makes it choose languages.
    fn row(&mut self, language: u64, list: u64, name: &str) -> Option<Row> {
        let o = self.copy(language, list, name);
        let chooser = self.component(o, "SelectLanguageGUI");
        if chooser != 0 {
            self.call(at::DESTROY, &[chooser]);
        }
        let t = self.call(at::OBJECT_TRANSFORM, &[o]);
        let row = Row {
            body: self.component(o, "PopulateExplicitNavigation"),
            label: self.part(t, "Text", "TextGUI")?,
            value: self.part(t, "ListText/OnText", "TextGUI")?,
            arrows: [self.part(t, "ListText/OnText/LeftIndicator", "Image")?, self.part(t, "ListText/OnText/RightIndicator", "Image")?],
        };
        for text in [row.label, row.value] {
            self.c.st64(text + TEXT_KEY, 0);
        }
        (row.body != 0).then_some(row)
    }

    fn fill(&mut self, row: Row, label: &str, value: &str, arrows: bool) {
        self.words(row.label, label);
        self.words(row.value, value);
        for a in row.arrows {
            self.show(a, arrows);
        }
    }

    fn build(&mut self, window: u64) -> Option<Screen> {
        let w = self.call(at::TRANSFORM, &[window]);
        let list = self.part(w, "MenuElements", "VerticalLayoutGroup")?;
        let language = self.find(w, "MenuElements/LanguageSelector");
        if language == 0 {
            return None;
        }
        let language = self.object(language);
        let title = self.part(w, "Header/SettingsText", "TextGUI")?;

        // Our list: a copy of the game's, whose own rows stay hidden, at the same place in the window.
        let list_object = self.object(list);
        let ours = self.copy(list_object, w, "RecompOptionsList");
        self.call(at::SET_ACTIVE, &[ours, 0]);
        let ours_transform = self.call(at::OBJECT_TRANSFORM, &[ours]);
        for i in 0..self.call(at::CHILD_COUNT, &[ours_transform]) as u32 as u64 {
            let child = self.call(at::CHILD, &[ours_transform, i]);
            self.show(child, false);
        }
        let rows = (0..ROWS).map(|i| self.row(language, ours_transform, &format!("Row{i}"))).collect::<Option<Vec<_>>>()?;
        let ours = self.component(ours, "VerticalLayoutGroup");

        let list_transform = self.call(at::TRANSFORM, &[list]);
        let mut entries = [Row::default(); 2];
        for (entry, (_, name, words)) in entries.iter_mut().zip(ENTRIES) {
            *entry = self.row(language, list_transform, name)?;
            self.show(entry.body, true);
            self.fill(*entry, words, "", false);
        }
        // The window fades its rows in and out from a list it made before these were there.
        let window_object = self.object(window);
        let fade = self.component(window_object, "VisibilityBroadcaster");
        if fade == 0 {
            return None;
        }
        self.call(at::FADE_LIST, &[fade]);
        let entry_ids = entries.map(|e| {
            let object = self.object(e.body);
            self.call(at::INSTANCE_ID, &[object]) as u32 as u64
        });
        Some(Screen { window, title, lists: [list, ours], entries, entry_ids, rows, ..Default::default() }).filter(|_| ours != 0)
    }

    /// Lets every row of the game's list find its neighbours again, now that there are more.
    fn connect(&mut self, list: u64) {
        let t = self.call(at::TRANSFORM, &[list]);
        let n = self.call(at::CHILD_COUNT, &[t]) as u32 as u64;
        let rows: Vec<u64> = (0..n)
            .map(|i| {
                let child = self.call(at::CHILD, &[t, i]);
                let o = self.object(child);
                self.component(o, "PopulateExplicitNavigation")
            })
            .filter(|&c| c != 0)
            .collect();
        for &r in &rows {
            self.c.st8(r + NAVIGATION_DONE, 0);
        }
        for &r in &rows {
            self.call(at::NAVIGATION, &[r]);
        }
    }

    fn play(&mut self, manager: u64, sound: Sound) {
        let config = self.call(at::AUDIO_CONFIG, &[manager]);
        let event = match sound {
            Sound::Move => at::SOUND_MOVE,
            Sound::Submit => at::SOUND_SUBMIT,
            Sound::Back => at::SOUND_BACK,
        };
        let event = self.call(event, &[config]);
        for v in &mut self.c.v[..3] {
            *v = [0; 2];
        }
        self.call(at::PLAY, &[event]);
    }

    fn select(&mut self, manager: u64, row: Row) {
        let o = self.object(row.body);
        self.call(at::SELECT, &[manager, o]);
    }

    fn show_page(&mut self, s: &mut Screen, manager: u64, view: &View) {
        let entering = s.shown.is_none();
        let (first, n) = visible(view.rows.len(), view.cursor);
        self.words(s.title, view.title);
        for (i, &row) in s.rows.iter().enumerate() {
            if i < n {
                let r = &view.rows[first + i];
                self.show(row.body, true);
                self.fill(row, &r.label, &r.value, r.arrows);
            } else {
                self.show(row.body, false);
            }
        }
        if entering {
            self.show(s.lists[1], true);
        }
        self.select(manager, s.rows[view.cursor - first]);
        if entering {
            self.show(s.lists[0], false);
        }
        s.shown = Some(view.version);
    }

    fn leave_page(&mut self, s: &mut Screen, manager: Option<u64>) {
        if s.shown.take().is_none() {
            return;
        }
        self.show(s.lists[0], true);
        if let Some(m) = manager {
            self.select(m, s.entries[s.used]);
        }
        self.show(s.lists[1], false);
        self.call(at::TRANSLATE, &[s.title]);
    }

    fn frame(&mut self, s: &mut Screen, manager: u64) {
        if s.stale {
            s.stale = false;
            self.connect(s.lists[0]);
        }
        match menu::view() {
            Some(view) => {
                if s.shown != Some(view.version) {
                    self.show_page(s, manager, &view);
                }
            }
            None => self.leave_page(s, Some(manager)),
        }
        if let Some(sound) = menu::take_sound() {
            self.play(manager, sound);
        }
        let selected = self.call(at::SELECTED, &[manager]);
        let entry = if s.shown.is_none() && selected != 0 {
            let id = self.call(at::INSTANCE_ID, &[selected]) as u32 as u64;
            s.entry_ids.iter().position(|e| *e == id)
        } else {
            None
        };
        if let Some(i) = entry {
            s.used = i;
        }
        ON_ENTRY.store(entry.map_or(0, |i| i as u8 + 1), Relaxed);
    }
}

/// `games::GameHooks::guest`: each call stands in place of `mov x1, xzr`.
pub fn guest(c: &mut Cpu, hook: u16) {
    static OFF: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if let 4 | 5 = hook {
        pictures::seen(c, hook == 4);
    } else if !*OFF.get_or_init(|| std::env::var("GOODJOB_NO_GAME_OPTIONS").is_ok_and(|v| v != "0")) {
        run(c, hook);
    }
    if hook == 1 && let Some(base) = c.process().module_base("main") {
        pictures::frame(c, base);
    }
    c.x[1] = 0;
}

fn run(c: &mut Cpu, hook: u16) {
    // Busy means one of our own calls below led back here.
    let Ok(mut screen) = SCREEN.try_lock() else { return };
    let s = screen.get_or_insert_default();
    if hook == 1 && !s.open {
        return;
    }
    let Some(base) = c.process().module_base("main") else { return };
    // The `this` of the update and the show function.
    let this = c.x[19];
    games::aside(c, |c| {
        let mut g = Game { c, base };
        match hook {
            1 => {
                if s.lists[0] == 0 {
                    let window = s.window;
                    match g.build(window) {
                        Some(new) => *s = Screen { open: true, stale: true, ..new },
                        None => {
                            eprintln!("goodjob: the game's Settings screen is not as expected; F1 still has every setting");
                            *s = Screen { window, ..Default::default() };
                            return;
                        }
                    }
                }
                g.frame(s, this);
            }
            2 => {
                if s.window != this {
                    *s = Screen { window: this, ..Default::default() };
                }
                (s.open, s.stale) = (true, true);
            }
            3 if s.open => {
                g.leave_page(s, None);
                s.open = false;
                ON_ENTRY.store(0, Relaxed);
                menu::leave_game_screen();
            }
            _ => {}
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cursor_is_always_on_the_screen() {
        for rows in 1..20 {
            for cursor in 0..rows {
                let (first, n) = visible(rows, cursor);
                assert!(n <= ROWS && first + n <= rows && (first..first + n).contains(&cursor), "{rows} {cursor}");
            }
        }
    }
}
