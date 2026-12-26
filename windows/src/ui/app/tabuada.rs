//! The times table game (no seeds, endless) and its presents.

use super::*;

/// The times-table screen.
impl App {
    // ----- times table game -----
    pub(super) fn tab_pick(&mut self, i: usize) {
        let now = self.now;
        let lang = self.lang();
        let Some(t) = &mut self.tabuada else { return };
        if t.picked.is_some() { return; }
        let right = t.q.options[i] == t.q.answer;
        t.picked = Some(i);
        t.picked_at = now;
        t.text_at = now;
        t.mood = if right { Mood::Good } else { Mood::Curious };
        t.anim.hop_now(now);
        let answer = t.q.answer.to_string();
        t.last_input = now;
        t.thought = None;
        t.streak = if right { t.streak + 1 } else { 0 };
        let streak = t.streak;
        t.acc_run = if right { t.acc_run + 1 } else { 0 };
        let acc_won = right && t.acc_run >= t.acc_goal;
        if acc_won { t.acc_run = 0; }
        let mut cat = if !right { Cat::TabBad } else if streak >= 3 && streak % 3 == 0 { Cat::TabStreak } else { Cat::TabGood };
        // Every kind of reaction has its own words, sound and movement, and the choice is random.
        if right {
            let total = { let t = self.tabuada.as_mut().unwrap(); t.total += 1; t.total };
            if total % 10 == 0 { cat = Cat::TabMilestone; }
            else if cat == Cat::TabGood && self.rng.below(4) == 0 { cat = Cat::TabChat; }
        }
        if acc_won {
            // Between 10 and 20 right answers in a row she earns something to wear, until she has them all.
            // While a special time of the year is open, some presents come wrapped for it.
            let pick = { let progress = &self.progress; acc::pick_gift(|a| progress.owns_acc(a), &mut self.rng, acc::today()) };
            if let Some(id) = pick {
                let wrap = acc::wrap_for(id, &mut self.rng);
                let need = 5 + self.rng.below(8) as u32;
                self.progress.add_pending_gift(id);
                self.dialog = Dialog::Gift { id, wrap, taps: 0, need, tap_at: -10.0, open_at: -1.0 };
                self.pick_sound(&[Kind::Happy, Kind::Trill, Kind::Cheer]);
            }
            let goal = 10 + self.rng.below(11) as u32;
            if let Some(t) = &mut self.tabuada { t.acc_goal = goal; }
        }
        let said = self.say_raw(cat);
        let bad = self.content.text(&lang, "tabuada_bad", &[&answer]);
        let party = if cat == Cat::TabMilestone { Some(self.rng.below(art::CELEBRATIONS as i64) as usize) } else { None };
        match cat {
            Cat::TabMilestone => { self.sound(Kind::Win); self.buzz(&crate::chirps::BUZZ_FINISH); self.tab_cue(&[Act::Twirl, Act::Dance, Act::Bounce, Act::Giggle]); }
            Cat::TabStreak => { self.v_streak(); self.tab_cue(&[Act::Dance, Act::Bounce, Act::Twirl, Act::Wow, Act::Stars]); }
            Cat::TabChat => { self.v_tap(); self.tab_cue(&[Act::Wink, Act::Nod, Act::Smile, Act::Giggle, Act::Crest]); }
            Cat::TabGood => { self.v_good(); self.tab_cue(&[Act::Hop, Act::Bounce, Act::Nod, Act::Hearts, Act::Stars, Act::Wink, Act::Giggle, Act::Dance, Act::Smile]); }
            _ => { self.v_soft(); self.tab_cue(&[Act::Left, Act::Right, Act::Nod, Act::Crest]); }
        }
        if let Some(t) = &mut self.tabuada {
            t.text = if right { said } else { format!("{said} {bad}") };
            if let Some(v) = party { t.party = Some((v, now)); }
            t.next_think = now + 9.0;
        }
        self.progress.record_answer(right);
    }

    /// The mascot does one of the acts now, in the times-table screen.
    pub(super) fn tab_cue(&mut self, acts: &[Act]) {
        let a = self.pick(acts);
        let now = self.now;
        if let Some(t) = self.tabuada.as_mut() { t.anim.cue(a, now, &mut self.rng); }
    }

