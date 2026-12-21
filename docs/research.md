# Almighty 24: research notes

> Design notes from the first research (December 2026). The app has changed since: see `app-spec.md` for what it does today.

Date: 20 Dec 2026. Purpose: references for design. Ideas only; we keep our own stack and code. Licences checked before any reuse.

## Existing 24 apps

| Reference | What it shows | Take / avoid |
|---|---|---|
| [24 Game - Single Digits (Common Sense review)](https://www.commonsensemedia.org/app-reviews/24-game-single-digits) | Rated 8+. Tap operator then two numbers, or drag number onto number. Result replaces the two numbers. 8 levels per round, timed. Reviewers: no instructions, no pause, a wrong answer sends the player back to the start, hard from level 1. | Take: tap-number / tap-operator / tap-number input and result merging. Avoid: no tutorial, no pause, punishing reset, timer pressure, hard first level. |
| [neojarma/24-Game](https://github.com/neojarma/24-Game) (Flutter, Firebase, no licence stated) | Single player with 4 or 6 cards, multiplayer, solver, poker card faces. | Idea only: card look, solver. No licence, so no code reuse. Avoid Firebase (accounts, network). |
| [a24game on IzzyOnDroid](https://apt.izzysoft.de/fdroid/index/apk/com.traffar.a24game?repo=main) (GPL-3.0, last update 2015) | Minimal four-number game. | GPL: ideas only, no code. Confirms the game needs very little. |
| App Store "24" apps (Math 24, Quick 24, Game Math 24, Math24 Puzzle) | Common pattern: cards, timer, score, leaderboards, ads. | Avoid ads and leaderboards. Keep: card metaphor, quick restart, undo. |
| the reference APK | Pending. | Wait for it before final UI decisions. |

## Rules of the real game (for the spec)
- Four numbers, each used exactly once, with + - x and division, to make 24. Brackets are free.
- Computed by me over all combinations (script in the thread files, simple exhaustive search with exact fractions):
  - Numbers 1 to 9: 495 combinations, 404 solvable (82%).
  - Numbers 1 to 13: 1820 combinations, 1362 solvable (75%). This matches the published figure.
  - Of the 1362, easiest solution uses: only + and - in 189 cases; + - x with no division in 882; division with whole-number steps in 275; fractions in the middle (for example 8 / (3 - 8/3)) in only 16.
- This gives a natural difficulty ladder with real data, no guessing. Levels are a fixed table of solvable sets, so every level is guaranteed solvable and tests can check it.

## Kids and the store
- [Google Play Families policy](https://support.google.com/googleplay/android-developer/answer/9893335) and [developer.android.com/families](https://developer.android.com/families): child-only apps may use only SDKs approved for children, no location, no AD_ID, must declare target age groups, privacy policy must match. Simplest safe route: no ads, no analytics, no network permission, no accounts. Then no SDK question exists.
- Common Sense rates the other 24 app 8+. Our target: all ages (owner decision, 20 Dec), most appealing to small children. The times table is taught in PT 1.º ciclo, so tabuada starts easy.
- Distribution: private APK for the owner first. Play Store is a later decision (needs a developer account and a content declaration).

## Stack
- Native Kotlin with Jetpack Compose, no third-party runtime libraries, one module. Reasons: smallest APK and fastest start, no cross-platform need (Android only), full control of touch, animation and accessibility, easy headless tests.
- Rust is the suite default (A3), but for an Android UI app Kotlin is the pragmatic choice. This is a Deviation to record in the spec and ask the owner to approve.
- Game logic (solver, level table, hint engine, tabuada generator) is pure Kotlin with no Android imports, so it is tested on the JVM in milliseconds.
- UI tests: [Roborazzi](https://github.com/takahirom/roborazzi) (Compose screenshots on the JVM with Robolectric, no emulator). Verified in its docs: record, verify and compare tasks.
- Engines like Godot or Flutter were considered and not chosen: bigger APK, heavier runtime, no benefit for a 2D tap game.
