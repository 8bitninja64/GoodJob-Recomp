//! The button pictures of the game's screens (menus and the prompts in the levels) as those of the controller in
//! use. The game has four neutral ones; each `Image` that shows one gets a picture from `badge.rs` laid over it
//! (`overrideSprite`), so the game's own comes back when that is taken away.
//!
//! `patches/goodjob.words` reports every `Image` that appears or disappears; the list only holds visible ones,
//! whose components Unity keeps alive. Pictures are made and changed once per frame, on the game's main thread.

use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU8, Ordering::Relaxed};

use kirikae_rt::cpu::Cpu;
use kirikae_rt::games;
use kirikae_rt::input::{self, Family};

use crate::badge::{self, Image, badge};
use crate::native::Game;

/// The game's functions, as offsets in `main` (version 1.0.0).
mod at {
    pub const ANCHORED: u64 = 0x73fd40;
    pub const APPLY: u64 = 0x1a6c9f0;
    pub const EULER: u64 = 0x1a70830;
    pub const HANDLE: u64 = 0x10509f0;
    pub const HIDE_FLAGS: u64 = 0x6f98b0;
    pub const INSTANCE_ID: u64 = 0x6fb8a0;
    pub const LOAD_TEXTURE: u64 = 0x1a6c620;
    pub const METADATA: u64 = 0xb4a1d0;
    pub const NAME: u64 = 0x6f63d0;
    pub const NEW_OBJECT: u64 = 0xb905b0;
    pub const NEW_SPRITE: u64 = 0x757260;
    pub const NEW_TEXTURE: u64 = 0x1a6a6b0;
    pub const OVERRIDE_SPRITE: u64 = 0x5014b0;
    pub const SIZE: u64 = 0x73ff30;
    pub const TRANSFORM: u64 = 0x6148f0;
}

/// Pointers to the number of a method that uses `Texture2D`, and to the class once that method is prepared.
const TEXTURE_USER: u64 = 0x4a4e8a0;
const TEXTURE_CLASS: u64 = 0x49a9918;
/// Field of an `Image`: the game's picture.
const SPRITE: u64 = 0xb0;

const NAVY: u32 = 0x1a1433;

/// `button_pictures` in `goodjob.cfg`: an entry of `CHOICES`.
static CHOICE: AtomicU8 = AtomicU8::new(0);

/// Names in `goodjob.cfg` and in the menus.
pub const CHOICES: [(&str, &str); 6] =
    [("auto", "Automatic"), ("xbox", "Xbox"), ("playstation", "PlayStation"), ("nintendo", "Nintendo"), ("keyboard", "Keyboard"), ("original", "Original")];

pub fn choice() -> usize {
    CHOICE.load(Relaxed) as usize
}

pub fn set_choice(i: usize) {
    CHOICE.store(i.min(CHOICES.len() - 1) as u8, Relaxed);
}

/// Whose buttons to show, `None` for the game's own pictures.
fn family() -> Option<Family> {
    match CHOICES[choice()].0 {
        "auto" => Some(input::family()),
        name => Family::named(name),
    }
}

/// What an image of the game stands for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Role {
    /// One button of the diamond, by how the picture is turned.
    Menu,
    /// "Continue" and "Hold to skip".
    Confirm,
    Stick,
    Shoulders,
    /// A prompt in a level: the button, the same while it is to be held, and the ring that fills then.
    Press,
    Hold,
    Progress,
    /// The other three buttons of a prompt's diamond.
    Rest,
}

fn role(sprite: &str, object: &str) -> Option<Role> {
    Some(match sprite {
        "controlsButtons" => Role::Menu,
        "wrkr_icon_continue" => Role::Confirm,
        "controlsJoystick" => Role::Stick,
        "PromptShoulderButtons" => Role::Shoulders,
        "PromptPress" => Role::Press,
        "PromptHoldBG" => Role::Hold,
        "PromptInActive" if object == "Fill" => Role::Progress,
        "PromptInActive" => Role::Rest,
        _ => return None,
    })
}

