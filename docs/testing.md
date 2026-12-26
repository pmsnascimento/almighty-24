# Testing

All tests run on your own machine. The project does not use GitHub Actions or any other online CI, so nothing needs secrets and nothing costs minutes.

## Run everything

```
sh tools/test-all.sh              # content packs, Android and Windows/web tests
sh tools/test-all.sh --no-android # same, without the Android part (no Android SDK needed)
```

You need JDK 17+, the Android SDK (`ANDROID_HOME`), `gradle`, Rust (`cargo`) and `python3`. A full run takes about five minutes. The script stops at the first failure.

## What is tested

| Layer | Where | What it proves |
|---|---|---|
| Content packs | `levels/tools/validate.py` | The pack follows the schema, texts are not too long, the SHA-256 in `levels/index.json` is right. |
| Kotlin engine | `engine/src/test/.../EngineTest.kt` (43 tests) | Exact fractions, solver counts over all four-number sets, generator rules per tier, moves, undo, hints, times-table questions, message variety, update version rules, chirp sounds. |
| Android screens | `app/src/test/.../ScreenshotTest.kt` (28 tests), `TabletScreenshotTest.kt` (9 tests), `ShortScreenshotTest.kt` (1 test) | Every screen and state renders in light, dark and AMOLED, and the main screens fit in a 1280 x 800 dp landscape window (tablets, right and left hand, huge size) and in a short window. The pictures go to `app/build/shots/`. |
| Rust engine | `windows/tests/engine.rs` | The same checks as Kotlin on the Rust port, plus saving and loading of progress, accessories, seeds and eggs, update parsing, text parity (see below). |
| Rust screens | `windows/tests/shots.rs` | Every screen renders, taps do the right thing, the sounds and the wardrobe swipe work, random taps never crash, and the cockatiel goes quiet when nobody touches the screen. The pictures go to `windows/target/shots/`. |

## Regression tests (same result on every platform)

The three versions must behave exactly the same. These tests keep them together:

- **Vectors.** `levels/tests/vectors.json` holds puzzles, solver counts and times-table questions made by the Kotlin code. The exact length of every synthesized chirp is written in both test suites. The Rust tests read the same file and must give the same numbers (`generator_gives_the_same_puzzles_as_the_android_app`, `solver_counts_match_the_android_app`, `tabuada_gives_the_same_questions_as_the_android_app`, `chirp_lengths_match_the_android_app`).
- **Texts.** `pack_texts_equal_the_android_string_files` checks that the texts used by Windows and the browser (`levels/packs/base.json`) are the same as the Android string files. `both_languages_have_the_same_text_keys` checks that Portuguese and English have the same keys and none is empty.
- **Accents.** `pack_texts_keep_their_accents` guards against a bad export that loses accented letters.
- **Bug fixes.** Each bug that was fixed has a test that fails without the fix (for example the seed limits and the one-piece wardrobe save).

## Robustness tests

- `monkey_taps_never_panic`: 1200 random taps and keys on every screen.
- `she_goes_quiet_when_nobody_touches_the_screen`: after a while the cockatiel stops chirping on her own, so the game is calm and light on battery.
- `every_tier_makes_solvable_puzzles_inside_its_band` and `generationIsFast`: puzzles are always solvable, inside the tier rules, and made in a few milliseconds.
- Progress files with wrong numbers (too many seeds, old formats) are repaired when loaded.

## Visual checks

Screenshots are made by the tests, so they are always from the current code. Look at them after a visual change:

```
gradle :app:recordRoborazziDebug     # app/build/shots/*.png (Android)
cd windows && cargo test --release   # windows/target/shots/*.png (Windows and browser)
```

The pictures in `docs/screenshots/` are copied from these folders at release time.

The short clips in `docs/media/` (egg hatching, chirping, a win, a present; GIF without sound and MP4 with sound) are recorded from the Windows app by `windows/tests/videos.rs`, which is slow and only runs on request:

```sh
cd windows && cargo test --release --test videos -- --ignored   # pictures and sound in windows/target/videos
cd .. && sh tools/make-videos.sh                                 # needs ffmpeg; writes docs/media/*.gif and *.mp4
```

## Not covered by automatic tests

Real devices (touch swipe, installing and updating the APK), listening to the sounds, a real Windows or Edge window, installing the Microsoft Store package, and the Partner Center review. These are checked by hand before a release.
