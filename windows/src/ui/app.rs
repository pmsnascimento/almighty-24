//! The whole game on one canvas: screens, taps, animation. Same screens and rules as the Android app.
use super::acc::{self, Slot};
use super::acc_say;
use super::art::{self, Act, Icon, Mood, Pose, BLUE, GREEN, ORANGE, RED};
use super::gfx::{color, Align, Fonts, Gfx, Rgb};
use crate::chirps::Kind;
use crate::content::{Cat, Content, Skin};
use crate::engine::difficulty;
use crate::engine::expr::Op;
use crate::engine::game::Game;
use crate::engine::generator::{Generator, Puzzle};
use crate::engine::hints::{self, Hint};
use crate::engine::rng::{clock_seed, Rng};
use crate::engine::solver;
use crate::engine::tabuada::{Question, Tabuada};
use crate::progress::Progress;
use std::f32::consts::PI;
use std::path::Path;
use std::sync::mpsc::{channel, Receiver};

/// Home, worlds, egg and collection screens.
mod menus;
/// Toast and dialog layers drawn over a screen.
mod overlays;
/// The puzzle screen and the win screen.
mod play;
/// Settings, about, parents and the update check.
mod settings;
/// Which sound and which words go with each moment.
mod sound;
/// The times-table screen.
mod tabuada;
/// Helpers for the picture tests.
mod testing;
/// The title bar of the window.
mod title;
/// The wardrobe, where cockatiels get dressed.
mod wardrobe;

const GAP: f32 = 12.0;
const BAR: f32 = 64.0;
/// Height of our own title bar (logical units).
const TB: f32 = 32.0;

/// How many different wardrobe tips exist.
const WARD_HINTS: i64 = 10;
/// When nobody touches the screen she thinks out loud this many times, then waits quietly (saves battery and ears).
const MAX_LONELY: u8 = 4;
const QUIET_AFTER: f32 = 90.0;
const MAX_LONELY_HOME: u8 = 5;
/// How long a caption stays on screen, in seconds: longer texts stay longer.
fn read_time(text: &str) -> f32 { (5.0 + 0.11 * text.chars().count() as f32).clamp(6.5, 13.0) }
/// Seconds after a line before she may say another one on her own after a move, so a child can finish reading.
/// Quiet time after a line was read, before the next remark of her own (a thought, a nudge) may start.
const SPEECH_PAUSE: f32 = 1.5;
/// Seconds the cockatiel celebrates before a new egg shows up.
const EGG_DELAY: f32 = 5.5;

/// The colors of one theme.
#[derive(Clone, Copy)]
struct Cols { bg: Rgb, card: Rgb, border: Rgb, text: Rgb, sub: Rgb, bubble: Rgb, slot: Rgb }

const LIGHT: Cols = Cols { bg: [255, 255, 255], card: [0xF1, 0xF2, 0xF5], border: [0xDD, 0xE0, 0xE6], text: [0x1B, 0x1E, 0x24], sub: [0x5B, 0x62, 0x70], bubble: [0xFF, 0xF1, 0xC2], slot: [0xE6, 0xE8, 0xEC] };
const DARK: Cols = Cols { bg: [0x0F, 0x11, 0x15], card: [0x1B, 0x1E, 0x24], border: [0x2A, 0x2E, 0x37], text: [0xE6, 0xE8, 0xEB], sub: [0x9A, 0xA1, 0xAC], bubble: [0x3A, 0x34, 0x22], slot: [0x15, 0x17, 0x1C] };
const AMOLED: Cols = Cols { bg: [0, 0, 0], card: [0x11, 0x13, 0x17], border: [0x24, 0x27, 0x2E], text: [0xE6, 0xE8, 0xEB], sub: [0x9A, 0xA1, 0xAC], bubble: [0x2A, 0x25, 0x18], slot: [0x08, 0x09, 0x0B] };

/// The screens of the game. A screen is chosen with `go`.
#[derive(Clone, PartialEq, Debug)]
pub enum Screen { Home, Worlds, Egg(i64, usize), Play { tier: i64, level: usize, seed: i64 }, Parents, Collection, Wardrobe, Settings, Tabuada, About }

/// Everything a tap can do. Each tappable area stores one of these.
#[derive(Clone)]
enum Do {
    Go(Screen), Back, Card(usize), Op(usize), Undo, Restart, Help, Solution, CloseDialog, Noop, Answer(usize), AskAgain, Theme(u8), Lang(u8), Gender(bool), Hand(bool), Haptics(u8), Repeat, Nudges(bool), Size(u8), WearAcc(u8), LockedAcc, OpenGift(u8), OpenEgg(i64, usize), CloseEgg, OpenUpdate, PutOn(u8), TapEgg, TapGift, WardSkin(i32), WardSlot(usize), WardSpecial, Strip,
    Solutions(bool), StartTier(i64), ResetAsk, ResetDo, UnlockAsk, UnlockDo, Gate(i64), Pick(String), Next, Practice, TabPick(usize), PlayNow, FreePlay, ChooseMascot,
    Check, Install, AutoUpdate(bool), Open(String), ToggleMute, PetTap, PetHold,
}

/// Where the update check stands now.
#[derive(Clone, PartialEq)]
enum Upd { Idle, Checking, UpToDate, Failed, Found(crate::update::Info), Installing, InstallFailed }
/// A message from the update thread back to the app.
enum UpdMsg { Checked(Result<Option<crate::update::Info>, String>), Installed(Result<std::path::PathBuf, String>) }

/// What is under the pointer in the title bar.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Title { None, Drag, Min, Max, Close }

/// A tappable rectangle with the action for a tap and an optional action for a long press.
struct Hit { x: f32, y: f32, w: f32, h: f32, act: Do, long: Option<Do> }

/// The box shown over a screen, if any.
enum Dialog { None, Unlock, Gift { id: u8, wrap: usize, taps: u32, need: u32, tap_at: f32, open_at: f32 }, Tabuada { tab: Tabuada, q: Question, result: Option<bool>, practice: bool }, Solution(String), Reset, Update }

/// The random small acts of one mascot (smile, hop, sing...) and the timing between them.
struct Anim { act: Act, start: f32, hold: f32, next: f32, hop0: f32, tilt: f32, last: f32, mood: Mood, voice: Option<Act> }

