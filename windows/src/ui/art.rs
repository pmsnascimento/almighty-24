//! Drawings: the cockatiel, eggs, seeds, icons and confetti. Ported from the Android drawing code.
use super::gfx::{color, Align, Gfx, Rgb};
use crate::content::Skin;
use std::f32::consts::PI;
use tiny_skia::{Path, PathBuilder, Transform};

pub const BLUE: Rgb = [0x2F, 0x6F, 0xED];
pub const YELLOW: Rgb = [0xF7, 0xDC, 0x4F];
pub const ORANGE: Rgb = [0xF2, 0x67, 0x2E];
pub const GREEN: Rgb = [0x2F, 0xB3, 0x6D];
pub const BROWN: Rgb = [0x7A, 0x5A, 0x3A];
pub const PINK: Rgb = [0xE3, 0xA9, 0xA0];
pub const SEED: Rgb = [0xD9, 0xA4, 0x41];
pub const RED: Rgb = [0xE5, 0x48, 0x4D];

/// How the cockatiel feels. It changes the face and the body.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mood { Idle, Good, Curious, Cheer }

/// Small random behaviours. One is picked every few seconds, in every mood.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Act { Smile, Think, Left, Right, Wink, Crest, Hop, Sing, Shake, Hearts, Stars, Dance, Twirl, Nod, Bounce, Giggle, Wow, Nuzzle }

/// Lists of acts and facts about them.
impl Act {
    pub const ALL: [Act; 18] = [Act::Smile, Act::Think, Act::Left, Act::Right, Act::Wink, Act::Crest, Act::Hop, Act::Sing, Act::Shake, Act::Hearts, Act::Stars, Act::Dance, Act::Twirl, Act::Nod, Act::Bounce, Act::Giggle, Act::Wow, Act::Nuzzle];
    /// Acts that make a sound of their own.
    pub fn has_voice(self) -> bool { matches!(self, Act::Sing | Act::Dance | Act::Giggle | Act::Twirl | Act::Bounce | Act::Stars | Act::Hearts | Act::Nuzzle | Act::Wow) }
    /// Acts that last longer, so they get a longer hold.
    pub fn is_long(self) -> bool { matches!(self, Act::Sing | Act::Dance | Act::Twirl | Act::Bounce | Act::Giggle | Act::Hearts | Act::Stars | Act::Nuzzle) }
    /// Smiles, winks and songs are listed twice, so they come more often.
    pub fn for_mood(m: Mood) -> &'static [Act] {
        use Act::*;
        match m {
            Mood::Idle => &[Smile, Left, Right, Wink, Crest, Hop, Sing, Shake, Hearts, Stars, Dance, Twirl, Nod, Bounce, Giggle, Wow, Nuzzle, Smile, Smile, Wink, Sing, Nod, Giggle],
            Mood::Good => &[Smile, Wink, Wink, Crest, Left, Right, Sing, Hearts, Stars, Dance, Twirl, Bounce, Nod, Giggle, Wow],
            Mood::Curious => &[Left, Right, Left, Right, Crest, Smile, Nod, Wow],
            Mood::Cheer => &[Wink, Crest, Sing, Shake, Hearts, Stars, Smile, Dance, Dance, Twirl, Bounce, Bounce, Giggle, Wow],
        }
    }
}

/// Everything that changes the picture of one mascot. All values are plain numbers, so a frame costs one draw.
#[derive(Clone, Copy)]
pub struct Pose { pub mood: Mood, pub act: Act, pub a: f32, pub loop_t: f32, pub hop: f32, pub cheer: f32, pub tilt: f32, pub male: bool, pub dress: [u8; 4] }

/// Ready-made poses.
impl Pose { pub fn still(mood: Mood) -> Pose { Pose { mood, act: Act::Smile, a: 0.0, loop_t: 0.0, hop: 0.0, cheer: 0.0, tilt: 0.0, male: false, dress: [0; 4] } } }

/// The three feathers on the head.
fn crest() -> Path {
    let mut b = PathBuilder::new();
    b.move_to(40.0, 36.0); b.quad_to(34.0, 14.0, 40.0, 3.0); b.quad_to(48.0, 18.0, 50.0, 34.0); b.close();
    b.move_to(50.0, 34.0); b.quad_to(48.0, 10.0, 56.0, 0.0); b.quad_to(62.0, 14.0, 58.0, 34.0); b.close();
    b.move_to(58.0, 34.0); b.quad_to(62.0, 18.0, 74.0, 12.0); b.quad_to(74.0, 28.0, 66.0, 38.0); b.close();
    b.finish().unwrap()
}

/// The beak shape.
fn beak() -> Path {
    let mut b = PathBuilder::new();
    b.move_to(43.0, 62.0); b.quad_to(50.0, 57.0, 57.0, 62.0); b.quad_to(55.0, 71.0, 50.0, 74.0); b.quad_to(45.0, 71.0, 43.0, 62.0); b.close();
    b.finish().unwrap()
}

/// A curved line from `a` to `e`, bent towards `c`.
fn quad(a: (f32, f32), c: (f32, f32), e: (f32, f32)) -> Path {
    let mut b = PathBuilder::new();
    b.move_to(a.0, a.1); b.quad_to(c.0, c.1, e.0, e.1);
    b.finish().unwrap()
}

/// 0 to 1 to 0: quick grow-in, long hold, soft fade-out. Used by the floating notes, hearts and stars.
fn fluid(ph: f32) -> f32 { if ph < 0.2 { ph / 0.2 } else if ph < 0.65 { 1.0 } else { 1.0 - (ph - 0.65) / 0.35 } }

/// A closed shape with straight sides through the points.
fn poly(pts: &[(f32, f32)]) -> Path {
    let mut b = PathBuilder::new();
    b.move_to(pts[0].0, pts[0].1);
    for p in &pts[1..] { b.line_to(p.0, p.1); }
    b.close();
    b.finish().unwrap()
}

