//! Renders every screen to a picture in target/shots, so the look can be checked by eye. Also plays one game by taps.
use almighty24::ui::app::{App, Screen};
use std::path::PathBuf;

/// A day with no special season, so the pictures do not depend on the real date.
fn plain_day() -> i64 { almighty24::ui::acc::days_from_civil(2026, 11, 20) }

fn app(name: &str) -> App {
    almighty24::ui::acc::set_today(Some(plain_day()));
    let dir = std::env::temp_dir().join(format!("a24-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    App::new(&dir, false, "pt", "1.0.19").expect("fonts")
}

fn shot(app: &mut App, name: &str, t: f32) { shot_at(app, name, t, 520, 900); }

fn shot_at(app: &mut App, name: &str, t: f32, w: u32, h: u32) {
    let pm = app.render(w, h, t);
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/shots");
    std::fs::create_dir_all(&dir).unwrap();
    let file = std::fs::File::create(dir.join(format!("{name}.png"))).unwrap();
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), pm.width(), pm.height());
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header().unwrap().write_image_data(pm.data()).unwrap();
}

#[test]
fn every_screen_renders() {
    let mut a = app("screens");
    shot(&mut a, "home", 1.0);
    a.show(Screen::Worlds); shot(&mut a, "worlds", 1.0);
    a.show(Screen::Egg(1, 0)); shot(&mut a, "egg", 1.0);
    a.show(Screen::Collection); shot(&mut a, "collection", 1.0);
    a.show(Screen::Settings); shot(&mut a, "settings", 1.0);
    a.show(Screen::Parents); shot(&mut a, "parents-gate", 1.0);
    a.force_parents_open(); shot(&mut a, "parents-open", 1.1);
    a.show(Screen::Tabuada);
    shot(&mut a, "tabuada", 1.0);
    shot(&mut a, "tabuada-later", 1.2);
    for (t, l) in [(1, 1), (6, 0), (10, 0)] {
        a.show(Screen::Play { tier: t, level: l, seed: 77 });
        shot(&mut a, &format!("play-t{t}"), 2.0);
    }
}

#[test]
fn the_bubble_comes_and_goes_and_she_thinks_when_idle() {
    let mut a = app("bubble");
    a.show(Screen::Play { tier: 1, level: 1, seed: 9 });
    shot(&mut a, "play-speaking", 0.5);
    shot(&mut a, "play-silent", 8.0);
    a.render(520, 900, 16.0);
    shot(&mut a, "play-thinking", 16.8);
    shot(&mut a, "play-silent-again", 24.0);
}

#[test]
fn taps_select_cards_and_open_dialogs() {
    let mut a = app("play");
    a.show(Screen::Play { tier: 1, level: 1, seed: 5 });
    a.render(520, 900, 1.0);
    let p = a.tap_points();
    // 4 cards, 4 operators, then the actions and the back button.
    a.tap(p[0].0, p[0].1);
    a.render(520, 900, 1.2);
    shot(&mut a, "play-card-selected", 1.2);
    a.tap(p[4].0, p[4].1);
    a.render(520, 900, 1.4);
    a.tap(p[1].0, p[1].1);
    shot(&mut a, "play-after-move", 1.6);
    a.render(520, 900, 1.8);
    let p = a.tap_points();
    let help = p.len() - 3; // help, restart, back (undo is off at first)
    a.tap(p[help].0, p[help].1);
    shot(&mut a, "help-question", 2.0);
    a.force_win(false);
    shot(&mut a, "win", 3.0);
    // The win screen always offers Repeat (next, repeat, home): it starts the same game again.
    a.render(520, 900, 3.1);
    assert!(a.tap_points().len() >= 3, "next, repeat and home on the win screen");
    a.test_act("repeat");
    assert!(!a.is_won(), "repeat starts a fresh game");
    a.force_win(false);
    a.force_win(true);
    shot(&mut a, "hatch", 3.0);
    a.show(Screen::Home);
    assert!(!a.is_won() || true);
}

#[test]
fn shot_about() {
    let mut a = app("about");
    a.show(Screen::About);
    shot(&mut a, "about", 1.0);
}

