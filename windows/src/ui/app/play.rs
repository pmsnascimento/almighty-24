//! A game of 24: the board, the moves, hints and the win screen with the egg.

use super::*;

/// The most helps a player can use in one game. Each one costs a seed of the reward.
pub const MAX_HELPS: u8 = 2;

/// The puzzle screen.
impl App {
    // ----- play -----
    pub(super) fn start_play(&mut self, tier: i64, level: usize, seed: i64) {
        let puzzle = Generator::new(seed, &self.content.tiers).next(tier);
        // Cards and operators change place in every game, so the player has to look.
        let cards = self.rng.shuffled(&puzzle.cards);
        let game = Game::new(&cards);
        let ops: [usize; 4] = { let v = self.rng.shuffled(&[0usize, 1, 2, 3]); [v[0], v[1], v[2], v[3]] };
        let say = self.say(Cat::Start, "");
        self.play = Some(Play { tier, level, game, puzzle, sel_a: None, sel_op: None, hint: None, helps: 0, ops, say, last_say: String::new(), say_at: 0.0, last_input: self.now, thought: None, thought_at: -100.0, mood: Mood::Idle, won: false, reward: None, won_at: 0.0, anim: Anim::new(), party: 0, extra: 0, idea: false, taps: 0, taps_need: 5, tap_at: -10.0, hatch_at: -10.0, peeped: false, chosen_at: -10.0, lonely: 0 });
        self.screen = Screen::Play { tier, level, seed };
        self.dialog = Dialog::None;
    }

    /// The operation for a button position.
    pub(super) fn op_of(i: usize) -> Op { Op::ALL[i] }
    /// The sign for an operation, with a real minus sign.
    pub(super) fn op_symbol(op: Op) -> String { if op == Op::Sub { "−".into() } else { op.symbol().to_string() } }
    /// The text key of the name of an operation.
    pub(super) fn op_noun(op: Op) -> &'static str { match op { Op::Add => "opn_add", Op::Sub => "opn_sub", Op::Mul => "opn_mul", Op::Div => "opn_div" } }

