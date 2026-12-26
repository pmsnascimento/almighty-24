//! The home screen, the worlds, an egg and the collection of cockatiels.

use super::*;

/// The main menus.
impl App {
    // ----- screens -----
    pub(super) fn home(&mut self) {
        let c = self.cols();
        let (x0, cw) = self.column();
        let side = (cw - 48.0).min(360.0);
        let tile = (side - GAP) / 2.0;
        let sx = x0 + (cw - side) / 2.0;
        // A wide window has no mascot in the column, so the buttons sit in the middle of it.
        let tiles_top = if self.wide { ((self.lh + BAR - (tile * 2.0 + GAP)) / 2.0).max(BAR + 8.0) } else { self.lh - 16.0 - (tile * 2.0 + GAP) };
        if let Upd::Found(i) = self.upd.clone() {
            let t = self.trn("update_available", &[&i.version]);
            let tw = self.gfx.text_width(&t, 14.0, true) + 32.0;
            let px = x0 + (cw - tw) / 2.0;
            self.gfx.rrect(px, 72.0, tw, 44.0, 22.0, Some(color(BLUE, 1.0)), None);
            self.label(&t, px + 16.0, 94.0, 14.0, true, [255, 255, 255], Align::Left);
            self.hit(x0 + (cw - tw) / 2.0, 72.0, tw, 44.0, Do::OpenUpdate);
        }
        // collection of cockatiels, mute, and settings (press and hold: the parents menu)
        self.tile(x0 + cw - 244.0, 16.0, 48.0, 48.0, c.card, c.border, 1.0, Some(Do::Go(Screen::Wardrobe)));
        art::icon(&mut self.gfx, Icon::Hanger, x0 + cw - 234.0, 26.0, c.text, (self.now % 2.8) / 2.8);
        self.tile(x0 + cw - 184.0, 16.0, 48.0, 48.0, c.card, c.border, 1.0, Some(Do::Go(Screen::Collection)));
        art::icon(&mut self.gfx, Icon::Egg, x0 + cw - 174.0, 26.0, c.text, (self.now % 2.4) / 2.4);
        self.tile(x0 + cw - 124.0, 16.0, 48.0, 48.0, c.card, c.border, 1.0, Some(Do::ToggleMute));
        art::icon(&mut self.gfx, if self.progress.muted { Icon::Mute } else { Icon::Sound }, x0 + cw - 114.0, 26.0, c.text, 0.0);
        self.tile(x0 + cw - 64.0, 16.0, 48.0, 48.0, c.card, c.border, 1.0, Some(Do::Go(Screen::Settings)));
        if let Some(h) = self.hits.last_mut() { h.long = Some(Do::Go(Screen::Parents)); }
        let ph = (self.now % 12.0) / 12.0;
        art::icon(&mut self.gfx, Icon::Settings, x0 + cw - 54.0, 26.0, c.text, ph);
        // She chirps on her own on the home screen: soon after it opens, then every few seconds.
        if self.now >= self.home_chirp_at && self.home_idle < MAX_LONELY_HOME {
            self.home_idle += 1;
            self.v_idle();
            if self.rng.below(3) == 0 { let a = self.pick(&[Act::Smile, Act::Nod, Act::Crest, Act::Hop, Act::Wink]); let n = self.now; self.home_anim.cue(a, n, &mut self.rng); }
            self.home_chirp_at = self.now + 15.0 + self.rng.below(20000) as f32 / 1000.0;
        }
        // mascot block
        // In a wide window she goes big to the free side; otherwise she is above the buttons and shrinks if the window is short.
        let (ms, mx, top) = if self.wide {
            let ms = (self.lw * 0.5 - 48.0).min(self.lh * 0.5).min(300.0);
            (ms, self.side_cx(), (self.lh - (ms + 110.0)) / 2.0)
        } else {
            let ms = (tiles_top - BAR - 24.0 - 94.0).clamp(96.0, 160.0);
            (ms, x0 + cw / 2.0, BAR + (tiles_top - BAR - (ms + 94.0)) / 2.0)
        };
        self.side_drawn = true;
        let skin_id = self.progress.selected_skin.clone();
        let sing = self.sing_ok();
        let pose = self.home_anim.pose(self.now, Mood::Idle, &mut self.rng, sing);
        self.mascot(&skin_id, mx - ms / 2.0, top, ms, pose);
        // Playing with her: a click, a double click, a long press and a stroke with the pointer each get a different reaction.
        self.mascot_rect = (mx - ms / 2.0, top, ms);
        self.hits.push(Hit { x: mx - ms / 2.0, y: top, w: ms, h: ms, act: Do::PetTap, long: Some(Do::PetHold) });
        self.label("24", mx, top + ms + 36.0, 56.0, true, BLUE, Align::Center);
        let seeds = self.trn("seeds_fmt", &[&self.progress.total_seeds().to_string()]);
        self.label(&seeds, mx, top + ms + 82.0, 15.0, false, c.sub, Align::Center);
        // buttons
        let rows = [
            [("play", Do::PlayNow, true, 24.0), ("practice", Do::Practice, false, 20.0)],
            [("worlds", Do::Go(Screen::Worlds), false, 20.0), ("free_play", Do::FreePlay, false, 20.0)],
        ];
        for (r, row) in rows.iter().enumerate() {
            for (i, (key, act, primary, fs)) in row.iter().enumerate() {
                let (tx, ty) = (sx + i as f32 * (tile + GAP), tiles_top + r as f32 * (tile + GAP));
                let (bg, br) = if *primary { (BLUE, BLUE) } else { (c.card, c.border) };
                self.tile(tx, ty, tile, tile, bg, br, 1.0, Some(act.clone()));
                let text = self.tr(key);
                self.label(&text, tx + tile / 2.0, ty + tile / 2.0, *fs, true, if *primary { [255, 255, 255] } else { c.text }, Align::Center);
            }
        }
    }

