//! Things the cockatiel can wear. The drawings come from one text file shared with the Android app
//! (`common/resources/accessories.txt`), so both apps show exactly the same shapes.
use super::gfx::Gfx;
use std::sync::OnceLock;
use tiny_skia::{Color, PathBuilder, Transform};

/// Where an accessory is worn. A cockatiel can wear one thing in each place.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Slot { Head, Face, Neck, Wing }

/// Facts about the places where things are worn.
impl Slot {
    pub const ALL: [Slot; 4] = [Slot::Head, Slot::Face, Slot::Neck, Slot::Wing];
    /// The place as a number from 0 to 3, which is also its position in the outfit.
    pub fn index(self) -> usize { self as usize }
    /// The key of the name in the text files.
    pub fn key(self) -> &'static str { ["slot_head", "slot_face", "slot_neck", "slot_wing"][self.index()] }
}

/// A basic shape from the accessory file: polygon, circle, oval, round rectangle or line.
enum Shape { Poly(Vec<(f32, f32)>), Circle(f32, f32, f32), Oval(f32, f32, f32, f32), Round(f32, f32, f32, f32, f32), Line(f32, f32, f32, f32) }

/// One drawing step of an accessory: a shape with its colors, drawn in body or face space.
/// `lang` set means the step is drawn only in that language (the flag of its country).
struct Op { lang: Option<String>, face: bool, behind: bool, fill: Option<Color>, line: Option<(Color, f32)>, shape: Shape }

/// An accessory: its number, where it is worn, its drawing steps and its size.
pub struct Acc { pub id: u8, pub slot: Slot, /// The special time of the year this accessory belongs to, if any.
    pub season: Option<String>, /// The moving effect drawn behind her (see `fx`), if this accessory has one.
    pub fx: Option<String>, ops: Vec<Op>, bounds: (f32, f32, f32, f32) }

/// Reads a color written in hex, like "FFAA00" or "80FFAA00" (the first byte is opacity).
fn hex(s: &str) -> Option<Color> {
    let v = u32::from_str_radix(s, 16).ok()?;
    Some(if s.len() == 8 { Color::from_rgba8((v >> 16) as u8, (v >> 8) as u8, v as u8, (v >> 24) as u8) } else { Color::from_rgba8((v >> 16) as u8, (v >> 8) as u8, v as u8, 255) })
}

/// Reads numbers separated by commas. Bad items are skipped.
fn nums(s: &str) -> Vec<f32> { s.split(',').filter_map(|n| n.parse().ok()).collect() }

