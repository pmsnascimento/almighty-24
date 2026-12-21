//! Small software canvas: rounded shapes, paths and text on a tiny-skia pixmap.
//! All positions are in logical units. The scale turns them into pixels.
use fontdue::{Font, FontSettings};
use std::collections::HashMap;
use tiny_skia::{Color, FillRule, Paint, Path, PathBuilder, Pixmap, Stroke, Transform};

pub type Rgb = [u8; 3];

/// Makes a drawing color from red, green, blue and an opacity from 0 to 1.
pub fn color(c: Rgb, a: f32) -> Color { Color::from_rgba8(c[0], c[1], c[2], (a.clamp(0.0, 1.0) * 255.0) as u8) }

/// Where text sits compared to its x position.
#[derive(Clone, Copy, PartialEq)]
pub enum Align { Left, Center, Right }

/// The two fonts used for all text: regular and bold.
pub struct Fonts { regular: Font, bold: Font }

/// Loading fonts.
impl Fonts {
    /// Fonts that come with the program (the browser version has no system fonts).
    pub fn from_bytes(regular: &[u8], bold: &[u8]) -> Option<Fonts> {
        let regular = Font::from_bytes(regular, FontSettings::default()).ok()?;
        let bold = Font::from_bytes(bold, FontSettings::default()).unwrap_or_else(|_| regular.clone());
        Some(Fonts { regular, bold })
    }

    /// Windows system fonts first. The other paths only matter when the tests run on Linux.
    pub fn load() -> Option<Fonts> {
        let reg = ["C:\\Windows\\Fonts\\segoeui.ttf", "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf"];
        let bold = ["C:\\Windows\\Fonts\\segoeuib.ttf", "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", "/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf"];
        let pick = |list: &[&str]| list.iter().find_map(|p| std::fs::read(p).ok()).and_then(|d| Font::from_bytes(d, FontSettings::default()).ok());
        let regular = pick(&reg)?;
        let bold = pick(&bold).unwrap_or_else(|| regular.clone());
        Some(Fonts { regular, bold })
    }
}

/// The software canvas. It draws shapes and text into a pixel image and caches letter shapes.
pub struct Gfx {
    pub pm: Pixmap,
    pub scale: f32,
    fonts: Fonts,
    cache: HashMap<(char, u32, bool), (fontdue::Metrics, Vec<u8>)>,
}

/// Drawing operations. All positions are in logical units and `scale` turns them into pixels.
impl Gfx {
    /// Makes a canvas of the given size in pixels (at least 1 by 1).
    pub fn new(w: u32, h: u32, fonts: Fonts) -> Gfx { Gfx { pm: Pixmap::new(w.max(1), h.max(1)).unwrap(), scale: 1.0, fonts, cache: HashMap::new() } }
    /// Changes the canvas size. It does nothing when the size is the same.
    pub fn resize(&mut self, w: u32, h: u32) { if self.pm.width() != w || self.pm.height() != h { self.pm = Pixmap::new(w.max(1), h.max(1)).unwrap(); } }
    /// Fills the whole canvas with one color.
    pub fn clear(&mut self, c: Rgb) { self.pm.fill(color(c, 1.0)); }

    /// A smooth-edged paint of one color.
    fn paint(c: Color) -> Paint<'static> { let mut p = Paint::default(); p.set_color(c); p.anti_alias = true; p }
    /// The change from logical units to pixels.
    fn tf(&self) -> Transform { Transform::from_scale(self.scale, self.scale) }

    /// The outline of a rectangle with round corners. The corner radius is limited to half the size.
    pub fn rrect_path(x: f32, y: f32, w: f32, h: f32, r: f32) -> Path {
        let r = r.min(w / 2.0).min(h / 2.0);
        let k = 0.5523 * r;
        let mut b = PathBuilder::new();
        b.move_to(x + r, y);
        b.line_to(x + w - r, y);
        b.cubic_to(x + w - r + k, y, x + w, y + r - k, x + w, y + r);
        b.line_to(x + w, y + h - r);
        b.cubic_to(x + w, y + h - r + k, x + w - r + k, y + h, x + w - r, y + h);
        b.line_to(x + r, y + h);
        b.cubic_to(x + r - k, y + h, x, y + h - r + k, x, y + h - r);
        b.line_to(x, y + r);
        b.cubic_to(x, y + r - k, x + r - k, y, x + r, y);
        b.close();
        b.finish().unwrap()
    }

    /// Draws a round rectangle, filled and/or with an outline.
    pub fn rrect(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, fill: Option<Color>, line: Option<(Color, f32)>) {
        let p = Self::rrect_path(x, y, w, h, r);
        let t = self.tf();
        if let Some(f) = fill { self.pm.fill_path(&p, &Self::paint(f), FillRule::Winding, t, None); }
        if let Some((c, lw)) = line {
            let s = Stroke { width: lw, ..Stroke::default() };
            self.pm.stroke_path(&p, &Self::paint(c), &s, t, None);
        }
    }

    /// Draws a circle, filled and/or with an outline.
    pub fn circle(&mut self, cx: f32, cy: f32, r: f32, fill: Option<Color>, line: Option<(Color, f32)>) {
        let Some(p) = PathBuilder::from_circle(cx, cy, r) else { return };
        let t = self.tf();
        if let Some(f) = fill { self.pm.fill_path(&p, &Self::paint(f), FillRule::Winding, t, None); }
        if let Some((c, lw)) = line { self.pm.stroke_path(&p, &Self::paint(c), &Stroke { width: lw, ..Stroke::default() }, t, None); }
    }

