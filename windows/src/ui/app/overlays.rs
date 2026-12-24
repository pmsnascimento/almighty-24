//! Layers over a screen: dialogs (present, question, solution, reset) and the small notice at the bottom.

use super::*;

/// Layers drawn over the current screen.
impl App {
    /// True when no dialog is open.
    pub(super) fn dialog_is_none(&self) -> bool { matches!(self.dialog, Dialog::None) }

    /// Shows a short message at the bottom.
    pub(super) fn show_toast(&mut self, text: String) { self.toast = Some((text, self.now)); }

    /// A small label at the bottom that tells the player what just happened. It fades after a few seconds.
    pub(super) fn toast_layer(&mut self) {
        let Some((text, at)) = self.toast.clone() else { return };
        let age = self.now - at;
        if age > 3.0 { self.toast = None; return; }
        let k = (age / 0.2).min(1.0).min((3.0 - age) / 0.4).max(0.0);
        let (x0, cw) = self.column_full();
        let size = 15.0;
        let w = (self.gfx.text_width(&text, size, true) + 40.0).min(cw - 24.0);
        let y = self.lh - 84.0 + (1.0 - k) * 16.0;
        self.gfx.rrect(x0 + (cw - w) / 2.0, y, w, 40.0, 20.0, Some(color(BLUE, k)), None);
        if k > 0.5 { self.label(&text, x0 + cw / 2.0, y + 20.0, size, true, [255, 255, 255], Align::Center); }
    }