/// Draws the cockatiel in the square at (x, y) with the given size.
pub fn mascot(g: &mut Gfx, skin: &Skin, x: f32, y: f32, size: f32, p: &Pose, sub: Rgb) {
    let s = size;
    let tau = 2.0 * PI;
    let l = p.loop_t;
    let a = p.a;
    let mut dy = (l * tau).sin() * 0.012 * s;
    let mut dx = 0.0f32;
    let mut rot = p.tilt + (l * tau).sin() * 1.2;
    match p.mood {
        Mood::Good => dy -= (p.hop * PI).sin() * 0.16 * s,
        Mood::Cheer => { dy -= p.cheer * 0.2 * s; rot = (p.cheer - 0.5) * 18.0; }
        _ => {}
    }
    match p.act {
        Act::Hop => dy -= (l * 8.0 * PI).sin().abs() * 0.1 * s * a,
        Act::Think => rot += 7.0 * a,
        Act::Wink => rot += 6.0 * a,
        Act::Smile => dy -= (l * 6.0 * PI).sin().powi(2) * 0.015 * s * a,
        Act::Left => rot -= 6.0 * a,
        Act::Right => rot += 6.0 * a,
        Act::Shake => rot += (l * 20.0 * PI).sin() * 6.0 * a,
        Act::Sing => rot += (l * 6.0 * PI).sin() * 4.0 * a,
        Act::Dance => { rot += (l * 14.0 * PI).sin() * 9.0 * a; dy -= (l * 7.0 * PI).sin().abs() * 0.08 * s * a; dx = (l * 7.0 * PI).sin() * 0.06 * s * a; }
        Act::Twirl => dy -= (l * 6.0 * PI).sin().abs() * 0.07 * s * a,
        Act::Nod => dy += (l * 12.0 * PI).sin() * 0.045 * s * a,
        Act::Bounce => dy -= (l * 10.0 * PI).sin().abs() * 0.15 * s * a,
        Act::Giggle => { rot += (l * 30.0 * PI).sin() * 5.0 * a; dy -= (l * 15.0 * PI).sin().abs() * 0.02 * s * a; }
        Act::Wow => dy -= 0.05 * s * a,
        Act::Nuzzle => { rot += 9.0 * a + (l * 8.0 * PI).sin() * 2.0 * a; dx = 0.03 * s * a; }
        _ => {}
    }
    // Squash and stretch: a little taller and thinner in the air, so a jump has weight. The pivot is the bottom centre.
    let air = (-dy / s).max(0.0);
    if size >= 60.0 {
        // A soft shadow on the ground: smaller and fainter the higher she is.
        let k = 1.0 - air.min(0.3) * 2.6;
        let mut b = PathBuilder::new();
        if let Some(r) = tiny_skia::Rect::from_xywh(x + s * (0.5 - 0.3 * k), y + s * 0.955, s * 0.6 * k, s * 0.07 * k) { b.push_oval(r); }
        if let Some(sh) = b.finish() { g.path(&sh, Transform::identity(), Some(color([0, 0, 0], 0.16 * k)), None, false); }
    }
    let base = Transform::from_translate(x + dx, y + dy).pre_rotate_at(rot, s / 2.0, s).pre_translate(s / 2.0, s).pre_scale(1.0 - 0.2 * air, 1.0 + 0.35 * air).pre_translate(-s / 2.0, -s).pre_scale(s / 100.0, s / 100.0);
    // Twirl: the face slides sideways and narrows while the round head stays, so she keeps her volume.
    let turn = if p.act == Act::Twirl { (l * 6.0 * PI).sin() * a } else { 0.0 };
    let face = base.pre_translate(turn * 11.0, 0.0).pre_translate(50.0, 58.0).pre_scale(1.0 - 0.3 * turn.abs(), 1.0).pre_translate(-50.0, -58.0);
    let happy = matches!(p.mood, Mood::Good | Mood::Cheer);
    let blink = l > 0.86 && l < 0.9;
    let smile = happy || blink || (matches!(p.act, Act::Smile | Act::Nuzzle | Act::Giggle | Act::Dance | Act::Bounce | Act::Nod | Act::Twirl) && a > 0.4) || (l > 0.30 && l < 0.44);
    let wink_right = p.act == Act::Wink && a > 0.4;
    let look_x = match p.act { Act::Left => -2.5 * a, Act::Right => 2.5 * a, Act::Think => 2.0 * a, _ => 0.0 };
    let look_y = (if p.mood == Mood::Curious { -2.0 } else { 0.0 }) + if p.act == Act::Think { -3.0 * a } else { 0.0 };
    let sway = (l * 4.0 * PI).sin() * 3.5 + if p.act == Act::Crest { (l * 12.0 * PI).sin() * 4.0 * a } else { 0.0 };
    let crest_scale = 1.0 + if p.act == Act::Crest { 0.16 * a } else if p.act == Act::Wow { 0.28 * a } else { 0.0 };
    let outline = skin.outline;

    if size >= 60.0 { for id in p.dress { if id > 0 { super::acc::draw_behind(g, id, base, l); } } }
    let ct = base.pre_rotate_at(sway, 50.0, 40.0).pre_concat(Transform::from_row(1.0, 0.0, 0.0, crest_scale, 0.0, 40.0 * (1.0 - crest_scale)));
    let cp = crest();
    g.path(&cp, ct, Some(color(skin.crest, 1.0)), Some((color(outline, 1.0), 2.5)), false);

    g.path(&PathBuilder::from_circle(50.0, 58.0, 38.0).unwrap(), base, Some(color(skin.head, 1.0)), None, false);
    if let Some(m) = skin.mask { g.path(&PathBuilder::from_circle(50.0, 64.0, 27.0).unwrap(), base, Some(color(m, 1.0)), None, false); }
    // Soft light from the top left and a little shade at the bottom right give the head a round look.
    g.shade(&PathBuilder::from_circle(50.0, 58.0, 38.0).unwrap(), base, (40.0, 44.0), 62.0);
    g.path(&PathBuilder::from_circle(50.0, 58.0, 38.0).unwrap(), base, None, Some((color(outline, 1.0), 2.5)), false);
    let puff = if smile { 1.12 } else { 1.0 };
    // The cheeks stay inside the outline of the face, also when she smiles and they puff up.
    for cx in [26.0, 74.0] { g.path(&PathBuilder::from_circle(cx, 64.0, 10.5 * puff).unwrap(), face, Some(color(skin.cheek, 1.0)), None, false); }

    for cx in [36.0f32, 64.0] {
        let d = if cx < 50.0 { -1.0 } else { 1.0 };
        let closed = smile || (wink_right && cx > 50.0);
        if closed {
            let arc = quad((cx - 6.5, 54.0), (cx, if smile { 44.0 } else { 59.0 }), (cx + 6.5, 54.0));
            g.path(&arc, face, None, Some((color(skin.eye, 1.0), 3.5)), true);
        } else {
            let (ex, ey) = (cx + look_x, 52.0 + look_y);
            let er = 5.5 + if p.act == Act::Wow { 1.6 * a } else { 0.0 };
            g.path(&PathBuilder::from_circle(ex, ey, er).unwrap(), face, Some(color(skin.eye, 1.0)), None, false);
            g.path(&PathBuilder::from_circle(ex + 1.5, ey - 2.0, 2.0).unwrap(), face, Some(color([255, 255, 255], 1.0)), None, false);
        }
        let bx = cx + d * if closed { 6.0 } else { 5.5 };
        let by = if closed { 53.0 } else { 50.0 + look_y };
        // Girls have eyelashes.
        if !p.male { for (dx, dyy) in [(4.0, -3.0), (3.0, -6.0)] {
            g.line((bx, by), (bx + d * dx, by + dyy), color(skin.eye, 1.0), 1.4, face);
        } }
    }
    let bk = beak();
    g.path(&bk, face, Some(color(PINK, 1.0)), Some((color(outline, 1.0), 2.0)), false);
    if size >= 60.0 { for id in p.dress { if id > 0 { super::acc::draw_on(g, id, base, face); } } }
    if matches!(p.act, Act::Sing | Act::Dance) && a > 0.05 {
        // The beak opens and notes float up in a gentle wave, each one growing in and fading out.
        let mut b = PathBuilder::new();
        b.push_oval(tiny_skia::Rect::from_xywh(46.5, 66.5, 7.0, ((3.0 + 4.0 * (l * 14.0 * PI).sin().abs()) * a).max(0.1)).unwrap());
        g.path(&b.finish().unwrap(), base, Some(color([0x8A, 0x3B, 0x3B], 1.0)), None, false);
        for i in 0..4 {
            let ph = (l * 2.5 + i as f32 * 0.25) % 1.0;
            let (nx, ny) = (76.0 + i as f32 * 5.0 + ((ph * 2.0 + i as f32) * PI).sin() * 5.0, 44.0 - ph * 34.0);
            let k = fluid(ph) * a;
            let c = color(outline, k);
            let r = 2.4 + 1.2 * (i % 2) as f32;
            g.path(&PathBuilder::from_circle(nx, ny, r * (0.5 + k * 0.5)).unwrap(), base, Some(c), None, false);
            g.line((nx + r, ny), (nx + r, ny - 9.0), c, 1.3, base);
            if i % 2 == 0 { g.line((nx + r, ny - 9.0), (nx + r + 3.5, ny - 6.0), c, 1.3, base); }
        }
    }
    if p.act == Act::Think && a > 0.05 {
        // Thought bubbles grow and drift up and to the right, one after the other.
        for i in 0..3 {
            let ph = (l * 2.0 + i as f32 * 0.3) % 1.0;
            let bs = [1.8f32, 2.6, 3.8][i];
            let (px, py) = (78.0 + i as f32 * 7.0 + ((ph + i as f32) * 2.0 * PI).sin() * 2.0, 40.0 - i as f32 * 9.0 - ph * 4.0);
            let k = a * (0.55 + 0.45 * (ph * PI).sin());
            g.path(&PathBuilder::from_circle(px, py, bs * (0.8 + 0.4 * (ph * PI).sin())).unwrap(), base, Some(color(sub, k)), None, false);
        }
    }
    let hearts = matches!(p.act, Act::Hearts | Act::Nuzzle | Act::Giggle);
    if (hearts || matches!(p.act, Act::Stars | Act::Wow | Act::Twirl | Act::Bounce)) && a > 0.05 {
        for i in 0..4 {
            let ph = (l * 2.2 + i as f32 * 0.25) % 1.0;
            let (cx, cy) = (24.0 + i as f32 * 17.0 + ((ph * 2.0 + i as f32) * PI).sin() * 4.0, 30.0 - ph * 26.0);
            let k = fluid(ph) * a;
            if hearts {
                let r = 3.0 + 1.5 * (i % 2) as f32;
                let mut h = PathBuilder::new();
                h.move_to(cx, cy + r);
                h.cubic_to(cx - r * 1.8, cy - r * 0.2, cx - r * 0.9, cy - r * 1.5, cx, cy - r * 0.5);
                h.cubic_to(cx + r * 0.9, cy - r * 1.5, cx + r * 1.8, cy - r * 0.2, cx, cy + r);
                g.path(&h.finish().unwrap(), base, Some(color(PINK, k)), None, false);
            } else {
                let r = (2.0 + 2.0 * (i % 2) as f32) * (0.5 + k * 0.5);
                g.line((cx - r, cy), (cx + r, cy), color(YELLOW, k), 1.4, base);
                g.line((cx, cy - r), (cx, cy + r), color(YELLOW, k), 1.4, base);
            }
        }
    }
    if p.act == Act::Wink && a > 0.4 {
        // A little twinkle by the winking eye.
        let k = (a - 0.4) / 0.6;
        let (cx, cy, r) = (76.0, 42.0 - 2.0 * k, 4.5 * k);
        g.line((cx - r, cy), (cx + r, cy), color(YELLOW, 1.0), 1.5, base);
        g.line((cx, cy - r), (cx, cy + r), color(YELLOW, 1.0), 1.5, base);
    }
    if skin.metal {
        for i in 0..3 {
            let ph = (l + i as f32 / 3.0) % 1.0;
            let r = (ph * PI).sin() * 4.5;
            let (cx, cy) = match i { 0 => (26.0, 36.0), 1 => (78.0, 30.0), _ => (60.0, 84.0) };
            g.line((cx - r, cy), (cx + r, cy), color([255, 255, 255], 1.0), 1.2, base);
            g.line((cx, cy - r), (cx, cy + r), color([255, 255, 255], 1.0), 1.2, base);
        }
    }
}