/// Choosing and timing the acts.
impl Anim {
    /// A new animation state that waits for its first act.
    fn new() -> Anim { Anim { act: Act::Smile, start: -10.0, hold: 0.4, next: 2.0, hop0: -10.0, tilt: 0.0, last: 0.0, mood: Mood::Idle, voice: None } }
    /// The pose for this moment. It picks a new random act when the last one is over.
    fn pose(&mut self, now: f32, mood: Mood, rng: &mut Rng, ready: bool) -> Pose {
        if mood != self.mood { if mood == Mood::Good { self.hop0 = now; } self.mood = mood; }
        let dt = (now - self.last).clamp(0.0, 0.2);
        self.last = now;
        let target = if mood == Mood::Curious { 12.0 } else { 0.0 };
        self.tilt += (target - self.tilt) * (dt * 9.0).min(1.0);
        let e = now - self.start;
        let a = if e < 0.42 { e / 0.42 } else if e < 0.42 + self.hold { 1.0 } else if e < 0.84 + self.hold { 1.0 - (e - 0.42 - self.hold) / 0.42 } else { 0.0 };
        if a == 0.0 && now >= self.next && e >= 0.84 + self.hold {
            let list = Act::for_mood(mood);
            self.act = list[rng.below(list.len() as i64) as usize];
            // Acts with a sound (and music notes) are not picked too often: she is lively, not noisy.
            if !ready && self.act.has_voice() {
                let quiet: Vec<Act> = list.iter().copied().filter(|a| !a.has_voice()).collect();
                self.act = quiet[rng.below(quiet.len() as i64) as usize];
            }
            self.voice = Some(self.act);
            self.start = now;
            self.hold = if self.act.is_long() { 1.5 + rng.below(800) as f32 / 1000.0 } else { 0.45 + rng.below(650) as f32 / 1000.0 };
            self.next = now + 0.84 + self.hold + 1.0 + rng.below(1400) as f32 / 1000.0;
        }
        let cheer = (1.0 - (now / 0.84 * 2.0 * PI).cos()) / 2.0;
        let hop = ((now - self.hop0) / 0.52).clamp(0.0, 1.0);
        Pose { mood, act: self.act, a, loop_t: (now % 3.6) / 3.6, hop, cheer, tilt: self.tilt, male: false, dress: [0; 4] }
    }
    /// Makes the mascot hop now.
    fn hop_now(&mut self, now: f32) { self.hop0 = now; }
    /// Starts an act right now (a reaction to what the player did).
    fn cue(&mut self, act: Act, now: f32, rng: &mut Rng) {
        self.act = act;
        self.start = now;
        self.hold = if act.is_long() { 1.5 + rng.below(800) as f32 / 1000.0 } else { 0.45 + rng.below(650) as f32 / 1000.0 };
        self.next = now + 0.84 + self.hold + 1.0 + rng.below(1400) as f32 / 1000.0;
    }
}

/// The state of the puzzle screen: the game, the selection, the mascot, the words she says and the hatching.
struct Play {
    tier: i64, level: usize, game: Game, puzzle: Puzzle, sel_a: Option<usize>, sel_op: Option<usize>, hint: Option<Hint>, helps: u8,
    ops: [usize; 4], say: String, last_say: String, say_at: f32, last_input: f32, thought: Option<String>, thought_at: f32, mood: Mood, won: bool, reward: Option<Skin>, won_at: f32, anim: Anim, party: usize, extra: u8, idea: bool,
    /// Hatching: the player taps the egg until it opens (5 to 12 taps).
    taps: u32, taps_need: u32, tap_at: f32, hatch_at: f32, peeped: bool, chosen_at: f32, lonely: u8,
}

/// A full egg that is being opened from the levels list.
struct EggOv { tier: i64, egg: usize, skin: Skin, taps: u32, taps_need: u32, tap_at: f32, hatch_at: f32, chosen_at: f32, peeped: bool, party: usize }

/// The state of the times-table screen.
struct TabState { tab: Tabuada, q: Question, picked: Option<usize>, picked_at: f32, text: String, text_at: f32, mood: Mood, anim: Anim, streak: u32, thought: Option<String>, thought_at: f32, last_input: f32, total: u32, next_think: f32, party: Option<(usize, f32)>, idea: bool, acc_run: u32, acc_goal: u32, lonely: u8 }

/// The wardrobe: who is being dressed, which place on the body is open, and what she says about it.
struct Ward { skin: String, slot: usize, special: bool, text: String, text_at: f32, anim: Anim, hint_at: f32, last_hint: usize, given: u8 }

/// The parents question: two numbers, the answer options and whether it was answered.
struct ParentsState { a: i64, b: i64, options: Vec<i64>, open: bool }

/// The whole app: content, progress, the current screen and everything the screens need.
/// /// The shell (window or web page) calls the methods of `App` and shows the picture it renders.
pub struct App {
    pub content: Content,
    pub progress: Progress,
    gfx: Gfx,
    system_dark: bool,
    system_lang: String,
    version: String,
    pub screen: Screen,
    hits: Vec<Hit>,
    scroll: f32,
    scroll_max: f32,
    play: Option<Play>,
    egg_ov: Option<EggOv>,
    dialog: Dialog,
    parents: ParentsState,
    tabuada: Option<TabState>,
    rng: Rng,
    recent: Vec<(Cat, usize)>,
    home_anim: Anim,
    press: Option<(f32, f32, f32)>,
    now: f32,
    lw: f32,
    lh: f32,
    pub quit: bool,
    upd: Upd,
    upd_rx: Option<Receiver<UpdMsg>>,
    /// Set by the shell when the window is maximised.
    pub maximized: bool,
    hover: Title,
    tb_px: u32,
    /// The browser version: no title bar of our own and no program updates (the page updates itself).
    web: bool,
    canvas: tiny_skia::Pixmap,
    /// A web page the shell should open.
    pub open_url: Option<String>,
    /// A sound the shell should play: the kind and a seed.
    pending_sound: Option<(Kind, i64)>,
    /// The vibration waiting for the shell (strengths per 20 ms, before the level is applied).
    pending_buzz: Vec<u8>,
    last_song: f32,
    busy_until: f32,
    busy_prio: u8,
    home_chirp_at: f32,
    mascot_rect: (f32, f32, f32),
    /// True when the window is wide: the game goes on one side and the cockatiel on the other.
    wide: bool,
    /// True when the screen drew its own block in the free side this frame.
    side_drawn: bool,
    pet_walk: f32,
    pet_last: f32,
    pet_pos: Option<(f32, f32)>,
    last_tap: f32,
    ward: Ward,
    toast: Option<(String, f32)>,
    /// How many times she chirped on the home screen with nobody touching it. She goes quiet after a few.
    home_idle: u8,
    /// When the player last touched the screen. After a minute and a half of nothing she stops singing on her own.
    last_touch: f32,
}

