//! Almighty 24 in the browser. The page is a thin shell: this module runs the same program as the Windows app
//! and the page only shows the picture, plays the sounds and keeps the progress in the browser.
use almighty24::chirps::{render_voice, wav, Kind};
use almighty24::engine::rng::set_clock;
use almighty24::ui::app::App;
use almighty24::ui::gfx::Fonts;
use wasm_bindgen::prelude::*;

/// The game object the web page uses. It wraps the app and remembers the sound to play next.
#[wasm_bindgen]
pub struct Game {
    app: App,
    sound: Option<(Kind, i64)>,
    buzz: Vec<u8>,
}

/// Methods the web page can call.
#[wasm_bindgen]
impl Game {
    /// `stored` is the progress text kept by the page, if any. `lang` is the browser language ("pt", "en", ...).
    #[wasm_bindgen(constructor)]
    pub fn new(stored: Option<String>, dark: bool, lang: &str, now_ms: f64) -> Game {
        set_clock((now_ms * 1_000_000.0) as i64);
        let fonts = Fonts::from_bytes(include_bytes!("../fonts/DejaVuSans.ttf"), include_bytes!("../fonts/DejaVuSans-Bold.ttf")).expect("fonts");
        Game { app: App::new_web(stored.as_deref(), fonts, dark, lang, env!("CARGO_PKG_VERSION")), sound: None, buzz: Vec::new() }
    }

    /// Draws one frame. Gives the address of the RGBA pixels in the memory of the module.
    pub fn frame(&mut self, w: u32, h: u32, now_s: f32) -> *const u8 {
        let p = self.app.render(w, h, now_s).data().as_ptr();
        self.sound = self.app.take_sound();
        let b = self.app.take_buzz();
        if !b.is_empty() { self.buzz = b; }
        p
    }

    /// True while something on screen moves, so the page must keep drawing.
    pub fn animating(&self) -> bool { self.app.animating() }
    /// Mouse moved over the point (x, y). Returns true when the pointer should look clickable.
    pub fn hover(&mut self, x: f32, y: f32) -> bool { self.app.hover(x, y) }
    /// The pointer went down at (x, y).
    pub fn press(&mut self, x: f32, y: f32) { self.app.press(x, y); }
    /// The pointer went up at (x, y).
    pub fn release(&mut self, x: f32, y: f32) { self.app.release(x, y); }
    /// Scrolls lists by the wheel amount.
    pub fn wheel(&mut self, dy: f32) { self.app.wheel(dy); }
    /// The Back key or Escape was pressed.
    pub fn key_back(&mut self) { self.app.key_back(); }
    /// True when the player turned the sound off.
    pub fn muted(&self) -> bool { self.app.progress.muted }

    /// The progress text to store, when it changed.
    pub fn take_save(&self) -> Option<String> { self.app.take_save() }

    /// A page to open (only the project pages), if the player asked for one.
    pub fn take_url(&mut self) -> Option<String> { self.app.open_url.take() }

    /// The index of the sound to play after the last frame, or -1.
    pub fn sound_kind(&self) -> i32 { self.sound.map_or(-1, |(k, _)| k.index() as i32) }

    /// The sound as a WAV file (the same sound as in the other apps).
    pub fn sound_wav(&self) -> Vec<u8> {
        self.sound.map_or_else(Vec::new, |(k, seed)| wav(&render_voice(k, seed, self.app.progress.male)))
    }
}

#[wasm_bindgen]
impl Game {
    /// The vibration of this frame, as a list of milliseconds (on, off, on...) for `navigator.vibrate`. Empty when there is none. Takes it, so it is given once.
    pub fn take_buzz(&mut self) -> Vec<u32> {
        let steps = std::mem::take(&mut self.buzz);
        // The browser knows only on and off, so a step counts as "on" from a strength that fits the level (the strengths were already scaled).
        // Runs of "on" and "off" steps; navigator.vibrate wants on, off, on, off... and starts with on.
        let mut runs: Vec<(bool, u32)> = Vec::new();
        for st in steps {
            let on = st >= 95;
            match runs.last_mut() { Some(r) if r.0 == on => r.1 += 20, _ => runs.push((on, 20)) }
        }
        if runs.first().map_or(false, |r| !r.0) { runs.insert(0, (true, 0)); }
        runs.into_iter().map(|r| r.1).collect()
    }
}
