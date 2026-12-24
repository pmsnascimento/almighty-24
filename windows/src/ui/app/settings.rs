//! Settings, the parents menu, the About screen and the daily update check.

use super::*;

/// Settings and updates.
impl App {
    // ----- updates -----
    /// The browser page and the Microsoft Store build update themselves, so the app has no update check of its own.
    pub(super) fn updates_off(&self) -> bool { self.web || cfg!(feature = "store") }
    /// The text key of the privacy note for this build.
    pub(super) fn privacy_key(&self) -> &'static str { if self.web { "privacy_note_web" } else if cfg!(feature = "store") { "privacy_note_store" } else { "privacy_note" } }
    /// Called once when the window is up: cleans the leftover of an update and checks once a day.
    pub fn startup(&mut self) {
        if self.updates_off() { return; }
        crate::update::cleanup();
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        if self.progress.auto_update && now.saturating_sub(self.progress.last_check) > crate::update::EVERY_SECONDS { self.start_check(); self.progress.checked(now); }
    }

    /// Starts a check for a new version in a background thread.
    pub(super) fn start_check(&mut self) {
        if self.upd_rx.is_some() { return; }
        let (tx, rx) = channel();
        let v = self.version.clone();
        self.upd = Upd::Checking;
        self.upd_rx = Some(rx);
        std::thread::spawn(move || { let _ = tx.send(UpdMsg::Checked(crate::update::check(&v))); });
    }

    /// Starts downloading and installing the new version in a background thread.
    pub(super) fn start_install(&mut self) {
        let Upd::Found(info) = self.upd.clone() else { return };
        if self.upd_rx.is_some() { return; }
        let (tx, rx) = channel();
        self.upd = Upd::Installing;
        self.upd_rx = Some(rx);
        std::thread::spawn(move || { let _ = tx.send(UpdMsg::Installed(crate::update::install(&info))); });
    }

    /// Looks for the answer of the background thread. It runs on every frame and does nothing when there is no answer yet.
    pub(super) fn poll_update(&mut self) {
        let Some(rx) = &self.upd_rx else { return };
        let Ok(msg) = rx.try_recv() else { return };
        self.upd_rx = None;
        match msg {
            UpdMsg::Checked(Ok(Some(i))) => self.upd = Upd::Found(i),
            UpdMsg::Checked(Ok(None)) => self.upd = Upd::UpToDate,
            UpdMsg::Checked(Err(_)) => self.upd = Upd::Failed,
            UpdMsg::Installed(Ok(path)) => { let _ = std::process::Command::new(path).spawn(); self.quit = true; }
            UpdMsg::Installed(Err(_)) => self.upd = Upd::InstallFailed,
        }
    }

    /// Draws the about screen: identity, update, privacy and links.
    pub(super) fn about_screen(&mut self) {
        let c = self.cols();
        let (x0, cw) = self.column();
        let pw = cw - 32.0;
        let (px, ix, iw) = (x0 + 16.0, x0 + 32.0, pw - 32.0);
        let mut y = BAR;
        // identity
        self.panel(px, y, pw, 154.0);
        self.label("Almighty 24", ix, y + 30.0, 22.0, true, c.text, Align::Left);
        let v = self.trn("version_fmt", &[&self.version.clone()]);
        self.label(&v, ix, y + 58.0, 15.0, false, c.sub, Align::Left);
        let l = self.tr("about_licence");
        self.label(&l, ix, y + 80.0, 15.0, false, c.sub, Align::Left);
        let n = self.tr(self.privacy_key());
        let lines = self.gfx.wrap(&n, 13.0, false, iw);
        for (i, l) in lines.iter().take(3).enumerate() { self.label(l, ix, y + 102.0 + i as f32 * 16.0, 13.0, false, c.sub, Align::Left); }
        y += 170.0;
        // updates (not in the browser version)
        if !self.updates_off() {
        let status = match &self.upd {
            Upd::Idle => String::new(),
            Upd::Checking => self.tr("update_checking"),
            Upd::UpToDate => self.tr("update_none"),
            Upd::Failed => self.tr("update_fail"),
            Upd::Found(i) => self.trn("update_available", &[&i.version]),
            Upd::Installing => self.tr("update_installing"),
            Upd::InstallFailed => self.tr("update_fail_install"),
        };
        let busy = self.upd_rx.is_some();
        let found = if let Upd::Found(i) = &self.upd { Some(i.clone()) } else { None };
        let notes: Vec<String> = found.as_ref().map(|i| self.gfx.wrap(&i.notes.replace('\n', " "), 13.0, false, iw)).unwrap_or_default();
        let notes_h = if found.is_some() && !notes.is_empty() { notes.len().min(4) as f32 * 16.0 + 12.0 } else { 0.0 };
        let h2 = 168.0 + 64.0 + if found.is_some() { 64.0 + notes_h } else { 0.0 };
        self.panel(px, y, pw, h2);
        let t = self.tr("settings_updates");
        self.label(&t, ix, y + 28.0, 18.0, true, c.text, Align::Left);
        self.label(&status, ix, y + 54.0, 15.0, true, if found.is_some() { BLUE } else { c.sub }, Align::Left);
        let t = self.tr("update_auto");
        self.label(&t, ix, y + 86.0, 15.0, false, c.sub, Align::Left);
        let labels = vec![self.tr("off"), self.tr("on")];
        let on = self.progress.auto_update;
        self.choice(ix, y + 100.0, iw / 2.0, &labels, on as usize, 2, &|i| Do::AutoUpdate(i == 1));
        let mut by = y + 168.0;
        if !busy { let b = self.tr("update_check"); self.btn(&b, ix, by, iw, 1, Do::Check); }
        by += 64.0;
        if found.is_some() && !busy {
            let b = self.tr("update_install");
            self.btn(&b, ix, by, iw, 0, Do::Install);
            by += 64.0;
            for (i, l) in notes.iter().take(4).enumerate() { self.label(l, ix, by + 8.0 + i as f32 * 16.0, 13.0, false, c.sub, Align::Left); }
        }
        y += h2 + 16.0;
        }
        // links (the Store build is a children's app and shows no outside links)
        if !cfg!(feature = "store") {
            self.panel(px, y, pw, 152.0);
            let b = self.tr("about_source");
            self.btn(&b, ix, y + 16.0, iw, 1, Do::Open(crate::update::SOURCE.into()));
            let b = self.tr("about_versions");
            self.btn(&b, ix, y + 80.0, iw, 1, Do::Open(crate::update::PAGE.into()));
        }
        let title = self.tr("about");
        self.top_bar(&title, true, "");
        let _ = BAR;
    }