/// Creating the app, input, navigation and drawing helpers.
impl App {
    /// Opens the app with the progress stored in `dir`. Returns None when the fonts or the content cannot be loaded.
    pub fn new(dir: &Path, system_dark: bool, system_lang: &str, version: &str) -> Option<App> {
        let content = Content::base();
        let _ = std::fs::create_dir_all(dir);
        let progress = Progress::open(dir, &content);
        let fonts = Fonts::load()?;
        Some(Self::build(content, progress, fonts, system_dark, system_lang, version))
    }

    /// The browser version: the page gives the fonts and the stored progress, and keeps the data when `take_save` has some.
    pub fn new_web(stored: Option<&str>, fonts: Fonts, system_dark: bool, system_lang: &str, version: &str) -> App {
        let content = Content::base();
        let progress = Progress::open_mem(stored, &content);
        let mut app = Self::build(content, progress, fonts, system_dark, system_lang, version);
        app.web = true;
        app
    }

    /// The progress text to store, when it changed.
    pub fn take_save(&self) -> Option<String> { self.progress.take_dirty() }

    /// Puts all the parts together in a new app with its start state.
    fn build(content: Content, progress: Progress, fonts: Fonts, system_dark: bool, system_lang: &str, version: &str) -> App {
        let mut rng = Rng::new(clock_seed());
        let gate = Self::gate(&mut rng);
        let ward = Ward { skin: progress.selected_skin.clone(), slot: 0, special: false, text: String::new(), text_at: -100.0, anim: Anim::new(), hint_at: 1e9, last_hint: 99, given: 0 };
        App {
            content, progress, gfx: Gfx::new(520, 900, fonts), system_dark, system_lang: system_lang.into(), version: version.into(), screen: Screen::Home,
            hits: Vec::new(), scroll: 0.0, scroll_max: 0.0, play: None, egg_ov: None, dialog: Dialog::None, parents: gate, tabuada: None, rng, recent: Vec::new(), home_anim: Anim::new(),
            press: None, now: 0.0, lw: 420.0, lh: 760.0, quit: false,
            upd: Upd::Idle, upd_rx: None, maximized: false, hover: Title::None, tb_px: 32, web: false, canvas: tiny_skia::Pixmap::new(1, 1).unwrap(), open_url: None, pending_sound: None, pending_buzz: Vec::new(), last_song: -100.0, busy_until: 0.0, busy_prio: 0, home_chirp_at: 2.0, mascot_rect: (0.0, 0.0, 0.0), wide: false, side_drawn: false, pet_walk: 0.0, pet_last: -10.0, pet_pos: None, last_tap: -10.0, ward, toast: None, home_idle: 0, last_touch: -1.0,
        }
    }

    /// Makes a new parents question: a times-table product with two wrong options.
    fn gate(rng: &mut Rng) -> ParentsState {
        let (a, b) = (rng.range(6, 10), rng.range(11, 13));
        let ans = a * b;
        ParentsState { a, b, options: rng.shuffled(&[ans, ans + b, ans - a]), open: false }
    }

    // ----- small helpers -----
    fn cols(&self) -> Cols {
        match self.progress.theme { 1 => LIGHT, 2 => DARK, 3 => AMOLED, _ => if self.system_dark { DARK } else { LIGHT } }
    }
    /// The language code in use, for example "pt", "en" or "es".
    fn lang(&self) -> String {
        let code: String = match crate::pack::LANGS.get((self.progress.language as usize).wrapping_sub(1)) {
            Some((code, _)) => (*code).into(),
            None => if crate::pack::LANGS.iter().any(|(c, _)| *c == self.system_lang) { self.system_lang.clone() } else { "en".into() },
        };
        super::acc::set_flag_lang(&code);
        code
    }
    /// Text for a key, in the language in use.
    fn tr(&self, key: &str) -> String { self.content.text(&self.lang(), key, &[]) }
    /// Text for a key, with arguments put into it.
    fn trn(&self, key: &str, args: &[&str]) -> String { self.content.text(&self.lang(), key, args) }
    /// The name of a cockatiel in the language in use.
    fn skin_name(&self, id: &str) -> String { let s = self.content.skin(id); self.content.name(&s.names, &self.lang()) }
        /// The number of tiers.
        fn tiers(&self) -> i64 { self.content.tier_count() }
    /// True when the screen has movement, so the shell must keep drawing.
    pub fn animating(&self) -> bool {
        matches!(self.screen, Screen::Home | Screen::Play { .. } | Screen::Tabuada | Screen::Wardrobe) || self.upd_rx.is_some() || self.egg_ov.is_some()
    }

    /// Milliseconds between two frames while something moves: 25 pictures a second while somebody plays, fewer when nobody has touched the game for a while (it saves power).
    pub fn frame_ms(&self) -> u64 { if self.egg_ov.is_none() && self.now - self.last_touch > QUIET_AFTER { 120 } else { 40 } }

    /// She may sing on her own: not too often, and only while somebody is there.
    fn sing_ok(&self) -> bool { self.now - self.last_song > 16.0 && self.now - self.last_touch < QUIET_AFTER }

    /// Adds a tappable rectangle.
    fn hit(&mut self, x: f32, y: f32, w: f32, h: f32, act: Do) { self.hits.push(Hit { x, y, w, h, act, long: None }); }

    /// Draws a square or round box and makes it tappable when it has an action.
    fn tile(&mut self, x: f32, y: f32, w: f32, h: f32, bg: Rgb, border: Rgb, bw: f32, act: Option<Do>) {
        let r = if (w - h).abs() < 1.0 { w * 0.22 } else { 16.0 };
        self.gfx.rrect(x + bw / 2.0, y + bw / 2.0, w - bw, h - bw, r, Some(color(bg, 1.0)), Some((color(border, 1.0), bw)));
        if let Some(a) = act { self.hit(x, y, w, h, a); }
    }

    /// Draws text and returns its width.
    fn label(&mut self, s: &str, x: f32, cy: f32, size: f32, bold: bool, c: Rgb, al: Align) -> f32 { self.gfx.text(s, x, cy, size, bold, c, al) }

    /// Draws a wide button. Kind 0 is blue, 1 is plain and 2 is red.
    fn btn(&mut self, label: &str, x: f32, y: f32, w: f32, kind: u8, act: Do) {
        let c = self.cols();
        let (bg, fg, border) = match kind { 0 => (BLUE, [255, 255, 255], BLUE), 1 => (c.bg, c.text, c.border), _ => (RED, [255, 255, 255], RED) };
        self.gfx.rrect(x, y, w, 56.0, 24.0, Some(color(bg, 1.0)), Some((color(border, 1.0), 1.0)));
        self.label(label, x + w / 2.0, y + 28.0, 17.0, true, fg, Align::Center);
        self.hit(x, y, w, 56.0, act);
    }