/// An egg. Its colour is `shell`; `wobble` turns it a few degrees.
pub fn egg(g: &mut Gfx, x: f32, y: f32, w: f32, h: f32, shell: Rgb, alpha: f32, wobble: f32) {
    let mut b = PathBuilder::new();
    b.move_to(w * 0.5, h * 0.04);
    b.cubic_to(w * 0.78, h * 0.04, w * 0.97, h * 0.45, w * 0.97, h * 0.64);
    b.cubic_to(w * 0.97, h * 0.84, w * 0.76, h * 0.96, w * 0.5, h * 0.96);
    b.cubic_to(w * 0.24, h * 0.96, w * 0.03, h * 0.84, w * 0.03, h * 0.64);
    b.cubic_to(w * 0.03, h * 0.45, w * 0.22, h * 0.04, w * 0.5, h * 0.04);
    b.close();
    let t = Transform::from_translate(x, y).pre_rotate_at(wobble, w / 2.0, h / 2.0);
    let p = b.finish().unwrap();
    g.path(&p, t, Some(color(shell, alpha)), Some((color(BROWN, 0.9 * alpha), w * 0.03)), false);
}

/// An egg wrapped in mystery: a light beige shell with speckles, a glowing question mark and a glint that travels around it.
/// `crack` is 0 to 1: more cracks appear as she is tapped. `wobble` is the tilt in degrees.
pub fn egg_mystery(g: &mut Gfx, x: f32, y: f32, w: f32, h: f32, crack: f32, wobble: f32, time: f32) {
    let mut b = PathBuilder::new();
    b.move_to(w * 0.5, h * 0.04);
    b.cubic_to(w * 0.78, h * 0.04, w * 0.97, h * 0.45, w * 0.97, h * 0.64);
    b.cubic_to(w * 0.97, h * 0.84, w * 0.76, h * 0.96, w * 0.5, h * 0.96);
    b.cubic_to(w * 0.24, h * 0.96, w * 0.03, h * 0.84, w * 0.03, h * 0.64);
    b.cubic_to(w * 0.03, h * 0.45, w * 0.22, h * 0.04, w * 0.5, h * 0.04);
    b.close();
    let t = Transform::from_translate(x, y).pre_rotate_at(wobble, w / 2.0, h / 2.0);
    let p = b.finish().unwrap();
    g.path(&p, t, Some(color([0xF3, 0xE8, 0xD2], 1.0)), Some((color(BROWN, 1.0), w * 0.03)), false);
    // Light from the top left, shade at the bottom right.
    g.shade(&p, t, (w * 0.35, h * 0.3), w * 0.9);
    for (i, (fx, fy, r)) in [(0.3f32, 0.35f32, 0.045f32), (0.68, 0.3, 0.03), (0.55, 0.78, 0.05), (0.25, 0.68, 0.03), (0.78, 0.62, 0.04), (0.42, 0.2, 0.025)].into_iter().enumerate() {
        let tw = 0.5 + 0.5 * (time * 2.0 + i as f32 * 1.7).sin();
        g.path(&PathBuilder::from_circle(w * fx, h * fy, w * r).unwrap(), t, Some(color([0xC9, 0xA6, 0x6B], 0.35 + 0.3 * tw)), None, false);
    }
    // The question mark glows softly.
    let pulse = 0.75 + 0.25 * (time * 3.0).sin();
    let cx = x + w * 0.5;
    let cy = y + h * 0.54;
    g.text("?", cx, cy, w * 0.5, true, [0xD9, 0x8A, 0x2B], Align::Center);
    let _ = pulse;
    // A glint travels around the shell.
    let a = time * 1.3;
    let (gx, gy) = (w * (0.5 + 0.3 * a.cos()), h * (0.5 + 0.34 * a.sin()));
    let k = (a * 1.0).sin().abs();
    g.line((gx - w * 0.06, gy), (gx + w * 0.06, gy), color([255, 255, 255], 0.9 * k), w * 0.02, t);
    g.line((gx, gy - w * 0.06), (gx, gy + w * 0.06), color([255, 255, 255], 0.9 * k), w * 0.02, t);
    // Cracks: a zigzag line from the top, with a branch when the egg is nearly open.
    let main = [(0.5f32, 0.06f32), (0.44, 0.17), (0.56, 0.27), (0.42, 0.38), (0.57, 0.49), (0.45, 0.6), (0.56, 0.71), (0.48, 0.82)];
    let branch = [(0.56f32, 0.27f32), (0.7, 0.34), (0.66, 0.46), (0.82, 0.55), (0.76, 0.66)];
    let line = |g: &mut Gfx, pts: &[(f32, f32)], part: f32| {
        let n = pts.len() - 1;
        let upto = part * n as f32;
        for i in 0..n {
            let f = (upto - i as f32).clamp(0.0, 1.0);
            if f <= 0.0 { break; }
            let (a, b) = (pts[i], pts[i + 1]);
            let e = (a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f);
            g.line((w * a.0, h * a.1), (w * e.0, h * e.1), color(BROWN, 1.0), w * 0.035, t);
        }
    };
    if crack > 0.0 { line(g, &main, (crack * 1.4).min(1.0)); }
    if crack > 0.45 { line(g, &branch, ((crack - 0.45) * 2.0).min(1.0)); }
}

/// The moment the egg opens: a flash and shell pieces that fly out, spin and fade. `t` is the time in seconds since it opened.
pub fn egg_burst(g: &mut Gfx, cx: f32, cy: f32, t: f32) {
    let flash = (1.0 - t / 0.35).max(0.0);
    if flash > 0.0 { g.circle(cx, cy, 30.0 + 140.0 * t / 0.35, Some(color([255, 250, 220], 0.7 * flash)), None); }
    for i in 0..9 {
        let a = i as f32 * 2.0 * PI / 9.0 + 0.3;
        let sp = 120.0 + 40.0 * ((i * 7 % 5) as f32 / 4.0);
        let (px, py) = (cx + a.cos() * sp * t, cy + a.sin() * sp * t - 80.0 * t + 260.0 * t * t);
        let rot = (i as f32 * 40.0 + t * 500.0) * if i % 2 == 0 { 1.0 } else { -1.0 };
        let fade = (1.0 - t / 0.7).clamp(0.0, 1.0);
        let tr = Transform::from_translate(px, py).pre_rotate_at(rot, 0.0, 0.0);
        let shell = poly(&[(-9.0, -5.0), (0.0, -11.0), (9.0, -4.0), (4.0, 8.0), (-6.0, 7.0)]);
        g.path(&shell, tr, Some(color([0x3B, 0x2F, 0x6B], fade)), Some((color([0xFF, 0xF3, 0xC8], fade), 1.5)), false);
    }
}