/// A picture to make: the same one is made once.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Picture {
    /// A button, turned counterclockwise by quarters because the game's image is turned the other way.
    Button(badge::Badge, usize),
    Shoulders(badge::Badge, badge::Badge),
    Hold(badge::Badge),
    Ring,
    Nothing,
    Keys([&'static str; 4]),
}

impl Picture {
    fn draw(self) -> Image {
        let square = || Image::new(128, 128);
        match self {
            Picture::Button(b, quarters) => {
                let mut i = square();
                i.badge(b, 64.0, 64.0, 124.0);
                i.turned(quarters)
            }
            Picture::Shoulders(l, r) => {
                let mut i = Image::new(328, 132);
                i.badge(l, 80.0, 66.0, 128.0);
                i.badge(r, 248.0, 66.0, 128.0);
                i
            }
            Picture::Hold(b) => {
                let mut i = square();
                i.ring(NAVY, 0.6, 57.0, 10.0);
                i.badge(b, 64.0, 64.0, 98.0);
                i
            }
            Picture::Ring => {
                let mut i = square();
                i.ring(0xff_ffff, 1.0, 57.0, 10.0);
                i
            }
            Picture::Nothing => Image::new(4, 4),
            Picture::Keys(k) => badge::movement_keys(k),
        }
    }

    /// The width the game's own picture has, in its units: lists take their spacing from it.
    fn width(self) -> f32 {
        match self {
            Picture::Shoulders(..) => 82.0,
            _ => 54.0,
        }
    }
}

fn picture(role: Role, family: Family, quarters: usize) -> Option<Picture> {
    let b = |button| badge(family, button);
    Some(match role {
        // The game's picture has its top button filled; turned left by quarters that is left, bottom, right.
        Role::Menu => Picture::Button(b([badge::X, badge::Y, badge::B, badge::A][quarters]), (4 - quarters) % 4),
        Role::Confirm | Role::Press => Picture::Button(b(badge::A), 0),
        Role::Stick if family == Family::Keyboard => Picture::Keys(badge::movement()),
        Role::Stick => return None,
        Role::Shoulders => Picture::Shoulders(b(badge::L), b(badge::R)),
        Role::Hold => Picture::Hold(b(badge::A)),
        Role::Progress => Picture::Ring,
        Role::Rest => Picture::Nothing,
    })
}

/// Size and place of a prompt's images: the game's, and ours in the middle of the diamond. The buttons that are
/// pressed and held are measured from their left edge, 10 to the right of the middle.
fn rect(role: Role, ours: bool) -> Option<(f32, f32)> {
    match (role, ours) {
        (Role::Press | Role::Hold | Role::Progress, false) => Some((34.0, 0.0)),
        (Role::Press, true) => Some((68.0, -44.0)),
        (Role::Hold, true) => Some((86.0, -53.0)),
        (Role::Progress, true) => Some((86.0, 0.0)),
        _ => None,
    }
}

#[derive(Default)]
struct State {
    /// Visible images: whether they were looked at since they appeared, and what they are.
    images: HashMap<u64, Option<Role>>,
    new: Vec<u64>,
    /// What the game's pictures are, by instance id.
    known: HashMap<u64, Option<Role>>,
    made: HashMap<Picture, u64>,
    /// What the images show now.
    shown: Option<(Family, [badge::Badge; 6])>,
    texture_class: u64,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);

impl Game<'_> {
    /// Calls with numbers in the floating-point registers.
    fn call_f(&mut self, at: u64, args: &[u64], floats: &[f32]) -> u64 {
        for (v, f) in self.c.v.iter_mut().zip(floats) {
            *v = [f.to_bits() as u64, 0];
        }
        self.call(at, args)
    }

    fn name(&mut self, object: u64) -> String {
        let s = self.call(at::NAME, &[object]);
        if s == 0 {
            return String::new();
        }
        let n = (self.c.ld32(s + 0x10)).min(64);
        String::from_utf16_lossy(&(0..n).map(|i| self.c.ld16(s + 0x14 + 2 * i) as u16).collect::<Vec<_>>())
    }

    /// Keeps an object from the garbage collector and from being unloaded with a level.
    fn keep(&mut self, object: u64) {
        const NORMAL: u64 = 2;
        const DONT_SAVE: u64 = 52;
        self.call(at::HANDLE, &[object, 0, NORMAL]);
        self.call(at::HIDE_FLAGS, &[object, DONT_SAVE]);
    }

    fn sprite(&mut self, s: &mut State, p: Picture) -> u64 {
        if let Some(&made) = s.made.get(&p) {
            return made;
        }
        const RGBA32: u64 = 4;
        let image = p.draw();
        let (w, h) = (image.width as u64, image.height as u64);
        let image = image.padded();
        if s.texture_class == 0 {
            let number = self.c.ld32(self.c.ld64(self.base + TEXTURE_USER));
            self.call(at::METADATA, &[number]);
            s.texture_class = self.c.ld64(self.c.ld64(self.base + TEXTURE_CLASS));
        }
        let texture = self.call(at::NEW_OBJECT, &[s.texture_class]);
        self.call(at::NEW_TEXTURE, &[texture, image.width as u64, image.height as u64, RGBA32, 1, 0]);
        self.keep(texture);
        let bytes = image.texture();
        // A string serves as memory of the game to hand the pixels over in.
        let buffer = self.buffer(bytes.len() as u64);
        for (i, b) in bytes.chunks_exact(4).enumerate() {
            self.c.st32(buffer + 4 * i as u64, u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as u64);
        }
        self.call(at::LOAD_TEXTURE, &[texture, buffer, bytes.len() as u64]);
        // Neither new smaller sizes (they are in the data) nor a copy to keep.
        self.call(at::APPLY, &[texture, 0, 1]);
        let (w, h) = (w as f32, h as f32);
        let sprite = self.call_f(at::NEW_SPRITE, &[texture, 0, 0], &[0.0, 0.0, w, h, 0.5, 0.5, 100.0 * w / p.width()]);
        self.keep(sprite);
        if std::env::var_os("GOODJOB_TRACE_PICTURES").is_some() {
            eprintln!("goodjob: picture {p:?}: {w}x{h} in {} bytes, texture {texture:#x}, sprite {sprite:#x}", bytes.len());
        }
        s.made.insert(p, sprite);
        sprite
    }

    fn role(&mut self, s: &mut State, image: u64) -> Option<Role> {
        let sprite = self.c.ld64(image + SPRITE);
        if sprite == 0 {
            return None;
        }
        let id = self.call(at::INSTANCE_ID, &[sprite]) as u32 as u64;
        let known = match s.known.get(&id) {
            Some(&r) => r,
            None => {
                let name = self.name(sprite);
                let r = role(&name, "");
                s.known.insert(id, r);
                r
            }
        };
        match known {
            Some(Role::Rest) => role("PromptInActive", &self.name(image)),
            r => r,
        }
    }

    fn dress(&mut self, s: &mut State, image: u64, role: Role, family: Option<Family>) {
        let t = self.call(at::TRANSFORM, &[image]);
        let quarters = if role == Role::Menu {
            self.call(at::EULER, &[t]);
            let z = f32::from_bits(self.c.v[2][0] as u32);
            (z / 90.0).round().rem_euclid(4.0) as usize
        } else {
            0
        };
        let sprite = match family.and_then(|f| picture(role, f, quarters)) {
            Some(p) => self.sprite(s, p),
            None => 0,
        };
        self.call(at::OVERRIDE_SPRITE, &[image, sprite]);
        if let Some((size, x)) = rect(role, sprite != 0) {
            self.call_f(at::SIZE, &[t], &[size, size]);
            self.call_f(at::ANCHORED, &[t], &[x, 0.0]);
        }
    }
}

