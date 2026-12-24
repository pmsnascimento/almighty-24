//! Settings, the parents menu, the About screen and the daily update check.

use super::*;

/// One row of a settings card: a title key (empty for none), the choices, the selected one and what each choice does.
struct SettingRow { key: &'static str, labels: Vec<String>, selected: usize, columns: usize, mk: Box<dyn Fn(usize) -> Do> }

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
        self.label(&t, ix, y + 28.0, 14.0, true, BLUE, Align::Left);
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

    /// The height of a block of choices.
    fn choice_h(w: f32, n: usize, columns: usize) -> f32 {
        let cw = (w - 8.0 * (columns as f32 - 1.0)) / columns as f32;
        let rows = (n + columns - 1) / columns;
        rows as f32 * cw.min(64.0) + (rows as f32 - 1.0) * 8.0
    }

    /// Draws a card with a blue title and one or more rows of settings. Returns the height of the card.
    fn section(&mut self, x: f32, y: f32, pw: f32, title_key: &str, rows: Vec<SettingRow>) -> f32 {
        let c = self.cols();
        let (ix, iw) = (x + 16.0, pw - 32.0);
        let body: f32 = rows.iter().map(|r| if r.key.is_empty() { 0.0 } else { 20.0 } + Self::choice_h(iw, r.labels.len(), r.columns)).sum::<f32>() + 28.0 * (rows.len() as f32 - 1.0);
        let h = 62.0 + body + 20.0;
        self.panel(x, y, pw, h);
        let t = self.tr(title_key);
        self.label(&t, ix, y + 28.0, 14.0, true, BLUE, Align::Left);
        let mut ry = y + 66.0;
        for r in rows {
            let off = if r.key.is_empty() { 0.0 } else { 20.0 };
            if !r.key.is_empty() {
                let t = self.tr(r.key);
                self.label(&t, ix, ry, 18.0, true, c.text, Align::Left);
            }
            let ch = self.choice(ix, ry + off, iw, &r.labels, r.selected, r.columns, &*r.mk);
            ry += off + ch + 28.0;
        }
        h
    }

    /// Draws the settings screen in titled cards: look, language, game, sound (web only) and a link to the about screen.
    pub(super) fn settings(&mut self) {
        let c = self.cols();
        let (x0, cw) = self.column();
        let pw = cw - 32.0;
        let start = self.hits.len();
        let px = x0 + 16.0;
        let mut y = BAR - self.scroll;
        let look = vec![
            SettingRow { key: "setting_theme", labels: ["theme_auto", "theme_light", "theme_dark", "theme_amoled"].iter().map(|k| self.tr(k)).collect(), selected: self.progress.theme as usize, columns: 4, mk: Box::new(|i| Do::Theme(i as u8)) },
            SettingRow { key: "setting_size", labels: ["size_s", "size_m", "size_l", "size_xl"].iter().map(|k| self.tr(k)).collect(), selected: self.progress.ui_size as usize, columns: 4, mk: Box::new(|i| Do::Size(i as u8)) },
        ];
        y += self.section(px, y, pw, "sec_look", look) + 16.0;
        let lang = vec![SettingRow { key: "", labels: std::iter::once(self.tr("theme_auto")).chain(crate::pack::LANGS.iter().map(|(_, n)| n.to_string())).collect(), selected: self.progress.language as usize, columns: 4, mk: Box::new(|i| Do::Lang(i as u8)) }];
        y += self.section(px, y, pw, "sec_language", lang) + 16.0;
        let game = vec![
            SettingRow { key: "setting_gender", labels: vec![self.tr("gender_f"), self.tr("gender_m")], selected: self.progress.male as usize, columns: 4, mk: Box::new(|i| Do::Gender(i == 1)) },
            SettingRow { key: "setting_hand", labels: vec![self.tr("hand_right"), self.tr("hand_left")], selected: self.progress.left_handed as usize, columns: 4, mk: Box::new(|i| Do::Hand(i == 1)) },
            SettingRow { key: "setting_nudges", labels: vec![self.tr("off"), self.tr("on")], selected: self.progress.indirect_help as usize, columns: 4, mk: Box::new(|i| Do::Nudges(i == 1)) },
        ];
        y += self.section(px, y, pw, "sec_game", game) + 16.0;
        if self.web {
            // Vibration only exists in the browser version (phones); Windows has none.
            let sound = vec![SettingRow { key: "setting_haptics", labels: vec![self.tr("off"), self.tr("buzz_low"), self.tr("buzz_mid"), self.tr("buzz_high")], selected: self.progress.haptics as usize, columns: 4, mk: Box::new(|i| Do::Haptics(i as u8)) }];
            y += self.section(px, y, pw, "sec_sound", sound) + 16.0;
        }
        let (ix, iw) = (x0 + 32.0, pw - 32.0);
        let ay = y;
        self.panel(px, ay, pw, 192.0);
        self.btn(&self.tr("about_more"), ix, ay + 128.0, iw, 1, Do::Go(Screen::About));
        let t = self.tr("about");
        self.label(&t, ix, ay + 28.0, 14.0, true, BLUE, Align::Left);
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
