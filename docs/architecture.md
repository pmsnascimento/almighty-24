# Architecture

Almighty 24 has three versions that look and behave the same: Android, Windows and the browser. There is one design and two code bases (Kotlin for Android, Rust for Windows and the browser). Tests keep the two code bases equal.

```
engine/ (Kotlin)   common/ (Kotlin + shared data)   app/ (Android shell)
        |                      |
        +---- same rules, same vectors, same sound lengths ----+
                                                               |
windows/src/engine (Rust)   windows/src/ui (Rust)   web/ (WebAssembly shell)   store/ (MSIX)
```

## Android

| Module | What it holds |
|---|---|
| `engine/` | Pure Kotlin, no Android classes. `Frac` (exact fractions), `Expr`, `Solver`, `Difficulty`, `Tier`, `Generator` (seeded), `Game` (moves, undo, restart), `Hints`, `Tabuada` (times-table questions), `Phrases` (cockatiel texts), `Chirps` (sound synthesis), `Updates` (version rules). |
| `common/kotlin` | The Compose app, one file for each part: `App` (navigation, state), `HomeScreen`, `WorldsScreen`, `PlayScreen`, `TabuadaScreen`, `SettingsScreens`, `HatchScreens`, `CollectionScreen`, `WardrobeScreen`, `Mascot` (drawing and acts), `Skins`, `Worlds`, `Acc` and `Gift` (accessories and presents), `Progress` (saved state), `Sounds`, `Strings`, `Ui` (shared controls), `Updater`. |
| `common/resources` | Interface texts (`strings/pt.json`, `strings/en.json`) and the accessory list (`accessories.txt`). One copy, used by Android and Rust. |
| `app/` | The Android shell: `MainActivity`, manifest, icons, build files. Two flavours: `direct` (GitHub APK, internet permission, checks for updates) and `play` (Google Play bundle, no internet, no update check). See `play-store.md`. |

Rules: the engine never touches the screen or the disk. Animations are read only when drawing, lists do not animate, and nothing runs when nobody touches the screen.

## Windows and browser (Rust)

One crate, `windows/`, has a library (`almighty24`) and a program.

| Part | What it holds |
|---|---|
| `src/engine/` | The same engine as Kotlin, ported one to one (`frac`, `expr`, `solver`, `difficulty`, `tier`, `generator`, `game`, `hints`, `tabuada`, `rng`). The random generator is SplitMix64 in both. |
| `src/pack.rs`, `content.rs` | Reads `levels/packs/base.json` (tiers, skins, worlds, phrases, texts). |
| `src/progress.rs` | Saved state with atomic write and a backup copy. |
| `src/chirps.rs` | Sound synthesis (bird chirps and the egg and prop sounds). |
| `src/update.rs` | Daily check of the latest release, SHA-256 check, file swap. Absent in the Store build. |
| `src/ui/gfx.rs`, `art.rs` | Drawing with `tiny-skia` and `fontdue`: shapes, icons, text. |
| `src/ui/app.rs` | App state, input, navigation, rendering. One child module for each screen in `src/ui/app/`: `title`, `menus`, `play`, `tabuada`, `wardrobe`, `settings`, `overlays`, `sound`, `testing`. |
| `src/ui/acc.rs` | Accessories (reads `common/resources/accessories.txt`). |
| `src/ui/acc_say.rs` | The lines the cockatiel says when an accessory is put on or taken off (Kotlin twin: `AccSay.kt`). |
| `src/main.rs` | The Windows window (`winit` and `softbuffer`). The window has no system title bar, the game draws its own. |

The picture is drawn on the CPU into one pixel buffer. The window redraws only while something moves (25 frames a second at most) and stops when it is not in focus.

## Browser

`web/` compiles the same library to WebAssembly (`web/src/lib.rs`). The page (`web/site/`) only shows the picture on a canvas, plays the sounds, and keeps the progress in `localStorage`. It is a PWA: a service worker keeps the files so the game works offline. Build with `sh tools/build-web.sh`.

## Microsoft Store

The Store build is the Windows program built with the Cargo feature `store` (no update check, because the Store updates the app). `store/` holds the manifest template, the logo files and `build-msix.ps1`, which packs the MSIX. The package identity is read from a private vault at build time and is not in this repository.

## Data that is shared

| Data | Where | Used by |
|---|---|---|
| Interface texts | `common/resources/strings/*.json` and the `strings` part of `levels/packs/base.json` | Android reads the first, Rust the second. A test checks they are equal. |
| Accessories and seasons | `common/resources/accessories.txt` (`A` lines: accessories, with an optional season name; `Z` lines: season windows) | Android and Rust read the same file. Both apps have tests for the dates. |
| App icons | `tools/make-icons.py` draws one icon and writes the Android, Windows (`windows/assets/almighty24.ico`, put in the exe by `windows/build.rs`), Store, Play and web sizes. | All versions. |
| Tiers, skins, worlds, phrases | Kotlin code and `levels/packs/base.json` | Tests check the puzzles, counts and sound lengths against each other. |
| Puzzle and question vectors | `levels/tests/vectors.json` | Rust tests. |

## Main design choices

- **Puzzles are made, not stored.** A seeded generator builds a puzzle that fits the rules of a tier, and the solver checks it. The same seed gives the same puzzle on every platform.
- **Exact maths.** Fractions are kept as numerator and denominator, never as decimals.
- **The cockatiel never judges.** Her reactions come from the solver (can 24 still be reached?), not from a stored answer.
- **Sounds are made on the spot** from small recipes, so they never repeat, and there are no sound files.
- **No data leaves the device.** The progress is one local file. The only network use is the daily update check, which can be turned off.
- **Small and calm.** The Windows program is about one megabyte, the Android APK a few megabytes, and a screen that nobody touches costs no CPU.
