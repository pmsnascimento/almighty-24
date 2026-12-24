//! Moving things behind the cockatiel: fireworks, snow, rain, leaves, bubbles and twinkling stars.
//! Every effect is a pure function of the animation time `l` (0 to 1, one loop), so it repeats without a jump.
//! The Android app has the same code in `Fx.kt`; both must give the same picture.
use super::gfx::{color, Gfx};
use std::f32::consts::TAU;
use tiny_skia::{PathBuilder, Transform};

/// The effect names that exist.
pub const KINDS: [&str; 6] = ["fire", "snow", "rain", "leaves", "bubbles", "stars"];

/// What an effect can draw. Colours are 0xRRGGBB numbers, positions are in the 100 x 100 drawing space.
pub struct Pen<'a> { pub g: &'a mut Gfx, pub t: Transform }

impl Pen<'_> {
    fn rgb(c: u32) -> [u8; 3] { [(c >> 16) as u8, (c >> 8) as u8, c as u8] }
    fn dot(&mut self, x: f32, y: f32, r: f32, c: u32, a: f32) {
        if let Some(p) = PathBuilder::from_circle(x, y, r) { self.g.path(&p, self.t, Some(color(Self::rgb(c), a)), None, true); }
    }
    fn seg(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, w: f32, c: u32, a: f32) {
        self.g.line((x1, y1), (x2, y2), color(Self::rgb(c), a), w, self.t);
    }
    fn ring(&mut self, x: f32, y: f32, r: f32, w: f32, c: u32, a: f32) {
        if let Some(p) = PathBuilder::from_circle(x, y, r) { self.g.path(&p, self.t, None, Some((color(Self::rgb(c), a), w)), true); }
    }
}

/// A repeatable number from 0 to 1 for item `i` and purpose `k`. The same in both apps.
pub fn rnd(i: i32, k: i32) -> f32 {
    let mut h = (i as u32).wrapping_mul(374761393).wrapping_add((k as u32).wrapping_mul(668265263));
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    h ^= h >> 16;
    (h & 0xFFFF) as f32 / 65535.0
}

fn fract(x: f32) -> f32 { x - x.floor() }

/// Draws the effect `kind` at animation time `l`.
pub fn draw(kind: &str, l: f32, p: &mut Pen) {
    match kind {
        "fire" => fire(l, p),
        "snow" => snow(l, p),
        "rain" => rain(l, p),
        "leaves" => leaves(l, p),
        "bubbles" => bubbles(l, p),
        "stars" => stars(l, p),
        _ => {}
    }
}

// Three bursts, one after the other: a rocket goes up, then sparks fly out, fall a little and fade.
fn fire(l: f32, p: &mut Pen) {
    let xs = [18.0, 84.0, 52.0]; let ys = [34.0, 28.0, 14.0];
    let cols = [0xFF5C8A, 0xFFD84A, 0x5CC8FF];
    for b in 0..3usize {
        let u = fract(l + b as f32 / 3.0);
        let (cx, cy) = (xs[b], ys[b]);
        if u < 0.22 {
            let q = u / 0.22;
            let y = 96.0 + (cy - 96.0) * q;
            p.seg(cx, y, cx, y + 12.0, 1.8, 0xFFB347, 0.7);
            p.dot(cx, y, 2.2, 0xFFE9A8, 1.0);
        } else {
            let pq = (u - 0.22) / 0.78;
            let e = 1.0 - (1.0 - pq) * (1.0 - pq);
            let a = 1.0 - pq;
            for i in 0..14 {
                let ang = TAU * (i as f32 / 14.0) + rnd(b as i32, i) * 0.25;
                let rr = 23.0 * e * (0.75 + 0.25 * rnd(b as i32, i + 20));
                let x = cx + ang.cos() * rr;
                let y = cy + ang.sin() * rr + 9.0 * pq * pq;
                p.seg(x, y, x - ang.cos() * 4.5 * a, y - ang.sin() * 4.5 * a, 1.6, cols[b], a * 0.7);
                p.dot(x, y, 2.5 * (1.0 - 0.5 * pq), cols[b], a);
            }
            if pq < 0.12 { p.dot(cx, cy, 4.0 * (1.0 - pq / 0.12), 0xFFFFFF, 0.8); }
        }
    }
}