    /// Draws the list of worlds with their eggs.
    pub(super) fn worlds(&mut self) {
        let c = self.cols();
        let (x0, cw) = self.column();
        let start = self.hits.len();
        let mut y = BAR - self.scroll;
        let tw = (cw - 32.0 - GAP * 2.0) / 3.0;
        let mut eggs: Vec<(i64, usize)> = Vec::new();
        for w in &self.content.worlds { for i in 0..w.eggs.len() { eggs.push((w.tier, i)); } }
        for (n, (tier, i)) in eggs.iter().enumerate() {
            let (tier, i) = (*tier, *i);
            let (col, row) = (n % 3, n / 3);
            let (ex, ey) = (x0 + 16.0 + col as f32 * (tw + GAP), y + row as f32 * (tw + GAP));
            let skin = self.content.skin(&self.content.world_of_tier(tier).eggs[i].skin).clone();
            let open = self.progress.egg_open(&self.content, tier, i);
            let hatched = self.progress.egg_hatched(tier, i);
            let act = if open { Some(Do::Go(Screen::Egg(tier, i))) } else { None };
            self.tile(ex, ey, tw, tw, c.bg, if open { if hatched { skin.crest } else { BLUE } } else { c.border }, if open { 3.0 } else { 1.0 }, act);
            if hatched { self.mascot_skin(&skin, ex + tw * 0.2, ey + tw * 0.04, tw * 0.6, Pose::still(Mood::Idle)); }
            else { art::egg_mystery(&mut self.gfx, ex + tw * 0.3, ey + tw * 0.08, tw * 0.4, tw * 0.5, 0.0, 0.0, 0.0); }
            self.label(&(n + 1).to_string(), ex + tw / 2.0, ey + tw * 0.7, 18.0, true, if open { c.text } else { c.sub }, Align::Center);
            let t = format!("{}/{}", self.progress.egg_seeds(&self.content, tier, i), self.progress.egg_max_seeds(&self.content, tier, i));
            self.label(&t, ex + tw / 2.0, ey + tw * 0.88, 11.0, true, c.sub, Align::Center);
        }
        y += ((eggs.len() + 2) / 3) as f32 * (tw + GAP) + 4.0;
        let note = self.tr("unlock_world");
        for (k, l) in self.gfx.wrap(&note, 13.0, false, cw - 48.0).iter().enumerate() { self.label(l, x0 + cw / 2.0, y + 8.0 + k as f32 * 16.0, 13.0, false, c.sub, Align::Center); }
        y += 60.0;
        self.finish_scroll(start, y + self.scroll);
        let right = self.trn("seeds_fmt", &[&self.progress.total_seeds().to_string()]);
        let title = self.tr("worlds");
        self.top_bar(&title, true, &right);
    }