    /// Draws a big rounded card behind a group of items.
    fn panel(&mut self, x: f32, y: f32, w: f32, h: f32) {
        let c = self.cols();
        self.gfx.rrect(x, y, w, h, 28.0, Some(color(c.card, 1.0)), Some((color(c.border, 1.0), 1.0)));
    }

    /// Rows of equal choices. All labels use one font size. Returns the height.
    fn choice(&mut self, x: f32, y: f32, w: f32, labels: &[String], selected: usize, columns: usize, mk: &dyn Fn(usize) -> Do) -> f32 {
        let c = self.cols();
        let fs = if labels.iter().any(|l| l.chars().count() > 4) { 13.0 } else { 20.0 };
        let cw = (w - 8.0 * (columns as f32 - 1.0)) / columns as f32;
        let ch = cw.min(64.0);
        for (i, l) in labels.iter().enumerate() {
            let (r, col) = (i / columns, i % columns);
            let (tx, ty) = (x + col as f32 * (cw + 8.0), y + r as f32 * (ch + 8.0));
            let on = i == selected;
            self.tile(tx, ty, cw, ch, if on { BLUE } else { c.bg }, if on { BLUE } else { c.border }, 1.0, Some(mk(i)));
            self.label(l, tx + cw / 2.0, ty + ch / 2.0, fs, true, if on { [255, 255, 255] } else { c.text }, Align::Center);
        }
        let rows = (labels.len() + columns - 1) / columns;
        rows as f32 * ch + (rows as f32 - 1.0) * 8.0
    }

    /// Draws a cockatiel by its id, with the player outfit and gender.
    fn mascot(&mut self, skin_id: &str, x: f32, y: f32, size: f32, pose: Pose) {
        let sub = self.cols().sub;
        let skin = self.content.skin(skin_id);
        let pose = Pose { male: self.progress.male, dress: if pose.dress == [0; 4] { self.progress.outfit(skin_id) } else { pose.dress }, ..pose };
        art::mascot(&mut self.gfx, skin, x, y, size, &pose, sub);
    }
    /// Draws a cockatiel from its look, with the player outfit and gender.
    fn mascot_skin(&mut self, skin: &Skin, x: f32, y: f32, size: f32, pose: Pose) {
        let sub = self.cols().sub;
        let pose = Pose { male: self.progress.male, dress: if pose.dress == [0; 4] { self.progress.outfit(&skin.id) } else { pose.dress }, ..pose };
        art::mascot(&mut self.gfx, skin, x, y, size, &pose, sub);
    }

    /// Springy grow-in, then a soft shrink at the end of its life.
    /// In a wide window the bubble sits above the mascot. Returns her size and top, and the bottom edge of the bubble band.
    fn wide_mascot(&self) -> (f32, f32, f32) {
        let ms = (self.lh - BAR - 150.0).clamp(120.0, 220.0);
        let group = 118.0 + ms;
        let top = BAR + ((self.lh - BAR - group) / 2.0).max(0.0);
        (ms, top + 118.0, top + 112.0)
    }

    fn pop(age: f32, life: f32) -> f32 {
        if age < 0.0 || age > life + 0.35 { return 0.0; }
        let k = (1.0 - (-9.0 * age).exp() * (11.0 * age).cos()).max(0.0);
        if age > life { k * (1.0 - (age - life) / 0.35) } else { k }
    }

    /// A speech bubble (with a small tail) or a thought bubble (with small circles), pointing left to the mascot.
    fn bubble(&mut self, text: &str, x: f32, cy: f32, w: f32, k: f32, thought: bool) {
        let c = self.cols();
        let size = 16.0;
        let lines = self.gfx.wrap(text, size, true, w - 32.0);
        let (size, lines) = if lines.len() > 3 { (13.0, self.gfx.wrap(text, 13.0, true, w - 32.0)) } else { (size, lines) };
        let h = (lines.len().min(4) as f32 * (size + 5.0) + 24.0).min(96.0);
        let mut tw = 0.0f32;
        for l in lines.iter().take(4) { tw = tw.max(self.gfx.text_width(l, size, true)); }
        let w = (tw + 32.0).min(w);
        let (bw, bh) = (w * k, h * k);
        let fill = if thought { c.card } else { c.bubble };
        let rad = (if thought { 30.0 } else { 20.0f32 }).min(h * 0.45) * k.min(1.0);
        if thought {
            self.gfx.circle(x - 8.0 * k, cy + h * 0.05 * k, 5.0 * k, Some(color(fill, 1.0)), Some((color(c.border, 1.0), 1.0)));
            self.gfx.circle(x - 18.0 * k, cy + h * 0.25 * k, 3.0 * k, Some(color(fill, 1.0)), Some((color(c.border, 1.0), 1.0)));
        } else {
            let mut t = tiny_skia::PathBuilder::new();
            t.move_to(x + 10.0 * k, cy - 7.0 * k); t.line_to(x - 9.0 * k, cy + 3.0 * k); t.line_to(x + 10.0 * k, cy + 9.0 * k); t.close();
            self.gfx.path(&t.finish().unwrap(), tiny_skia::Transform::identity(), Some(color(fill, 1.0)), None, false);
        }
        self.gfx.rrect(x, cy - bh / 2.0, bw, bh, rad, Some(color(fill, 1.0)), if thought { Some((color(c.border, 1.0), 1.0)) } else { None });
        if k > 0.85 {
            for (i, l) in lines.iter().take(4).enumerate() {
                self.label(l, x + 16.0, cy - h / 2.0 + 12.0 + size / 2.0 + i as f32 * (size + 5.0), size, true, if thought { c.sub } else { c.text }, Align::Left);
            }
        }
    }