/// An `Image` is about to appear or disappear.
pub fn seen(c: &Cpu, appears: bool) {
    let mut state = STATE.lock().unwrap();
    let s = state.get_or_insert_default();
    let image = c.x[0];
    if appears {
        s.new.push(image);
    } else {
        s.new.retain(|&i| i != image);
        s.images.remove(&image);
    }
}

/// Once per frame on the game's main thread.
pub fn frame(c: &mut Cpu, base: u64) {
    let family = family();
    let wanted = family.map(|f| (f, std::array::from_fn(|b| badge(f, b))));
    // Taken out meanwhile: nothing below makes images appear, but a lock held while the game runs could block it.
    let Some(mut s) = STATE.lock().unwrap().take() else { return };
    let changed = s.shown != wanted;
    if changed || !s.new.is_empty() {
        games::aside(c, |c| {
            let mut g = Game { c, base };
            let new = std::mem::take(&mut s.new);
            let mut todo: Vec<(u64, Role)> = if changed { s.images.iter().filter_map(|(&i, r)| r.map(|r| (i, r))).collect() } else { Vec::new() };
            for image in new {
                let role = g.role(&mut s, image);
                s.images.insert(image, role);
                todo.extend(role.map(|r| (image, r)));
            }
            for (image, role) in todo {
                g.dress(&mut s, image, role, family);
            }
        });
        s.shown = wanted;
    }
    let mut state = STATE.lock().unwrap();
    if let Some(other) = state.take() {
        s.new.extend(other.new);
    }
    *state = Some(s);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn images_of_the_game_are_recognised() {
        assert_eq!(role("controlsButtons", "Image"), Some(Role::Menu));
        assert_eq!(role("PromptInActive", "Fill"), Some(Role::Progress));
        assert_eq!(role("PromptInActive", "Top"), Some(Role::Rest));
        assert_eq!(role("iconPause", "Image"), None);
    }

    #[test]
    fn menu_buttons_follow_the_turn_and_stay_upright() {
        // The game turns "back" by 180 degrees and "confirm" by 270.
        let f = Family::Nintendo;
        assert_eq!(picture(Role::Menu, f, 2), Some(Picture::Button(badge(f, badge::B), 2)));
        assert_eq!(picture(Role::Menu, f, 3), Some(Picture::Button(badge(f, badge::A), 1)));
        assert_eq!(picture(Role::Stick, f, 0), None);
    }

    #[test]
    fn every_choice_has_a_meaning() {
        for (name, _) in CHOICES {
            assert_eq!(Family::named(name).is_none(), matches!(name, "auto" | "original"), "{name}");
        }
    }
}