/// Reads the accessory file, one accessory per line.
fn parse(text: &str) -> Vec<Acc> {
    let mut list: Vec<Acc> = Vec::new();
    let mut only_lang: Option<String> = None;
    for raw in text.lines() {
        let t: Vec<&str> = raw.split_whitespace().collect();
        // "V es" starts steps that are drawn only in Spanish; "V -" ends them (for flags).
        if t.len() == 2 && t[0] == "V" { only_lang = if t[1] == "-" { None } else { Some(t[1].to_string()) }; continue; }
        if t.len() < 3 { continue; }
        if t[0] == "A" {
            only_lang = None;
            let slot = match t[2] { "H" => Slot::Head, "F" => Slot::Face, "N" => Slot::Neck, _ => Slot::Wing };
            list.push(Acc { id: t[1].parse().unwrap_or(0), slot, season: t.get(3).map(|s| s.to_string()), fx: None, ops: Vec::new(), bounds: (1e9, 1e9, -1e9, -1e9) });
            continue;
        }
        // Any other line is a drawing step for the accessory started before it.
        let Some(cur) = list.last_mut() else { continue };
        if t[0] == "X" { if super::fx::KINDS.contains(&t[1]) { cur.fx = Some(t[1].to_string()); } continue; }
        let face = t[1] == "1"; let behind = t[1] == "2";
        let (fill, line, shape, pad);
        if t[0] == "L" {
            let w: f32 = t[3].parse().unwrap_or(1.0);
            let n = nums(t[4]);
            if n.len() < 4 { continue; }
            fill = None; line = hex(t[2]).map(|c| (c, w)); shape = Shape::Line(n[0], n[1], n[2], n[3]); pad = w / 2.0;
        } else {
            fill = if t[2] == "-" { None } else { hex(t[2]) };
            let mut lw = 0.0;
            line = if t[3] == "-" { None } else { let mut it = t[3].split(':'); let c = hex(it.next().unwrap_or("")); lw = it.next().and_then(|w| w.parse().ok()).unwrap_or(1.0); c.map(|c| (c, lw)) };
            pad = lw / 2.0;
            shape = match t[0] {
                "P" => Shape::Poly(t[4..].iter().filter_map(|p| { let n = nums(p); if n.len() == 2 { Some((n[0], n[1])) } else { None } }).collect()),
                "C" => { let n = nums(t[4]); if n.len() < 3 { continue; } Shape::Circle(n[0], n[1], n[2]) }
                "E" => { let n = nums(t[4]); if n.len() < 4 { continue; } Shape::Oval(n[0], n[1], n[2], n[3]) }
                "R" => { let n = nums(t[4]); if n.len() < 5 { continue; } Shape::Round(n[0], n[1], n[2], n[3], n[4]) }
                _ => continue,
            };
        }
        // Find the box of this shape, and grow the accessory box with it.
        let (x0, y0, x1, y1) = match &shape {
            Shape::Poly(p) => (p.iter().map(|q| q.0).fold(1e9, f32::min), p.iter().map(|q| q.1).fold(1e9, f32::min), p.iter().map(|q| q.0).fold(-1e9, f32::max), p.iter().map(|q| q.1).fold(-1e9, f32::max)),
            Shape::Circle(x, y, r) => (x - r, y - r, x + r, y + r),
            Shape::Oval(x, y, rx, ry) => (x - rx, y - ry, x + rx, y + ry),
            Shape::Round(x, y, w, h, _) => (*x, *y, x + w, y + h),
            Shape::Line(a, b, c, d) => (a.min(*c), b.min(*d), a.max(*c), b.max(*d)),
        };
        let b = &mut cur.bounds;
        *b = (b.0.min(x0 - pad), b.1.min(y0 - pad), b.2.max(x1 + pad), b.3.max(y1 + pad));
        cur.ops.push(Op { lang: only_lang.clone(), face, behind, fill, line, shape });
    }
    // Drop accessories that have a bad number or nothing to draw.
    list.retain(|a| a.id > 0 && !a.ops.is_empty());
    list
}

/// All accessories. They are read once, the first time they are needed.
pub fn all() -> &'static Vec<Acc> {
    static LIST: OnceLock<Vec<Acc>> = OnceLock::new();
    LIST.get_or_init(|| parse(include_str!("../../../common/resources/accessories.txt")))
}

/// How many accessories exist. Ids are 1 to this number.
pub fn count() -> u8 { all().len() as u8 }
/// Finds an accessory by number.
pub fn get(id: u8) -> Option<&'static Acc> { all().iter().find(|a| a.id == id) }
/// The place where an accessory is worn.
pub fn slot_of(id: u8) -> Option<Slot> { get(id).map(|a| a.slot) }
/// The numbers of all accessories.
pub fn ids() -> Vec<u8> { all().iter().map(|a| a.id).collect() }
/// The numbers of the accessories for one place. Seasonal ones are only in the special page.
pub fn ids_of(slot: Slot) -> Vec<u8> { all().iter().filter(|a| a.slot == slot && a.season.is_none()).map(|a| a.id).collect() }

/// One special time of the year (Christmas, Carnival, Easter...). It is a window of dates every year, or a window counted
/// in days from Easter Sunday (Carnival and Easter move every year). Windows open about a month before the date.
pub struct Season { pub name: String, easter: bool, a: i32, b: i32 }

impl Season {
    /// True when the day (days since 1970) is inside the window of this season.
    pub fn is_active(&self, days: i64) -> bool {
        let (y, m, d) = civil(days);
        if self.easter {
            let e = easter(y);
            return days >= e + self.a as i64 && days <= e + self.b as i64;
        }
        let md = (m * 100 + d) as i32;
        if self.a <= self.b { md >= self.a && md <= self.b } else { md >= self.a || md <= self.b } // a window can cross the new year
    }
}

/// Year, month and day of a day number (days since 1970).
pub fn civil(days: i64) -> (i32, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    ((yoe + era * 400 + if m <= 2 { 1 } else { 0 }) as i32, m, d)
}