    /// A speech or thought bubble above the mascot, centred on `cx`, with its bottom edge at `bottom`. The tail (or the small circles) point down to her.
    fn bubble_above(&mut self, text: &str, cx: f32, bottom: f32, w: f32, k: f32, thought: bool) {
        let c = self.cols();
        let size = 16.0;
        let lines = self.gfx.wrap(text, size, true, w - 32.0);
        let (size, lines) = if lines.len() > 3 { (13.0, self.gfx.wrap(text, 13.0, true, w - 32.0)) } else { (size, lines) };
        let h = (lines.len().min(4) as f32 * (size + 5.0) + 24.0).min(96.0);
        let mut tw = 0.0f32;
        for l in lines.iter().take(4) { tw = tw.max(self.gfx.text_width(l, size, true)); }
        let w = (tw + 32.0).min(w);
        let (bw, bh) = (w * k, h * k);
        let fill = if thought { c.card } else { c.bubble };
        let rad = (if thought { 30.0 } else { 20.0f32 }).min(h * 0.45) * k.min(1.0);
        let left = cx - bw / 2.0;
        let top = bottom - 22.0 * k - bh;
        let base = top + bh;
        if thought {
            self.gfx.circle(cx, base + 8.0 * k, 5.0 * k, Some(color(fill, 1.0)), Some((color(c.border, 1.0), 1.0)));
            self.gfx.circle(cx + 4.0 * k, base + 19.0 * k, 3.0 * k, Some(color(fill, 1.0)), Some((color(c.border, 1.0), 1.0)));
        } else {
            let mut t = tiny_skia::PathBuilder::new();
            t.move_to(cx - 10.0 * k, base - 2.0 * k); t.line_to(cx, base + 14.0 * k); t.line_to(cx + 10.0 * k, base - 2.0 * k); t.close();
            self.gfx.path(&t.finish().unwrap(), tiny_skia::Transform::identity(), Some(color(fill, 1.0)), None, false);
        }
        self.gfx.rrect(left, top, bw, bh, rad, Some(color(fill, 1.0)), if thought { Some((color(c.border, 1.0), 1.0)) } else { None });
        if k > 0.85 {
            for (i, l) in lines.iter().take(4).enumerate() {
                self.label(l, left + 16.0, top + 12.0 + size / 2.0 + i as f32 * (size + 5.0), size, true, if thought { c.sub } else { c.text }, Align::Left);
            }
        }
    }

    /// Draws the bar at the top with a title, an optional back button and a small text on the right.
    fn top_bar(&mut self, title: &str, back: bool, right: &str) {
        let c = self.cols();
        let (x0, cw) = self.column();
        self.gfx.rrect(0.0, 0.0, self.lw, BAR, 0.0, Some(color(c.bg, 1.0)), None);
        let mut tx = x0 + 16.0;
        if back {
            self.tile(x0 + 16.0, 12.0, 40.0, 40.0, c.card, c.border, 1.0, Some(Do::Back));
            self.label("‹", x0 + 36.0, 31.0, 28.0, true, c.text, Align::Center);
            tx += 52.0;
        }
        self.label(title, tx, 32.0, 22.0, true, c.text, Align::Left);
        self.label(right, x0 + cw - 16.0, 32.0, 14.0, false, c.sub, Align::Right);
    }

    // ----- frame -----
    pub fn render(&mut self, w: u32, h: u32, now: f32) -> &tiny_skia::Pixmap {
        let _ = self.lang(); // sets the flag language
        let tb = if self.web { 0.0 } else { TB };
        // The chosen size (Settings) makes everything bigger or smaller, but never so big that the layout no longer fits.
        let fit = (w as f32 / 420.0).min(h as f32 / (760.0 + tb)).max(0.6);
        let k = [0.85f32, 1.0, 1.15, 1.3][self.progress.ui_size.min(3) as usize];
        let s = (fit * k).min(w as f32 / 420.0).min(h as f32 / (640.0 + tb)).max(0.6);
        self.tb_px = (tb * s).round() as u32;
        let ch = h.saturating_sub(self.tb_px).max(1);
        self.gfx.resize(w, ch);
        self.gfx.scale = s;
        self.lw = w as f32 / s;
        self.lh = ch as f32 / s;
        self.now = now;
        self.wide = self.lw >= 600.0 && self.lw >= self.lh * 1.25;
        self.side_drawn = false;
        if self.last_touch < 0.0 { self.last_touch = now; }
        self.poll_update();
        let voice = self.home_anim.voice.take().or_else(|| self.play.as_mut().and_then(|p| p.anim.voice.take())).or_else(|| self.tabuada.as_mut().and_then(|t| t.anim.voice.take()));
        if let Some(act) = voice { if let Some(k) = self.kind_for(act) { if k != Kind::Peep { self.last_song = now; self.sound(k); } } }
        let c = self.cols();
        self.gfx.clear(c.bg);
        self.hits.clear();
        match self.screen.clone() {
            Screen::Home => self.home(),
            Screen::Worlds => self.worlds(),
            Screen::Egg(t, e) => { self.egg_screen(t, e); if self.egg_ov.is_some() { self.egg_overlay(); } }
            Screen::Play { .. } => self.play_screen(),
            Screen::Parents => self.parents_screen(),
            Screen::Collection => self.collection(),
            Screen::Wardrobe => self.wardrobe(),
            Screen::Settings => self.settings(),
            Screen::Tabuada => self.tabuada_screen(),
            Screen::About => self.about_screen(),
        }
        if self.wide && !self.side_drawn && !matches!(self.screen, Screen::Wardrobe) { self.default_side(); }
        self.dialog_layer();
        self.toast_layer();
        // The game is drawn below our own title bar.
        if self.canvas.width() != w || self.canvas.height() != h { self.canvas = tiny_skia::Pixmap::new(w, h).unwrap(); }
        std::mem::swap(&mut self.gfx.pm, &mut self.canvas);
        self.gfx.clear(c.bg);
        self.gfx.pm.draw_pixmap(0, self.tb_px as i32, self.canvas.as_ref(), &tiny_skia::PixmapPaint::default(), tiny_skia::Transform::identity(), None);
        if !self.web { self.title_bar(); }
        std::mem::swap(&mut self.gfx.pm, &mut self.canvas);
        &self.canvas
    }

    /// The centred column where content goes: its left edge and its width.
    fn column(&self) -> (f32, f32) {
        if !self.wide || self.screen == Screen::Wardrobe { return self.column_full(); }
        // Wide window: the content sits in the half on the side of the hand the player uses.
        let cw = (self.lw / 2.0 - 24.0).min(440.0);
        let half = self.lw / 2.0;
        let x0 = if self.progress.left_handed { (half - cw) / 2.0 } else { half + (half - cw) / 2.0 };
        (x0, cw)
    }

    /// The column centred in the whole window (dialogs, presents and messages use this one).
    fn column_full(&self) -> (f32, f32) { let cw = self.lw.min(440.0); ((self.lw - cw) / 2.0, cw) }

    /// The middle of the free side of a wide window, where the cockatiel goes.
    fn side_cx(&self) -> f32 { if self.progress.left_handed { self.lw * 0.75 } else { self.lw * 0.25 } }

    /// Draws the cockatiel big in the free side for screens that have no block of their own. She can be tapped like on the home screen.
    fn default_side(&mut self) {
        let size = (self.lw * 0.5 - 48.0).min(self.lh * 0.5).min(300.0);
        let (x, y) = (self.side_cx() - size / 2.0, (self.lh - size) / 2.0 - 20.0);
        let skin_id = self.progress.selected_skin.clone();
        let sing = self.sing_ok();
        let pose = self.home_anim.pose(self.now, Mood::Idle, &mut self.rng, sing);
        self.mascot(&skin_id, x, y, size, pose);
        self.mascot_rect = (x, y, size);
        self.hits.push(Hit { x, y, w: size, h: size, act: Do::PetTap, long: Some(Do::PetHold) });
    }