    /// Draws the puzzle screen: the four cards, the operation buttons, the mascot and her words.
    pub(super) fn play_screen(&mut self) {
        let c = self.cols();
        let (x0, cw) = self.column();
        let Some(mut pl) = self.play.take() else { return };
        let title = if pl.level > 0 {
            let w = self.content.world_of_tier(pl.tier);
            let e = w.egg_of(pl.level);
            format!("{} · {}", self.trn("level_fmt", &[&self.content.egg_number(pl.tier, e).to_string()]), self.trn("game_fmt", &[&(pl.level + 1 - w.first_level(e)).to_string()]))
        } else { self.tr("free_play") };
        // In a wide window the cockatiel and her bubble are in the free side, so the board gets the whole height.
        let head = if self.wide { 0.0 } else { 96.0 };
        let avail = self.lh - BAR - head - GAP * 4.0 - 16.0 - if self.progress.show_solutions { 52.0 } else { 0.0 };
        let side = (cw - 32.0).min((avail + GAP * 1.5) / 1.5);
        let card = (side - GAP) / 2.0;
        let small = (side - GAP * 3.0) / 4.0;
        let used = head + if self.wide { 0.0 } else { GAP } + card * 2.0 + GAP * 2.0 + small * 2.0 + GAP * 2.0 + if self.progress.show_solutions { 52.0 } else { 0.0 };
        let sx = x0 + (cw - side) / 2.0;
        let mut y = BAR + ((self.lh - BAR - used) / 2.0).max(0.0);
        // mascot and bubble
        let skin_id = self.progress.selected_skin.clone();
        let sing = self.sing_ok();
        let pose = pl.anim.pose(self.now, pl.mood, &mut self.rng, sing);
        let (mx, my, ms) = if self.wide { let (wm, wt, _) = self.wide_mascot(); (self.side_cx() - wm / 2.0, wt, wm) } else { (sx, y + 8.0, 80.0) };
        self.mascot(&skin_id, mx, my, ms, pose);
        self.side_drawn = true;
        self.mascot_rect = (0.0, 0.0, 0.0);
        // The bubble is only there while she speaks. When the player waits for a while she thinks out loud.
        let now = self.now;
        if pl.say != pl.last_say { pl.last_say = pl.say.clone(); pl.say_at = now; }
        let idle_from = pl.last_input.max(pl.thought_at + 4.8);
        if pl.thought.is_none() && !pl.won && pl.lonely < MAX_LONELY && now - idle_from >= 14.0 + 2.0 * pl.lonely as f32 + (pl.thought_at * 7.0).fract() * 4.0 && now - pl.say_at > read_time(&pl.say) + SPEECH_PAUSE {
            pl.lonely += 1;
            let lang = self.lang();
            // Waiting a long time: she thinks (a tiny peep) or, when gentle hints are on, says a very light hint about this very game.
            let roll = self.rng.below(10);
            let cat = if !self.progress.indirect_help { Cat::Think } else if roll < 6 { Cat::Nudge } else if roll < 8 { Cat::Idea } else { Cat::Think };
            pl.idea = cat != Cat::Think;
            let male = self.progress.male;
            let text = if cat == Cat::Nudge {
                match hints::next(&pl.game, 3) {
                    Hint::Step(a, b, op) => {
                        let pick = if self.rng.below(2) == 0 { a } else { b };
                        let n = pl.game.cards()[pick].as_ref().map(|e| e.value().to_string()).unwrap_or_default();
                        let noun = self.tr(Self::op_noun(op));
                        let left = pl.game.cards().iter().flatten().count();
                        let word = match (lang.as_str(), left) { ("pt", 4) => "quatro", ("pt", 3) => "três", ("pt", _) => "duas", ("es", 4) => "cuatro", ("es", 3) => "tres", ("es", _) => "dos", ("fr", 4) => "quatre", ("fr", 3) => "trois", ("fr", _) => "deux", (_, 4) => "four", (_, 3) => "three", _ => "two" };
                        self.content.say(&lang, Cat::Nudge, &noun, &mut self.rng, &mut self.recent, male).replace("{n}", &n).replace("{left}", word)
                    }
                    _ => self.content.say(&lang, Cat::Undo, "", &mut self.rng, &mut self.recent, male),
                }
            } else { self.content.say(&lang, cat, "", &mut self.rng, &mut self.recent, male) };
            pl.thought = Some(text);
            pl.thought_at = now;
            pl.anim.cue(Act::Think, now, &mut self.rng);
            self.sound(Kind::Peep);
        }
        if pl.thought.as_ref().map_or(false, |x| now - pl.thought_at > read_time(x) + 0.4) { pl.thought = None; }
        let (text, age, life, thought) = if now - pl.say_at < read_time(&pl.say) + 0.35 { (pl.say.clone(), now - pl.say_at, read_time(&pl.say), false) }
            else if let Some(t) = &pl.thought { (t.clone(), now - pl.thought_at, read_time(t), !pl.idea) } else { (String::new(), -1.0, 0.0, false) };
        let k = Self::pop(age, life);
        if k > 0.02 {
            if self.wide { let (_, _, bb) = self.wide_mascot(); self.bubble_above(&text, self.side_cx(), bb, 300.0, k, thought); } else { self.bubble(&text, sx + 92.0, y + 48.0, side - 92.0, k, thought); }
        }
        y += head + if self.wide { 0.0 } else { GAP };
        // cards
        let hot: Vec<usize> = match &pl.hint { Some(Hint::Step(a, b, _)) => vec![*a, *b], _ => vec![] };
        let hot_op = match &pl.hint { Some(Hint::Step(_, _, op)) => Some(*op), _ => None };
        for r in 0..2 {
            for cc in 0..2 {
                let i = r * 2 + cc;
                let (tx, ty) = (sx + cc as f32 * (card + GAP), y + r as f32 * (card + GAP));
                let e = pl.game.cards()[i].clone();
                let sel = pl.sel_a == Some(i);
                let glow = hot.contains(&i);
                let label = e.as_ref().map(|e| e.value().to_string()).unwrap_or_default();
                let bg = if e.is_none() { c.slot } else if sel { BLUE } else { c.card };
                let border = if glow { ORANGE } else if sel { BLUE } else { c.border };
                self.tile(tx, ty, card, card, bg, border, if sel || glow { 4.0 } else { 1.0 }, if e.is_some() { Some(Do::Card(i)) } else { None });
                if e.is_some() {
                    let n = label.chars().count();
                    let fs = card * if n <= 2 { 0.46 } else if n <= 4 { 0.34 } else { 0.22 };
                    self.label(&label, tx + card / 2.0, ty + card / 2.0, fs, true, if sel { [255, 255, 255] } else { c.text }, Align::Center);
                }
            }
        }
        y += card * 2.0 + GAP * 2.0;
        for (pos, &i) in pl.ops.iter().enumerate() {
            let op = Self::op_of(i);
            let on = pl.sel_op == Some(i);
            let tx = sx + pos as f32 * (small + GAP);
            let hotb = hot_op == Some(op);
            self.tile(tx, y, small, small, if on { BLUE } else { c.card }, if hotb { ORANGE } else { c.border }, if hotb { 4.0 } else { 1.0 }, Some(Do::Op(i)));
            self.label(&Self::op_symbol(op), tx + small / 2.0, y + small / 2.0, small * 0.5, true, if on { [255, 255, 255] } else { c.text }, Align::Center);
        }
        y += small + GAP;
        // Undo on the left, a big Help in the middle (two blocks wide), Restart on the right.
        let can_help = pl.helps < MAX_HELPS && !pl.won && !pl.game.finished();
        let actions: [(Icon, &str, bool, Do, usize); 3] = [
            (Icon::Undo, "undo", pl.game.can_undo() && !pl.won, Do::Undo, 1),
            (Icon::Help, "help", can_help, Do::Help, 2),
            (Icon::Restart, "restart", !pl.won, Do::Restart, 1),
        ];
        let mut col = 0usize;
        for (ic, key, enabled, act, span) in actions {
            let tx = sx + col as f32 * (small + GAP);
            let wdt = small * span as f32 + GAP * (span as f32 - 1.0);
            let big = span == 2;
            let (bg, border) = if big { (if enabled { BLUE } else { [0x9F, 0xB9, 0xEE] }, BLUE) } else { (c.card, c.border) };
            self.tile(tx, y, wdt, small, bg, border, 1.0, if enabled { Some(act) } else { None });
            let tc = if big { [255, 255, 255] } else if enabled { c.text } else { c.sub };
            art::icon(&mut self.gfx, ic, tx + wdt / 2.0 - 14.0, y + small / 2.0 - 22.0, tc, if enabled { (self.now % 2.4) / 2.4 } else { 0.0 });
            let mut t = self.tr(key);
            if key == "help" { t = format!("{} ({})", t, MAX_HELPS.saturating_sub(pl.helps)); }
            self.label(&t, tx + wdt / 2.0, y + small / 2.0 + 18.0, if big { 14.0 } else { 11.0 }, true, if big { [255, 255, 255] } else { c.sub }, Align::Center);
            col += span;
        }
        if self.progress.show_solutions {
            y += small + GAP;
            let t = self.tr("solution");
            self.tile(sx, y, side, 40.0, c.bg, c.border, 1.0, if !pl.won { Some(Do::Solution) } else { None });
            self.label(&t, sx + side / 2.0, y + 20.0, 15.0, true, c.text, Align::Center);
        }
        self.top_bar(&title, true, "");
        self.play = Some(pl);
        if self.play.as_ref().map_or(false, |p| p.won) { self.win_layer(); }
    }

