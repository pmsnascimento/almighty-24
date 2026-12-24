//! Bird sounds made by a small synthesizer, so no sound files are needed. Same recipe as the
//! Android app. Every seed gives a different sound. Mono, 16 bit, `RATE` samples per second.
use crate::engine::rng::Rng;
use std::f64::consts::PI;

pub const RATE: usize = 22050;

/// The kinds of sound: bird sounds, plus two prop sounds (a cracking shell and rustling paper).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind { Piu, Tweet, Trill, Happy, Win, Soft, Peep, Whistle, Call, Warble, Cheer, Pet, Crack, Rustle }

/// Converting a kind to a number and back.
impl Kind {
    /// The kind with this index (the browser page passes kinds around as numbers).
    pub fn from_index(i: i64) -> Option<Kind> {
        [Kind::Piu, Kind::Tweet, Kind::Trill, Kind::Happy, Kind::Win, Kind::Soft, Kind::Peep, Kind::Whistle, Kind::Call, Kind::Warble, Kind::Cheer, Kind::Pet, Kind::Crack, Kind::Rustle].into_iter().find(|k| k.index() == i)
    }

    /// The number of the kind (the opposite of `from_index`).
    pub fn index(self) -> i64 { match self { Kind::Piu => 0, Kind::Tweet => 1, Kind::Trill => 2, Kind::Happy => 3, Kind::Win => 4, Kind::Soft => 5, Kind::Peep => 6, Kind::Whistle => 7, Kind::Call => 8, Kind::Warble => 9, Kind::Cheer => 10, Kind::Pet => 11, Kind::Crack => 12, Kind::Rustle => 13 } }
    pub const ALL: [Kind; 14] = [Kind::Piu, Kind::Tweet, Kind::Trill, Kind::Happy, Kind::Win, Kind::Soft, Kind::Peep, Kind::Whistle, Kind::Call, Kind::Warble, Kind::Cheer, Kind::Pet, Kind::Crack, Kind::Rustle];
}

/// One syllable of a bird song: when it starts, how long it is, how its pitch moves and how it sounds.
#[derive(Clone)]
struct Syl { gap: f64, dur: f64, f0: f64, f1: f64, arch: f64, vib_rate: f64, vib_depth: f64, trem_rate: f64, trem_depth: f64, h2: f64, h3: f64, gain: f64 }

/// Random numbers in useful forms: decimals in a range and whole numbers in a range.
struct Dice(Rng);
/// Helper methods for picking random values.
impl Dice {
    /// A random decimal number from `a` up to `b`.
    fn d(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * ((self.0.next_u64() >> 11) as f64 / (1u64 << 53) as f64) }
    /// A random whole number from `a` to `b`, both included.
    fn i(&mut self, a: i64, b: i64) -> i64 { self.0.range(a, b + 1) }
}

/// The pitch ratio for `n` semitones (12 semitones are one octave, a ratio of 2).
fn semi(n: f64) -> f64 { 2f64.powf(n / 12.0) }

/// One note. `slow` gives a pure whistle with a slow vibrato, otherwise a quick flutter with more overtones.
#[allow(clippy::too_many_arguments)]
fn note(d: &mut Dice, gap: f64, dur: f64, f0: f64, ratio: f64, gain: f64, vib: f64, arch: f64, trem: f64, slow: bool) -> Syl {
    let vr = if slow { d.d(4.5, 7.5) } else { d.d(18.0, 55.0) };
    let h2 = d.d(0.1, 0.45) * if slow { 0.35 } else { 1.0 };
    let h3 = d.d(0.0, 0.2) * if slow { 0.3 } else { 1.0 };
    let tr = d.d(14.0, 30.0);
    Syl { gap, dur, f0, f1: f0 * ratio, arch, vib_rate: vr, vib_depth: vib, trem_rate: tr, trem_depth: trem, h2, h3, gain }
}

/// Copy of a motif, moved by `st` half steps and played `tempo` times as long, starting after `gap` seconds.
fn again(m: &[Syl], st: f64, tempo: f64, gap: f64) -> Vec<Syl> {
    let k = semi(st);
    m.iter().enumerate().map(|(i, s)| { let mut c = s.clone(); c.gap = if i == 0 { gap } else { s.gap * tempo }; c.dur = s.dur * tempo; c.f0 = s.f0 * k; c.f1 = s.f1 * k; c }).collect()
}