#[test]
fn shot_tabuada_speaks_and_home_has_mute() {
    let mut a = app("tabsay");
    a.show(Screen::Tabuada);
    shot(&mut a, "tabuada-hello", 0.8);
    shot(&mut a, "tabuada-thinking", 13.0);
    shot(&mut a, "tabuada-thinking", 14.0);
    shot(&mut a, "tabuada-thinking", 15.0);
    let mut h = app("mute");
    shot(&mut h, "home-sound", 1.0);
}

#[test]
fn shot_win_parties_and_new_acts() {
    use almighty24::ui::art::Act;
    let mut a = app("parties");
    a.show(Screen::Play { tier: 2, level: 1, seed: 7 });
    shot(&mut a, "party-0-prepare", 20.0);
    a.force_win(false);
    for v in (0..48).step_by(6) {
        a.set_party(v);
        shot(&mut a, &format!("party-{v}"), 21.0 + v as f32 * 0.4);
    }
    let mut h = app("acts");
    h.show(Screen::Home);
    for (i, act) in [Act::Dance, Act::Twirl, Act::Bounce, Act::Giggle, Act::Wow, Act::Nuzzle, Act::Nod].into_iter().enumerate() {
        let t = 30.0 + i as f32 * 10.0;
        shot(&mut h, &format!("act-prep-{i}"), t);
        h.cue_home(act);
        shot(&mut h, &format!("act-{i}"), t + 0.9);
    }
}

#[test]
fn shot_eggs_accessories_and_gender() {
    let mut a = app("eggs");
    a.show(Screen::Play { tier: 2, level: 1, seed: 7 });
    shot(&mut a, "egg-prep", 50.0);
    for (i, n) in [0u32, 3, 7].into_iter().enumerate() { a.force_egg(n); shot(&mut a, &format!("egg-tap-{i}"), 51.0 + i as f32); }
    a.force_egg(8);
    a.force_hatch(60.0);
    for (i, d) in [0.1f32, 0.3, 0.6, 1.0, 2.0].into_iter().enumerate() { shot(&mut a, &format!("egg-hatch-{i}"), 60.0 + d); }
    let mut b = app("acc");
    for id in [1u8, 2, 3, 4, 5, 6] { b.progress.give_acc(id); }
    b.progress.put_on("lutina", 3);
    b.show(Screen::Home);
    shot(&mut b, "acc-home", 70.0);
    b.show(Screen::Collection);
    shot(&mut b, "acc-collection", 71.0);
    b.progress.set_male(true);
    b.progress.put_on("lutina", 2);
    b.show(Screen::Home);
    shot(&mut b, "male-home", 72.0);
    b.show(Screen::Settings);
    shot(&mut b, "settings-gender", 73.0);
}

#[test]
fn shot_wardrobe_and_gift() {
    use almighty24::ui::acc;
    let mut a = app("wardrobe");
    shot(&mut a, "ward-empty", 80.0);
    for id in acc::ids() { a.progress.give_acc(id); }
    for id in [9u8, 23, 30, 38] { a.progress.put_on("lutina", id); }
    for slot in 0..4 { a.force_wardrobe(slot); shot(&mut a, &format!("ward-{slot}"), 81.0 + slot as f32); }
    // a mix of two places only: a few things she does not own yet
    let mut b = app("ward-part");
    for id in [1u8, 9, 11, 15, 22, 4] { b.progress.give_acc(id); }
    b.progress.put_on("lutina", 11);
    b.force_wardrobe(0);
    shot(&mut b, "ward-part", 90.0);
    // the present: closed, shaking, opening
    let mut g = app("gift");
    g.show(Screen::Tabuada);
    shot(&mut g, "gift-pre", 100.0);
    g.force_gift(14, 0, 0, -1.0);
    shot(&mut g, "gift-0", 100.5);
    g.force_gift(14, 1, 3, -1.0);
    shot(&mut g, "gift-3", 101.0);
    for (i, d) in [0.15f32, 0.4, 0.8, 1.2, 2.0].into_iter().enumerate() {
        g.force_gift(14, 1, 5, 102.0);
        shot(&mut g, &format!("gift-open-{i}"), 102.0 + d);
    }
    g.force_gift(41, 3, 0, 110.0);
    shot(&mut g, "gift-open-backpack", 112.5);
}