/// A sunflower seed: a pointed oval with dark stripes. Earned seeds are full colour, the others a faint outline.
pub fn seed(g: &mut Gfx, x: f32, y: f32, w: f32, filled: bool, border: Rgb) {
    let mut b = PathBuilder::new();
    b.move_to(w * 0.5, w * 0.04);
    b.cubic_to(w * 0.78, w * 0.26, w * 0.9, w * 0.7, w * 0.56, w * 0.96);
    b.cubic_to(w * 0.28, w * 0.99, w * 0.1, w * 0.62, w * 0.5, w * 0.04);
    b.close();
    let t = Transform::from_translate(x, y);
    let p = b.finish().unwrap();
    if filled {
        g.path(&p, t, Some(color([0xEB, 0xDD, 0xB8], 1.0)), None, false);
        for k in [-0.16f32, 0.0, 0.16] {
            let mut s = PathBuilder::new();
            s.move_to(w * 0.5, w * 0.1);
            s.quad_to(w * (0.5 + k * 2.6), w * 0.5, w * (0.53 + k * 0.7), w * 0.9);
            g.path(&s.finish().unwrap(), t, None, Some((color([0x5A, 0x46, 0x36], 1.0), w * 0.07)), true);
        }
        g.path(&p, t, None, Some((color(BROWN, 0.7), w * 0.04)), false);
    } else { g.path(&p, t, None, Some((color(border, 1.0), w * 0.07)), false); }
}

/// Draws a centred row of seeds: the first `count` are full, the others are empty.
pub fn seed_row(g: &mut Gfx, cx: f32, y: f32, count: i64, total: usize, size: f32, border: Rgb) {
    let gap = size * 0.2;
    let width = total as f32 * size + (total as f32 - 1.0) * gap;
    for i in 0..total { seed(g, cx - width / 2.0 + i as f32 * (size + gap), y, size, (i as i64) < count, border); }
}

pub const SHAPES: usize = 8;
pub const MOTIONS: usize = 6;
/// 8 shapes times 6 movements: 48 different win parties.
pub const CELEBRATIONS: usize = SHAPES * MOTIONS;

const PALETTES: [&[Rgb]; 6] = [
    &[YELLOW, ORANGE, BLUE, GREEN, PINK],
    &[ORANGE, YELLOW, PINK, RED],
    &[BLUE, GREEN, [0x56, 0xB4, 0xE9], [0x8E, 0x5B, 0xD6]],
    &[PINK, [0xF7, 0xB6, 0xD2], [0xFF, 0xD9, 0xA8], [0xBF, 0xE3, 0xF5]],
    &[RED, ORANGE, YELLOW, GREEN, BLUE, [0x8E, 0x5B, 0xD6]],
    &[YELLOW, [0xFF, 0xE6, 0x80], [0xF2, 0xB6, 0x00], ORANGE],
];

/// Seeded number from 0 to 1 for item `i`, so every item keeps its own place and speed.
fn unit(i: i64, k: i64) -> f32 {
    let mut h = i.wrapping_mul(374761393).wrapping_add(k.wrapping_mul(668265263));
    h = (h ^ ((h as u64) >> 13) as i64).wrapping_mul(1274126177);
    h ^= ((h as u64) >> 16) as i64;
    (h & 0xFFFF) as f32 / 65535.0
}

/// The outline of a heart of radius `r`.
fn heart_path(cx: f32, cy: f32, r: f32) -> Path {
    let mut h = PathBuilder::new();
    h.move_to(cx, cy + r);
    h.cubic_to(cx - r * 1.8, cy - r * 0.2, cx - r * 0.9, cy - r * 1.5, cx, cy - r * 0.5);
    h.cubic_to(cx + r * 0.9, cy - r * 1.5, cx + r * 1.8, cy - r * 0.2, cx, cy + r);
    h.finish().unwrap()
}

/// Draws a star with four points, turned by `rot`.
fn star_shape(g: &mut Gfx, cx: f32, cy: f32, r: f32, rot: f32, c: Rgb, alpha: f32) {
    let mut b = PathBuilder::new();
    for i in 0..8 {
        let rr = if i % 2 == 0 { r } else { r * 0.42 };
        let an = rot + i as f32 * PI / 4.0;
        let (px, py) = (cx + an.cos() * rr, cy + an.sin() * rr);
        if i == 0 { b.move_to(px, py); } else { b.line_to(px, py); }
    }
    b.close();
    g.path(&b.finish().unwrap(), Transform::identity(), Some(color(c, alpha)), None, false);
}

/// One piece of a party: a shape (0 to 7) at (cx, cy) with size r.
fn piece(g: &mut Gfx, shape: usize, cx: f32, cy: f32, r: f32, rot: f32, c: Rgb, a: f32) {
    let id = Transform::identity();
    let oval = |x: f32, y: f32, w: f32, h: f32| { let mut b = PathBuilder::new(); b.push_oval(tiny_skia::Rect::from_xywh(x, y, w.max(0.1), h.max(0.1)).unwrap()); b.finish().unwrap() };
    match shape {
        0 => g.circle(cx, cy, r * 0.6, Some(color(c, a)), None),
        1 => g.path(&heart_path(cx, cy, r * 0.7), id, Some(color(c, a)), None, false),
        2 => star_shape(g, cx, cy, r, rot, c, a),
        3 => {
            let tf = Transform::from_translate(cx, cy).pre_rotate(rot * 40.0);
            g.path(&oval(-r * 0.35, -r, r * 0.7, r * 2.0), tf, Some(color(c, a)), None, false);
            g.line((0.0, -r), (0.0, r), color(c, a * 0.6), 1.5, tf);
        }
        4 => {
            g.line((cx, cy + r * 1.1), (cx + rot.sin() * 4.0, cy + r * 2.4), color([0x88, 0x88, 0x88], a * 0.55), 1.5, id);
            g.path(&oval(cx - r * 0.8, cy - r, r * 1.6, r * 2.1), id, Some(color(c, a)), None, false);
            g.circle(cx - r * 0.3, cy - r * 0.4, r * 0.2, Some(color([255, 255, 255], 0.5 * a)), None);
        }
        5 => {
            g.circle(cx, cy + r * 0.5, r * 0.4, Some(color(c, a)), None);
            g.line((cx + r * 0.4, cy + r * 0.5), (cx + r * 0.4, cy - r), color(c, a), 2.0, id);
            g.line((cx + r * 0.4, cy - r), (cx + r * 0.9, cy - r * 0.5), color(c, a), 2.0, id);
        }
        6 => {
            for k in 0..5 { let an = rot + k as f32 * 2.0 * PI / 5.0; g.circle(cx + an.cos() * r * 0.55, cy + an.sin() * r * 0.55, r * 0.4, Some(color(c, a)), None); }
            g.circle(cx, cy, r * 0.3, Some(color(YELLOW, a)), None);
        }
        _ => {
            let tf = Transform::from_translate(cx, cy).pre_rotate(rot * 30.0 + 45.0);
            let mut b = PathBuilder::new();
            b.push_rect(tiny_skia::Rect::from_xywh(-r * 0.55, -r * 0.55, r * 1.1, r * 1.1).unwrap());
            g.path(&b.finish().unwrap(), tf, Some(color(c, a)), None, false);
        }
    }
}

