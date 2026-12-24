//! Records short clips of the Windows app (egg cracking, chirping, a win, a present) with their sounds, for the docs.
//! Slow, so it only runs on request: `cargo test --release --test videos -- --ignored`.
//! It writes numbered pictures and a WAV file for each clip into target/videos; `tools/make-videos.sh` turns them into GIF and MP4.
use almighty24::chirps::{self, Kind};
use almighty24::ui::app::{App, Screen};
use std::path::PathBuf;

const FPS: usize = 20;

fn app(name: &str) -> App {
    almighty24::ui::acc::set_today(Some(almighty24::ui::acc::days_from_civil(2026, 11, 20)));
    let dir = std::env::temp_dir().join(format!("a24-video-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    App::new(&dir, false, "pt", "1.0.14").expect("fonts")
}

/// Sounds to play: (second, kind, seed).
type Sounds = Vec<(f32, Kind, i64)>;

/// Renders `secs` seconds. `script` runs before every frame with the time in the clip and can add sounds.
fn record(name: &str, a: &mut App, t0: f32, secs: f32, mut script: impl FnMut(&mut App, f32, f32, &mut Sounds)) {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/videos").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let mut sounds: Sounds = Vec::new();
    let n = (secs * FPS as f32) as usize;
    for i in 0..n {
        let local = i as f32 / FPS as f32;
        script(a, t0 + local, local, &mut sounds);
        let pm = a.render(520, 900, t0 + local);
        let file = std::fs::File::create(dir.join(format!("f{i:04}.png"))).unwrap();
        let mut enc = png::Encoder::new(std::io::BufWriter::new(file), pm.width(), pm.height());
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.write_header().unwrap().write_image_data(pm.data()).unwrap();
    }
    let mut track = vec![0i32; (secs * chirps::RATE as f32) as usize + chirps::RATE];
    for (at, kind, seed) in sounds {
        let start = (at * chirps::RATE as f32) as usize;
        for (k, s) in chirps::render(kind, seed).iter().enumerate() { if start + k < track.len() { track[start + k] += *s as i32; } }
    }
    let samples: Vec<i16> = track.iter().map(|v| (*v).clamp(-32767, 32767) as i16).collect();
    std::fs::write(dir.join("audio.wav"), chirps::wav(&samples)).unwrap();
}

#[test]
#[ignore]
fn record_clips() {
    use almighty24::ui::art::Act;
    // 1. An egg that cracks with every tap and hatches.
    let mut a = app("egg");
    a.show(Screen::Play { tier: 2, level: 1, seed: 7 });
    let mut tapped = 0u32;
    record("egg-hatching", &mut a, 50.0, 6.5, |a, t, l, s| {
        if tapped < 8 && l >= 0.5 + tapped as f32 * 0.42 {
            tapped += 1;
            if tapped < 8 { a.force_egg(tapped); s.push((l, Kind::Crack, 10 + tapped as i64)); }
            else { a.force_egg(8); a.force_hatch(t); s.push((l, Kind::Crack, 30)); s.push((l + 0.15, Kind::Cheer, 5)); s.push((l + 1.0, Kind::Tweet, 6)); }
        } else if tapped == 0 { a.force_egg(0); }
    });
    // 2. The cockatiel on the home screen chirps and plays.
    let mut h = app("home");
    h.show(Screen::Home);
    let plan = [(0.4f32, Act::Wink, Kind::Piu), (1.8, Act::Giggle, Kind::Happy), (3.3, Act::Dance, Kind::Warble), (5.2, Act::Wow, Kind::Tweet), (6.6, Act::Nuzzle, Kind::Pet)];
    let mut next = 0;
    record("chirping", &mut h, 30.0, 8.5, |h, _t, l, s| {
        if next < plan.len() && l >= plan[next].0 { h.cue_home(plan[next].1); s.push((l, plan[next].2, 40 + next as i64)); next += 1; }
    });
    // 3. A game of 24 won, with the party.
    let mut w = app("win");
    w.show(Screen::Play { tier: 2, level: 1, seed: 7 });
    let mut won = false;
    record("win-24", &mut w, 20.0, 6.0, |w, _t, l, s| {
        if !won && l >= 0.3 { won = true; w.force_win(false); w.set_party(18); s.push((l, Kind::Win, 3)); s.push((l + 0.7, Kind::Cheer, 4)); s.push((l + 1.8, Kind::Happy, 8)); }
    });
    // 4. A present from the times table: tap, tap, tap, and out comes a new accessory.
    let mut g = app("gift");
    g.show(Screen::Tabuada);
    let wrap = almighty24::ui::art::wrap_code(4242, None);
    let mut taps = 0u32;
    record("gift-opening", &mut g, 40.0, 7.0, |g, t, l, s| {
        if taps < 5 && l >= 0.6 + taps as f32 * 0.5 {
            taps += 1;
            if taps < 5 { g.force_gift(14, wrap, taps, -1.0); s.push((l, Kind::Rustle, 20 + taps as i64)); }
            else { g.force_gift(14, wrap, 5, t); s.push((l, Kind::Win, 9)); s.push((l + 0.5, Kind::Rustle, 33)); }
        } else if taps == 0 { g.force_gift(14, wrap, 0, -1.0); }
    });
}