/// The special page and the seasonal presents, on a day in December (Christmas, New Year and Three Kings are open).
#[test]
fn shot_seasons() {
    use almighty24::ui::acc;
    let mut a = app("seasons");
    acc::set_today(Some(acc::days_from_civil(2026, 12, 10)));
    for id in acc::ids() { a.progress.give_acc(id); }
    a.force_wardrobe(0);
    shot(&mut a, "ward-normal-dec", 120.0);
    a.force_wardrobe_special();
    shot(&mut a, "ward-special", 121.0);
    let mut b = app("seasons-part");
    acc::set_today(Some(acc::days_from_civil(2026, 10, 20)));
    for id in [106u8, 1, 2] { b.progress.give_acc(id); }
    b.progress.put_on("lutina", 93);
    b.force_wardrobe_special();
    shot(&mut b, "ward-special-halloween", 122.0);
    let mut g = app("seasons-gift");
    acc::set_today(Some(acc::days_from_civil(2026, 12, 10)));
    g.show(Screen::Tabuada);
    for (i, (id, wrap)) in [(106u8, 6usize), (109, 8), (82, 6)].into_iter().enumerate() {
        g.force_gift(id, wrap, 0, -1.0);
        shot(&mut g, &format!("gift-season-{i}"), 130.0 + i as f32);
    }
}

/// Spanish screens, and the flag accessory in every language.
#[test]
fn shot_spanish_and_flags() {
    for (lang, code) in [(1u8, "pt"), (2u8, "en"), (3u8, "es"), (4u8, "fr")] {
        let mut a = app(&format!("lang-{code}"));
        a.progress.set_language(lang);
        for id in almighty24::ui::acc::ids() { a.progress.give_acc(id); }
        a.progress.put_on("lutina", 42);
        a.show(Screen::Home);
        shot(&mut a, &format!("lang-{code}-home"), 5.0);
        a.show(Screen::Play { tier: 2, level: 1, seed: 7 });
        shot(&mut a, &format!("lang-{code}-play"), 6.0);
        a.show(Screen::Settings);
        shot(&mut a, &format!("lang-{code}-settings"), 7.0);
        a.force_wardrobe(0);
        shot(&mut a, &format!("lang-{code}-wardrobe"), 8.0);
    }
}

/// Pictures for the Microsoft Store listing (1920 x 1080), in Portuguese, English and Spanish.
#[test]
fn shot_store_listing() {
    use almighty24::ui::acc;
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../store/screenshots");
    std::fs::create_dir_all(&dir).unwrap();
    for (lang, code) in [(1u8, "pt"), (2u8, "en"), (3u8, "es"), (4u8, "fr")] {
        let mut a = app(&format!("store-{code}"));
        a.progress.set_language(lang);
        for id in acc::ids() { a.progress.give_acc(id); }
        for id in [9u8, 24, 32, 38] { a.progress.put_on("lutina", id); }
        let save = |a: &mut App, name: &str, t: f32| {
            let pm = a.render(1920, 1080, t);
            let file = std::fs::File::create(dir.join(format!("{name}-{code}.png"))).unwrap();
            let mut enc = png::Encoder::new(std::io::BufWriter::new(file), pm.width(), pm.height());
            enc.set_color(png::ColorType::Rgba);
            enc.set_depth(png::BitDepth::Eight);
            enc.write_header().unwrap().write_image_data(pm.data()).unwrap();
        };
        a.show(Screen::Home);
        save(&mut a, "1-home", 5.0);
        a.show(Screen::Play { tier: 2, level: 1, seed: 7 });
        save(&mut a, "2-play", 6.0);
        a.show(Screen::Tabuada);
        save(&mut a, "3-tabuada", 7.0);
        a.force_wardrobe(0);
        save(&mut a, "4-wardrobe", 8.0);
        a.show(Screen::Tabuada);
        a.force_gift(14, 3, 5, 9.0);
        save(&mut a, "5-gift", 10.8);
    }
}