/// Win parties: `variant` is one of CELEBRATIONS. It picks a shape (confetti, hearts, stars, feathers, balloons,
/// notes, flowers, diamonds), one of six movements (falling, rising, fireworks, ring, slanting rain, fountain)
/// and a set of colours. `t` goes from 0 to 1 and repeats.
pub fn celebration(g: &mut Gfx, variant: usize, x: f32, y: f32, w: f32, h: f32, t: f32) {
    let tw = 2.0 * PI;
    let v = variant % CELEBRATIONS;
    let (shape, motion) = (v % SHAPES, v / SHAPES);
    let pal = PALETTES[(v * 5 / 3) % PALETTES.len()];
    let n: i64 = if shape == 4 { 10 } else { 24 };
    // One piece of confetti per loop. Its position depends on the motion style.
    for i in 0..n {
        let ph = (t + unit(i, 1)) % 1.0;
        let col = pal[i as usize % pal.len()];
        let r = 6.0 + 6.0 * unit(i, 2);
        let rot = (t * 2.0 + unit(i, 3)) * tw;
        let fi = i as f32;
        let (px, py, k) = match motion {
            0 => (unit(i, 4) * w + ((ph * 2.0 + fi) * tw).sin() * 14.0, ph * (h + 40.0) - 20.0, 1.0),
            1 => (unit(i, 4) * w + ((ph * 2.0 + fi) * tw).sin() * 14.0, h + 20.0 - ph * (h + 40.0), 1.0),
            2 => {
                let b = i % 5;
                let bp = (t * 2.0 + b as f32 * 0.2 + unit(b, 5)) % 1.0;
                let e = 1.0 - (1.0 - bp) * (1.0 - bp);
                let an = (i / 5) as f32 * tw / 5.0 + b as f32;
                (w * (0.15 + 0.7 * unit(b, 6)) + an.cos() * 80.0 * e, h * (0.2 + 0.45 * unit(b, 7)) + an.sin() * 80.0 * e + bp * 20.0, (1.0 - bp).clamp(0.0, 1.0))
            }
            3 => { let an = (fi / n as f32 + t) * tw; let rr = h * 0.42 + ((t * 4.0 + fi) * tw).sin() * 8.0; (w / 2.0 + an.cos() * rr * 1.5, h / 2.0 + an.sin() * rr, 1.0) }
            4 => ((unit(i, 4) * w + ph * w * 0.5) % w, ph * (h + 20.0) - 10.0, 1.0),
            _ => (w / 2.0 + (unit(i, 4) - 0.5) * w * 0.9 * ph, h - 4.0 * ph * (1.0 - ph) * h * (0.6 + 0.6 * unit(i, 8)), (1.0 - ph).clamp(0.0, 1.0)),
        };
        piece(g, shape, x + px, y + py, r, rot, col, k);
    }
    // Some variants also draw a growing rainbow.
    if v % 7 == 0 {
        let grow = (t * 1.6).min(1.0);
        for (k, col) in PALETTES[4].iter().enumerate() {
            let r = w * 0.46 - k as f32 * 11.0;
            let steps = 40;
            let mut b = PathBuilder::new();
            for i in 0..=steps {
                let a = (180.0 + 180.0 * grow * i as f32 / steps as f32) * PI / 180.0;
                let (px, py) = (x + w / 2.0 + r * a.cos(), y + h * 0.78 + r * a.sin());
                if i == 0 { b.move_to(px, py); } else { b.line_to(px, py); }
            }
            if grow > 0.02 { g.path(&b.finish().unwrap(), Transform::identity(), None, Some((color(*col, 0.7), 11.0)), false); }
        }
    }
}

/// The small pictures used on buttons.
#[derive(Clone, Copy, PartialEq)]
pub enum Icon { Undo, Restart, Help, Solution, Settings, Sound, Mute, Egg, Hanger }

/// Icons are drawn in a 28 x 28 box at (x, y). `t` (0 to 1) moves them a little while they are active.
pub fn icon(g: &mut Gfx, ic: Icon, x: f32, y: f32, c: Rgb, t: f32) {
    let w = 28.0;
    let wave = (t * 2.0 * PI).sin();
    let mut tf = Transform::from_translate(x, y);
    match ic {
        Icon::Settings | Icon::Restart => tf = tf.pre_rotate_at(t * 360.0, w / 2.0, w / 2.0),
        Icon::Undo => tf = tf.pre_translate(wave * 2.5, 0.0),
        Icon::Egg => tf = tf.pre_rotate_at(wave * 7.0, w / 2.0, w / 2.0),
        _ => { let s = 1.0 + 0.08 * (wave * 0.5 + 0.5); tf = tf.pre_translate(w / 2.0, w / 2.0).pre_scale(s, s).pre_translate(-w / 2.0, -w / 2.0); }
    }
    let col = color(c, 1.0);
    let lw = w * 0.11;
    let arc = |g: &mut Gfx, start: f32, sweep: f32| {
        let (cx, cy, r) = (w / 2.0, w / 2.0, w * 0.32);
        let n = 24;
        let mut b = PathBuilder::new();
        for i in 0..=n {
            let a = (start + sweep * i as f32 / n as f32) * PI / 180.0;
            let (px, py) = (cx + r * a.cos(), cy + r * a.sin());
            if i == 0 { b.move_to(px, py); } else { b.line_to(px, py); }
        }
        g.path(&b.finish().unwrap(), tf, None, Some((col, lw)), true);
        let end = (start + sweep) * PI / 180.0;
        let tip = (cx + r * end.cos(), cy + r * end.sin());
        let dir = if sweep > 0.0 { (-end.sin(), end.cos()) } else { (end.sin(), -end.cos()) };
        let nrm = (-dir.1, dir.0);
        let mut h = PathBuilder::new();
        h.move_to(tip.0 + dir.0 * w * 0.16, tip.1 + dir.1 * w * 0.16);
        h.line_to(tip.0 + nrm.0 * w * 0.14, tip.1 + nrm.1 * w * 0.14);
        h.line_to(tip.0 - nrm.0 * w * 0.14, tip.1 - nrm.1 * w * 0.14);
        h.close();
        g.path(&h.finish().unwrap(), tf, Some(col), None, false);
    };
    match ic {
        Icon::Undo => arc(g, 10.0, -250.0),
        Icon::Restart => arc(g, -70.0, 290.0),
        Icon::Help => {
            g.path(&PathBuilder::from_circle(w / 2.0, w / 2.0, w * 0.4).unwrap(), tf, None, Some((col, lw)), false);
            g.path(&PathBuilder::from_circle(w / 2.0, w * 0.7, w * 0.05).unwrap(), tf, Some(col), None, false);
            let mut q = PathBuilder::new();
            q.move_to(w * 0.38, w * 0.4); q.quad_to(w * 0.38, w * 0.26, w * 0.5, w * 0.26); q.quad_to(w * 0.64, w * 0.26, w * 0.62, w * 0.4); q.quad_to(w * 0.6, w * 0.5, w * 0.5, w * 0.55);
            g.path(&q.finish().unwrap(), tf, None, Some((col, w * 0.09)), true);
        }
        Icon::Settings => {
            g.path(&PathBuilder::from_circle(w / 2.0, w / 2.0, w * 0.2).unwrap(), tf, None, Some((col, lw)), false);
            for i in 0..8 {
                let a = i as f32 * PI / 4.0;
                g.line((w / 2.0 + a.cos() * w * 0.3, w / 2.0 + a.sin() * w * 0.3), (w / 2.0 + a.cos() * w * 0.42, w / 2.0 + a.sin() * w * 0.42), col, w * 0.12, tf);
            }
        }
        Icon::Sound | Icon::Mute => {
            let mut sp = PathBuilder::new();
            sp.move_to(w * 0.16, w * 0.4); sp.line_to(w * 0.32, w * 0.4); sp.line_to(w * 0.5, w * 0.24); sp.line_to(w * 0.5, w * 0.76); sp.line_to(w * 0.32, w * 0.6); sp.line_to(w * 0.16, w * 0.6); sp.close();
            g.path(&sp.finish().unwrap(), tf, Some(col), None, false);
            if ic == Icon::Sound {
                for r in [w * 0.16, w * 0.28] {
                    let mut a = PathBuilder::new();
                    for i in 0..=12 { let ang = (-45.0 + 90.0 * i as f32 / 12.0) * PI / 180.0; let (px, py) = (w * 0.5 + r * ang.cos(), w / 2.0 + r * ang.sin()); if i == 0 { a.move_to(px, py); } else { a.line_to(px, py); } }
                    g.path(&a.finish().unwrap(), tf, None, Some((col, lw)), true);
                }
            } else {
                g.line((w * 0.62, w * 0.38), (w * 0.86, w * 0.62), col, w * 0.1, tf);
                g.line((w * 0.86, w * 0.38), (w * 0.62, w * 0.62), col, w * 0.1, tf);
            }
        }
        Icon::Egg => {
            let mut e = PathBuilder::new();
            e.move_to(w * 0.5, w * 0.12);
            e.cubic_to(w * 0.76, w * 0.12, w * 0.84, w * 0.46, w * 0.82, w * 0.6);
            e.cubic_to(w * 0.8, w * 0.8, w * 0.66, w * 0.9, w * 0.5, w * 0.9);
            e.cubic_to(w * 0.34, w * 0.9, w * 0.2, w * 0.8, w * 0.18, w * 0.6);
            e.cubic_to(w * 0.16, w * 0.46, w * 0.24, w * 0.12, w * 0.5, w * 0.12);
            e.close();
            g.path(&e.finish().unwrap(), tf, None, Some((col, lw)), false);
            let mut z = PathBuilder::new();
            z.move_to(w * 0.34, w * 0.58); z.line_to(w * 0.42, w * 0.5); z.line_to(w * 0.52, w * 0.6); z.line_to(w * 0.62, w * 0.5);
            g.path(&z.finish().unwrap(), tf, None, Some((col, w * 0.07)), true);
        }
        Icon::Hanger => {
            // A clothes hanger: a hook on top and a triangle under it.
            let mut hk = PathBuilder::new();
            hk.move_to(w * 0.5, w * 0.44); hk.line_to(w * 0.5, w * 0.34);
            hk.cubic_to(w * 0.5, w * 0.27, w * 0.66, w * 0.27, w * 0.66, w * 0.17);
            hk.cubic_to(w * 0.66, w * 0.08, w * 0.52, w * 0.05, w * 0.45, w * 0.13);
            g.path(&hk.finish().unwrap(), tf, None, Some((col, lw)), true);
            let mut tri = PathBuilder::new();
            tri.move_to(w * 0.5, w * 0.44); tri.line_to(w * 0.93, w * 0.74); tri.line_to(w * 0.07, w * 0.74); tri.close();
            g.path(&tri.finish().unwrap(), tf, None, Some((col, lw)), true);
        }
        Icon::Solution => {
            g.path(&PathBuilder::from_circle(w / 2.0, w / 2.0, w * 0.4).unwrap(), tf, None, Some((col, lw)), false);
            let mut k = PathBuilder::new();
            k.move_to(w * 0.3, w * 0.52); k.line_to(w * 0.45, w * 0.66); k.line_to(w * 0.72, w * 0.36);
            g.path(&k.finish().unwrap(), tf, None, Some((col, w * 0.1)), true);
        }
    }
}

