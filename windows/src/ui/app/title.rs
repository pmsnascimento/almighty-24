//! Our own title bar (the Windows frame has no caption) and the window buttons.

use super::*;

/// The title bar.
impl App {
    // ----- title bar (the window has no standard Windows caption) -----
    pub(super) fn title_bar(&mut self) {
        let c = self.cols();
        let w = self.lw;
        self.gfx.rrect(0.0, 0.0, w, TB, 0.0, Some(color(c.bg, 1.0)), None);
        self.gfx.rrect(0.0, TB - 1.0, w, 1.0, 0.0, Some(color(c.border, 1.0)), None);
        let skin_id = self.progress.selected_skin.clone();
        self.mascot(&skin_id, 8.0, 4.0, 24.0, Pose::still(Mood::Idle));
        self.label("Almighty 24", 40.0, TB / 2.0, 13.0, true, c.text, Align::Left);
        let glyph = color(c.text, 1.0);
        for (i, kind) in [Title::Min, Title::Max, Title::Close].into_iter().enumerate() {
            let x = w - 120.0 + i as f32 * 40.0;
            if self.hover == kind {
                let bg = if kind == Title::Close { RED } else { c.card };
                self.gfx.rrect(x + 2.0, 2.0, 36.0, TB - 4.0, 8.0, Some(color(bg, 1.0)), None);
            }
            let (cx, cy) = (x + 20.0, TB / 2.0);
            let id = tiny_skia::Transform::identity();
            let g = if kind == Title::Close && self.hover == kind { color([255, 255, 255], 1.0) } else { glyph };
            match kind {
                Title::Min => self.gfx.line((cx - 5.0, cy), (cx + 5.0, cy), g, 1.3, id),
                Title::Max if self.maximized => {
                    self.gfx.rrect(cx - 5.0, cy - 2.0, 7.0, 7.0, 1.5, None, Some((g, 1.3)));
                    self.gfx.line((cx - 2.0, cy - 5.0), (cx + 5.0, cy - 5.0), g, 1.3, id);
                    self.gfx.line((cx + 5.0, cy - 5.0), (cx + 5.0, cy + 2.0), g, 1.3, id);
                }
                Title::Max => self.gfx.rrect(cx - 5.0, cy - 5.0, 10.0, 10.0, 2.0, None, Some((g, 1.3))),
                _ => {
                    self.gfx.line((cx - 5.0, cy - 5.0), (cx + 5.0, cy + 5.0), g, 1.3, id);
                    self.gfx.line((cx + 5.0, cy - 5.0), (cx - 5.0, cy + 5.0), g, 1.3, id);
                }
            }
        }
    }

    /// What is at a window position (in pixels) of the title bar.
    pub fn title_hit(&self, x: f32, y: f32) -> Title {
        if y < 0.0 || y >= self.tb_px as f32 { return Title::None; }
        let s = self.gfx.scale;
        let bx = x / s - (self.lw - 120.0);
        if bx >= 0.0 { return match (bx / 40.0) as u32 { 0 => Title::Min, 1 => Title::Max, _ => Title::Close }; }
        Title::Drag
    }

    /// Remembers the hovered title button. True when it changed (a redraw is needed).
    pub fn hover(&mut self, x: f32, y: f32) -> bool {
        let t = match self.title_hit(x, y) { Title::Drag => Title::None, t => t };
        let changed = t != self.hover;
        self.hover = t;
        self.stroke(x, y);
        changed
    }

    /// Moving the pointer over the mascot on the home screen is a stroke: after enough movement she enjoys it.
    pub(super) fn stroke(&mut self, x: f32, y: f32) {
        if !(self.screen == Screen::Home || (self.wide && self.screen != Screen::Wardrobe)) || !matches!(self.dialog, Dialog::None) { return; }
        let (lx, ly) = (x / self.gfx.scale, (y - self.tb_px as f32) / self.gfx.scale);
        let (mx, my, ms) = self.mascot_rect;
        if ms > 0.0 && lx >= mx && lx <= mx + ms && ly >= my && ly <= my + ms {
            if let Some((px, py)) = self.pet_pos { self.pet_walk += ((lx - px).powi(2) + (ly - py).powi(2)).sqrt(); }
            self.pet_pos = Some((lx, ly));
            if self.pet_walk > ms * 0.8 && self.now - self.pet_last > 0.9 {
                self.pet_walk = 0.0; self.pet_last = self.now;
                let a = self.pick(&[Act::Nuzzle, Act::Hearts, Act::Giggle, Act::Smile]);
                let n = self.now;
                self.home_anim.cue(a, n, &mut self.rng);
                self.v_pet();
            }
        } else { self.pet_pos = None; self.pet_walk = 0.0; }
    }
}