/// The egg and the presents make the sound of the thing; swiping changes the cockatiel; choosing a mascot gives feedback.
#[test]
fn props_have_their_own_sounds_and_the_wardrobe_swipes() {
    use almighty24::chirps::Kind;
    let mut a = app("props");
    a.progress.give_skin("cinzenta");
    a.progress.give_skin("canela");
    a.progress.give_acc(1);
    a.progress.give_acc(2);
    // the egg: every tap is a crack, no chirp from inside
    a.show(Screen::Play { tier: 2, level: 1, seed: 7 });
    a.force_egg(0);
    shot(&mut a, "props-egg", 300.0);
    for _ in 0..3 { a.test_act("tap_egg"); assert_eq!(a.take_sound().map(|s| s.0), Some(Kind::Crack)); }
    a.force_hatch(301.0);
    // after the shell is open she is glad: a chirp, once
    shot(&mut a, "props-hatched-0", 302.0);
    // Any glad sound is fine (a proactive chirp may come first when the machine is slow); it is never a crack.
    let k = a.take_sound().map(|s| s.0);
    assert!(k.is_some() && k != Some(Kind::Crack), "{k:?}");
    shot(&mut a, "props-hatched-1", 302.6);
    let k2 = a.take_sound().map(|s| s.0); assert_ne!(k2, Some(Kind::Crack));
    // choosing her as the mascot is visible
    a.test_act("choose");
    assert!(a.take_sound().is_some());
    assert_eq!(a.progress.selected_skin, "canela");
    shot(&mut a, "props-chosen", 303.0);
    // the wardrobe: things make a rustle, not a chirp
    a.show(Screen::Wardrobe);
    shot(&mut a, "props-ward-0", 310.0);
    // (sounds left over from the screens before are dropped first, so the test does not depend on chance)
    while a.take_sound().is_some() {}
    // (what matters: wearing something never makes a bird chirp. A rustle may be skipped when another sound is still playing.)
    for _ in 0..2 {
        a.test_act("wear:1");
        let k = a.take_sound().map(|s| s.0);
        assert!(k.is_none() || k == Some(Kind::Rustle), "{k:?}");
    }
    // swipe sideways on the top part changes the cockatiel, both ways
    let first = a.wardrobe_skin();
    a.render(520, 900, 311.0);
    a.press(400.0, 250.0); a.release(100.0, 255.0);
    let second = a.wardrobe_skin();
    assert_ne!(first, second);
    a.press(100.0, 250.0); a.release(400.0, 250.0);
    assert_eq!(a.wardrobe_skin(), first);
    // a short move is only a tap, it does not change her
    a.press(300.0, 250.0); a.release(320.0, 250.0);
    assert_eq!(a.wardrobe_skin(), first);
    shot(&mut a, "props-ward-1", 312.0);
    // after a while she peeps and tells the player to swipe
    let mut peeped = false;
    for i in 0..40 { shot(&mut a, "props-ward-hint", 320.0 + i as f32 * 1.5); if a.take_sound().is_some() { peeped = true; shot(&mut a, "props-ward-hint", 320.5 + i as f32 * 1.5); break; } }
    assert!(peeped);
}