    /// Draws the settings screen: theme, language, cockatiel gender and a link to the about screen.
    pub(super) fn settings(&mut self) {
        let c = self.cols();
        let (x0, cw) = self.column();
        let pw = cw - 32.0;
        let start = self.hits.len();
        let y = BAR - self.scroll;
        let hx = if self.web { 76.0 } else { 0.0 };
        self.panel(x0 + 16.0, y, pw, 252.0 + 88.0 + 208.0 + 104.0 + hx);
        let ix = x0 + 32.0;
        let iw = pw - 32.0;
        let t = self.tr("setting_theme");
        self.label(&t, ix, y + 28.0, 18.0, true, c.text, Align::Left);
        let labels: Vec<String> = ["theme_auto", "theme_light", "theme_dark", "theme_amoled"].iter().map(|k| self.tr(k)).collect();
        let th = self.choice(ix, y + 48.0, iw, &labels, self.progress.theme as usize, 4, &|i| Do::Theme(i as u8));
        let ly = y + 48.0 + th + 28.0;
        let t = self.tr("setting_language");
        self.label(&t, ix, ly, 18.0, true, c.text, Align::Left);
        let labels = vec![self.tr("theme_auto"), "Português".to_string(), "English".to_string()];
        let lh = self.choice(ix, ly + 20.0, iw, &labels, self.progress.language as usize, 4, &|i| Do::Lang(i as u8));
        let gy = ly + 20.0 + lh + 28.0;
        let t = self.tr("setting_gender");
        self.label(&t, ix, gy, 18.0, true, c.text, Align::Left);
        let labels = vec![self.tr("gender_f"), self.tr("gender_m")];
        let gh = self.choice(ix, gy + 20.0, iw, &labels, self.progress.male as usize, 4, &|i| Do::Gender(i == 1));
        let hy = gy + 20.0 + gh + 28.0;
        let t = self.tr("setting_hand");
        self.label(&t, ix, hy, 18.0, true, c.text, Align::Left);
        let labels = vec![self.tr("hand_right"), self.tr("hand_left")];
        let hh = self.choice(ix, hy + 20.0, iw, &labels, self.progress.left_handed as usize, 4, &|i| Do::Hand(i == 1));
        let ny = hy + 20.0 + hh + 28.0;
        let t = self.tr("setting_nudges");
        self.label(&t, ix, ny, 18.0, true, c.text, Align::Left);
        let labels = vec![self.tr("off"), self.tr("on")];
        let nh = self.choice(ix, ny + 20.0, iw, &labels, self.progress.indirect_help as usize, 4, &|i| Do::Nudges(i == 1));
        let mut zy = ny + 20.0 + nh + 28.0;
        if self.web {
            // Vibration only exists in the browser version (phones); Windows has none.
            let t = self.tr("setting_haptics");
            self.label(&t, ix, zy, 18.0, true, c.text, Align::Left);
            let labels = vec![self.tr("off"), self.tr("buzz_low"), self.tr("buzz_mid"), self.tr("buzz_high")];
            let vh = self.choice(ix, zy + 20.0, iw, &labels, self.progress.haptics as usize, 4, &|i| Do::Haptics(i as u8));
            zy += 20.0 + vh + 28.0;
        }
        let t = self.tr("setting_size");
        self.label(&t, ix, zy, 18.0, true, c.text, Align::Left);
        let labels: Vec<String> = ["size_s", "size_m", "size_l", "size_xl"].iter().map(|k| self.tr(k)).collect();
        self.choice(ix, zy + 20.0, iw, &labels, self.progress.ui_size as usize, 4, &|i| Do::Size(i as u8));
        let ay = y + 252.0 + 88.0 + 208.0 + 104.0 + hx + 16.0;
        self.panel(x0 + 16.0, ay, pw, 192.0);
        self.btn(&self.tr("about_more"), ix, ay + 128.0, iw, 1, Do::Go(Screen::About));
        let t = self.tr("about");
        self.label(&t, ix, ay + 28.0, 18.0, true, c.text, Align::Left);
        let v = self.trn("version_fmt", &[&self.version.clone()]);
        self.label(&v, ix, ay + 56.0, 15.0, false, c.sub, Align::Left);
        let n = self.tr(self.privacy_key());
        let lines = self.gfx.wrap(&n, 15.0, false, iw);
        for (i, l) in lines.iter().take(2).enumerate() { self.label(l, ix, ay + 80.0 + i as f32 * 20.0, 15.0, false, c.sub, Align::Left); }
        self.finish_scroll(start, ay + 192.0 + self.scroll + 16.0);
        let title = self.tr("settings");
        self.top_bar(&title, true, "");
    }