    /// Draws the win screen, with the egg that hatches when there is a reward.
    pub(super) fn win_layer(&mut self) {
        let c = self.cols();
        let (x0, cw) = self.column();
        let Some(pl) = self.play.take() else { return };
        self.hits.clear();
        self.gfx.rrect(0.0, 0.0, self.lw, self.lh, 0.0, Some(color(c.bg, 1.0)), None);
        let t = self.now - pl.won_at;
        // A full egg shows up only after she has celebrated for a while. Until then it is the normal win screen.
        let celebrating = pl.reward.is_some() && pl.taps == 0 && t < EGG_DELAY;
        let hatching = pl.reward.is_some() && !celebrating;
        let waiting = hatching && pl.taps < pl.taps_need;
        let ht = self.now - pl.hatch_at;
        let mut y = (self.lh - 560.0).max(16.0) / 2.0;
        let mut anim = Anim { ..Anim::new() };
        let mut pose = anim.pose(self.now, Mood::Cheer, &mut self.rng, true);
        // Each party has its own dance, and a few more chirps while the player looks at it.
        const PARTY_ACTS: [Act; 8] = [Act::Bounce, Act::Dance, Act::Twirl, Act::Giggle, Act::Dance, Act::Wow, Act::Bounce, Act::Twirl];
        pose.act = PARTY_ACTS[pl.party % PARTY_ACTS.len()];
        pose.a = (if hatching { ht } else { t } / 0.3).clamp(0.0, 1.0);
        let mut pl = pl;
        if hatching && !waiting && !pl.peeped && ht > 0.9 { pl.peeped = true; self.v_delight(); }
        if self.now - pl.chosen_at < 2.5 { pose.act = Act::Hearts; }
        if !waiting && pl.extra == 0 && (if hatching { ht } else { t }) > 3.3 { pl.extra = 1; self.v_good(); }
        if !waiting && pl.extra == 1 && (if hatching { ht } else { t }) > 6.3 { pl.extra = 2; self.v_streak(); }
        let mx = x0 + cw / 2.0;
        if let Some(rw) = pl.reward.as_ref().filter(|_| hatching) {
            if waiting {
                // A mystery egg: it sways by itself, jumps when it is tapped and cracks more each time.
                let since = self.now - pl.tap_at;
                let jolt = if since < 0.6 { (since * 22.0).sin() * 14.0 * (1.0 - since / 0.6) } else { 0.0 };
                let sway = (self.now * 2.4).sin() * 3.0 + (self.now * 5.3).sin() * (1.0 + 4.0 * pl.taps as f32 / pl.taps_need as f32);
                let hop = if since < 0.3 { -(since * PI / 0.3).sin() * 14.0 } else { 0.0 };
                let crack = pl.taps as f32 / pl.taps_need as f32;
                let (ew, eh) = (130.0, 165.0);
                art::egg_mystery(&mut self.gfx, mx - ew / 2.0, y + 22.0 + hop, ew, eh, crack, sway + jolt, self.now);
                self.hit(mx - 80.0, y, 160.0, 210.0, Do::TapEgg);
            } else {
                // It opens: shell pieces fly out, a flash, and the cockatiel springs in.
                art::celebration(&mut self.gfx, pl.party, x0, y, cw, 200.0, (self.now % 3.2) / 3.2);
                let k = if ht <= 0.0 { 0.0 } else { 1.0 - (-5.0 * ht).exp() * (11.0 * ht).cos() };
                let size = 150.0 * k.max(0.01);
                let base_y = y + 190.0;
                let mut pose = pose;
                if ht < 1.0 { pose.act = Act::Hop; pose.a = 1.0; }
                self.mascot_skin(rw, mx - size / 2.0, base_y - size, size, pose);
                if ht < 0.7 {
                    art::egg_burst(&mut self.gfx, mx, y + 110.0, ht);
                }
            }
            y += 210.0;
        } else {
            art::celebration(&mut self.gfx, pl.party, x0, y, cw, 260.0, (self.now % 3.2) / 3.2);
            let id = self.progress.selected_skin.clone();
            self.mascot(&id, mx - 95.0, y + 35.0, 190.0, pose);
            y += 260.0;
        }
        let msg = if waiting { self.tr(if pl.taps == 0 { "egg_mystery" } else { "egg_tap" }) } else if hatching { self.tr("hatch_title") } else { pl.say.clone() };
        for l in self.gfx.wrap(&msg, 24.0, true, cw - 64.0).iter().take(3) { self.label(l, mx, y + 14.0, 24.0, true, c.text, Align::Center); y += 30.0; }
        y += 8.0;
        if waiting { self.play = Some(pl); return; }
        if let Some(rw) = pl.reward.as_ref().filter(|_| hatching) {
            if ht > 0.8 {
                let n = self.skin_name(&rw.id);
                self.label(&n, mx, y + 12.0, 20.0, true, BLUE, Align::Center);
            }
            y += 32.0;
            let b = self.tr("choose_mascot");
            if ht > 1.2 {
                if pl.chosen_at > 0.0 { let d = self.tr("mascot_chosen"); self.btn(&d, x0 + 32.0, y, cw - 64.0, 0, Do::Noop); }
                else { self.btn(&b, x0 + 32.0, y, cw - 64.0, 1, Do::ChooseMascot); }
            }
            y += 68.0;
        }
        // What the game holds now: a replay with help never takes seeds away.
        let seeds_now = if pl.level > 0 { self.progress.seeds_for(pl.tier, pl.level) } else { 3 - pl.helps as i64 };
        art::seed_row(&mut self.gfx, mx, y, seeds_now, self.content.seeds_per_game, 34.0, c.border);
        y += 46.0;
        let ex = format!("{} = 24", pl.game.expression().unwrap_or_default());
        self.label(&ex, mx, y + 10.0, 18.0, false, c.sub, Align::Center);
        y += 36.0;
        let world_games = self.content.world_of_tier(pl.tier).games();
        if (pl.level >= 1 && pl.level < world_games) || pl.level == 0 {
            let b = self.tr("next");
            self.btn(&b, x0 + 32.0, y, cw - 64.0, 0, Do::Next);
            y += 68.0;
        }
        // Always possible, with or without all the seeds: play the same game again.
        let b = self.tr("repeat");
        self.btn(&b, x0 + 32.0, y, cw - 64.0, if (pl.level >= 1 && pl.level < world_games) || pl.level == 0 { 1 } else { 0 }, Do::Repeat);
        y += 68.0;
        let b = self.tr("home");
        self.btn(&b, x0 + 32.0, y, cw - 64.0, 1, Do::Back);
        self.play = Some(pl);
    }

