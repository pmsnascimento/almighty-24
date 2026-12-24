//! The wardrobe: pick a cockatiel (swipe), a place on the body and what she wears.

use super::*;

/// The wardrobe.
impl App {
    /// Draws the wardrobe: the cockatiel, the places on the body and the accessories to wear.
    pub(super) fn wardrobe(&mut self) {
        let c = self.cols();
        let (x0, cw) = self.column();
        let pw = cw - 32.0;
        let now = self.now;
        let owned: Vec<String> = self.content.skins.iter().filter(|k| self.progress.owns(&k.id)).map(|k| k.id.clone()).collect();
        if !owned.contains(&self.ward.skin) { self.ward.skin = owned.first().cloned().unwrap_or_default(); }
        let skin_id = self.ward.skin.clone();
        let slot = Slot::ALL[self.ward.slot.min(3)];
        let outfit = self.progress.outfit(&skin_id);
        // --- the grid of accessories scrolls under the fixed top part ---
        const TOP: f32 = 236.0;
        let start = self.hits.len();
        let tw = (pw - 8.0 * 3.0) / 4.0;
        // The normal page lists one place of the body. The special page lists every open season, one after the other.
        let today = acc::today();
        let seasons = acc::active_seasons(today);
        let special = self.ward.special && !seasons.is_empty();
        let groups: Vec<(Option<&str>, Vec<u8>)> = if special { seasons.iter().map(|s| (Some(*s), acc::ids_of_season(s))).collect() } else { vec![(None, acc::ids_of(slot))] };
        let visible = acc::visible_ids(today);
        let have = visible.iter().filter(|i| self.progress.owns_acc(**i)).count();
        let mut y = BAR + TOP - self.scroll;
        let count = self.content.text(&self.lang(), "ward_count", &[&have.to_string(), &visible.len().to_string()]);
        self.label(&count, x0 + 16.0, y + 20.0, 14.0, true, c.sub, Align::Left);
        y += 44.0;
        for (season, ids) in &groups {
          if let Some(s) = season {
            let name = self.tr(&format!("season_{s}"));
            self.label(&name, x0 + 16.0, y + 8.0, 14.0, true, c.text, Align::Left);
            y += 26.0;
          }
          for row in ids.chunks(4) {
            for (i, id) in row.iter().enumerate() {
                let id = *id;
                let tx = x0 + 16.0 + i as f32 * (tw + 8.0);
                let own = self.progress.owns_acc(id);
                let wrapped = !own && self.progress.has_pending_gift(id);
                let place = acc::slot_of(id).unwrap_or(slot);
                let worn = outfit[place.index()] == id;
                self.tile(tx, y, tw, tw, if worn { c.bubble } else { c.card }, if worn { BLUE } else { c.border }, if worn { 4.0 } else { 1.0 }, Some(if own { Do::WearAcc(id) } else if wrapped { Do::OpenGift(id) } else { Do::LockedAcc }));
                if own {
                    acc::draw_icon(&mut self.gfx, id, tx + tw * 0.12, y + tw * 0.12, tw * 0.76);
                    let n = self.tr(&format!("acc_{id}"));
                    let fs = if self.gfx.text_width(&n, 11.0, true) > tw + 6.0 && !n.contains(' ') { 9.5 } else { 11.0 };
                    let lines = self.gfx.wrap(&n, fs, true, tw + 6.0);
                    for (k, l) in lines.iter().take(2).enumerate() { self.label(l, tx + tw / 2.0, y + tw + 10.0 + k as f32 * 13.0, fs, true, c.text, Align::Center); }
                } else {
                    art::gift(&mut self.gfx, tx + tw * 0.2, y + tw * 0.18, tw * 0.6, id as usize, 0.0, 0.0, -1.0, !wrapped);
                }
            }
            y += tw + 34.0;
          }
        }
        let content_h = y + self.scroll - BAR + 8.0;
        self.scroll_max = (content_h - (self.lh - BAR)).max(0.0);
        self.scroll = self.scroll.clamp(0.0, self.scroll_max);
        self.finish_scroll(start, content_h);
        // --- fixed top part ---
        self.gfx.rrect(0.0, BAR, self.lw, TOP, 0.0, Some(color(c.bg, 1.0)), None);
        self.hit(0.0, BAR, self.lw, TOP, Do::Noop);
        
        let msize = 120.0;
        let my = BAR + 4.0;
        let sing = self.sing_ok();
        let pose = self.ward.anim.pose(now, Mood::Idle, &mut self.rng, sing);
        let pose = Pose { dress: if outfit == [0; 4] { [255, 0, 0, 0] } else { outfit }, ..pose };
        let mx = x0 + 16.0 + 44.0;
        if let Some(sk) = self.content.skins.iter().find(|k| k.id == skin_id).cloned() { self.mascot_skin(&sk, mx, my, msize, pose); }
        let name = self.skin_name(&skin_id);
        self.label(&name, mx + msize / 2.0, my + msize + 6.0, 13.0, true, c.sub, Align::Center);
        // Dots show how many cockatiels there are and which one is on. The player swipes to change.
        if owned.len() > 1 {
            let n = owned.len().min(12);
            let at = owned.iter().position(|k| *k == skin_id).unwrap_or(0);
            let gap = 11.0;
            let dx0 = mx + msize / 2.0 - gap * (n as f32 - 1.0) / 2.0;
            for i in 0..n {
                let r = if i == at { 4.0 } else { 3.0 };
                let col = if i == at { BLUE } else { c.border };
                self.gfx.circle(dx0 + i as f32 * gap, my + msize + 22.0, r, Some(color(col, 1.0)), None);
            }
            // From time to time she looks to the side and peeps, to tell the player to swipe.
            if now >= self.ward.hint_at && now - self.ward.text_at > read_time(&self.ward.text) {
                let mut n = self.rng.below(WARD_HINTS) as usize;
                if n == self.ward.last_hint { n = (n + 1) % WARD_HINTS as usize; }
                self.ward.last_hint = n;
                self.ward.text = self.tr(&format!("ward_swipe_{}", n + 1));
                self.ward.text_at = now;
                let a = if self.rng.below(2) == 0 { Act::Left } else { Act::Right };
                self.ward.anim.cue(a, now, &mut self.rng);
                self.pick_sound(&[Kind::Piu, Kind::Call, Kind::Peep, Kind::Tweet]);
                self.ward.given += 1;
                self.ward.hint_at = if self.ward.given >= 4 { 1e9 } else { now + 12.0 + self.rng.below(14000) as f32 / 1000.0 };
            }
        }
        let bx = mx + msize + 52.0;
        let age = now - self.ward.text_at;
        let life = read_time(&self.ward.text);
        let k = Self::pop(age, life);
        if k > 0.02 { let t = self.ward.text.clone(); self.bubble(&t, bx, my + 50.0, x0 + cw - 16.0 - bx, k, false); }
        // the four places: head, face, neck, wing
        let ty = BAR + TOP - 82.0;
        let n_tiles = if seasons.is_empty() { 4.0 } else { 5.0 };
        let sw = (pw - 8.0 * (n_tiles - 1.0)) / n_tiles;
        for (i, sl) in Slot::ALL.iter().enumerate() {
            let tx = x0 + 16.0 + i as f32 * (sw + 8.0);
            let on = i == self.ward.slot && !special;
            self.tile(tx, ty, sw, 74.0, if on { c.bubble } else { c.card }, if on { BLUE } else { c.border }, if on { 3.0 } else { 1.0 }, Some(Do::WardSlot(i)));
            let w = outfit[i];
            if w > 0 { acc::draw_icon(&mut self.gfx, w, tx + sw / 2.0 - 17.0, ty + 6.0, 34.0); }
            let l = self.tr(sl.key());
            self.label(&l, tx + sw / 2.0, ty + 58.0, 12.0, true, if on { c.text } else { c.sub }, Align::Center);
        }
        // The special button only exists while a special time of the year is open.
        if !seasons.is_empty() {
            let tx = x0 + 16.0 + 4.0 * (sw + 8.0);
            self.tile(tx, ty, sw, 74.0, if special { c.bubble } else { c.card }, if special { BLUE } else { c.border }, if special { 3.0 } else { 1.0 }, Some(Do::WardSpecial));
            art::gold_star(&mut self.gfx, tx + sw / 2.0, ty + 23.0, 17.0);
            let l = self.tr("ward_special");
            self.label(&l, tx + sw / 2.0, ty + 58.0, 12.0, true, if special { c.text } else { c.sub }, Align::Center);
        }
        // take everything off
        let sb = self.tr("ward_strip");
        let bw = self.gfx.text_width(&sb, 12.0, true) + 20.0;
        self.tile(x0 + cw - 16.0 - bw, my + 96.0, bw, 30.0, c.card, c.border, 1.0, Some(Do::Strip));
        self.label(&sb, x0 + cw - 16.0 - bw / 2.0, my + 111.0, 12.0, true, c.text, Align::Center);
        let title = self.tr("wardrobe");
        self.top_bar(&title, true, "");
    }
}