/// A short run of notes that walks up and down by half steps.
#[allow(clippy::too_many_arguments)]
fn phrase(d: &mut Dice, fc: f64, n: i64, slow: bool, dur_min: f64, dur_max: f64, st_min: i64, st_max: i64, climb: bool) -> Vec<Syl> {
    let mut out = Vec::new();
    let mut f = fc * d.d(0.7, 0.95);
    for k in 0..n {
        let gap = if k == 0 { 0.0 } else { d.d(0.012, 0.05) };
        let dur = d.d(dur_min, dur_max);
        let r = d.d(0.9, 1.25);
        let g = d.d(0.6, 0.9);
        let v = if slow { d.d(0.012, 0.035) } else { d.d(0.0, 0.02) };
        let trem = if slow { d.d(0.0, 0.08) } else { 0.0 };
        out.push(note(d, gap, dur, f, r, g, v, 0.0, trem, slow));
        let step = d.i(st_min, st_max);
        let up = climb || d.i(0, 2) > 0;
        f *= semi(if up { step } else { -step } as f64);
        if f > 4600.0 { f *= 0.5; }
        if f < 1500.0 { f *= 2.0; }
    }
    out
}

/// Makes a closing syllable that continues from the last one, a little higher and softer.
fn tail(m: &[Syl], d: &mut Dice, slow: bool) -> Syl {
    let dur = d.d(0.16, 0.34);
    let f = m[m.len() - 1].f1 * d.d(1.0, 1.3);
    let r = d.d(0.8, 1.2);
    let v = d.d(0.02, 0.05);
    let a = d.d(0.0, 0.15);
    let gap = d.d(0.02, 0.06);
    note(d, gap, dur, f.min(4800.0), r, 0.85, v, a, 0.0, slow)
}