/// Paper, shade and ribbon colours of the seasonal wraps, in the order of the accessories file (natal, anonovo, reis, namorados, carnaval, pai, abril, pascoa, mae, santos, verao, halloween, smartinho).
const SEASON_WRAPS: [(Rgb, Rgb, Rgb); 13] = [
    ([0xC6, 0x2F, 0x3A], [0x8F, 0x1F, 0x29], [0x2F, 0xB3, 0x6D]),
    ([0x1F, 0x2F, 0x66], [0x14, 0x20, 0x48], [0xF2, 0xC9, 0x4C]),
    ([0xF2, 0xC9, 0x4C], [0xD9, 0xA5, 0x20], [0xE5, 0x48, 0x4D]),
    ([0xFF, 0x8F, 0xB8], [0xD9, 0x63, 0x92], [0xE5, 0x48, 0x4D]),
    ([0x8E, 0x4F, 0xD6], [0x6B, 0x3A, 0xB0], [0xF2, 0xC9, 0x4C]),
    ([0x2F, 0x6F, 0xED], [0x1F, 0x4F, 0xC0], [0xFF, 0xFF, 0xFF]),
    ([0xE5, 0x48, 0x4D], [0xB8, 0x2F, 0x36], [0x2F, 0xB3, 0x6D]),
    ([0xF9, 0xE2, 0x7A], [0xD9, 0xBE, 0x3A], [0xFF, 0x8F, 0xB8]),
    ([0xC9, 0xA6, 0xF2], [0x9B, 0x79, 0xD8], [0xFF, 0xFF, 0xFF]),
    ([0x2F, 0xB3, 0x6D], [0x1F, 0x86, 0x50], [0xE5, 0x48, 0x4D]),
    ([0x3F, 0xC3, 0xE0], [0x2A, 0x9A, 0xB5], [0xF2, 0xC9, 0x4C]),
    ([0xF2, 0x80, 0x1F], [0xC6, 0x62, 0x10], [0x2B, 0x2B, 0x33]),
    ([0xA2, 0x5C, 0x28], [0x7A, 0x44, 0x18], [0xF2, 0xC9, 0x4C]),
];
/// Which small picture decorates each seasonal wrap: 0 star, 1 heart, 2 dots, 3 egg, 4 pumpkin, 5 sun, 6 flower, 7 leaf, 8 crown.
const EMBLEMS: [u8; 13] = [0, 2, 8, 1, 2, 0, 6, 3, 6, 2, 5, 4, 7];

/// What a wrap looks like: three colours, the pattern (0 plain, 1 and 2 stripes, 3 dots, 4 checks, 5 diamonds),
/// the pattern colour with its strength (0 to 1) and the seasonal picture (-1 for none).
pub struct WrapStyle { pub paper: Rgb, pub shade: Rgb, pub ribbon: Rgb, pub pattern: u8, pub pat: Rgb, pub pat_a: f32, pub emblem: i8 }

const SEASON_BITS: usize = 5;
/// Makes a wrap code from a random seed and a season number (None for no season).
pub fn wrap_code(seed: usize, season: Option<usize>) -> usize { (seed << SEASON_BITS) | season.map_or(0, |s| s + 1) }
/// The season number inside a wrap code.
pub fn wrap_season(code: usize) -> Option<usize> { (code & 31).checked_sub(1) }

/// A mixed whole number from a seed and a step number, always 0 or more. Same maths as the Android app.
fn mix(seed: usize, k: i32) -> i32 {
    let mut h = (seed as u32 as i32).wrapping_mul(0x9E3779B1u32 as i32).wrapping_add(k.wrapping_mul(0x85EBCA6Bu32 as i32)) as u32;
    h ^= h >> 15; h = h.wrapping_mul(0x2C1B3C6D); h ^= h >> 12;
    (h & 0x7FFF_FFFF) as i32
}

/// Turns hue (0 to 360), saturation and value (0 to 1) into a colour.
fn hsv(h: f32, s: f32, v: f32) -> Rgb {
    let c = v * s; let hh = (h % 360.0) / 60.0;
    let x = c * (1.0 - (hh % 2.0 - 1.0).abs()); let m = v - c;
    let (r, g, b) = match hh as i32 { 0 => (c, x, 0.0), 1 => (x, c, 0.0), 2 => (0.0, c, x), 3 => (0.0, x, c), 4 => (x, 0.0, c), _ => (c, 0.0, x) };
    let ch = |f: f32| ((f + m) * 255.0 + 0.5).clamp(0.0, 255.0) as u8;
    [ch(r), ch(g), ch(b)]
}