    /// Draws the open dialog (a gift, a question, a solution or a reset check) over a dimmed screen.
    pub(super) fn dialog_layer(&mut self) {
        let c = self.cols();
        if matches!(self.dialog, Dialog::None) { return; }
        self.hits.clear();
        let is_gift = matches!(self.dialog, Dialog::Gift { .. });
        // A present covers the whole window (opaque, no cross); other dialogs dim it, and a tap outside closes them.
        self.gfx.rrect(0.0, 0.0, self.lw, self.lh, 0.0, Some(color(if is_gift { c.bg } else { [0, 0, 0] }, if is_gift { 1.0 } else { 0.55 })), None);
        self.hit(0.0, 0.0, self.lw, self.lh, if is_gift { Do::Noop } else { Do::CloseDialog });
        let (x0, cw) = self.column_full();
        let mw = cw - 48.0;
        let mx = x0 + 24.0;
        let cx = x0 + cw / 2.0;
        // The modal content is measured first, then drawn centred.
        let update_lines = if matches!(self.dialog, Dialog::Update) { self.update_lines(mw - 48.0) } else { Vec::new() };
        let height = match &self.dialog { Dialog::Update => 250.0 + update_lines.len() as f32 * 18.0 + if update_lines.is_empty() { 0.0 } else { 30.0 }, Dialog::Tabuada { result, .. } => if result.is_some() { 380.0 } else { 260.0 }, Dialog::Solution(_) => 200.0, Dialog::Gift { .. } => 540.0f32.min(self.lh - 16.0).max(470.0), _ => 240.0 };
        let top = ((self.lh - height) / 2.0).max(8.0);
        if !is_gift {
            self.gfx.rrect(mx, top, mw, height, 32.0, Some(color(c.bg, 1.0)), Some((color(c.border, 1.0), 1.0)));
            self.hit(mx, top, mw, height, Do::Noop);
        }
        if !matches!(self.dialog, Dialog::Reset | Dialog::Unlock | Dialog::Gift { .. } | Dialog::Update) {
            self.tile(mx + mw - 52.0, top + 12.0, 40.0, 40.0, c.card, c.border, 1.0, Some(Do::CloseDialog));
            self.label("x", mx + mw - 32.0, top + 31.0, 20.0, true, c.sub, Align::Center);
        }
        let ix = mx + 24.0;
        let iw = mw - 48.0;
        match std::mem::replace(&mut self.dialog, Dialog::None) {
            Dialog::Tabuada { tab, q, result, practice } => {
                let t = self.tr(if practice { "practice_title" } else { "help_title" });
                self.label(&t, cx, top + 36.0, 18.0, true, c.sub, Align::Center);
                self.label(&q.text, cx, top + 86.0, 40.0, true, BLUE, Align::Center);
                let tw = (iw - GAP * 2.0) / 3.0;
                for (i, o) in q.options.iter().enumerate() {
                    let tx = ix + i as f32 * (tw + GAP);
                    let right = result.is_some() && *o == q.answer;
                    self.tile(tx, top + 120.0, tw, tw, if right { GREEN } else { c.card }, c.border, 1.0, if result.is_none() { Some(Do::Answer(i)) } else { None });
                    self.label(&o.to_string(), tx + tw / 2.0, top + 120.0 + tw / 2.0, 28.0, true, if right { [255, 255, 255] } else { c.text }, Align::Center);
                }
                if let Some(r) = result {
                    let ty = top + 120.0 + tw + 28.0;
                    let msg = if r { self.tr(if practice { "practice_ok" } else { "help_ok" }) } else { self.trn("tabuada_bad", &[&q.answer.to_string()]) };
                    self.label(&msg, cx, ty, 17.0, true, if r { GREEN } else { ORANGE }, Align::Center);
                    let mut by = ty + 24.0;
                    if !r || practice { let b = self.tr("tabuada_again"); self.btn(&b, ix, by, iw, 1, Do::AskAgain); by += 64.0; }
                    let b = self.tr("close");
                    self.btn(&b, ix, by, iw, 0, Do::CloseDialog);
                }
                self.dialog = Dialog::Tabuada { tab, q, result, practice };
            }
            Dialog::Solution(s) => {
                let t = self.tr("solution_title");
                self.label(&t, cx, top + 36.0, 18.0, true, c.sub, Align::Center);
                self.label(&format!("{s} = 24"), cx, top + 84.0, 24.0, true, BLUE, Align::Center);
                let b = self.tr("close");
                self.btn(&b, ix, top + 124.0, iw, 0, Do::CloseDialog);
                self.dialog = Dialog::Solution(s);
            }
            Dialog::Gift { id, wrap, taps, need, tap_at, open_at } => {
                let opened = open_at >= 0.0;
                let ot = if opened { self.now - open_at } else { -1.0 };
                let name = self.tr(&format!("acc_{id}"));
                // title and a line under it
                if ot > 0.6 {
                    let a = ((ot - 0.6) / 0.3).clamp(0.0, 1.0);
                    self.label(&name, cx, top + 34.0, 24.0, true, color_mix(BLUE, c.bg, a), Align::Center);
                    let say = self.tr(&format!("acc_say_{id}"));
                    for (k, l) in self.gfx.wrap(&say, 15.0, false, iw).iter().take(2).enumerate() { self.label(l, cx, top + 66.0 + k as f32 * 20.0, 15.0, false, color_mix(c.sub, c.bg, a), Align::Center); }
                } else {
                    let t = self.tr("acc_new");
                    self.label(&t, cx, top + 34.0, 22.0, true, c.text, Align::Center);
                    let hint = if taps == 0 || self.now - tap_at > 2.5 { self.tr("gift_tap") } else { self.tr(&format!("gift_t{}", 1 + (taps as usize - 1) % 5)) };
                    for (k, l) in self.gfx.wrap(&hint, 15.0, false, iw).iter().take(2).enumerate() { self.label(l, cx, top + 66.0 + k as f32 * 20.0, 15.0, false, c.sub, Align::Center); }
                }
                let size = 250.0;
                let (bx, by) = (cx - size / 2.0, top + 112.0);
                let age = self.now - tap_at;
                let shake = if taps == 0 { (self.now * 3.2).sin() * 1.6 } else { (age * 38.0).sin() * 7.5 * (-age * 5.5).exp() + (self.now * 3.2).sin() * 1.0 };
                let loose = if opened { 1.0 } else { taps as f32 / need as f32 };
                if opened {
                    let rk = (1.0 - ot / 2.2).clamp(0.0, 1.0);
                    art::rays(&mut self.gfx, cx, top + 215.0, 150.0 * (1.0 - (-3.0 * ot).exp()), self.now, rk.max(0.35));
                }
                art::gift(&mut self.gfx, bx, by, size, wrap, shake, loose, ot, false);
                if opened {
                    art::confetti(&mut self.gfx, cx, by + 70.0, size, ot);
                    let k = (1.0 - (-5.0 * ot).exp() * (9.0 * ot).cos()).max(0.0);
                    let isz = 150.0 * k;
                    let iy = top + 255.0 - 50.0 * (1.0 - (-4.0 * ot).exp()) + (self.now * 2.6).sin() * 3.0;
                    acc::draw_icon(&mut self.gfx, id, cx - isz / 2.0, iy - isz / 2.0, isz);
                    if ot > 0.9 {
                        let b = self.tr("acc_wear");
                        self.btn(&b, ix, top + 392.0, iw, 0, Do::PutOn(id));
                        let b = self.tr("acc_keep");
                        self.btn(&b, ix, top + 458.0, iw, 1, Do::CloseDialog);
                    }
                } else {
                    self.hit(bx, by, size, size, Do::TapGift);
                }
                self.dialog = Dialog::Gift { id, wrap, taps, need, tap_at, open_at };
            }
            Dialog::Unlock => {
                let t = self.tr("unlock_confirm");
                for (k, l) in self.gfx.wrap(&t, 18.0, true, iw).iter().take(3).enumerate() { self.label(l, cx, top + 40.0 + k as f32 * 24.0, 18.0, true, c.text, Align::Center); }
                let b = self.tr("unlock_all");
                self.btn(&b, ix, top + 120.0, iw, 0, Do::UnlockDo);
                let b = self.tr("cancel");
                self.btn(&b, ix, top + 184.0, iw, 1, Do::CloseDialog);
                self.dialog = Dialog::Unlock;
            }
            Dialog::Reset => {
                let t = self.tr("reset_confirm");
                self.label(&t, cx, top + 44.0, 20.0, true, c.text, Align::Center);
                let b = self.tr("delete");
                self.btn(&b, ix, top + 80.0, iw, 2, Do::ResetDo);
                let b = self.tr("cancel");
                self.btn(&b, ix, top + 148.0, iw, 1, Do::CloseDialog);
                self.dialog = Dialog::Reset;
            }
            Dialog::Update => {
                let ver = if let Upd::Found(i) = &self.upd { i.version.clone() } else { String::new() };
                let t = self.trn("update_available", &[&ver]);
                self.label(&t, cx, top + 44.0, 20.0, true, c.text, Align::Center);
                let mut y = top + 76.0;
                if !update_lines.is_empty() {
                    let h = self.tr("update_news");
                    self.label(&h, ix, y + 6.0, 14.0, true, c.sub, Align::Left);
                    y += 26.0;
                    for l in &update_lines { self.label(l, ix, y + 6.0, 13.0, false, c.text, Align::Left); y += 18.0; }
                    y += 8.0;
                }
                let b = self.tr("update_win_hint");
                for (k, l) in self.gfx.wrap(&b, 12.0, false, iw).iter().take(2).enumerate() { self.label(l, cx, y + 8.0 + k as f32 * 14.0, 12.0, false, c.sub, Align::Center); }
                y += 40.0;
                let b = self.tr("update_install");
                self.btn(&b, ix, y, iw, 0, Do::Install);
                let b = self.tr("update_later");
                self.btn(&b, ix, y + 64.0, iw, 1, Do::CloseDialog);
                self.dialog = Dialog::Update;
            }
            Dialog::None => {}
        }
    }

    /// The wrapped "what is new" lines of the version that was found.
    fn update_lines(&mut self, width: f32) -> Vec<String> {
        let Upd::Found(i) = self.upd.clone() else { return Vec::new() };
        let pt = self.lang().starts_with("pt");
        let mut out = Vec::new();
        for n in crate::update::notes_for(&i.notes, pt, 5) {
            let text = format!("• {n}");
            out.extend(self.gfx.wrap(&text, 13.0, false, width).into_iter().take(2));
        }
        out.truncate(8);
        out
    }
}