/// Chooses the syllables of a bird sound. Each kind has its own recipe, with random values for variety.
fn plan(kind: Kind, d: &mut Dice) -> Vec<Syl> {
    let fc = d.d(2300.0, 3700.0);
    let mut out: Vec<Syl> = Vec::new();
    match kind {
        Kind::Piu => {
            let (dur, f, r, g, v) = (d.d(0.07, 0.11), fc * d.d(0.8, 0.95), d.d(1.25, 1.65), d.d(0.7, 0.9), d.d(0.0, 0.02));
            out.push(note(d, 0.0, dur, f, r, g, v, 0.0, 0.0, false));
            let (gap, dur2, f2, r2, g2, v2) = (d.d(0.0, 0.02), d.d(0.09, 0.16), fc * d.d(1.1, 1.3), d.d(0.55, 0.85), d.d(0.55, 0.8), d.d(0.0, 0.03));
            out.push(note(d, gap, dur2, f2, r2, g2, v2, 0.0, 0.0, false));
            if d.i(0, 3) == 0 {
                let (gap3, dur3, f3, r3) = (d.d(0.04, 0.09), d.d(0.06, 0.1), fc * d.d(0.9, 1.1), d.d(0.6, 0.9));
                out.push(note(d, gap3, dur3, f3, r3, 0.5, 0.0, 0.0, 0.0, false));
            }
        }
        Kind::Peep => {
            let (dur, f, r, v) = (d.d(0.045, 0.09), fc * d.d(0.9, 1.25), d.d(0.7, 1.5), d.d(0.0, 0.03));
            out.push(note(d, 0.0, dur, f, r, 0.8, v, 0.0, 0.0, false));
        }
        Kind::Tweet => {
            let n = d.i(3, 6);
            for k in 0..n {
                let gap = if k == 0 { 0.0 } else { d.d(0.03, 0.09) };
                let dur = d.d(0.045, 0.095);
                let f = fc * d.d(0.85, 1.2);
                let shape = d.i(0, 2);
                let r = match shape { 0 => d.d(1.2, 1.5), 1 => d.d(0.65, 0.85), _ => d.d(0.95, 1.1) };
                let g = d.d(0.6, 0.9);
                let v = d.d(0.0, 0.03);
                let a = if shape == 2 { d.d(0.1, 0.3) } else { 0.0 };
                out.push(note(d, gap, dur, f, r, g, v, a, 0.0, false));
            }
        }
        Kind::Trill => {
            let n = d.i(8, 16);
            for k in 0..n {
                let gap = if k == 0 { 0.0 } else { d.d(0.008, 0.02) };
                let dur = d.d(0.022, 0.04);
                let f = fc * if k % 2 == 0 { d.d(1.0, 1.1) } else { d.d(0.82, 0.92) };
                let r = if k % 2 == 0 { d.d(0.8, 0.95) } else { d.d(1.1, 1.3) };
                let (g, v) = (d.d(0.55, 0.8), d.d(0.02, 0.06));
                out.push(note(d, gap, dur, f, r, g, v, 0.0, 0.0, false));
            }
        }
        Kind::Happy => {
            let mut f = fc * 0.75;
            let n = d.i(4, 7);
            for k in 0..n {
                let last = k == n - 1;
                let gap = if k == 0 { 0.0 } else { d.d(0.02, 0.05) };
                let dur = if last { d.d(0.14, 0.24) } else { d.d(0.07, 0.11) };
                let (r, g) = (d.d(1.04, 1.16), d.d(0.6, 0.85));
                let v = if last { d.d(0.02, 0.05) } else { 0.0 };
                let a = if last { d.d(0.05, 0.2) } else { 0.0 };
                out.push(note(d, gap, dur, f, r, g, v, a, 0.0, false));
                f *= semi(d.i(2, 4) as f64);
                if f > 4700.0 { f *= 0.5; }
            }
        }
        Kind::Soft => {
            let (dur, f, r, g, a) = (d.d(0.12, 0.2), fc * d.d(0.7, 0.9), d.d(0.5, 0.8), d.d(0.3, 0.45), d.d(0.0, 0.05));
            let tr = d.d(0.0, 0.1);
            out.push(note(d, 0.0, dur, f, r, g, 0.0, a, tr, false));
        }
        Kind::Pet => {
            let n = d.i(2, 3);
            let mut f = fc * d.d(0.7, 0.85);
            for k in 0..n {
                let gap = if k == 0 { 0.0 } else { d.d(0.03, 0.07) };
                let (dur, r, g, v) = (d.d(0.09, 0.17), d.d(1.05, 1.3), d.d(0.35, 0.5), d.d(0.005, 0.02));
                let (a, tr) = (d.d(0.0, 0.08), d.d(0.05, 0.2));
                out.push(note(d, gap, dur, f, r, g, v, a, tr, true));
                f *= semi(d.i(1, 4) as f64);
            }
        }
        Kind::Whistle => {
            let n = d.i(3, 4);
            let m = phrase(d, fc, n, true, 0.1, 0.2, 1, 4, false);
            out.extend(m.iter().cloned());
            let times = d.i(1, 2);
            let mut base = m;
            for _ in 0..times {
                let (st, tempo, gap) = (d.i(-3, 3) as f64, d.d(0.9, 1.15), d.d(0.06, 0.14));
                base = again(&base, st, tempo, gap);
                out.extend(base.iter().cloned());
            }
            let t = tail(&out, d, true);
            out.push(t);
        }
        Kind::Call => {
            let n = d.i(2, 4);
            let (dur, f, up, dn, v) = (d.d(0.1, 0.17), fc * d.d(0.7, 0.85), d.d(1.35, 1.9), d.d(0.5, 0.7), d.d(0.02, 0.05));
            let first = note(d, 0.0, dur, f, up, 0.85, v, 0.0, 0.0, true);
            let (gap2, mul) = (d.d(0.0, 0.02), d.d(0.9, 1.4));
            let second = note(d, gap2, dur * mul, f * up, dn, 0.75, v, 0.0, 0.0, true);
            let el = vec![first, second];
            out.extend(el.iter().cloned());
            for _ in 1..n {
                let (st, gap) = (d.i(-2, 3) as f64, d.d(0.07, 0.16));
                let tempo = d.d(0.9, 1.15);
                out.extend(again(&el, st, tempo, gap));
            }
        }
        Kind::Warble => {
            let na = d.i(2, 3);
            let a = phrase(d, fc, na, false, 0.05, 0.1, 1, 5, false);
            out.extend(a.iter().cloned());
            let ta = d.i(1, 3);
            for _ in 0..ta {
                let (st, tempo, gap) = (d.i(-3, 3) as f64, d.d(0.9, 1.2), d.d(0.04, 0.1));
                out.extend(again(&a, st, tempo, gap));
            }
            let shift = d.d(0.95, 1.2);
            let nb = d.i(3, 4);
            let b = phrase(d, fc * shift, nb, false, 0.04, 0.09, 1, 4, true);
            let gap = d.d(0.08, 0.16);
            out.extend(again(&b, 0.0, 1.0, gap));
            let (st, tempo, gap2) = (d.i(-2, 2) as f64, d.d(0.9, 1.1), d.d(0.04, 0.1));
            out.extend(again(&b, st, tempo, gap2));
        }
        Kind::Cheer => {
            let n = d.i(3, 4);
            let m = phrase(d, fc, n, false, 0.06, 0.1, 2, 5, true);
            out.extend(m.iter().cloned());
            let t = tail(&m, d, false);
            out.push(t);
        }
        Kind::Win => {
            let n = d.i(3, 4);
            let m = phrase(d, fc, n, false, 0.06, 0.1, 2, 4, true);
            out.extend(m.iter().cloned());
            let nw = d.i(3, 4);
            let w = phrase(d, fc, nw, true, 0.1, 0.2, 1, 4, false);
            let g1 = d.d(0.1, 0.2);
            out.extend(again(&w, 0.0, 1.0, g1));
            let (st, tempo, g2) = (d.i(2, 5) as f64, d.d(0.85, 1.05), d.d(0.06, 0.12));
            out.extend(again(&w, st, tempo, g2));
            let trill_n = d.i(8, 12);
            for k in 0..trill_n {
                let gap = if k == 0 { d.d(0.1, 0.18) } else { d.d(0.008, 0.02) };
                let dur = d.d(0.022, 0.04);
                let f = fc * if k % 2 == 0 { d.d(1.0, 1.1) } else { d.d(0.82, 0.92) };
                let r = if k % 2 == 0 { d.d(0.8, 0.95) } else { d.d(1.1, 1.3) };
                let (g, v) = (d.d(0.55, 0.8), d.d(0.02, 0.06));
                out.push(note(d, gap, dur, f, r, g, v, 0.0, 0.0, false));
            }
            let (dur, f, v) = (d.d(0.3, 0.5), fc * d.d(1.2, 1.4), d.d(0.02, 0.04));
            let (gap, r, a) = (d.d(0.05, 0.12), d.d(0.95, 1.1), d.d(0.0, 0.1));
            out.push(note(d, gap, dur, f.min(4600.0), r, 0.9, v, a, 0.0, true));
        }
        // These two are no bird sounds: they are made by `foley`.
        Kind::Crack | Kind::Rustle => {}
    }
    out
}