    /// Draws one egg: its seeds and its games.
    pub(super) fn egg_screen(&mut self, tier: i64, egg_i: usize) {
        let c = self.cols();
        let (x0, cw) = self.column();
        let start = self.hits.len();
        let world = self.content.world_of_tier(tier).clone();
        let egg = world.eggs[egg_i].clone();
        let skin = self.content.skin(&egg.skin).clone();
        let first = world.first_level(egg_i);
        let (have, max) = (self.progress.egg_seeds(&self.content, tier, egg_i), self.progress.egg_max_seeds(&self.content, tier, egg_i));
        // Top panel: the cockatiel (or a mystery egg), its seeds and what is still needed.
        let missing = max - have;
        let mut y = BAR - self.scroll;
        let pw = cw - 32.0;
        self.panel(x0 + 16.0, y, pw, 104.0);
        if self.progress.egg_hatched(tier, egg_i) { self.mascot_skin(&skin, x0 + 32.0, y + 16.0, 72.0, Pose::still(Mood::Idle)); }
        else {
            art::egg_mystery(&mut self.gfx, x0 + 36.0, y + 16.0, 56.0, 72.0, 0.0, 0.0, 0.0);
            if self.progress.egg_pending(&self.content, tier, egg_i) { self.hit(x0 + 16.0, y, 104.0, 104.0, Do::OpenEgg(tier, egg_i)); }
        }
        let name = if self.progress.egg_hatched(tier, egg_i) { self.skin_name(&skin.id) } else { self.tr("egg_secret") };
        self.label(&name, x0 + 120.0, y + 34.0, 20.0, true, c.text, Align::Left);
        self.label(&format!("{have}/{max}"), x0 + 120.0, y + 58.0, 15.0, false, c.sub, Align::Left);
        let pending = self.progress.egg_pending(&self.content, tier, egg_i);
        let note = if pending { self.tr("egg_tap") } else if missing > 0 && !self.progress.egg_hatched(tier, egg_i) { self.trn("seeds_goal", &[&missing.to_string()]) } else { self.tr("egg_hatched") };
        let lines = self.gfx.wrap(&note, 12.0, false, pw - 120.0);
        for (i, l) in lines.iter().take(2).enumerate() { self.label(l, x0 + 120.0, y + 78.0 + i as f32 * 14.0, 12.0, false, c.sub, Align::Left); }
        y += 104.0 + 16.0;
        // Grid of games, three in a row. A game is tappable when it is open.
        let tw = (pw - GAP * 2.0) / 3.0;
        let spg = self.content.seeds_per_game;
        for (n, l) in (first..first + egg.games).enumerate() {
            let (col, row) = (n % 3, n / 3);
            let (tx, ty) = (x0 + 16.0 + col as f32 * (tw + GAP), y + row as f32 * (tw + GAP));
            let open = self.progress.level_open(&self.content, tier, l);
            let seeds = self.progress.seeds_for(tier, l);
            let seed = tier * 100000 + l as i64;
            let act = if open { Some(Do::Go(Screen::Play { tier, level: l, seed })) } else { None };
            self.tile(tx, ty, tw, tw, c.card, if open { if self.progress.egg_hatched(tier, egg_i) { skin.crest } else { BLUE } } else { c.border }, if open { 3.0 } else { 1.0 }, act);
            self.label(&format!("{}", n + 1), tx + tw / 2.0, ty + tw * 0.36, 24.0, true, if open { c.text } else { c.sub }, Align::Center);
            art::seed_row(&mut self.gfx, tx + tw / 2.0, ty + tw * 0.58, seeds, spg, 16.0, c.border);
        }
        let rows = (egg.games + 2) / 3;
        y += rows as f32 * (tw + GAP) + 8.0;
        self.finish_scroll(start, y + self.scroll - BAR + BAR);
        let title = self.trn("level_fmt", &[&self.content.egg_number(tier, egg_i).to_string()]);
        self.top_bar(&title, true, "");
    }