// Flakes fall slowly and sway.
fn snow(l: f32, p: &mut Pen) {
    for i in 0..28 {
        let c = (1 + i % 2) as f32;
        let x = rnd(i, 0) * 100.0 + 3.0 * (TAU * (c * l + rnd(i, 1))).sin();
        let y = fract(rnd(i, 2) + c * l) * 112.0 - 6.0;
        let r = 1.4 + rnd(i, 3) * 1.8;
        p.dot(x, y, r, 0xA9D6F5, 0.9);
        p.dot(x, y, r * 0.6, 0xFFFFFF, 1.0);
    }
}

// A dark cloud drifts at the top, rain falls from it and now and then there is a flash of lightning.
fn rain(l: f32, p: &mut Pen) {
    let drift = 4.0 * (TAU * l).sin();
    for i in 0..34 {
        let x = rnd(i, 0) * 100.0;
        let y = 16.0 + fract(rnd(i, 1) + 3.0 * l) * 100.0;
        p.seg(x, y, x - 2.4, y + 8.0, 1.6, 0x7FB6E8, 0.9);
    }
    let cx = [28.0, 40.0, 54.0, 67.0, 36.0, 58.0, 47.0];
    let cy = [10.0, 6.0, 8.0, 11.0, 14.0, 15.0, 13.0];
    let cr = [9.0, 11.0, 10.0, 9.0, 9.0, 9.0, 10.0];
    for i in 0..7 { p.dot(cx[i] + drift, cy[i], cr[i], 0x4A5160, 1.0); }
    p.dot(40.0 + drift, 4.0, 5.0, 0x5E6678, 1.0);
    if fract(l * 2.0) < 0.07 {
        p.seg(52.0 + drift, 20.0, 46.0 + drift, 34.0, 2.2, 0xFFE66B, 1.0);
        p.seg(46.0 + drift, 34.0, 53.0 + drift, 34.0, 2.2, 0xFFE66B, 1.0);
        p.seg(53.0 + drift, 34.0, 45.0 + drift, 52.0, 2.2, 0xFFE66B, 1.0);
    }
}

// Autumn leaves turn while they fall.
fn leaves(l: f32, p: &mut Pen) {
    let cols = [0xE8782A, 0xC8421F, 0xF2B134, 0x9A5B1E];
    for i in 0..16 {
        let c = (1 + i % 2) as f32;
        let x = rnd(i, 0) * 100.0 + 7.0 * (TAU * (c * l + rnd(i, 1))).sin();
        let y = fract(rnd(i, 2) + c * l) * 112.0 - 6.0;
        let ang = TAU * (rnd(i, 3) + c * l);
        let (dx, dy) = (ang.cos() * 3.2, ang.sin() * 3.2);
        p.seg(x - dx, y - dy, x + dx, y + dy, 4.6, cols[i as usize % 4], 0.95);
        p.seg(x - dx, y - dy, x + dx, y + dy, 0.9, 0x6B3A10, 0.8);
    }
}

// Soap bubbles rise and sway.
fn bubbles(l: f32, p: &mut Pen) {
    for i in 0..12 {
        let x = 8.0 + rnd(i, 0) * 84.0 + 3.0 * (TAU * (l + rnd(i, 1))).sin();
        let y = 108.0 - fract(rnd(i, 2) + l) * 118.0;
        let r = 3.0 + rnd(i, 3) * 4.5;
        p.dot(x, y, r, 0xBFE6FF, 0.25);
        p.ring(x, y, r, 1.0, 0x8FD0FF, 0.9);
        p.dot(x - r * 0.35, y - r * 0.35, r * 0.22, 0xFFFFFF, 0.9);
    }
}

// Stars that twinkle one after the other.
fn stars(l: f32, p: &mut Pen) {
    for i in 0..14 {
        let x = 6.0 + rnd(i, 0) * 88.0;
        let y = 6.0 + rnd(i, 1) * 70.0;
        let s = 0.5 + 0.5 * (TAU * (l * (1 + i % 2) as f32 + rnd(i, 2))).sin();
        let size = 2.0 + 5.0 * s * (0.6 + 0.4 * rnd(i, 3));
        let a = 0.4 + 0.6 * s;
        p.seg(x - size, y, x + size, y, 1.6, 0xFFD84A, a);
        p.seg(x, y - size, x, y + size, 1.6, 0xFFD84A, a);
        p.dot(x, y, size * 0.3, 0xFFFFFF, s);
    }
}