/// One small noise hit of a prop: a shell that cracks or paper that rustles.
struct Hit { gap: f64, dur: f64, body: f64, gain: f64, bright: f64 }

/// Chooses the small noise hits of a prop sound: two or three for a crack, five to nine for a rustle.
fn foley_plan(kind: Kind, d: &mut Dice) -> Vec<Hit> {
    let mut out = Vec::new();
    if kind == Kind::Crack {
        let n = d.i(2, 3);
        for k in 0..n {
            let first = k == 0;
            let gap = if first { 0.0 } else { d.d(0.012, 0.045) };
            let dur = if first { d.d(0.05, 0.09) } else { d.d(0.03, 0.07) };
            let body = d.d(140.0, 260.0);
            let gain = if first { d.d(0.7, 1.0) } else { d.d(0.5, 0.8) };
            let bright = d.d(0.55, 0.85);
            out.push(Hit { gap, dur, body, gain, bright });
        }
    } else {
        let n = d.i(5, 9);
        for k in 0..n {
            let gap = if k == 0 { 0.0 } else { d.d(0.006, 0.03) };
            let dur = d.d(0.01, 0.025);
            let gain = d.d(0.3, 0.7);
            let bright = d.d(0.3, 0.6);
            out.push(Hit { gap, dur, body: 0.0, gain, bright });
        }
    }
    out
}