    /// The egg that was full but not opened yet: a full screen on top of the egg list, with the same taps and the same opening as after a game.
    pub(super) fn egg_overlay(&mut self) {
        let c = self.cols();
        let (x0, cw) = self.column();
        let Some(mut ov) = self.egg_ov.take() else { return };
        self.hits.clear();
        self.gfx.rrect(0.0, 0.0, self.lw, self.lh, 0.0, Some(color(c.bg, 1.0)), None);
        let waiting = ov.taps < ov.taps_need;
        let ht = self.now - ov.hatch_at;
        let mut y = (self.lh - 420.0).max(16.0) / 2.0;
        let mx = x0 + cw / 2.0;
        if waiting {
            let since = self.now - ov.tap_at;
            let jolt = if since < 0.6 { (since * 22.0).sin() * 14.0 * (1.0 - since / 0.6) } else { 0.0 };
            let sway = (self.now * 2.4).sin() * 3.0 + (self.now * 5.3).sin() * (1.0 + 4.0 * ov.taps as f32 / ov.taps_need as f32);
            let hop = if since < 0.3 { -(since * PI / 0.3).sin() * 14.0 } else { 0.0 };
            let crack = ov.taps as f32 / ov.taps_need as f32;
            art::egg_mystery(&mut self.gfx, mx - 65.0, y + 22.0 + hop, 130.0, 165.0, crack, sway + jolt, self.now);
            self.hit(mx - 80.0, y, 160.0, 210.0, Do::TapEgg);
        } else {
            art::celebration(&mut self.gfx, ov.party, x0, y, cw, 200.0, (self.now % 3.2) / 3.2);
            let k = if ht <= 0.0 { 0.0 } else { 1.0 - (-5.0 * ht).exp() * (11.0 * ht).cos() };
            let size = 150.0 * k.max(0.01);
            let mut pose = Anim::new().pose(self.now, Mood::Cheer, &mut self.rng, true);
            pose.act = if ov.chosen_at > 0.0 && self.now - ov.chosen_at < 2.5 { Act::Hearts } else { Act::Hop };
            pose.a = 1.0;
            let skin = ov.skin.clone();
            self.mascot_skin(&skin, mx - size / 2.0, y + 190.0 - size, size, pose);
            if ht < 0.7 { art::egg_burst(&mut self.gfx, mx, y + 110.0, ht); }
            if !ov.peeped && ht > 0.9 { ov.peeped = true; self.v_delight(); }
        }
        y += 210.0;
        let msg = self.tr(if waiting { if ov.taps == 0 { "egg_mystery" } else { "egg_tap" } } else { "hatch_title" });
        for l in self.gfx.wrap(&msg, 24.0, true, cw - 64.0).iter().take(2) { self.label(l, mx, y + 14.0, 24.0, true, c.text, Align::Center); y += 30.0; }
        y += 8.0;
        if !waiting {
            if ht > 0.8 { let n = self.skin_name(&ov.skin.id); self.label(&n, mx, y + 12.0, 20.0, true, BLUE, Align::Center); }
            y += 32.0;
            if ht > 1.2 {
                if ov.chosen_at > 0.0 { let d = self.tr("mascot_chosen"); self.btn(&d, x0 + 32.0, y, cw - 64.0, 0, Do::Noop); }
                else { let b = self.tr("choose_mascot"); self.btn(&b, x0 + 32.0, y, cw - 64.0, 1, Do::ChooseMascot); }
                y += 68.0;
                let b = self.tr("close");
                self.btn(&b, x0 + 32.0, y, cw - 64.0, 1, Do::CloseEgg);
            }
        }
        self.egg_ov = Some(ov);
    }

    /// Draws the collection of cockatiels, owned and not yet owned.
    pub(super) fn collection(&mut self) {
        let c = self.cols();
        let (x0, cw) = self.column();
        let start = self.hits.len();
        let pw = cw - 32.0;
        let tw = (pw - GAP * 2.0) / 3.0;
        let skins: Vec<Skin> = self.content.skins.clone();
        let mut y = BAR - self.scroll;
        for row in skins.chunks(3) {
            for (i, sk) in row.iter().enumerate() {
                let tx = x0 + 16.0 + i as f32 * (tw + GAP);
                let own = self.progress.owns(&sk.id);
                let sel = self.progress.selected_skin == sk.id;
                self.tile(tx, y, tw, tw, if sel { c.bubble } else { c.card }, if sel { BLUE } else { c.border }, if sel { 4.0 } else { 1.0 }, if own { Some(Do::Pick(sk.id.clone())) } else { None });
                if own { self.mascot_skin(sk, tx + tw * 0.1, y + tw * 0.1, tw * 0.8, Pose::still(Mood::Idle)); }
                else { art::egg_mystery(&mut self.gfx, tx + tw * 0.3, y + tw * 0.15, tw * 0.4, tw * 0.5, 0.0, 0.0, 0.0); }
                if own {
                    let n = self.skin_name(&sk.id);
                    self.label(&n, tx + tw / 2.0, y + tw + 12.0, 13.0, true, c.text, Align::Center);
                } else {
                    let note = self.trn("complete_world", &[&self.content.number_of_skin(&sk.id).to_string()]);
                    let lines = self.gfx.wrap(&note, 11.0, false, tw);
                    for (k, l) in lines.iter().take(2).enumerate() { self.label(l, tx + tw / 2.0, y + tw + 10.0 + k as f32 * 13.0, 11.0, false, c.sub, Align::Center); }
                }
            }
            y += tw + 30.0 + GAP;
        }
        // The accessories have their own wardrobe.
        let b = self.tr("wardrobe");
        self.btn(&b, x0 + 16.0, y, pw, 1, Do::Go(Screen::Wardrobe));
        y += 64.0;
        self.finish_scroll(start, y + self.scroll - BAR + BAR + 8.0);
        let title = self.tr("collection");
        self.top_bar(&title, true, "");
    }
}