    /// Draws the times-table screen: the question, three answers, the mascot and her words.
    pub(super) fn tabuada_screen(&mut self) {
        let c = self.cols();
        let (x0, cw) = self.column();
        let Some(mut t) = self.tabuada.take() else { return };
        let now = self.now;
        if t.picked.is_some() && now - t.picked_at >= 1.7 { t.q = t.tab.help_question(); t.picked = None; t.mood = Mood::Idle; t.last_input = now; }
        let side = (cw - 32.0).min(420.0);
        let tw = (side - GAP * 2.0) / 3.0;
        let sx = x0 + (cw - side) / 2.0;
        let qh = side * 0.4;
        let head = if self.wide { 0.0 } else { 96.0 };
        let total = head + GAP * 2.0 + qh + GAP * 2.0 + tw;
        let mut y = BAR + ((self.lh - BAR - total) / 2.0).max(0.0);
        let skin_id = self.progress.selected_skin.clone();
        let sing = self.sing_ok();
        let pose = t.anim.pose(now, t.mood, &mut self.rng, sing);
        let (mx, my, ms) = if self.wide { let (wm, wt, _) = self.wide_mascot(); (self.side_cx() - wm / 2.0, wt, wm) } else { (sx, y + 8.0, 80.0) };
        self.mascot(&skin_id, mx, my, ms, pose);
        self.side_drawn = true;
        self.mascot_rect = (0.0, 0.0, 0.0);
        // She speaks about the times table; when the player waits, she thinks out loud.
        if t.thought.is_none() && t.picked.is_none() && t.lonely < MAX_LONELY && now >= t.next_think && now - t.text_at >= read_time(&t.text) + SPEECH_PAUSE && now - t.last_input >= 6.0 {
            let lang = self.lang();
            // Only when the player is slow: she thinks (a tiny peep) or gives a times table hint.
            t.idea = self.progress.indirect_help && self.rng.below(2) == 0;
            let cat = if t.idea { Cat::TabHint } else { Cat::TabThink };
            t.thought = Some(self.content.say(&lang, cat, "", &mut self.rng, &mut self.recent, self.progress.male));
            t.thought_at = now;
            t.lonely += 1;
            t.next_think = now + 9.0 + self.rng.below(3000) as f32 / 1000.0 + 4.8;
            t.anim.cue(Act::Think, now, &mut self.rng);
            self.sound(Kind::Peep);
        }
        if t.thought.as_ref().map_or(false, |x| now - t.thought_at > read_time(x) + 0.4) { t.thought = None; }
        let (txt, age, life, thought) = if now - t.text_at < read_time(&t.text) + 0.35 { (t.text.clone(), now - t.text_at, read_time(&t.text), false) }
            else if let Some(th) = &t.thought { (th.clone(), now - t.thought_at, read_time(th), !t.idea) } else { (String::new(), -1.0, 0.0, false) };
        let k = if age < 0.0 { 0.0 } else { Self::pop(age, life) };
        if k > 0.02 {
            if self.wide { let (_, _, bb) = self.wide_mascot(); self.bubble_above(&txt, self.side_cx(), bb, 300.0, k, thought); } else { self.bubble(&txt, sx + 92.0, y + 48.0, side - 92.0, k, thought); }
        }
        y += head + GAP * 2.0;
        self.gfx.rrect(sx, y, side, qh, 28.0, Some(color(c.card, 1.0)), Some((color(c.border, 1.0), 1.0)));
        self.label(&t.q.text, sx + side / 2.0, y + qh / 2.0, side * 0.15, true, BLUE, Align::Center);
        y += qh + GAP * 2.0;
        for (i, o) in t.q.options.iter().enumerate() {
            let tx = sx + i as f32 * (tw + GAP);
            let done = t.picked.is_some();
            let right = *o == t.q.answer;
            let mine = t.picked == Some(i);
            let (bg, border, bw) = if done && right { (GREEN, c.border, 1.0) } else if done && mine { (c.card, ORANGE, 4.0) } else { (c.card, c.border, 1.0) };
            self.tile(tx, y, tw, tw, bg, border, bw, if done { None } else { Some(Do::TabPick(i)) });
            self.label(&o.to_string(), tx + tw / 2.0, y + tw / 2.0, tw * 0.4, true, if done && right { [255, 255, 255] } else { c.text }, Align::Center);
        }
        if let Some((v, at)) = t.party { if now - at < 3.6 { art::celebration(&mut self.gfx, v, 0.0, 0.0, self.lw, self.lh, (now % 3.2) / 3.2); } else { t.party = None; } }
        self.tabuada = Some(t);
        let title = self.tr("practice_title");
        self.top_bar(&title, true, "");
    }

    /// Opens the times-table question in a dialog.
    pub(super) fn open_tabuada(&mut self, practice: bool) {
        let mut tab = Tabuada::new(clock_seed());
        let q = tab.help_question();
        self.dialog = Dialog::Tabuada { tab, q, result: None, practice };
    }
}