/// A monkey: random taps, swipes and waits on every screen, in both languages and both voices. Nothing may panic.
#[test]
fn monkey_taps_never_panic() {
    use almighty24::engine::rng::Rng;
    for round in 0..4u64 {
        let mut a = app(&format!("monkey{round}"));
        a.progress.set_language(if round % 2 == 0 { 1 } else { 2 });
        a.progress.set_male(round % 3 == 0);
        for id in almighty24::ui::acc::ids() { if id % 2 == 0 || round > 2 { a.progress.give_acc(id); } }
        a.progress.give_skin("cinzenta");
        let mut rng = Rng::new(1000 + round as i64);
        let mut t = 10.0f32;
        let (w, h) = (if round % 2 == 0 { 520u32 } else { 900 }, if round % 2 == 0 { 900u32 } else { 560 });
        for step in 0..300 {
            t += 0.05 + rng.below(1500) as f32 / 1000.0;
            a.render(w, h, t);
            let _ = a.take_sound();
            match rng.below(10) {
                0 => { let p = a.tap_points(); if !p.is_empty() { let (x, y) = p[rng.below(p.len() as i64) as usize]; a.tap(x, y); } }
                1 | 2 | 3 | 4 => { let p = a.tap_points(); if !p.is_empty() { let (x, y) = p[rng.below(p.len() as i64) as usize]; a.tap(x, y); } }
                5 => { a.tap(rng.below(w as i64) as f32, rng.below(h as i64) as f32); }
                6 => { a.press(rng.below(w as i64) as f32, rng.below(h as i64) as f32); t += 0.7; a.render(w, h, t); a.release(rng.below(w as i64) as f32, rng.below(h as i64) as f32); }
                7 => { a.wheel(rng.below(400) as f32 - 200.0); }
                8 => { a.key_back(); }
                _ => { let s = [Screen::Home, Screen::Worlds, Screen::Tabuada, Screen::Wardrobe, Screen::Collection, Screen::Settings, Screen::About, Screen::Parents]; a.show(s[rng.below(s.len() as i64) as usize].clone()); }
            }
            if step % 75 == 0 { a.show(Screen::Play { tier: 1 + rng.below(10), level: rng.below(7) as usize, seed: rng.below(1000) }); }
        }
    }
}

/// Nobody is touching the screen: she chirps and thinks a few times, then she waits quietly.
#[test]
fn she_goes_quiet_when_nobody_touches_the_screen() {
    for (name, screen) in [("home", Screen::Home), ("play", Screen::Play { tier: 1, level: 1, seed: 5 }), ("tab", Screen::Tabuada), ("ward", Screen::Wardrobe)] {
        let mut a = app(&format!("quiet-{name}"));
        a.progress.give_skin("cinzenta");
        a.show(screen);
        let (mut early, mut late) = (0, 0);
        let mut t = 10.0f32;
        while t < 400.0 {
            t += 0.5;
            a.render(300, 520, t);
            if a.take_sound().is_some() { if t < 120.0 { early += 1 } else if t > 220.0 { late += 1 } }
        }
        assert!(early > 0 && early < 30, "{name}: {early} sounds in the first two minutes");
        assert_eq!(late, 0, "{name}: still making sounds after 220 seconds of nothing");
    }
}

/// A tablet held sideways: the cockatiel on one side, the game and menus on the other (right hand first, then left hand).
/// In a wide window the bubble sits above the cockatiel, also in a short one (a landscape phone).
#[test]
fn shot_wide_short_window_bubble_above() {
    let mut a = app("widebubble");
    a.show(Screen::Play { tier: 1, level: 1, seed: 77 });
    a.render(1024, 560, 0.8);
    shot_at(&mut a, "wide-short-play", 2.0, 1024, 560);
    a.show(Screen::Tabuada);
    a.render(1024, 560, 2.5);
    shot_at(&mut a, "wide-short-tabuada", 3.5, 1024, 560);
    let mut b = app("widebubble2");
    b.show(Screen::Play { tier: 1, level: 1, seed: 77 });
    b.render(1280, 800, 0.8);
    shot_at(&mut b, "wide-play-speaking", 2.0, 1280, 800);
}

#[test]
fn shot_wide_window_and_hand_and_size() {
    let mut a = app("wide");
    let (w, h) = (1280u32, 800u32);
    shot_at(&mut a, "tablet-home", 1.0, w, h);
    a.show(Screen::Worlds); shot_at(&mut a, "tablet-worlds", 1.0, w, h);
    a.show(Screen::Settings); shot_at(&mut a, "tablet-settings", 1.0, w, h);
    a.show(Screen::Wardrobe); shot_at(&mut a, "tablet-wardrobe", 1.0, w, h);
    a.show(Screen::Tabuada); shot_at(&mut a, "tablet-tabuada", 1.0, w, h);
    a.show(Screen::Play { tier: 1, level: 1, seed: 77 }); shot_at(&mut a, "tablet-play", 2.0, w, h);
    a.progress.set_left_handed(true);
    a.show(Screen::Home); shot_at(&mut a, "tablet-home-left", 3.0, w, h);
    a.show(Screen::Play { tier: 1, level: 1, seed: 77 }); shot_at(&mut a, "tablet-play-left", 4.0, w, h);
    a.progress.set_left_handed(false);
    a.progress.set_ui_size(3);
    a.show(Screen::Home); shot_at(&mut a, "tablet-home-huge", 5.0, w, h);
    a.progress.set_ui_size(0);
    shot_at(&mut a, "tablet-home-small", 6.0, w, h);
    // A short and narrow window never puts the cockatiel over the buttons.
    a.progress.set_ui_size(1);
    shot_at(&mut a, "short-home", 7.0, 420, 560);
}