/// Makes the sound samples of a prop sound by filtering noise for each hit.
fn render_foley(kind: Kind, d: &mut Dice) -> Vec<i16> {
    let hits = foley_plan(kind, d);
    let total: f64 = hits.iter().map(|h| h.gap + h.dur).sum::<f64>() + 0.03;
    let mut out = vec![0f32; (total * RATE as f64) as usize + 1];
    let mut pos = 0.0;
    for h in &hits {
        pos += h.gap;
        let start = (pos * RATE as f64) as usize;
        let n = (h.dur * RATE as f64) as usize;
        let mut lp = 0.0f64;
        for k in 0..n {
            let u = k as f64 / n as f64;
            let t = k as f64 / RATE as f64;
            let noise = d.d(-1.0, 1.0);
            lp += 0.3 * (noise - lp);
            let mut v = noise * h.bright + lp * (1.0 - h.bright);
            if h.body > 0.0 { v += 0.6 * (2.0 * PI * h.body * t).sin() * (-u * 9.0).exp(); }
            let attack = (k as f64 / (0.001 * RATE as f64)).min(1.0);
            let env = attack * (-u * 7.0).exp();
            if start + k < out.len() { out[start + k] += (v * env * h.gain) as f32; }
        }
        pos += h.dur;
    }
    let peak = out.iter().fold(0.0001f32, |m, x| m.max(x.abs()));
    let quiet = if kind == Kind::Rustle { 0.45 } else { 0.9 };
    let scale = 0.8 * 32767.0 / peak * quiet;
    out.iter().map(|x| ((x * scale) as i32).clamp(-32767, 32767) as i16).collect()
}

/// The sound for `seed`, as 16 bit samples. About 0.05 to 3.5 seconds.
pub fn render(kind: Kind, seed: i64) -> Vec<i16> { render_voice(kind, seed, false) }

/// The same sound for a boy cockatiel: a little lower.
pub fn render_voice(kind: Kind, seed: i64, male: bool) -> Vec<i16> {
    let pitch = if male { 0.84 } else { 1.0 };
    let mut d = Dice(Rng::new(seed.wrapping_mul(31).wrapping_add(kind.index() + 1)));
    if kind == Kind::Crack || kind == Kind::Rustle { return render_foley(kind, &mut d); }
    let syls = plan(kind, &mut d);
    let total: f64 = syls.iter().map(|s| s.gap + s.dur).sum::<f64>() + 0.03;
    let mut out = vec![0f32; (total * RATE as f64) as usize + 1];
    let mut pos = 0.0;
    for s in &syls {
        pos += s.gap;
        let start = (pos * RATE as f64) as usize;
        let n = (s.dur * RATE as f64) as usize;
        let mut phase = 0.0f64;
        for k in 0..n {
            let u = k as f64 / n as f64;
            let t = k as f64 / RATE as f64;
            let glide = s.f0 + (s.f1 - s.f0) * u + s.arch * s.f0 * (PI * u).sin();
            let f = glide * pitch * (1.0 + s.vib_depth * (2.0 * PI * s.vib_rate * t).sin());
            phase += 2.0 * PI * f / RATE as f64;
            let mut v = phase.sin();
            if f * 2.0 < 10500.0 { v += s.h2 * (2.0 * phase).sin(); }
            if f * 3.0 < 10500.0 { v += s.h3 * (3.0 * phase).sin(); }
            let env = (PI * u).sin().powf(0.55) * (1.0 - 0.35 * u) * (1.0 - s.trem_depth + s.trem_depth * (2.0 * PI * s.trem_rate * t).sin());
            if start + k < out.len() { out[start + k] += (v * env * s.gain) as f32; }
        }
        pos += s.dur;
    }
    let peak = out.iter().fold(0.0001f32, |m, x| m.max(x.abs()));
    let quiet = match kind { Kind::Soft => 0.6, Kind::Pet => 0.55, Kind::Peep => 0.7, _ => 1.0 };
    let scale = 0.8 * 32767.0 / peak * quiet;
    out.iter().map(|x| ((x * scale) as i32).clamp(-32767, 32767) as i16).collect()
}