    /// Clears the selected card and operation and the hint.
    pub(super) fn reset_move(&mut self) {
        let s = self.say(Cat::Again, "");
        if let Some(pl) = &mut self.play { pl.hint = None; pl.sel_a = None; pl.sel_op = None; pl.mood = Mood::Idle; pl.say = s; }
    }

    /// Shows the next hint step and marks that help was used. She says which operation to look at, or suggests an undo when the cards cannot make 24.
    pub(super) fn apply_help(&mut self) {
        let Some(pl) = &mut self.play else { return };
        pl.helps += 1;
        let h = hints::next(&pl.game, 3);
        let step_op = if let Hint::Step(_, _, op) = &h { Some(*op) } else { None };
        pl.hint = Some(h);
        let now = self.now;
        pl.anim.hop_now(now);
        match step_op {
            Some(op) => { let noun = self.tr(Self::op_noun(op)); let s = self.say(Cat::Help, &noun); if let Some(pl) = &mut self.play { pl.say = s; pl.mood = Mood::Idle; } }
            None => { let s = self.say(Cat::Undo, ""); if let Some(pl) = &mut self.play { pl.say = s; pl.mood = Mood::Curious; } }
        }
    }

    /// The player tapped a card: select it, or combine it with the selected card and operation.
    pub(super) fn on_card(&mut self, i: usize) {
        let now = self.now;
        let Some(pl) = &mut self.play else { return };
        if pl.game.finished() || pl.game.cards()[i].is_none() || pl.won { return; }
        let (a, op) = (pl.sel_a, pl.sel_op);
        let mut cat: Option<Cat> = None;
        let mut mini = false;
        let mut tick = false;
        let mut won_reward = None;
        if let (Some(a), Some(opi)) = (a, op) {
            if a != i {
                if pl.game.apply(a, i, Self::op_of(opi)) {
                    pl.hint = None;
                    if pl.game.finished() {
                        if pl.game.won() {
                            pl.won = true; pl.won_at = now; pl.mood = Mood::Cheer; cat = Some(Cat::Win); pl.party = self.rng.below(art::CELEBRATIONS as i64) as usize;
                            if pl.level > 0 { won_reward = Some((pl.tier, pl.level, 3 - pl.helps as i64)); }
                        } else { pl.mood = Mood::Curious; cat = Some(Cat::End); }
                    } else {
                        let atoms: Vec<_> = pl.game.cards().iter().flatten().cloned().collect();
                        if solver::is_solvable(&atoms) { pl.mood = Mood::Good; tick = true; pl.anim.hop_now(now); if self.rng.below(100) < 45 { cat = Some(Cat::Good); } else { pl.last_input = now; if self.rng.below(100) < 35 { mini = true; } } } else { pl.mood = Mood::Curious; if self.rng.below(100) < 65 { cat = Some(Cat::Curious); } else { pl.last_input = now; } }
                    }
                }
                pl.sel_a = None; pl.sel_op = None;
            } else { pl.sel_a = None; pl.sel_op = None; }
        } else { pl.sel_a = if a == Some(i) { None } else { Some(i) }; pl.sel_op = None; }
        if tick { self.buzz(&crate::chirps::BUZZ_TICK); }
        // A remark about a move waits until the child had time to read the last line.
        if matches!(cat, Some(Cat::Good | Cat::Curious)) && self.play.as_ref().map_or(false, |p| self.now - p.say_at < read_time(&p.say) + SPEECH_PAUSE || p.thought.is_some()) { cat = None; }
        let mut reward = None;
        if let Some((t, l, n)) = won_reward { self.progress.finish_level(t, l, n); reward = self.progress.pending_egg(&self.content, t, l); }
        if let Some(c) = cat { let s = self.say(c, ""); if let Some(pl) = &mut self.play { pl.say = s; if reward.is_some() { pl.taps = 0; pl.taps_need = 5 + self.rng.below(8) as u32; pl.tap_at = -10.0; pl.hatch_at = -10.0; pl.peeped = false; pl.chosen_at = -10.0; } pl.reward = reward; } }
        if mini { let a = self.pick(&[Act::Hop, Act::Smile, Act::Wink, Act::Nod]); self.cue_one(&[a]); }
    }
}