    /// Draws the parents area. A question must be answered first. Then it shows the solutions option, the start level and the reset.
    pub(super) fn parents_screen(&mut self) {
        let c = self.cols();
        let (x0, cw) = self.column();
        let pw = cw - 32.0;
        if !self.parents.open {
            let q = self.trn("parent_gate", &[&self.parents.a.to_string(), &self.parents.b.to_string()]);
            let lines = self.gfx.wrap(&q, 20.0, true, cw - 48.0);
            for (i, l) in lines.iter().enumerate() { self.label(l, x0 + 24.0, BAR + 24.0 + i as f32 * 26.0, 20.0, true, c.text, Align::Left); }
            let ty = BAR + 24.0 + lines.len() as f32 * 26.0 + 16.0;
            let tw = (cw - 48.0 - GAP * 2.0) / 3.0;
            for (i, o) in self.parents.options.clone().iter().enumerate() {
                let tx = x0 + 24.0 + i as f32 * (tw + GAP);
                self.tile(tx, ty, tw, tw, c.card, c.border, 1.0, Some(Do::Gate(*o)));
                self.label(&o.to_string(), tx + tw / 2.0, ty + tw / 2.0, 24.0, true, c.text, Align::Center);
            }
        } else {
            let y = BAR;
            let ix = x0 + 32.0;
            let iw = pw - 32.0;
            self.panel(x0 + 16.0, y, pw, 304.0);
            let t = self.tr("show_solutions");
            self.label(&t, ix, y + 28.0, 18.0, true, c.text, Align::Left);
            let labels = vec![self.tr("off"), self.tr("on")];
            let sel = self.progress.show_solutions as usize;
            let h1 = self.choice(ix, y + 48.0, iw / 2.0, &labels, sel, 2, &|i| Do::Solutions(i == 1));
            let ty = y + 48.0 + h1 + 24.0;
            let t = self.tr("start_tier");
            self.label(&t, ix, ty, 18.0, true, c.text, Align::Left);
            let labels: Vec<String> = (1..=self.tiers()).map(|n| n.to_string()).collect();
            let sel = (self.progress.start_tier - 1).max(0) as usize;
            let h2 = self.choice(ix, ty + 20.0, iw, &labels, sel, 5, &|i| Do::StartTier(i as i64 + 1));
            let st = self.trn("stats_fmt", &[&self.progress.correct.to_string(), &self.progress.answered.to_string()]);
            self.label(&st, ix, ty + 20.0 + h2 + 24.0, 15.0, false, c.sub, Align::Left);
            let b = self.tr("reset_progress");
            let u = self.tr("unlock_all");
            self.btn(&u, x0 + 16.0, y + 304.0 + 16.0, pw, 1, Do::UnlockAsk);
            self.btn(&b, x0 + 16.0, y + 304.0 + 16.0 + 64.0, pw, 2, Do::ResetAsk);
        }
        let title = self.tr("parents");
        self.top_bar(&title, true, "");
    }
}