/// A WAV file in memory.
pub fn wav(samples: &[i16]) -> Vec<u8> {
    let n = samples.len() * 2;
    let mut b = Vec::with_capacity(44 + n);
    b.extend_from_slice(b"RIFF"); b.extend_from_slice(&((36 + n) as u32).to_le_bytes());
    b.extend_from_slice(b"WAVEfmt "); b.extend_from_slice(&16u32.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes()); b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&(RATE as u32).to_le_bytes()); b.extend_from_slice(&(RATE as u32 * 2).to_le_bytes());
    b.extend_from_slice(&2u16.to_le_bytes()); b.extend_from_slice(&16u16.to_le_bytes());
    b.extend_from_slice(b"data"); b.extend_from_slice(&(n as u32).to_le_bytes());
    for s in samples { b.extend_from_slice(&s.to_le_bytes()); }
    b
}

/// How strong the buzz of a sound is, in percent. A small peep gives no buzz at all.
fn buzz_percent(kind: Kind) -> u32 {
    match kind {
        Kind::Win | Kind::Crack => 100,
        Kind::Cheer | Kind::Happy | Kind::Warble | Kind::Whistle | Kind::Trill => 80,
        Kind::Call | Kind::Tweet | Kind::Piu => 65,
        Kind::Pet | Kind::Soft => 45,
        Kind::Rustle => 40,
        Kind::Peep => 0,
    }
}

/// A vibration that follows the loudness of a sound, so touch and sound stay together.
/// The sound is cut in steps of 20 ms; each step gets a strength from 0 to 255 (0 means still).
/// At most 3 seconds. An empty list means no buzz. The Android app does exactly the same.
pub fn haptic(pcm: &[i16], kind: Kind) -> Vec<u8> {
    let pct = buzz_percent(kind);
    if pct == 0 { return Vec::new(); }
    let step = RATE / 50;
    let n = ((pcm.len() + step - 1) / step).min(150);
    let mut rms = vec![0.0f64; n];
    let mut peak = 0.0f64;
    for i in 0..n {
        let part = &pcm[i * step..((i + 1) * step).min(pcm.len())];
        let sum: f64 = part.iter().map(|v| (*v as f64) * (*v as f64)).sum();
        rms[i] = if part.is_empty() { 0.0 } else { (sum / part.len() as f64).sqrt() };
        if rms[i] > peak { peak = rms[i]; }
    }
    if peak < 1.0 { return Vec::new(); }
    rms.iter().map(|r| {
        let a = ((r / peak).sqrt() * 255.0 * pct as f64 / 100.0).round() as i64;
        if a < 35 { 0 } else { a as u8 }
    }).collect()
}

// ---- Vibration patterns for key moments. One value per 20 ms, 0 = still, 255 = strongest. ----
/// A small tap: a correct step in the game.
pub const BUZZ_TICK: [u8; 2] = [230, 230];
/// A little longer: the 24 was reached, or a party starts.
pub const BUZZ_FINISH: [u8; 9] = [255; 9];
/// Three taps: the egg or the present opens and what is inside comes out.
pub const BUZZ_TRIPLE: [u8; 15] = [255, 255, 255, 0, 0, 0, 255, 255, 255, 0, 0, 0, 255, 255, 255];

/// Makes a pattern weaker for the chosen `level` (0 off, 1 low, 2 medium, 3 high). A step that is still felt never goes under 30.
pub fn buzz_scaled(steps: &[u8], level: u8) -> Vec<u8> {
    let k = [0.0f64, 0.45, 0.75, 1.0][level.min(3) as usize];
    if k == 0.0 { return Vec::new(); }
    steps.iter().map(|s| if *s == 0 { 0 } else { ((*s as f64 * k).round() as i64).clamp(30, 255) as u8 }).collect()
}