/// The day number (days since 1970) of a date.
pub fn days_from_civil(y: i32, m: u32, d: u32) -> i64 {
    let y = (if m <= 2 { y - 1 } else { y }) as i64;
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let mp = if m > 2 { m - 3 } else { m + 9 } as i64;
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Easter Sunday of a year, as a day number (the usual Gregorian calculation).
pub fn easter(year: i32) -> i64 {
    let (a, b, c) = (year % 19, year / 100, year % 100);
    let (d, e, f) = (b / 4, b % 4, (b + 8) / 25);
    let g = (b - f + 1) / 3;
    let h = (19 * a + b - d - g + 15) % 30;
    let (i, k) = (c / 4, c % 4);
    let l = (32 + 2 * e + 2 * i - h - k) % 7;
    let m = (a + 11 * h + 22 * l) / 451;
    days_from_civil(year, ((h + l - 7 * m + 114) / 31) as u32, ((h + l - 7 * m + 114) % 31 + 1) as u32)
}

/// Reads the "Z" lines of the accessory file.
fn parse_seasons(text: &str) -> Vec<Season> {
    let md = |s: &str| -> Option<i32> { let (m, d) = s.split_once('-')?; Some(m.parse::<i32>().ok()? * 100 + d.parse::<i32>().ok()?) };
    text.lines().filter_map(|raw| {
        let t: Vec<&str> = raw.split_whitespace().collect();
        if t.len() != 5 || t[0] != "Z" { return None; }
        match t[2] {
            "fixed" => Some(Season { name: t[1].into(), easter: false, a: md(t[3])?, b: md(t[4])? }),
            "easter" => Some(Season { name: t[1].into(), easter: true, a: t[3].parse().ok()?, b: t[4].parse().ok()? }),
            _ => None,
        }
    }).collect()
}

/// The special times of the year, in the order of the file.
pub fn seasons() -> &'static Vec<Season> {
    static LIST: OnceLock<Vec<Season>> = OnceLock::new();
    LIST.get_or_init(|| parse_seasons(include_str!("../../../common/resources/accessories.txt")))
}

thread_local! {
    /// Tests set this to look at another day.
    static TODAY: std::cell::Cell<Option<i64>> = const { std::cell::Cell::new(None) };
}

/// Today as a day number. Tests can replace it with [`set_today`].
pub fn today() -> i64 { TODAY.with(|t| t.get()).unwrap_or_else(crate::engine::rng::epoch_days) }

/// Makes [`today`] answer another day (only for the current thread); `None` goes back to the real day.
pub fn set_today(days: Option<i64>) { TODAY.with(|t| t.set(days)); }

/// The names of the seasons that are open on a day, in the order of the file.
pub fn active_seasons(days: i64) -> Vec<&'static str> { let all = show_all(); seasons().iter().filter(|s| all || s.is_active(days)).map(|s| s.name.as_str()).collect() }

static SHOW_ALL: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// When on, every season counts as open (the unlock-all option of the parents menu, for looking at everything).
pub fn set_show_all(on: bool) { SHOW_ALL.store(on, std::sync::atomic::Ordering::Relaxed); }
fn show_all() -> bool { SHOW_ALL.load(std::sync::atomic::Ordering::Relaxed) }

/// The season of an accessory, or None when it belongs to every day of the year.
pub fn season_of(id: u8) -> Option<&'static str> { get(id).and_then(|a| a.season.as_deref()) }

/// The number of a season in the file (the wrapping paper of its presents follows it).
pub fn season_index(name: &str) -> Option<usize> { seasons().iter().position(|s| s.name == name) }

/// The numbers of the accessories that can be seen on a day: those with no season, and those of an open season.
pub fn visible_ids(days: i64) -> Vec<u8> {
    let on = active_seasons(days);
    all().iter().filter(|a| a.season.as_deref().map_or(true, |s| on.contains(&s))).map(|a| a.id).collect()
}

/// The numbers of the accessories of one season, in order.
pub fn ids_of_season(name: &str) -> Vec<u8> { all().iter().filter(|a| a.season.as_deref() == Some(name)).map(|a| a.id).collect() }