/// The look of a wrap code: a seasonal one keeps its season colours and picture; the others get random colours, ribbon and pattern.
pub fn wrap_style(code: usize) -> WrapStyle {
    let seed = code >> SEASON_BITS;
    let u = |k: i32| (mix(seed, k) % 1000) as f32 / 1000.0;
    if let Some(sea) = wrap_season(code).filter(|s| *s < SEASON_WRAPS.len()) {
        let (paper, shade, ribbon) = SEASON_WRAPS[sea];
        return WrapStyle { paper, shade, ribbon, pattern: [0u8, 1, 3][(mix(seed, 3) % 3) as usize], pat: [255, 255, 255], pat_a: 0x38 as f32 / 255.0, emblem: EMBLEMS[sea] as i8 };
    }
    let h = u(1) * 360.0; let sat = 0.5 + 0.35 * u(4); let v = 0.82 + 0.15 * u(5);
    let paper = hsv(h, sat, v); let shade = hsv(h, (sat + 0.1).min(1.0), v * 0.78);
    let ribbon = match mix(seed, 2) % 3 { 0 => hsv((h + 180.0) % 360.0, 0.65, 0.95), 1 => [255, 255, 255], _ => [0xF2, 0xC9, 0x4C] };
    let (pat, pat_a) = if mix(seed, 6) % 2 == 0 { ([255, 255, 255], 0x66 as f32 / 255.0) } else { (shade, 0x59 as f32 / 255.0) };
    WrapStyle { paper, shade, ribbon, pattern: (mix(seed, 3) % 6) as u8, pat, pat_a, emblem: -1 }
}

/// Draws a pattern inside the rectangle (x, y, w, h) of a present, in the 100 x 100 space.
fn wrap_pattern(g: &mut Gfx, base: Transform, kind: u8, (x, y, w, h): (f32, f32, f32, f32), c: tiny_skia::Color) {
    let rect = |g: &mut Gfx, rx: f32, ry: f32, rw: f32, rh: f32| { if let Some(r) = tiny_skia::Rect::from_xywh(rx, ry, rw, rh) { g.path(&PathBuilder::from_rect(r), base, Some(c), None, false); } };
    match kind {
        1 => { let n = 6; let sw = w / n as f32; for i in (1..n).step_by(2) { rect(g, x + i as f32 * sw, y, sw, h); } }
        2 => { let n = ((h / 8.0) as i32).max(2); let sh = h / n as f32; for i in (1..n).step_by(2) { rect(g, x, y + i as f32 * sh, w, sh); } }
        3 => { let cols = 7; let rows = ((h / 11.0) as i32).max(1); let (cw, ch) = (w / cols as f32, h / rows as f32);
            for j in 0..rows { for i in 0..cols { let mut cx = x + (i as f32 + 0.5 + if j % 2 == 1 { 0.5 } else { 0.0 }) * cw; if cx > x + w { cx -= w; }
                if let Some(p) = PathBuilder::from_circle(cx, y + (j as f32 + 0.5) * ch, cw.min(ch) * 0.22) { g.path(&p, base, Some(c), None, false); } } } }
        4 => { let cols = 8; let rows = ((h / 9.0) as i32).max(1); let (cw, ch) = (w / cols as f32, h / rows as f32);
            for j in 0..rows { for i in 0..cols { if (i + j) % 2 == 1 { rect(g, x + i as f32 * cw, y + j as f32 * ch, cw, ch); } } } }
        5 => { let cols = 5; let rows = ((h / 14.0) as i32).max(1); let (cw, ch) = (w / cols as f32, h / rows as f32); let r = cw.min(ch) * 0.36;
            for j in 0..rows { for i in 0..cols { let (cx, cy) = (x + (i as f32 + 0.5) * cw, y + (j as f32 + 0.5) * ch);
                g.path(&poly(&[(cx, cy - r), (cx + r, cy), (cx, cy + r), (cx - r, cy)]), base, Some(c), None, false); } } }
        _ => {}
    }
}

/// Draws a small yellow star with five points (the special button of the wardrobe).
pub fn gold_star(g: &mut Gfx, cx: f32, cy: f32, r: f32) {
    let pts: Vec<(f32, f32)> = (0..10).map(|i| { let rr = if i % 2 == 0 { r } else { r * 0.43 }; let an = -PI / 2.0 + i as f32 * PI / 5.0; (cx + rr * an.cos(), cy + rr * an.sin()) }).collect();
    g.path(&poly(&pts), Transform::identity(), Some(color([0xF2, 0xC9, 0x4C], 1.0)), None, false);
}

/// Draws the little picture of a seasonal wrap on the front of the box (in the 100 x 100 space of the present, centred at (cx, cy)).
fn emblem(g: &mut Gfx, base: Transform, kind: u8, cx: f32, cy: f32, a: f32) {
    let white = color([0xFF, 0xFF, 0xFF], a);
    let dark = color([0x2B, 0x2B, 0x33], a);
    let fill = |g: &mut Gfx, p: Path, c| g.path(&p, base, Some(c), None, false);
    let circle = |g: &mut Gfx, x: f32, y: f32, r: f32, c| { if let Some(p) = PathBuilder::from_circle(x, y, r) { g.path(&p, base, Some(c), None, false); } };
    let oval = |g: &mut Gfx, x: f32, y: f32, w: f32, h: f32, c| { if let Some(r) = tiny_skia::Rect::from_xywh(x, y, w, h) { if let Some(p) = PathBuilder::from_oval(r) { g.path(&p, base, Some(c), None, false); } } };
    match kind {
        0 => { let pts: Vec<(f32, f32)> = (0..10).map(|i| { let r = if i % 2 == 0 { 9.0 } else { 4.0 }; let an = -PI / 2.0 + i as f32 * PI / 5.0; (cx + r * an.cos(), cy + r * an.sin()) }).collect(); fill(g, poly(&pts), white); }
        1 => { let red = color([0xE5, 0x48, 0x4D], a); circle(g, cx - 5.0, cy - 3.0, 5.0, red); circle(g, cx + 5.0, cy - 3.0, 5.0, red); fill(g, poly(&[(cx - 9.6, cy), (cx + 9.6, cy), (cx, cy + 11.0)]), red); }
        2 => { let cs = [[0xF2, 0xC9, 0x4C], [0xFF, 0xFF, 0xFF], [0xFF, 0x8F, 0xB8], [0x7F, 0xD0, 0xF0]]; for i in 0..7 { circle(g, cx - 12.0 + i as f32 * 4.0, cy + if i % 2 == 0 { -4.0 } else { 4.0 }, 2.4, color(cs[i % 4], a)); } }
        3 => { oval(g, cx - 7.0, cy - 9.0, 14.0, 18.0, white); if let Some(p) = Gfx::rrect_path(cx - 6.4, cy - 2.0, 12.8, 3.0, 0.0).into() { g.path(&p, base, Some(color([0xFF, 0x8F, 0xB8], a)), None, false); } g.path(&Gfx::rrect_path(cx - 6.8, cy + 4.0, 13.6, 3.0, 0.0), base, Some(color([0x7F, 0xD0, 0xF0], a)), None, false); }
        4 => { oval(g, cx - 11.0, cy - 8.0, 22.0, 18.0, color([0xF5, 0x8A, 0x2A], a)); fill(g, poly(&[(cx - 7.0, cy - 2.0), (cx - 2.0, cy - 2.0), (cx - 4.5, cy + 2.0)]), dark); fill(g, poly(&[(cx + 7.0, cy - 2.0), (cx + 2.0, cy - 2.0), (cx + 4.5, cy + 2.0)]), dark); fill(g, poly(&[(cx - 5.0, cy + 5.0), (cx - 2.0, cy + 3.0), (cx + 2.0, cy + 5.0), (cx + 5.0, cy + 3.0), (cx + 4.0, cy + 7.0), (cx - 4.0, cy + 7.0)]), dark); }
        5 => { let y = color([0xFF, 0xD8, 0x4A], a); circle(g, cx, cy, 6.0, y); for i in 0..8 { let an = i as f32 * PI / 4.0; g.line((cx + 8.0 * an.cos(), cy + 8.0 * an.sin()), (cx + 12.0 * an.cos(), cy + 12.0 * an.sin()), y, 2.0, base); } }
        6 => { for i in 0..5 { let an = -PI / 2.0 + i as f32 * 2.0 * PI / 5.0; circle(g, cx + 6.0 * an.cos(), cy + 6.0 * an.sin(), 4.4, white); } circle(g, cx, cy, 3.4, color([0xF2, 0xC9, 0x4C], a)); }
        7 => fill(g, poly(&[(cx, cy - 11.0), (cx + 4.0, cy - 3.0), (cx + 10.0, cy - 5.0), (cx + 6.0, cy + 3.0), (cx + 9.0, cy + 8.0), (cx + 1.0, cy + 6.0), (cx, cy + 11.0), (cx - 1.0, cy + 6.0), (cx - 9.0, cy + 8.0), (cx - 6.0, cy + 3.0), (cx - 10.0, cy - 5.0), (cx - 4.0, cy - 3.0)]), color([0xFF, 0xD8, 0x4A], a)),
        _ => fill(g, poly(&[(cx - 11.0, cy + 7.0), (cx - 12.0, cy - 7.0), (cx - 6.0, cy - 1.0), (cx, cy - 9.0), (cx + 6.0, cy - 1.0), (cx + 12.0, cy - 7.0), (cx + 11.0, cy + 7.0)]), white),
    }
}

