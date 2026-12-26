use almighty24::engine::difficulty::rate;
use almighty24::engine::game::Game;
use almighty24::engine::generator::Generator;
use almighty24::engine::hints::{self, Hint};
use almighty24::engine::expr::Op;
use almighty24::engine::solver;
use almighty24::engine::tabuada::Tabuada;
use almighty24::pack;
use serde_json::Value;

fn base() -> Value { pack::parse(pack::BASE_PACK).unwrap() }

#[test]
fn solver_counts_match_the_android_app() {
    let (mut sets, mut solvable, mut frac) = (0, 0, 0);
    for a in 1..=13 { for b in a..=13 { for c in b..=13 { for d in c..=13 {
        sets += 1;
        if let Some(r) = rate(&[a, b, c, d]) {
            solvable += 1;
            if r.easiest.nodes().iter().any(|n| !n.value().is_int()) { frac += 1; }
        }
    }}}}
    assert_eq!((sets, solvable, frac), (1820, 1362, 16));
}

#[test]
fn nine_card_counts() {
    let (mut sets, mut solvable) = (0, 0);
    for a in 1..=9 { for b in a..=9 { for c in b..=9 { for d in c..=9 { sets += 1; if rate(&[a, b, c, d]).is_some() { solvable += 1; } }}}}
    assert_eq!((sets, solvable), (495, 404));
}

#[test]
fn generator_gives_the_same_puzzles_as_the_android_app() {
    let tiers = pack::tiers(&base());
    let vectors: Value = serde_json::from_str(include_str!("../../levels/tests/vectors.json")).unwrap();
    for case in vectors["generator"].as_array().unwrap() {
        let (tier, seed) = (case["tier"].as_i64().unwrap(), case["seed"].as_i64().unwrap());
        let mut g = Generator::new(seed, &tiers);
        for want in case["puzzles"].as_array().unwrap() {
            let p = g.next(tier);
            let cards: Vec<i64> = want["cards"].as_array().unwrap().iter().map(|c| c.as_i64().unwrap()).collect();
            assert_eq!(p.cards.iter().map(|&c| c as i64).collect::<Vec<_>>(), cards, "tier {tier} seed {seed}");
            assert_eq!(p.score as i64, want["score"].as_i64().unwrap(), "tier {tier} seed {seed}");
            assert_eq!(p.solution_count as i64, want["solutions"].as_i64().unwrap());
            assert_eq!(p.easiest.to_string(), want["easiest"].as_str().unwrap());
        }
    }
}

#[test]
fn tabuada_gives_the_same_questions_as_the_android_app() {
    let vectors: Value = serde_json::from_str(include_str!("../../levels/tests/vectors.json")).unwrap();
    for case in vectors["tabuada"].as_array().unwrap() {
        let mut t = Tabuada::new(case["seed"].as_i64().unwrap());
        let qs = case["questions"].as_array().unwrap();
        for (i, want) in qs.iter().enumerate() {
            let q = if i < 3 { t.help_question() } else { t.question(1 + (i as i64 - 3) * 2) };
            assert_eq!(q.text, want["text"].as_str().unwrap());
            assert_eq!(q.answer, want["answer"].as_i64().unwrap());
            let opts: Vec<i64> = want["options"].as_array().unwrap().iter().map(|o| o.as_i64().unwrap()).collect();
            assert_eq!(q.options, opts);
        }
    }
}

#[test]
fn game_moves_undo_and_win() {
    let mut g = Game::new(&[3, 3, 8, 8]);
    assert!(g.apply(0, 1, Op::Mul)); // 9 on slot 1
    assert!(g.can_undo());
    assert!(g.undo());
    let mut g = Game::new(&[1, 1, 1, 24]);
    assert!(g.apply(0, 1, Op::Mul));
    assert!(g.apply(1, 2, Op::Mul));
    assert!(g.apply(2, 3, Op::Mul));
    assert!(g.won());
}