/// Chooses a present: an accessory that can be seen on this day and is not owned yet. While a season is open, half of the
/// presents come from it (when something is left there). Returns None when she has everything.
pub fn pick_gift(owned: impl Fn(u8) -> bool, rng: &mut crate::engine::rng::Rng, days: i64) -> Option<u8> {
    let free: Vec<u8> = visible_ids(days).into_iter().filter(|a| !owned(*a)).collect();
    if free.is_empty() { return None; }
    let seasonal: Vec<u8> = free.iter().copied().filter(|a| season_of(*a).is_some()).collect();
    let pool = if !seasonal.is_empty() && rng.below(2) == 0 { &seasonal } else { &free };
    Some(pool[rng.below(pool.len() as i64) as usize])
}

/// The wrapping paper of a present, made on the spot: a random seed, plus the season of a seasonal accessory (see `art::wrap_style`).
pub fn wrap_for(id: u8, rng: &mut crate::engine::rng::Rng) -> usize {
    super::art::wrap_code(rng.below(1 << 22) as usize, season_of(id).and_then(season_index))
}

/// The language whose flag is drawn (steps marked with a language in the file are drawn only for it).
static FLAG_LANG: std::sync::RwLock<String> = std::sync::RwLock::new(String::new());
/// Sets the language of the flag accessory.
pub fn set_flag_lang(code: &str) { if *FLAG_LANG.read().unwrap() != code { *FLAG_LANG.write().unwrap() = code.to_string(); } }

/// Draws all steps of an accessory. Steps in face space follow the head.
fn run(g: &mut Gfx, a: &Acc, base: Transform, face: Transform, only: u8) {
    for op in &a.ops {
        // only: 0 = every step (icons), 1 = in front of her, 2 = behind her.
        if (only == 1 && op.behind) || (only == 2 && !op.behind) { continue; }
        if let Some(l) = &op.lang { if *l != *FLAG_LANG.read().unwrap() { continue; } }
        let t = if op.face { face } else { base };
        let path = match &op.shape {
            Shape::Poly(p) => { if p.len() < 3 { continue; } let mut b = PathBuilder::new(); b.move_to(p[0].0, p[0].1); for q in &p[1..] { b.line_to(q.0, q.1); } b.close(); b.finish() }
            Shape::Circle(x, y, r) => PathBuilder::from_circle(*x, *y, *r),
            Shape::Oval(x, y, rx, ry) => tiny_skia::Rect::from_xywh(x - rx, y - ry, rx * 2.0, ry * 2.0).map(PathBuilder::from_oval).flatten(),
            Shape::Round(x, y, w, h, r) => Some(Gfx::rrect_path(*x, *y, *w, *h, *r)),
            Shape::Line(x0, y0, x1, y1) => { if let Some((c, w)) = op.line { g.line((*x0, *y0), (*x1, *y1), c, w, t); } continue; }
        };
        if let Some(p) = path { g.path(&p, t, op.fill, op.line, false); }
    }
}

/// Draws one accessory on the cockatiel (100 x 100 space). Glasses and masks follow the face when she turns her head.
pub fn draw_on(g: &mut Gfx, id: u8, base: Transform, face: Transform) { if let Some(a) = get(id) { run(g, a, base, face, 1); } }

/// Draws what happens behind her (fireworks, sparkles, bubbles). It breathes gently with the animation time `l`.
pub fn draw_behind(g: &mut Gfx, id: u8, base: Transform, l: f32) {
    let Some(a) = get(id) else { return };
    if let Some(kind) = &a.fx { super::fx::draw(kind, l, &mut super::fx::Pen { g, t: base }); return; }
    if !a.ops.iter().any(|o| o.behind) { return; }
    let k = 1.0 + 0.05 * (l * 6.0 * std::f32::consts::PI).sin();
    let t = base.pre_translate(50.0, 58.0).pre_scale(k, k).pre_translate(-50.0, -58.0);
    run(g, a, t, t, 2);
}

/// Draws one accessory alone, big, inside the square at (x, y). Used by the wardrobe and the gift.
pub fn draw_icon(g: &mut Gfx, id: u8, x: f32, y: f32, size: f32) {
    let Some(a) = get(id) else { return };
    let (bw, bh) = (a.bounds.2 - a.bounds.0, a.bounds.3 - a.bounds.1);
    let k = size * 0.92 / bw.max(bh).max(1.0);
    let t = Transform::from_translate(x + size / 2.0 - (a.bounds.0 + bw / 2.0) * k, y + size / 2.0 - (a.bounds.1 + bh / 2.0) * k).pre_scale(k, k);
    run(g, a, t, t, 0);
}