    /// Ends a scrolling list: sets the scroll limit and removes tappable areas that are scrolled out of view.
    fn finish_scroll(&mut self, start: usize, content_h: f32) {
        self.scroll_max = (content_h - (self.lh - BAR)).max(0.0);
        self.scroll = self.scroll.clamp(0.0, self.scroll_max);
        let lh = self.lh;
        let mut i = start;
        while i < self.hits.len() {
            let hh = &self.hits[i];
            let cy = hh.y + hh.h / 2.0;
            if cy < BAR || cy > lh { self.hits.remove(i); } else { i += 1; }
        }
    }

    // ----- input -----
    pub fn press(&mut self, x: f32, y: f32) {
        let y = y - self.tb_px as f32;
        self.press = Some((x / self.gfx.scale, y / self.gfx.scale, self.now));
        let now = self.now;
        if self.home_idle >= MAX_LONELY_HOME { self.home_chirp_at = self.now + 15.0; }
        self.home_idle = 0;
        self.last_touch = now;
        if let Some(pl) = &mut self.play { pl.last_input = now; pl.thought = None; pl.lonely = 0; }
        if let Some(t) = &mut self.tabuada { t.last_input = now; t.thought = None; t.lonely = 0; }
    }

    /// The pointer went up. It runs the action under it (a long press may have another action), or changes the cockatiel after a swipe in the wardrobe.
    pub fn release(&mut self, x: f32, y: f32) {
        let y = y - self.tb_px as f32;
        let (px, py) = (x / self.gfx.scale, y / self.gfx.scale);
        let long = self.press.map_or(false, |(_, _, t)| self.now - t >= 0.6);
        let start = self.press;
        self.press = None;
        // In the wardrobe a swipe on the top part changes the cockatiel.
        if self.screen == Screen::Wardrobe && self.dialog_is_none() {
            if let Some((sx, sy, _)) = start {
                let (dx, dy) = (px - sx, py - sy);
                if sy < BAR + 236.0 && dx.abs() > 40.0 && dx.abs() > dy.abs() * 1.5 {
                    self.act(Do::WardSkin(if dx < 0.0 { 1 } else { -1 }));
                    return;
                }
            }
        }
        let Some(i) = self.hits.iter().rposition(|h| px >= h.x && px <= h.x + h.w && py >= h.y && py <= h.y + h.h) else { return };
        let act = if long { self.hits[i].long.clone().unwrap_or_else(|| self.hits[i].act.clone()) } else { self.hits[i].act.clone() };
        self.act(act);
    }

    /// Scrolls the list by the wheel amount.
    pub fn wheel(&mut self, dy: f32) { self.scroll = (self.scroll - dy).clamp(0.0, self.scroll_max); }
    /// The Back key: closes a dialog or goes one screen back.
    pub fn key_back(&mut self) { self.act(Do::Back); }
    /// Opens a screen, as if the player had walked there.
    pub fn show(&mut self, s: Screen) { self.go(s); }
    /// Centres of the tappable areas in pixels, in drawing order. The tests use them to play.
    pub fn tap_points(&self) -> Vec<(f32, f32)> { let s = self.gfx.scale; self.hits.iter().map(|h| ((h.x + h.w / 2.0) * s, (h.y + h.h / 2.0) * s + self.tb_px as f32)).collect() }
    /// A press and release at the same point.
    pub fn tap(&mut self, x: f32, y: f32) { self.press(x, y); self.release(x, y); }
    /// The screen that Back leads to from the current one.
    fn back_of(&self) -> Screen {
        match &self.screen {
            Screen::Play { tier, level, .. } if *level > 0 => Screen::Egg(*tier, self.content.world_of_tier(*tier).egg_of(*level)),
            Screen::Egg(..) => Screen::Worlds,
            Screen::About => Screen::Settings,
            _ => Screen::Home,
        }
    }

    /// Moves to a screen and sets up what that screen needs.
    fn go(&mut self, s: Screen) {
        if s == Screen::Home { self.home_chirp_at = self.now + 1.2 + self.rng.below(1800) as f32 / 1000.0; }
        self.scroll = 0.0; self.egg_ov = None;
        if let Screen::Play { tier, level, seed } = s { self.start_play(tier, level, seed); return; }
        if s == Screen::Wardrobe {
            let now = self.now;
            self.ward.skin = self.progress.selected_skin.clone();
            self.ward.text = self.tr(if self.progress.acc_count() > 0 { "ward_hi" } else { "ward_empty" });
            self.ward.text_at = now;
            self.ward.given = 0;
            self.ward.hint_at = now + 7.0 + self.rng.below(6000) as f32 / 1000.0;
        }
        if s == Screen::Parents { self.parents = Self::gate(&mut self.rng); }
        if s == Screen::Tabuada {
            let mut tab = Tabuada::new(clock_seed());
            let q = tab.help_question();
            let text = self.say_raw(Cat::TabStart);
            let now = self.now;
            self.tabuada = Some(TabState { tab, q, picked: None, picked_at: 0.0, text, text_at: now, mood: Mood::Idle, anim: Anim::new(), streak: 0, thought: None, thought_at: -100.0, last_input: now, total: 0, next_think: now + 9.0, party: None, idea: false, acc_run: 0, acc_goal: 10 + self.rng.below(11) as u32, lonely: 0 });
            self.v_greet();
        }
        self.screen = s;
    }

    /// The highest tier that is open.
    fn max_open(&self) -> i64 { (1..=self.tiers()).rev().find(|&t| self.progress.world_open(&self.content, t)).unwrap_or(1) }