/// A present drawn in the square at (x, y). `shake` is a tilt in degrees, `loose` (0 to 1) how much the bow
/// has come undone, `open_t` the seconds since it opened (negative while it is closed). `locked` draws it in grey.
pub fn gift(g: &mut Gfx, x: f32, y: f32, size: f32, wrap: usize, shake: f32, loose: f32, open_t: f32, locked: bool) {
    let st = if locked { None } else { Some(wrap_style(wrap)) };
    let (paper, shade, ribbon) = match &st { None => ([0xC9, 0xCE, 0xD8], [0xA9, 0xB0, 0xBC], [0xE3, 0xE6, 0xEC]), Some(s) => (s.paper, s.shade, s.ribbon) };
    let fade = if open_t > 0.9 { (1.0 - (open_t - 0.9) / 0.5).clamp(0.0, 1.0) } else { 1.0 };
    if fade <= 0.0 { return; }
    let outline = [0x7A, 0x5A, 0x3A];
    let base = Transform::from_translate(x, y).pre_rotate_at(shake, size / 2.0, size * 0.92).pre_scale(size / 100.0, size / 100.0);
    let (pc, sc, rc, oc) = (color(paper, fade), color(shade, fade), color(ribbon, fade), color(outline, fade));
    let line = Some((oc, 1.6));
    // ground shadow
    let mut sh = PathBuilder::new();
    if let Some(r) = tiny_skia::Rect::from_xywh(14.0, 90.0, 72.0, 8.0) { sh.push_oval(r); }
    if let Some(p) = sh.finish() { g.path(&p, base, Some(color([0, 0, 0], 0.14 * fade)), None, false); }
    // body and its ribbon
    g.path(&Gfx::rrect_path(14.0, 46.0, 72.0, 46.0, 4.0), base, Some(pc), line, false);
    if let Some(s) = st.as_ref().filter(|s| s.pattern != 0) { wrap_pattern(g, base, s.pattern, (16.0, 48.0, 68.0, 32.0), color(s.pat, s.pat_a * fade)); }
    g.path(&Gfx::rrect_path(14.0, 80.0, 72.0, 12.0, 4.0), base, Some(sc), None, false);
    g.path(&Gfx::rrect_path(44.0, 46.0, 12.0, 46.0, 0.0), base, Some(rc), None, false);
    if let Some(k) = st.as_ref().filter(|s| s.emblem >= 0).map(|s| s.emblem as u8) {
        emblem(g, base, k, 30.0, 62.0, fade);
        emblem(g, base, k, 70.0, 62.0, fade);
    }
    if open_t >= 0.0 {
        let mut m = PathBuilder::new();
        if let Some(r) = tiny_skia::Rect::from_xywh(16.0, 43.0, 68.0, 8.0) { m.push_oval(r); }
        if let Some(p) = m.finish() { g.path(&p, base, Some(color([0x2B, 0x23, 0x33], fade)), None, false); }
    }
    // The lid (with the bow) lifts a little as the bow comes undone, and flies away when the present opens.
    let lt;
    if open_t >= 0.0 {
        let k = 1.0 - (-5.0 * open_t).exp();
        lt = base.pre_translate(34.0 * k, -(48.0 * k) + 60.0 * (open_t * 0.5).powi(2)).pre_rotate_at(38.0 * k, 50.0, 40.0);
    } else {
        lt = base.pre_translate(0.0, -loose * 4.0);
    }
    let lf = if open_t >= 0.0 { (1.0 - open_t / 0.8).clamp(0.0, 1.0) * fade } else { fade };
    let (pc, sc, rc, oc) = (color(paper, lf), color(shade, lf), color(ribbon, lf), color(outline, lf));
    g.path(&Gfx::rrect_path(10.0, 32.0, 80.0, 16.0, 3.5), lt, Some(pc), Some((oc, 1.6)), false);
    if let Some(s) = st.as_ref().filter(|s| s.pattern != 0) { wrap_pattern(g, lt, s.pattern, (12.0, 34.0, 76.0, 8.0), color(s.pat, s.pat_a * lf)); }
    g.path(&Gfx::rrect_path(10.0, 42.0, 80.0, 6.0, 3.0), lt, Some(sc), None, false);
    g.path(&Gfx::rrect_path(44.0, 32.0, 12.0, 16.0, 0.0), lt, Some(rc), None, false);
    let droop = loose * 28.0;
    for d in [-1.0f32, 1.0] {
        let t = lt.pre_rotate_at(d * (-20.0 + droop), 50.0 + d * 3.0, 32.0);
        let mut b = PathBuilder::new();
        if let Some(r) = tiny_skia::Rect::from_xywh(50.0 + d * 11.0 - 11.0, 24.0, 22.0, 13.0 - loose * 3.0) { b.push_oval(r); }
        if let Some(p) = b.finish() { g.path(&p, t, Some(rc), Some((oc, 1.4)), false); }
    }
    g.path(&PathBuilder::from_circle(50.0, 31.0, 4.8).unwrap(), lt, Some(rc), Some((oc, 1.4)), false);
}

/// Bits of paper flying out of an opened present. `t` is seconds since it opened; (cx, cy) is where they start.
pub fn confetti(g: &mut Gfx, cx: f32, cy: f32, size: f32, t: f32) {
    if t < 0.0 || t > 2.4 { return; }
    let palette = [[0xE5, 0x48, 0x4D], [0x2F, 0x6F, 0xED], [0xF2, 0xC9, 0x4C], [0x2F, 0xB3, 0x6D], [0xFF, 0x8F, 0xB8], [0x8E, 0x6B, 0xE8]];
    for i in 0..34 {
        let f = |k: f32| ((i as f32 * k).sin() * 43758.545).fract().abs();
        let ang = -PI * (0.08 + 0.84 * f(12.9898));
        let speed = size * (0.9 + 1.6 * f(78.233));
        let run = (1.0 - (-3.2 * t).exp()) / 3.2;
        let (px, py) = (cx + ang.cos() * speed * run, cy + ang.sin() * speed * run + size * 1.1 * t * t);
        let a = (1.0 - (t - 1.5) / 0.9).clamp(0.0, 1.0);
        if a <= 0.0 { continue; }
        let r = 2.0 + 2.6 * f(4.1414);
        let spin = t * (4.0 + 10.0 * f(9.17)) + i as f32;
        let tr = Transform::from_translate(px, py).pre_rotate_at(spin * 57.3, 0.0, 0.0);
        g.path(&Gfx::rrect_path(-r, -r * 0.5, r * 2.0, r, 0.5), tr, Some(color(palette[i % palette.len()], a)), None, false);
    }
}

/// Soft golden rays turning slowly behind something precious.
pub fn rays(g: &mut Gfx, cx: f32, cy: f32, r: f32, t: f32, alpha: f32) {
    if alpha <= 0.0 { return; }
    for i in 0..14 {
        let a0 = t * 0.5 + i as f32 * 2.0 * PI / 14.0;
        let a1 = a0 + PI / 14.0;
        let mut b = PathBuilder::new();
        b.move_to(cx, cy); b.line_to(cx + r * a0.cos(), cy + r * a0.sin()); b.line_to(cx + r * a1.cos(), cy + r * a1.sin()); b.close();
        if let Some(p) = b.finish() { g.path(&p, Transform::identity(), Some(color([0xFF, 0xE0, 0x7A], 0.6 * alpha)), None, false); }
    }
}
