//! Hooks for the tests and the picture tests only.

use super::*;

/// Helpers used by the picture tests.
impl App {
    /// For the picture tests only: shows the win screen with or without a hatching egg.
    #[doc(hidden)]
    pub fn force_win(&mut self, hatch: bool) {
        let skin = self.content.skins[3].clone();
        let now = self.now;
        if let Some(pl) = &mut self.play { pl.won = true; pl.won_at = now - if hatch { 9.0 } else { 0.0 }; pl.mood = Mood::Cheer; pl.reward = if hatch { Some(skin) } else { None }; pl.taps = 5; pl.taps_need = 5; pl.hatch_at = now - 2.0; }
    }
    /// For the tests only: shows the win screen of a game with a full egg, `age` seconds after the win.
    #[doc(hidden)]
    pub fn force_win_age(&mut self, age: f32) {
        self.force_win(true);
        let now = self.now;
        if let Some(pl) = &mut self.play { pl.won_at = now - age; pl.taps = 0; pl.taps_need = 6; pl.hatch_at = -10.0; }
    }
    /// For the picture tests only: pretends the daily check found a new version.
    #[doc(hidden)]
    pub fn force_update_found(&mut self, version: &str, notes: &str) {
        self.upd = Upd::Found(crate::update::Info { version: version.into(), exe_url: None, sums_url: None, notes: notes.into() });
    }
    /// For the tests only: opens the update dialog the way a tap on the home banner does.
    #[doc(hidden)]
    pub fn open_update_dialog(&mut self) { self.act(Do::OpenUpdate); }
    /// For the tests only: true while the egg of the levels list is being opened.
    #[doc(hidden)]
    pub fn egg_overlay_open(&self) -> bool { self.egg_ov.is_some() }
    /// For the picture tests only: shows the present from the times table, with some taps done or already open.
    #[doc(hidden)]
    pub fn force_gift(&mut self, id: u8, wrap: usize, taps: u32, open_at: f32) {
        self.dialog = Dialog::Gift { id, wrap, taps, need: 5, tap_at: self.now - 0.1, open_at };
    }
    /// For the tests only: does one thing a tap would do ("tap_egg", "wear:<id>", "choose").
    #[doc(hidden)]
    pub fn test_act(&mut self, what: &str) {
        if let Some(id) = what.strip_prefix("wear:") { self.act(Do::WearAcc(id.parse().unwrap())); return; }
        match what { "tap_egg" => self.act(Do::TapEgg), "open_egg" => { if let Screen::Egg(t, e) = self.screen.clone() { self.act(Do::OpenEgg(t, e)); } }, "close_egg" => self.act(Do::CloseEgg), "close_dialog" => self.act(Do::CloseDialog), "choose" => self.act(Do::ChooseMascot), "repeat" => self.act(Do::Repeat), "help" => self.apply_help(), _ => {} }
    }
    /// For the picture tests only: the parents menu with the question already answered.
    #[doc(hidden)]
    pub fn force_parents_open(&mut self) { self.show(Screen::Parents); self.parents.open = true; }
    /// For the tests only: the cockatiel shown in the wardrobe.
    #[doc(hidden)]
    pub fn wardrobe_skin(&self) -> String { self.ward.skin.clone() }
    /// For the picture tests only: opens the wardrobe on one place of the body.
    #[doc(hidden)]
    pub fn force_wardrobe(&mut self, slot: usize) { self.go(Screen::Wardrobe); self.ward.slot = slot; self.ward.special = false; }
    /// Opens the wardrobe on the special page (the accessories of the open seasons).
    pub fn force_wardrobe_special(&mut self) { self.go(Screen::Wardrobe); self.ward.special = true; }
    /// Picks the win party (used by the screenshot tests).
    pub fn set_party(&mut self, v: usize) { if let Some(pl) = &mut self.play { pl.party = v; } }
    /// Makes the home mascot do one act at once (used by the screenshot tests).
    pub fn cue_home(&mut self, act: Act) { let n = self.now; self.home_anim.cue(act, n, &mut self.rng); }
    /// For the picture tests only: a win screen with an egg that was tapped `n` times of 8.
    pub fn force_egg(&mut self, n: u32) {
        self.force_win(true);
        let now = self.now;
        if let Some(pl) = &mut self.play { pl.taps = n; pl.taps_need = 8; pl.tap_at = now - 0.2; pl.hatch_at = -10.0; }
    }
    /// For the picture tests only: the egg opened at time `at`.
    pub fn force_hatch(&mut self, at: f32) {
        if let Some(pl) = &mut self.play { pl.taps = pl.taps_need; pl.hatch_at = at; }
    }
    /// For the tests only: true when the Help button of the screen can be pressed now (call after a render).
    #[doc(hidden)]
    pub fn help_available(&self) -> bool { self.hits.iter().any(|h| matches!(h.act, Do::Help)) }
    /// For the tests only: the longest possible phrase of every kind in both languages, as the number of lines it needs in a bubble
    /// of the given width. Returns the phrases that need more than four lines (they would be cut), so the list should be empty.
    #[doc(hidden)]
    pub fn phrases_that_do_not_fit(&mut self, width: f32) -> Vec<String> {
        let mut bad = Vec::new();
        for lang in ["pt", "en", "es", "fr"] {
            for cat in Cat::ALL {
                let Some(p) = self.content.parts(lang, cat) else { continue };
                let top = |v: &Vec<String>| { let mut w = v.clone(); w.sort_by_key(|t| std::cmp::Reverse(t.chars().count())); w.truncate(4); if w.is_empty() { w.push(String::new()); } w };
                let (o, m, c) = (top(&p.openers), top(&p.middles), top(&p.closers));
                for a in &o { for b in &m { for d in &c {
                    // placeholders are replaced by the longest values they can have
                    let t = format!("{a} {b} {d}").replace("{op}", match lang { "es" => "la multiplicación", "fr" => "la multiplication", _ => "a multiplicação" }).replace("{n}", "12").replace("{left}", match lang { "es" => "cuatro", "fr" => "quatre", _ => "quatro" }).split_whitespace().collect::<Vec<_>>().join(" ");
                    let lines = self.gfx.wrap(&t, 13.0, true, width - 32.0);
                    if lines.len() > 4 { bad.push(format!("{lang}/{cat:?}: {t}")); }
                } } }
            }
        }
        bad
    }
    /// True when the puzzle on screen is solved.
    pub fn is_won(&self) -> bool { self.play.as_ref().map_or(false, |p| p.won) }
}