    /// Runs the action of a tap.
    fn act(&mut self, a: Do) {
        match a {
            Do::Go(s) => self.go(s),
            Do::Back => {
                if let Dialog::Gift { open_at, .. } = &self.dialog { if *open_at < 0.0 { return; } }
                if !matches!(self.dialog, Dialog::None) { self.dialog = Dialog::None; return; }
                if self.screen == Screen::Home { return; }
                let b = self.back_of();
                self.go(b);
            }
            Do::PlayNow => {
                let tiers = self.tiers();
                let mut target = None;
                'o: for t in self.progress.start_tier..=tiers {
                    for l in 1..=self.content.world_of_tier(t).games() {
                        if self.progress.level_open(&self.content, t, l) && (self.progress.seeds_for(t, l) as usize) < self.content.seeds_per_game { target = Some((t, l, t * 100000 + l as i64)); break 'o; }
                    }
                }
                let (t, l, s) = target.unwrap_or((self.max_open(), 0, clock_seed()));
                self.go(Screen::Play { tier: t, level: l, seed: s });
            }
            Do::FreePlay => {
                let (lo, hi) = (self.progress.start_tier, self.max_open());
                let t = if hi > lo { self.rng.range(lo, hi + 1) } else { hi };
                self.go(Screen::Play { tier: t, level: 0, seed: clock_seed() });
            }
            Do::Practice => self.go(Screen::Tabuada),
            Do::TabPick(i) => self.tab_pick(i),
            Do::Theme(t) => self.progress.set_theme(t),
            Do::Lang(l) => self.progress.set_language(l),
            Do::Gender(m) => self.progress.set_male(m),
            Do::Hand(l) => self.progress.set_left_handed(l),
            Do::Nudges(on) => self.progress.set_indirect_help(on),
            Do::Haptics(level) => { self.progress.set_haptics(level); self.buzz(&crate::chirps::BUZZ_FINISH); }
            Do::Size(i) => self.progress.set_ui_size(i),
            Do::WearAcc(id) => {
                let skin = self.ward.skin.clone();
                self.progress.wear(&skin, id);
                let slot = acc::slot_of(id).map_or(0, |s| s.index());
                let on = self.progress.outfit(&skin)[slot] == id;
                let now = self.now;
                let (lang, male) = (self.lang(), self.progress.male);
                let (c, lg) = (&self.content, lang.clone());
                let text = |k: &str| c.text(&lg, k, &[]);
                let line = if on { acc_say::wear(&text, &lang, id, male, &mut self.rng) } else { acc_say::off(&text, &lang, id, male, &mut self.rng) };
                self.ward.text = line;
                self.ward.text_at = now;
                let acts = if on { [Act::Twirl, Act::Giggle, Act::Hop, Act::Wink, Act::Hearts, Act::Stars, Act::Bounce] } else { [Act::Nod, Act::Smile, Act::Wink, Act::Crest, Act::Smile, Act::Nod, Act::Smile] };
                let a = self.pick(&acts);
                self.ward.anim.cue(a, now, &mut self.rng);
                self.sound(Kind::Rustle);
            }
            Do::OpenUpdate => { if matches!(self.upd, Upd::Found(_)) { self.dialog = Dialog::Update; } }
            Do::OpenEgg(tier, egg) => {
                if self.progress.egg_pending(&self.content, tier, egg) {
                    let skin = self.content.skin(&self.content.world_of_tier(tier).eggs[egg].skin).clone();
                    let need = 5 + self.rng.below(8) as u32;
                    let party = self.rng.below(art::CELEBRATIONS as i64) as usize;
                    self.egg_ov = Some(EggOv { tier, egg, skin, taps: 0, taps_need: need, tap_at: -10.0, hatch_at: -10.0, chosen_at: -10.0, peeped: false, party });
                    self.sound(Kind::Rustle);
                }
            }
            Do::CloseEgg => { self.egg_ov = None; }
            Do::OpenGift(id) => {
                let wrap = acc::wrap_for(id, &mut self.rng);
                let need = 5 + self.rng.below(8) as u32;
                let now = self.now;
                self.ward.text = self.tr("gift_tap"); self.ward.text_at = now;
                self.dialog = Dialog::Gift { id, wrap, taps: 0, need, tap_at: -10.0, open_at: -1.0 };
                self.sound(Kind::Rustle);
            }
            Do::LockedAcc => { let now = self.now; self.ward.text = self.tr("acc_locked"); self.ward.text_at = now; self.sound(Kind::Rustle); }
            Do::WardSlot(i) => { self.ward.slot = i.min(3); self.ward.special = false; self.scroll = 0.0; }
            Do::WardSpecial => {
                let now = self.now;
                self.ward.special = true; self.scroll = 0.0;
                self.ward.text = self.tr("ward_special_say"); self.ward.text_at = now;
                self.sound(Kind::Rustle);
            }
            Do::WardSkin(d) => {
                let owned: Vec<String> = self.content.skins.iter().filter(|k| self.progress.owns(&k.id)).map(|k| k.id.clone()).collect();
                if !owned.is_empty() {
                    let i = owned.iter().position(|k| *k == self.ward.skin).unwrap_or(0) as i32;
                    self.ward.skin = owned[(i + d).rem_euclid(owned.len() as i32) as usize].clone();
                    let now = self.now; self.ward.anim.cue(Act::Hop, now, &mut self.rng); self.v_tap();
                }
            }
            Do::Strip => { let skin = self.ward.skin.clone(); self.progress.strip(&skin); let now = self.now; let (lang, male) = (self.lang(), self.progress.male); let (c, lg) = (&self.content, lang.clone()); let text = |k: &str| c.text(&lg, k, &[]); self.ward.text = acc_say::off_all(&text, &lang, male, &mut self.rng); self.ward.text_at = now; self.ward.anim.cue(Act::Shake, now, &mut self.rng); self.sound(Kind::Rustle); }
            Do::TapGift => {
                let now = self.now;
                let mut opened = None;
                if let Dialog::Gift { id, taps, need, tap_at, open_at, .. } = &mut self.dialog {
                    if *open_at < 0.0 { *taps += 1; *tap_at = now; if *taps >= *need { *open_at = now; opened = Some(*id); } }
                }
                match opened {
                    Some(id) => { self.progress.give_acc(id); self.sound(Kind::Win); self.buzz(&crate::chirps::BUZZ_TRIPLE); }
                    None => self.sound_buzz(Kind::Rustle),
                }
            }
            Do::TapEgg => {
                let now = self.now;
                let mut hatched = false;
                let mut opened = None;
                let mut tapped = false;
                if let Some(ov) = &mut self.egg_ov {
                    if ov.taps < ov.taps_need { tapped = true; ov.taps += 1; ov.tap_at = now; if ov.taps >= ov.taps_need { ov.hatch_at = now; hatched = true; opened = Some((ov.tier, ov.egg)); } }
                } else if let Some(pl) = &mut self.play {
                    if pl.reward.is_some() && pl.taps < pl.taps_need && now - pl.won_at >= EGG_DELAY {
                        tapped = true; pl.taps += 1; pl.tap_at = now;
                        if pl.taps >= pl.taps_need { pl.hatch_at = now; hatched = true; opened = Some((pl.tier, pl.level)); }
                    }
                }
                // The cockatiel is owned only now that the egg is open. Leaving before that keeps the egg closed.
                if hatched && opened.is_some() {
                    let (t, l) = opened.unwrap();
                    if self.egg_ov.is_some() { self.progress.hatch_egg(&self.content, t, l); } else { self.progress.claim_egg(&self.content, t, l); }
                }
                // The shell cracks. The bird does not chirp from inside the egg. Each tap buzzes with its sound; the last one buzzes three times.
                if hatched { self.sound(Kind::Crack); self.buzz(&crate::chirps::BUZZ_TRIPLE); } else if tapped { self.sound_buzz(Kind::Crack); }
            }
            Do::PutOn(id) => {
                let skin = if self.screen == Screen::Wardrobe { self.ward.skin.clone() } else { self.progress.selected_skin.clone() };
                self.progress.put_on(&skin, id);
                self.dialog = Dialog::None;
                let (lang, male) = (self.lang(), self.progress.male);
                let (c, lg) = (&self.content, lang.clone());
                let tr = |k: &str| c.text(&lg, k, &[]);
                let text = acc_say::wear(&tr, &lang, id, male, &mut self.rng);
                let now = self.now;
                if self.screen == Screen::Wardrobe { self.ward.text = text; self.ward.text_at = now; }
                else if let Some(t) = &mut self.tabuada { t.text = text; t.text_at = now; }
                self.tab_cue(&[Act::Twirl, Act::Giggle, Act::Hearts, Act::Bounce]);
                self.sound(Kind::Rustle);
            }
            Do::Solutions(on) => self.progress.set_show_solutions(on),
            Do::StartTier(t) => { let m = self.tiers(); self.progress.set_start_tier(t, m); }
            Do::ResetAsk => self.dialog = Dialog::Reset,
            Do::UnlockAsk => self.dialog = Dialog::Unlock,
            Do::UnlockDo => { let ids: Vec<String> = self.content.skins.iter().map(|k| k.id.clone()).collect(); self.progress.unlock_all(&ids); self.dialog = Dialog::None; self.go(Screen::Home); }
            Do::ResetDo => { self.progress.reset(); self.dialog = Dialog::None; self.go(Screen::Home); }
            Do::Gate(v) => { if v == self.parents.a * self.parents.b { self.parents.open = true; } else { self.go(Screen::Home); } }
            Do::Pick(id) => {
                let was = self.progress.selected_skin == id;
                self.progress.select(&id);
                if !was { let n = self.skin_name(&id); let t = self.trn("mascot_toast", &[&n]); self.show_toast(t); self.v_delight(); }
            }
            Do::Noop => {}
            Do::PetTap => {
                let now = self.now;
                if now - self.last_tap < 0.4 {
                    let a = self.pick(&[Act::Twirl, Act::Dance, Act::Bounce]);
                    self.home_anim.cue(a, now, &mut self.rng); self.v_delight();
                } else {
                    let a = self.pick(&[Act::Wink, Act::Smile, Act::Hop, Act::Nod, Act::Giggle, Act::Wow]);
                    self.home_anim.cue(a, now, &mut self.rng); self.v_tap();
                }
                self.last_tap = now;
            }
            Do::PetHold => { let n = self.now; self.home_anim.cue(Act::Nuzzle, n, &mut self.rng); self.v_pet(); }
            Do::ToggleMute => { let m = !self.progress.muted; self.progress.set_muted(m); if !m { self.sound(Kind::Piu); } }
            Do::Check => self.start_check(),
            Do::Install => { self.dialog = Dialog::None; self.start_install() }
            Do::AutoUpdate(on) => self.progress.set_auto_update(on),
            Do::Open(u) => self.open_url = Some(u),
            Do::CloseDialog => {
                if let Dialog::Gift { open_at, .. } = &self.dialog { if *open_at < 0.0 { return; } }
                if let Dialog::Tabuada { result, practice, .. } = &self.dialog {
                    let right = *result == Some(true);
                    let practice = *practice;
                    self.dialog = Dialog::None;
                    if right && !practice { self.apply_help(); }
                } else { self.dialog = Dialog::None; }
            }
            Do::Answer(i) => {
                if let Dialog::Tabuada { q, result, .. } = &mut self.dialog {
                    if result.is_none() { let o = q.options[i]; let right = o == q.answer; *result = Some(right); self.progress.record_answer(right); }
                }
            }
            Do::AskAgain => {
                if let Dialog::Tabuada { tab, q, result, .. } = &mut self.dialog { *q = tab.help_question(); *result = None; }
            }
            Do::Help => self.open_tabuada(false),
            Do::Solution => {
                if let Some(pl) = &self.play {
                    let atoms: Vec<_> = pl.game.cards().iter().flatten().cloned().collect();
                    let sol = solver::solutions(&atoms).iter().min_by_key(|s| difficulty::cost(s)).map(|s| s.to_string()).unwrap_or_else(|| pl.puzzle.easiest.to_string());
                    self.dialog = Dialog::Solution(sol);
                }
            }
            Do::Card(i) => self.on_card(i),
            Do::Op(i) => { if let Some(pl) = &mut self.play { if pl.sel_a.is_some() && !pl.won { pl.sel_op = if pl.sel_op == Some(i) { None } else { Some(i) }; } } }
            Do::Undo => { if let Some(pl) = &mut self.play { pl.game.undo(); } self.reset_move(); }
            Do::Restart => { if let Some(pl) = &mut self.play { pl.game.restart(); } self.reset_move(); }
            Do::ChooseMascot => {
                let now = self.now;
                let mut id = None;
                if let Some(ov) = &mut self.egg_ov { id = Some(ov.skin.id.clone()); ov.chosen_at = now; }
                else if let Some(pl) = &mut self.play { if let Some(r) = &pl.reward { id = Some(r.id.clone()); pl.chosen_at = now; } }
                if let Some(id) = id { self.progress.select(&id); self.sound(Kind::Happy); }
            }
            Do::Repeat => {
                if let Some(pl) = &self.play {
                    let (t, l) = (pl.tier, pl.level);
                    if l == 0 { self.go(Screen::Play { tier: t, level: 0, seed: clock_seed() }); } else { self.go(Screen::Play { tier: t, level: l, seed: t * 100000 + l as i64 }); }
                }
            }
            Do::Next => {
                if let Some(pl) = &self.play {
                    let (t, l) = (pl.tier, pl.level);
                    if l == 0 { self.go(Screen::Play { tier: t, level: 0, seed: clock_seed() }); } else { self.go(Screen::Play { tier: t, level: l + 1, seed: t * 100000 + l as i64 + 1 }); }
                }
            }
        }
    }

}

/// Mixes colour `a` into `b`: 1 is all `a`.
fn color_mix(a: Rgb, b: Rgb, k: f32) -> Rgb { [0, 1, 2].map(|i| (b[i] as f32 + (a[i] as f32 - b[i] as f32) * k.clamp(0.0, 1.0)) as u8) }