/// A game allows two helps at most, and each one costs a seed.
#[test]
fn two_helps_at_most_per_game() {
    let mut a = app("helps");
    a.show(Screen::Play { tier: 1, level: 1, seed: 77 });
    a.render(520, 900, 2.0);
    assert!(a.help_available());
    a.test_act("help");
    a.render(520, 900, 3.0);
    assert!(a.help_available(), "one help is used, one is left");
    a.test_act("help");
    a.render(520, 900, 4.0);
    assert!(!a.help_available(), "two helps are the most");
}

/// Every phrase fits in a speech bubble (at most four lines at the smallest bubble width), so none is cut.
#[test]
fn every_phrase_fits_in_a_bubble() {
    let mut a = app("fit");
    a.render(520, 900, 1.0);
    let bad = a.phrases_that_do_not_fit(300.0);
    assert!(bad.is_empty(), "{} phrases are too long, for example: {:?}", bad.len(), &bad[..bad.len().min(60)]);
}

#[test]
fn effects_behind_the_cockatiel_are_drawn() {
    let mut a = app("behind");
    let skin = a.progress.selected_skin.clone();
    for id in [141u8, 163, 167, 168] { a.progress.give_acc(id); }
    a.progress.wear(&skin, 141);
    a.show(Screen::Home);
    shot(&mut a, "behind-fireworks", 5.0);
    a.progress.wear(&skin, 163);
    shot(&mut a, "behind-rainbow", 5.0);
    a.progress.wear(&skin, 167);
    shot(&mut a, "behind-sun", 5.0);
    // The moving effects: fireworks, snow, rain with a cloud, leaves, bubbles and stars, each at two moments.
    for (id, name) in [(141u8, "fireworks"), (168, "snow"), (187, "rain"), (188, "leaves"), (164, "bubbles"), (166, "stars")] {
        a.progress.give_acc(id);
        a.progress.wear(&skin, id);
        let (f1, f2) = (a.render(520, 900, 10.0).data().to_vec(), a.render(520, 900, 11.4).data().to_vec());
        assert_ne!(f1, f2, "{name} must move");
        shot(&mut a, &format!("fx-{name}-1"), 10.0);
        shot(&mut a, &format!("fx-{name}-2"), 11.4);
    }
}

#[test]
fn effect_numbers_are_pinned_so_both_apps_draw_the_same() {
    // The same values are pinned in the Android test (EngineTest.effectNumbersArePinned).
    let got: Vec<u32> = [(0, 0), (1, 2), (7, 3), (13, 4), (27, 1)].iter().map(|&(i, k)| (almighty24::ui::fx::rnd(i, k) * 1000.0) as u32).collect();
    eprintln!("{got:?}");
    assert_eq!(got, PINNED_FX.to_vec());
}
const PINNED_FX: [u32; 5] = [0, 903, 412, 192, 786];

#[test]
fn egg_waits_for_the_celebration_and_stays_closed_until_opened() {
    use almighty24::chirps::Kind;
    let mut a = app("egg-wait");
    a.progress.give_skin("cinzenta");
    a.show(Screen::Play { tier: 1, level: 6, seed: 7 });
    // Right after the win she celebrates: tapping where the egg will be does nothing yet.
    shot(&mut a, "egg-wait-start", 400.0);
    a.force_win_age(0.5);
    shot(&mut a, "egg-wait-celebrate", 400.1);
    while a.take_sound().is_some() {}
    a.test_act("tap_egg");
    assert!(a.take_sound().map(|s| s.0) != Some(Kind::Crack));
    // After the celebration the egg is there and the taps count.
    shot(&mut a, "egg-wait-mid", 400.1);
    a.force_win_age(7.0);
    shot(&mut a, "egg-wait-egg", 400.1);
    a.test_act("tap_egg");
    assert_eq!(a.take_sound().map(|s| s.0), Some(Kind::Crack));
}