#[test]
fn hints_name_a_real_next_step() {
    let g = Game::new(&[6, 6, 6, 6]);
    match hints::next(&g, 3) {
        Hint::Step(a, b, _) => assert!(a != b && a < 4 && b < 4),
        h => panic!("{h:?}"),
    }
    let mut stuck = Game::new(&[1, 1, 1, 1]);
    assert_eq!(hints::next(&stuck, 3), Hint::Undo);
    stuck.restart();
}

#[test]
fn every_tier_makes_solvable_puzzles_inside_its_band() {
    let tiers = pack::tiers(&base());
    assert_eq!(tiers.len(), 10);
    for t in &tiers {
        let mut g = Generator::new(1000 + t.id, &tiers);
        for _ in 0..40 {
            let p = g.next(t.id);
            assert!(!solver::solutions_of(&p.cards).is_empty());
            assert!(p.score >= t.score_min && p.score <= t.score_max, "tier {} score {}", t.id, p.score);
        }
    }
}

#[test]
fn content_has_the_worlds_eggs_and_texts() {
    let c = almighty24::content::Content::base();
    assert_eq!(c.worlds.len(), 10);
    assert_eq!(c.skins.len(), 23);
    assert_eq!(c.tiers.len(), 10);
    assert!(c.phrase_count("pt") >= 5000 && c.phrase_count("en") >= 5000);
    assert_eq!(c.text("pt", "seeds_fmt", &["7"]), "Sementes: 7");
    assert_eq!(c.text("en", "no_such_key", &[]), "no_such_key");
    assert_eq!(c.world_of_tier(1).games(), 18);
    assert_eq!(c.world_of_tier(8).games(), 12);
}