    /// Draws a path given in its own space. `t` places that space in logical units.
    pub fn path(&mut self, p: &Path, t: Transform, fill: Option<Color>, line: Option<(Color, f32)>, round: bool) {
        let t = t.post_concat(self.tf());
        if let Some(f) = fill { self.pm.fill_path(p, &Self::paint(f), FillRule::Winding, t, None); }
        if let Some((c, lw)) = line {
            let mut s = Stroke { width: lw, ..Stroke::default() };
            if round { s.line_cap = tiny_skia::LineCap::Round; s.line_join = tiny_skia::LineJoin::Round; }
            self.pm.stroke_path(p, &Self::paint(c), &s, t, None);
        }
    }

    /// Lights a shape with a white-to-dark radial gradient: light near `centre`, shade at the far edge.
    pub fn shade(&mut self, p: &Path, t: Transform, centre: (f32, f32), radius: f32) {
        use tiny_skia::{GradientStop, Point, RadialGradient, SpreadMode};
        let stops = vec![
            GradientStop::new(0.0, Color::from_rgba8(255, 255, 255, 77)),
            GradientStop::new(0.5, Color::from_rgba8(255, 255, 255, 0)),
            GradientStop::new(1.0, Color::from_rgba8(0, 0, 0, 36)),
        ];
        let c = Point::from_xy(centre.0, centre.1);
        let Some(sh) = RadialGradient::new(c, c, radius, stops, SpreadMode::Pad, Transform::identity()) else { return };
        let mut paint = Paint::default();
        paint.shader = sh;
        paint.anti_alias = true;
        self.pm.fill_path(p, &paint, FillRule::Winding, t.post_concat(self.tf()), None);
    }

    /// Draws a straight line with round ends.
    pub fn line(&mut self, a: (f32, f32), b: (f32, f32), c: Color, w: f32, t: Transform) {
        let mut pb = PathBuilder::new();
        pb.move_to(a.0, a.1);
        pb.line_to(b.0, b.1);
        if let Some(p) = pb.finish() { self.path(&p, t, None, Some((c, w)), true); }
    }

    /// The picture of one letter at one size. It is made once and then kept in the cache.
    fn glyph(&mut self, ch: char, px: u32, bold: bool) -> &(fontdue::Metrics, Vec<u8>) {
        let fonts = &self.fonts;
        self.cache.entry((ch, px, bold)).or_insert_with(|| {
            let f = if bold { &fonts.bold } else { &fonts.regular };
            f.rasterize(ch, px as f32)
        })
    }

    /// How wide the text is, in logical units.
    pub fn text_width(&mut self, s: &str, size: f32, bold: bool) -> f32 {
        let px = (size * self.scale).round().max(1.0) as u32;
        let sc = self.scale;
        s.chars().map(|c| self.glyph(c, px, bold).0.advance_width).sum::<f32>() / sc
    }

    /// Text centred on the line `cy`. Returns the width.
    pub fn text(&mut self, s: &str, x: f32, cy: f32, size: f32, bold: bool, c: Rgb, align: Align) -> f32 {
        let width = self.text_width(s, size, bold);
        let px = (size * self.scale).round().max(1.0) as u32;
        let mut pen = match align { Align::Left => x, Align::Center => x - width / 2.0, Align::Right => x - width } * self.scale;
        let base = (cy * self.scale + px as f32 * 0.36).round();
        let (pw, ph) = (self.pm.width() as i32, self.pm.height() as i32);
        for ch in s.chars() {
            let (m, bmp) = { let g = self.glyph(ch, px, bold); (g.0, g.1.clone()) };
            let gx = (pen + m.xmin as f32).round() as i32;
            let gy = base as i32 - m.ymin - m.height as i32;
            let data = self.pm.data_mut();
            for row in 0..m.height {
                let yy = gy + row as i32;
                if yy < 0 || yy >= ph { continue; }
                for col in 0..m.width {
                    let xx = gx + col as i32;
                    if xx < 0 || xx >= pw { continue; }
                    let cov = bmp[row * m.width + col] as u32;
                    if cov == 0 { continue; }
                    let i = ((yy * pw + xx) * 4) as usize;
                    for k in 0..3 { let d = data[i + k] as u32; data[i + k] = (d + ((c[k] as u32).wrapping_sub(d).wrapping_mul(cov) as i32 / 255) as u32) as u8; }
                    data[i + 3] = 255;
                }
            }
            pen += m.advance_width;
        }
        width
    }

    /// Words wrapped to a width. Returns the lines.
    pub fn wrap(&mut self, s: &str, size: f32, bold: bool, width: f32) -> Vec<String> {
        let mut lines = Vec::new();
        let mut cur = String::new();
        for w in s.split_whitespace() {
            let try_ = if cur.is_empty() { w.to_string() } else { format!("{cur} {w}") };
            if self.text_width(&try_, size, bold) > width && !cur.is_empty() { lines.push(std::mem::take(&mut cur)); cur = w.to_string(); } else { cur = try_; }
        }
        if !cur.is_empty() { lines.push(cur); }
        lines
    }
}