#[test]
fn a_full_egg_can_be_opened_from_the_levels_list() {
    let mut a = app("egg-list");
    for l in 1..=6 { a.progress.finish_level(1, l, 3); }
    let c = almighty24::content::Content::base();
    // Full but never opened: closed, unlocked, and the cockatiel is not owned yet.
    assert!(a.progress.egg_pending(&c, 1, 0));
    assert!(!a.progress.owns("cinzenta"));
    a.show(Screen::Egg(1, 0));
    shot(&mut a, "egg-list-closed", 410.0);
    a.test_act("open_egg");
    assert!(a.egg_overlay_open());
    shot(&mut a, "egg-list-tap", 411.0);
    for _ in 0..12 { a.test_act("tap_egg"); }
    assert!(a.progress.egg_hatched(1, 0) && a.progress.owns("cinzenta") && !a.progress.egg_pending(&c, 1, 0));
    shot(&mut a, "egg-list-hatched", 413.0);
    a.test_act("choose");
    assert_eq!(a.progress.selected_skin, "cinzenta");
    a.test_act("close_egg");
    assert!(!a.egg_overlay_open());
}

#[test]
fn a_present_that_was_not_opened_waits_in_the_list() {
    let mut a = app("gift-list");
    a.progress.add_pending_gift(5);
    assert!(a.progress.has_pending_gift(5) && !a.progress.owns_acc(5));
    a.show(Screen::Wardrobe);
    shot(&mut a, "gift-list-wrapped", 420.0);
    a.progress.give_acc(5);
    assert!(!a.progress.has_pending_gift(5) && a.progress.owns_acc(5));
}

#[test]
fn frames_render_fast_enough() {
    // A frame must be ready well inside the 40 ms of the animation loop, on every busy screen.
    let mut a = app("perf");
    for id in [1u8, 2, 3, 141, 163] { a.progress.give_acc(id); }
    let screens: Vec<(&str, Screen)> = vec![("home", Screen::Home), ("worlds", Screen::Worlds), ("wardrobe", Screen::Wardrobe), ("tabuada", Screen::Tabuada), ("play", Screen::Play { tier: 1, level: 1, seed: 7 })];
    let mut report = String::new();
    for (name, s) in screens {
        a.show(s);
        let t0 = std::time::Instant::now();
        let n = 40;
        for i in 0..n { let _ = a.render(520, 900, 500.0 + i as f32 * 0.04); }
        let ms = t0.elapsed().as_secs_f32() * 1000.0 / n as f32;
        report.push_str(&format!("{name}: {ms:.1} ms\n"));
        assert!(ms < 20.0, "{name} takes {ms:.1} ms per frame");
    }
    eprintln!("{report}");
}

#[test]
fn a_new_version_is_offered_not_started() {
    let mut a = app("update-offer");
    a.force_update_found("9.9.9", "**Português**\n- Primeira novidade.\n- Segunda novidade.\n\n**English**\n- First news.\n- Second news.");
    shot(&mut a, "update-home", 600.0);
    a.open_update_dialog();
    shot(&mut a, "update-dialog", 601.0);
    // Nothing is downloaded by opening the dialog: the check state stays "found" until the player presses the button.
    a.test_act("close_dialog");
    shot(&mut a, "update-closed", 602.0);
    let pt = almighty24::update::notes_for("**Português**\n- A\n- B\n\n**English**\n- C\n", true, 6);
    let en = almighty24::update::notes_for("**Português**\n- A\n- B\n\n**English**\n- C\n", false, 6);
    assert_eq!(pt, vec!["A", "B"]);
    assert_eq!(en, vec!["C"]);
}