#[test]
fn seeds_and_eggs_follow_the_rules() {
    use almighty24::progress::Progress;
    let c = almighty24::content::Content::base();
    let dir = std::env::temp_dir().join(format!("a24-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut p = Progress::open(&dir, &c);
    for l in 1..=5 { p.finish_level(1, l, 2); }
    assert!(p.claim_egg(&c, 1, 5).is_none()); // the sixth game was not won yet
    p.finish_level(1, 6, 1); // one seed is enough: every game of the egg was won once
    assert!(p.egg_full(&c, 1, 0));
    for l in 1..=6 { p.finish_level(1, l, 3); }
    assert_eq!(p.claim_egg(&c, 1, 6).unwrap().id, "cinzenta");
    assert!(p.claim_egg(&c, 1, 6).is_none());
    // A full egg stays closed until it is opened.
    let mut r = Progress::open(&std::env::temp_dir().join(format!("a24-test-pend-{}", std::process::id())), &c);
    for l in 1..=6 { r.finish_level(1, l, 3); }
    assert!(r.egg_pending(&c, 1, 0) && r.pending_egg(&c, 1, 6).is_some() && !r.owns("cinzenta"));
    assert!(r.hatch_egg(&c, 1, 0).is_some() && r.owns("cinzenta") && !r.egg_pending(&c, 1, 0));
    assert!(r.hatch_egg(&c, 1, 0).is_none());
    assert!(!p.world_open(&c, 2));
    // 90% opens the next egg, and the egg is ready once every game was won.
    assert!(!p.egg_open(&c, 1, 2));
    for l in 7..=17 { p.finish_level(1, l, 3); }
    p.finish_level(1, 18, 2);
    assert!(p.egg_percent(&c, 1, 2) >= 90 && p.egg_full(&c, 1, 2));
    assert!(p.world_open(&c, 2));
    p.finish_level(1, 18, 3);
    assert!(p.claim_egg(&c, 1, 18).is_some());
    // saved and read back
    let q = Progress::open(&dir, &c);
    assert_eq!(q.total_seeds(), 54);
    assert_eq!(c.egg_number(2, 0), 4);
    assert!(q.owns("cinzenta"));
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn pack_texts_keep_their_accents() {
    // A past export lost every accented letter and left a question mark. Real texts have almost none.
    let c = almighty24::content::Content::base();
    assert!(c.phrase_count("pt") > 5000);
    let raw = include_str!("../../levels/packs/base.json");
    // A lost accent leaves a question mark between two letters, like in "Come?a".
    let b: Vec<char> = raw.chars().collect();
    let broken = (1..b.len() - 1).filter(|&i| b[i] == '?' && b[i - 1].is_alphabetic() && b[i + 1].is_alphabetic()).count();
    assert_eq!(broken, 0, "accents were lost in the base pack");
    assert!(raw.contains("Começa por onde te apetecer"));
}

#[test]
fn update_versions_and_hash() {
    use almighty24::update::*;
    assert!(is_newer("0.9.5", "v0.9.6") && is_newer("0.9.9", "0.10.0"));
    assert!(!is_newer("0.9.6", "0.9.6") && !is_newer("0.9.6", "0.9.5") && !is_newer("0.9.6", "junk"));
    assert_eq!(sha256(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    assert_eq!(sha256(&[b'a'; 1000]).len(), 64);
    let sums = format!("{}  Almighty24-0.9.0-windows.exe\n", "a".repeat(64));
    assert_eq!(hash_for(&sums, "Almighty24-0.9.0-windows.exe"), Some("a".repeat(64)));
    assert_eq!(hash_for(&sums, "other.exe"), None);
}

#[test]
fn update_release_parsing_only_trusts_the_repository() {
    use almighty24::update::*;
    let d = "https://github.com/pmsnascimento/almighty-24/releases/download/v0.9.7/";
    let json = format!(r#"{{"tag_name":"v0.9.7","body":"News","assets":[{{"browser_download_url":"{d}Almighty24-0.9.0-windows.exe"}},{{"browser_download_url":"{d}SHA256SUMS.txt"}}]}}"#);
    let i = parse_release(&json, "0.9.6").unwrap();
    assert_eq!(i.version, "0.9.7");
    assert!(i.exe_url.unwrap().ends_with("windows.exe") && i.sums_url.is_some());
    assert!(parse_release(&json, "0.9.7").is_none());
    let evil = json.replace("pmsnascimento/almighty-24", "someone/else");
    assert!(parse_release(&evil, "0.9.6").unwrap().exe_url.is_none());
}

#[test]
fn chirps_are_varied_short_and_quiet_at_the_edges() {
    use almighty24::chirps::*;
    for k in Kind::ALL {
        let mut seen = std::collections::HashSet::new();
        for seed in 1..=300 {
            let s = render(k, seed);
            let sec = s.len() as f64 / RATE as f64;
            assert!((0.05..=4.0).contains(&sec), "{k:?} {seed} {sec}");
            let peak = s.iter().map(|x| (*x as i32).abs()).max().unwrap();
            assert!((5000..=32767).contains(&peak), "{k:?} {seed} peak {peak}");
            assert!((s[0] as i32).abs() < 1500 && (s[s.len() - 1] as i32).abs() < 1500);
            seen.insert(s.iter().fold(7i64, |h, x| h.wrapping_mul(31).wrapping_add(*x as i64)));
        }
        assert!(seen.len() >= 299, "{k:?} {}", seen.len());
    }
    assert_eq!(&wav(&render(Kind::Piu, 1))[..4], b"RIFF");
}

#[test]
fn chirp_lengths_match_the_android_app() {
    use almighty24::chirps::*;
    let want: [(Kind, [usize; 3]); 14] = [
        (Kind::Piu, [9211, 5115, 5773]), (Kind::Tweet, [11563, 13512, 9969]), (Kind::Trill, [9399, 15551, 8030]),
        (Kind::Happy, [15464, 17694, 14747]), (Kind::Win, [60899, 57021, 67119]), (Kind::Soft, [4565, 4820, 3364]),
        (Kind::Peep, [1661, 1910, 1669]), (Kind::Whistle, [31329, 34106, 42442]), (Kind::Call, [34834, 19558, 38378]),
        (Kind::Warble, [45531, 35768, 37206]), (Kind::Cheer, [15400, 12706, 17632]), (Kind::Pet, [11406, 7743, 12083]),
        (Kind::Crack, [5911, 3949, 5588]), (Kind::Rustle, [6111, 6017, 4317]),
    ];
    for (k, lens) in want {
        let got: Vec<usize> = (1..=3).map(|s| render(k, s).len()).collect();
        assert_eq!(got, lens.to_vec(), "{k:?}");
    }
}

#[test]
fn times_table_phrases_exist_in_both_languages() {
    use almighty24::content::{Cat, Content};
    use almighty24::engine::rng::Rng;
    let c = Content::base();
    let mut rng = Rng::new(3);
    let mut recent = Vec::new();
    for lang in ["pt", "en", "es", "fr"] {
        for cat in [Cat::TabStart, Cat::TabGood, Cat::TabBad, Cat::TabStreak, Cat::TabThink, Cat::TabChat, Cat::TabMilestone, Cat::Idea, Cat::TabHint] {
            for _ in 0..20 { assert!(!c.say(lang, cat, "", &mut rng, &mut recent, false).is_empty(), "{lang} {cat:?}"); }
        }
    }
}

#[test]
fn web_progress_is_kept_by_the_page() {
    use almighty24::content::Content;
    use almighty24::progress::Progress;
    let c = Content::base();
    let mut p = Progress::open_mem(None, &c);
    assert!(p.take_dirty().is_none());
    p.set_muted(true);
    let text = p.take_dirty().expect("something to store");
    assert!(p.take_dirty().is_none());
    let again = Progress::open_mem(Some(&text), &c);
    assert!(again.muted);
    // A broken text is ignored and the defaults are used.
    assert!(!Progress::open_mem(Some("not json"), &c).muted);
}

#[test]
fn web_app_has_no_title_bar_and_draws() {
    use almighty24::ui::app::App;
    use almighty24::ui::gfx::Fonts;
    let fonts = Fonts::from_bytes(include_bytes!("../../web/fonts/DejaVuSans.ttf"), include_bytes!("../../web/fonts/DejaVuSans-Bold.ttf")).unwrap();
    let mut app = App::new_web(None, fonts, false, "pt", "0.9.0");
    let (w, h) = (420u32, 760u32);
    let pm = app.render(w, h, 1.0);
    assert_eq!((pm.width(), pm.height()), (w, h));
    // The top row of the picture is the page background, not a title bar with buttons.
    assert!(pm.data().chunks_exact(4).take(w as usize).all(|p| p[0] == pm.data()[0]));
    assert!(app.take_save().is_none());
}

#[test]
fn boy_texts_use_masculine_words_and_a_lower_voice() {
    use almighty24::content::masculine;
    assert_eq!(masculine("Estou orgulhosa!"), "Estou orgulhoso!");
    assert_eq!(masculine("Pronta para brincar!"), "Pronto para brincar!");
    assert_eq!(masculine("Fico toda contente."), "Fico todo contente.");
    assert_eq!(masculine("Até a caturra volta atrás."), "Até o caturro volta atrás.");
    assert_eq!(masculine("Boa jogada!"), "Boa jogada!");
    // Same length, lower pitch: the zero crossings are fewer.
    use almighty24::chirps::{render, render_voice, Kind};
    let (a, b) = (render(Kind::Tweet, 5), render_voice(Kind::Tweet, 5, true));
    assert_eq!(a.len(), b.len());
    let cross = |s: &[i16]| s.windows(2).filter(|w| (w[0] < 0) != (w[1] < 0)).count();
    assert!(cross(&b) < cross(&a));
    assert_eq!(render_voice(Kind::Tweet, 5, false), a);
}

#[test]
fn accessories_are_kept_and_worn() {
    use almighty24::content::Content;
    use almighty24::progress::Progress;
    let c = Content::base();
    let mut p = Progress::open_mem(None, &c);
    p.wear("lutina", 3);
    assert_eq!(p.outfit("lutina"), [0; 4], "cannot wear what she does not own");
    p.give_acc(3);
    p.give_acc(23);
    p.wear("lutina", 3);
    assert_eq!(p.outfit("lutina")[0], 3, "a crown goes on the head");
    p.wear("lutina", 23);
    assert_eq!(p.outfit("lutina"), [3, 23, 0, 0], "one thing in each place");
    p.wear("lutina", 3);
    assert_eq!(p.outfit("lutina")[0], 0, "tapping the worn one takes it off");
    p.put_on("lutina", 3);
    assert_eq!(p.outfit("pardal"), [0; 4], "each cockatiel has her own clothes");
    let text = p.take_dirty().unwrap();
    let q = Progress::open_mem(Some(&text), &c);
    assert!(q.owns_acc(3) && q.outfit("lutina") == [3, 23, 0, 0] && !q.owns_acc(4));
    let mut r = Progress::open_mem(Some(&text), &c);
    r.strip("lutina");
    assert_eq!(r.outfit("lutina"), [0; 4]);
}

#[test]
fn an_old_save_with_one_worn_thing_still_loads() {
    use almighty24::content::Content;
    use almighty24::progress::Progress;
    let c = Content::base();
    let old = r#"{"acc":[3,8],"worn":8,"selected":"lutina","skins":["lutina"]}"#;
    let p = Progress::open_mem(Some(old), &c);
    assert_eq!(p.outfit("lutina"), [0, 0, 8, 0], "the bow tie goes to the neck");
}

#[test]
fn seasons_open_a_month_before_and_hide_their_accessories() {
    use almighty24::ui::acc::{self, days_from_civil as d};
    // Easter Sunday of some years, from the usual tables.
    assert_eq!(acc::easter(2026), d(2026, 4, 5));
    assert_eq!(acc::easter(2027), d(2027, 3, 28));
    assert_eq!(acc::easter(2038), d(2038, 4, 25));
    assert_eq!(acc::civil(d(2026, 12, 21)), (2026, 12, 21));
    let on = |y, m, day| acc::active_seasons(d(y, m, day));
    assert!(on(2026, 11, 25).contains(&"natal"), "Christmas opens a month before");
    assert!(!on(2026, 11, 24).contains(&"natal"));
    assert!(on(2027, 1, 3).contains(&"natal") == false && on(2027, 1, 3).contains(&"reis"), "windows cross the new year");
    assert!(on(2026, 10, 20).contains(&"halloween") && !on(2026, 11, 3).contains(&"halloween"));
    assert!(on(2026, 2, 17).contains(&"carnaval"), "Carnival 2026 is on 17 February");
    assert!(on(2026, 1, 20).contains(&"carnaval") && !on(2026, 1, 10).contains(&"carnaval"));
    assert!(on(2026, 3, 10).contains(&"pascoa") && !on(2026, 4, 20).contains(&"pascoa"));
    assert!(acc::active_seasons(d(2026, 11, 20)).is_empty(), "a plain day has no season");
    // A hidden accessory is not in the lists, and a visible one is.
    let (hat, plain) = (106u8, 1u8);
    assert_eq!(acc::season_of(hat), Some("natal"));
    assert!(!acc::visible_ids(d(2026, 11, 20)).contains(&hat) && acc::visible_ids(d(2026, 12, 10)).contains(&hat));
    assert!(acc::visible_ids(d(2026, 11, 20)).contains(&plain));
    for s in acc::Slot::ALL { assert!(!acc::ids_of(s).contains(&hat), "seasonal things are only in the special page"); }
    // Every season has things to wear, and a wrap for its presents.
    for s in acc::seasons() { assert!(!acc::ids_of_season(&s.name).is_empty(), "{} has accessories", s.name); }
    // Presents: outside a season they are plain; inside, half come from the season and are wrapped for it.
    let mut rng = almighty24::engine::rng::Rng::new(7);
    for _ in 0..200 { let id = acc::pick_gift(|_| false, &mut rng, d(2026, 11, 20)).unwrap(); assert!(acc::season_of(id).is_none()); }
    let seasonal = (0..400).filter(|_| acc::season_of(acc::pick_gift(|_| false, &mut rng, d(2026, 12, 10)).unwrap()).is_some()).count();
    assert!(seasonal > 100, "a good share of the presents are seasonal, got {seasonal}");
    assert!(acc::pick_gift(|_| true, &mut rng, d(2026, 12, 10)).is_none(), "nothing left to give");
    use almighty24::ui::art::{wrap_code, wrap_season, wrap_style};
    assert_eq!(wrap_season(acc::wrap_for(hat, &mut rng)), acc::season_index("natal"));
    assert_eq!(wrap_season(acc::wrap_for(plain, &mut rng)), None);
    // Wraps are made on the spot: many different looks, every pattern shows up, seasonal ones keep their picture.
    let looks: Vec<_> = (0..300).map(|_| wrap_style(wrap_code(rng.below(1 << 22) as usize, None))).collect();
    assert!(looks.iter().map(|l| l.paper).collect::<std::collections::HashSet<_>>().len() > 200);
    assert_eq!((0..6u8).filter(|p| looks.iter().any(|l| l.pattern == *p)).count(), 6);
    assert!(looks.iter().all(|l| l.emblem < 0));
    assert!(wrap_style(wrap_code(5, Some(0))).emblem >= 0);
}

#[test]
fn the_accessory_catalogue_is_complete() {
    use almighty24::ui::acc::{self, Slot};
    assert!(acc::count() >= 186, "many accessories to win");
    let ids = acc::ids();
    let mut sorted = ids.clone(); sorted.sort(); sorted.dedup();
    assert_eq!(sorted.len(), ids.len(), "ids are unique");
    assert_eq!(*ids.last().unwrap() as usize, ids.len(), "ids have no gaps");
    for s in Slot::ALL { assert!(acc::ids_of(s).len() >= 8, "enough things for every place"); }
    let pt = almighty24::content::Content::base();
    for id in ids {
        assert!(!pt.text("pt", &format!("acc_{id}"), &[]).starts_with("acc_"), "name of {id}");
        assert!(!pt.text("en", &format!("acc_say_{id}"), &[]).starts_with("acc_"), "line of {id}");
    }
}

#[test]
fn saved_seeds_above_the_limit_are_brought_back() {
    use almighty24::progress::Progress;
    let c = almighty24::content::Content::base();
    let p = Progress::open_mem(Some(r#"{"seeds":{"1-1":99,"1-2":-5,"1-3":2}}"#), &c);
    assert_eq!((p.seeds_for(1, 1), p.seeds_for(1, 2), p.seeds_for(1, 3)), (c.seeds_per_game as i64, 0, 2));
    let mut q = Progress::open_mem(None, &c);
    q.finish_level(1, 1, 50);
    assert_eq!(q.seeds_for(1, 1), c.seeds_per_game as i64);
}

/// The Windows and web apps read their texts from the content pack, the Android app from the JSON files in
/// `common/resources/strings`. Both must hold exactly the same texts.
#[test]
fn pack_texts_equal_the_android_string_files() {
    let pack: serde_json::Value = serde_json::from_str(include_str!("../../levels/packs/base.json")).unwrap();
    for (lang, file) in [("pt", include_str!("../../common/resources/strings/pt.json")), ("en", include_str!("../../common/resources/strings/en.json"))] {
        let android: serde_json::Value = serde_json::from_str(file).unwrap();
        assert_eq!(pack["strings"][lang], android, "the {lang} texts differ between the pack and the Android files");
    }
}

/// A language pack and the Android files hold exactly the same texts and phrases, and every Portuguese key exists.
#[test]
fn language_packs_equal_the_android_files() {
    let pt: serde_json::Map<String, serde_json::Value> = serde_json::from_str(include_str!("../../common/resources/strings/pt.json")).unwrap();
    for (code, pack, strings, phrases) in [
        ("es", include_str!("../../levels/packs/lang-es.json"), include_str!("../../common/resources/strings/es.json"), include_str!("../../common/resources/phrases/es.json")),
        ("fr", include_str!("../../levels/packs/lang-fr.json"), include_str!("../../common/resources/strings/fr.json"), include_str!("../../common/resources/phrases/fr.json")),
    ] {
        let pack: serde_json::Value = serde_json::from_str(pack).unwrap();
        let s: serde_json::Value = serde_json::from_str(strings).unwrap();
        let p: serde_json::Value = serde_json::from_str(phrases).unwrap();
        assert_eq!(pack["strings"][code], s, "{code} strings differ from the Android file");
        assert_eq!(pack["phrases"][code], p, "{code} phrases differ from the Android file");
        let t = s.as_object().unwrap();
        assert!(pt.keys().all(|k| t.contains_key(k)), "a {code} text is missing");
        assert!(t.keys().all(|k| pt.contains_key(k)), "a {code} text has no Portuguese twin");
        assert!(t.values().all(|v| v.as_str().map_or(false, |x| !x.trim().is_empty())), "empty {code} text");
    }
}

/// Every text exists in both languages, and no text is empty.
#[test]
fn both_languages_have_the_same_text_keys() {
    let pt: serde_json::Map<String, serde_json::Value> = serde_json::from_str(include_str!("../../common/resources/strings/pt.json")).unwrap();
    let en: serde_json::Map<String, serde_json::Value> = serde_json::from_str(include_str!("../../common/resources/strings/en.json")).unwrap();
    let missing_en: Vec<_> = pt.keys().filter(|k| !en.contains_key(*k)).collect();
    let missing_pt: Vec<_> = en.keys().filter(|k| !pt.contains_key(*k)).collect();
    assert!(missing_en.is_empty(), "missing in English: {missing_en:?}");
    assert!(missing_pt.is_empty(), "missing in Portuguese: {missing_pt:?}");
    for (k, v) in pt.iter().chain(en.iter()) { assert!(v.as_str().map_or(false, |s| !s.trim().is_empty()), "empty text {k}"); }
}

#[test]
fn accessory_lines_are_many_and_complete() {
    use almighty24::ui::{acc, acc_say};
    let c = almighty24::content::Content::base();
    let mut rng = almighty24::engine::rng::Rng::new(3);
    for lang in ["pt", "en", "es", "fr"] {
        let text = |k: &str| c.text(lang, k, &[]);
        for a in acc::all() {
            let wear = acc_say::wear_keys(a.id);
            assert!(wear.len() >= 49, "accessory {} has {} wear lines", a.id, wear.len());
            assert!(acc_say::off_keys(a.id).len() >= 36);
            for k in wear.iter().chain(acc_say::off_keys(a.id).iter()) {
                let raw = text(k);
                assert_ne!(raw, *k, "missing text {k} in {lang}");
                let line = acc_say::fill(&text, lang, &raw, a.id);
                assert!(!line.contains('{') && !line.is_empty(), "{lang} {k}: {line}");
            }
            assert!(["m", "f", "mp", "fp"].contains(&text(&format!("acc_g_{}", a.id)).as_str()));
        }
        for k in acc_say::off_all_keys() { assert_ne!(text(&k), k, "missing {k}"); }
        // Lines change from one tap to the next.
        let seen: std::collections::HashSet<String> = (0..12).map(|_| acc_say::wear(&text, lang, 15, false, &mut rng)).collect();
        assert!(seen.len() >= 10, "varied lines, got {}", seen.len());
    }
    // The right little word: o, a, os, as.
    let t = |k: &str| c.text("pt", k, &[]);
    assert_eq!(acc_say::fill(&t, "pt", "Com {o}!", 15), "Com o gorro de Natal!");
    assert_eq!(acc_say::fill(&t, "pt", "{O} ao pescoço", 30), "A gravata ao pescoço");
    assert_eq!(acc_say::fill(&t, "pt", "Reparaste {no} que trago?", 4), "Reparaste nos óculos que trago?");
    assert_eq!(acc_say::fill(&t, "pt", "{do}", 17), "das orelhas de coelho");
    let e = |k: &str| c.text("en", k, &[]);
    assert_eq!(acc_say::fill(&e, "en", "{O} on!", 15), "The Santa hat on!");
}

#[test]
fn unlock_all_gives_everything_and_reset_undoes_it() {
    use almighty24::ui::acc::{self, days_from_civil as d};
    use almighty24::content::Content;
    let c = Content::base();
    let mut p = almighty24::progress::Progress::open_mem(None, &c);
    let skins: Vec<String> = c.skins.iter().map(|s| s.id.clone()).collect();
    p.unlock_all(&skins);
    assert_eq!(p.acc_count(), acc::count() as usize);
    assert!(skins.iter().all(|s| p.owns(s)));
    // Every season is open, even on a day with none.
    assert_eq!(acc::visible_ids(d(2026, 11, 20)).len(), acc::count() as usize);
    p.reset();
    assert_eq!(p.acc_count(), 0);
    assert!(acc::visible_ids(d(2026, 11, 20)).len() < acc::count() as usize);
}

#[test]
fn haptic_follows_the_sound_like_the_android_app() {
    use almighty24::chirps::*;
    // (kind, seed, number of steps, sum of strengths): the Android test pins the same numbers
    let mut got = Vec::new();
    for (k, seed) in [(Kind::Win, 1), (Kind::Crack, 2), (Kind::Cheer, 3), (Kind::Rustle, 4), (Kind::Pet, 5)] {
        let h = haptic(&render(k, seed), k);
        got.push((h.len(), h.iter().map(|x| *x as u32).sum::<u32>()));
    }
    assert_eq!(got, vec![(139, 20497), (9, 742), (40, 5702), (15, 702), (21, 1514)]);
    assert!(haptic(&render(Kind::Peep, 1), Kind::Peep).is_empty(), "a peep does not buzz");
    assert!(got.iter().all(|(n, s)| *n > 0 && *s > 0 && *n <= 150));
}

#[test]
fn buzz_levels_match_the_android_app() {
    use almighty24::chirps::*;
    let sum = |v: Vec<u8>| v.iter().map(|x| *x as u32).sum::<u32>();
    assert_eq!([0u8, 1, 2, 3].map(|l| sum(buzz_scaled(&BUZZ_TRIPLE, l))), [0, 1035, 1719, 2295]);
    assert_eq!(buzz_scaled(&BUZZ_TICK, 1), vec![104, 104]);
    assert_eq!(buzz_scaled(&[10, 0], 1), vec![30, 0]);
    assert_eq!(BUZZ_FINISH.len(), 9);
}

#[test]
fn every_category_has_at_least_143_parts_in_both_languages() {
    let mut b = base();
    let es: serde_json::Value = serde_json::from_str(include_str!("../../levels/packs/lang-es.json")).unwrap();
    b["phrases"]["es"] = es["phrases"]["es"].clone();
    let fr: serde_json::Value = serde_json::from_str(include_str!("../../levels/packs/lang-fr.json")).unwrap();
    b["phrases"]["fr"] = fr["phrases"]["fr"].clone();
    for lang in ["pt", "en", "es", "fr"] {
        for (cat, v) in b["phrases"][lang].as_object().unwrap() {
            let n: usize = ["openers", "middles", "closers"].iter().map(|k| v[*k].as_array().map_or(0, |a| a.len())).sum();
            assert!(n >= 143, "{lang} {cat} has {n} parts");
        }
    }
}
