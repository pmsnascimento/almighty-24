# Almighty 24: app spec (version 1.0.0)

Written in simple English. It describes what the app does today. Design history and references are in `research.md`; code layout is in `architecture.md`; tests are in `testing.md`.

## 1. Purpose
A calm game of 24 for small children (and anyone who likes numbers), in European Portuguese, English, Spanish and French. Four numbers, make 24. A cockatiel (caturra) mascot cheers, thinks out loud and gives hints. No ads, no accounts, no tracking.

## 2. Platforms
Android (Kotlin and Jetpack Compose), Windows (Rust, one small `.exe`), browser and installable web app (the same Rust code as WebAssembly), and a Microsoft Store build of the Windows program. The three versions have the same screens, texts, sounds and rules.

## 3. How a game works
- Four numbers in a 2 x 2 grid and four operators (+ − × ÷). Tap a number, an operator, another number: the two become one number. When one number is left, 24 wins.
- Division that is not whole stays an exact fraction (for example 8/3). Results are never rounded.
- **Undo** and **Restart** are free. When a game does not reach 24, the cockatiel cheers the child on and the numbers can be reset with one tap.
- **Help** (at most two per game, each costs one seed): the child answers a times-table question (a × b, b from 2 to 9, three options, no timer). A right answer highlights the two numbers and the operator of a good next step, found by solving again from the numbers on the table. If 24 can no longer be reached it suggests Undo. A different answer shows the right one kindly and offers another question.
- The app never shows a solution by default. Parents can switch on "Show solutions" in the parents menu.
- The child always plays at their own pace: no timer, and every game can be tried again.

## 4. Puzzles and difficulty
Puzzles are made by a seeded generator, never stored. The same seed gives the same puzzle on every platform. Ten tiers set the rules (operators, number range, score band, fractions). Early tiers use few operators and many easy solutions; tiers 5 to 10 are rare sets found by sampling and checking with the solver; tiers 9 and 10 need fractions in the middle. The difficulty score comes from the solver: operation kinds in the easiest solution, shape of the expression, size of the numbers, fractions, and how few solutions exist.

## 5. Seeds, eggs, levels and cockatiels
- A game gives up to **3 seeds** (3 without help, 2 with one help, 1 with two). A replay never lowers the seeds already earned and never shows fewer than the game holds.
- There are **22 levels**. Each level is an **egg** that holds 6 games (12 in the last four levels, the metal ones). The egg shows the colour of the cockatiel inside and its seeds. Levels are grouped in 10 difficulty steps (tiers), with 3 levels in each of the first six steps and 1 in each of the last four.
- At 90% of the seeds of an egg the next level opens. When every game of the egg has been won at least once (any number of seeds), the mystery egg appears and, when opened, a new cockatiel joins the collection.
- 23 cockatiels: the lutino (first one), 18 colours in the first 18 levels, and bronze, silver, gold and platinum in the last four.
- **Mystery egg:** the egg must be tapped a random number of times (5 to 12). Each tap makes a shell crack sound; the cockatiel only chirps after the egg opens.
- **First the party, then the egg:** when an egg is full, the win screen first shows the normal celebration for about 5.5 seconds, then the egg to tap. The cockatiel belongs to the player only after the egg is open. If the player leaves before that, the egg stays closed but unlocked: in the levels list the egg shows "Toca no ovo!" and tapping it runs the same hatching (taps, crack sounds, vibration, then "Usar mascote").
- **Presents wait too:** a present won in the Tabuada is saved as pending until it is opened. A pending present shows wrapped in the Accessories list and opens with the same taps.
- When a cockatiel hatches the child can choose her as the mascot. The button changes to "Já é a tua mascote!", she shows hearts and chirps. In the Collection, choosing a cockatiel shows a short notice.

## 6. Tabuada (times table)
A separate endless game: no seeds, no help, no timer. The cockatiel has her own phrases. Every 10 right answers there is a small party. After 10 to 20 right answers in a row a **present** appears: tap it 5 to 12 times (random) to unwrap it and find an accessory.

## 7. Accessories and Wardrobe
- 188 accessories in 4 slots (head, face, neck, wing), defined in `common/resources/accessories.txt`. A drawing step with layer `2` is drawn behind the cockatiel and breathes gently with the animation (rainbow, fireworks, sun...); icons show it still. A line `X <kind>` after the accessory line (fire, snow, rain, leaves, bubbles, stars) replaces the layer-2 art with a moving effect drawn in code (`Fx.kt` and `windows/src/ui/fx.rs`, same maths, pinned numbers in both test suites).
- The **Wardrobe** (hanger icon on the home screen) shows one cockatiel at a time. She can wear one thing in each slot. Swipe sideways to change cockatiel (dots show where you are). From time to time she peeks sideways, chirps and suggests the swipe (10 different lines).
- **Special times of the year.** 76 accessories belong to a season (Christmas, New Year, Three Kings' Day, Valentine's Day, Carnival, Father's Day, Freedom Day, Easter, Mother's Day, Saints' Festivals, Summer, Halloween, St Martin's Day). The seasons are the `Z` lines of `accessories.txt`: a window of dates, or days around Easter for Carnival and Easter. A window opens about a month before the date. Outside its window a seasonal accessory is hidden everywhere (wardrobe lists, counts and presents). While a window is open, a **Special** button (gold star) appears next to the four places in the Wardrobe and shows the accessories of every open season, with locked presents for those she does not have yet. Half of the presents then come from the open seasons, wrapped in paper of that season (its own colours and small picture, plus a random pattern). The date comes from the device clock. The parents menu has an **Unlock everything** option (with a confirm) that gives every accessory and cockatiel and opens every season, only for looking at everything; erasing progress undoes it.
- Wearing, removing and unwrapping make only a soft rustle sound, never a chirp.
- **Present paper is made on the spot.** A wrap code holds a random seed and the season number. The seed gives the colours (paper, shade, ribbon) and one pattern: plain, vertical or horizontal stripes, dots, checks or diamonds. A seasonal present keeps its season colours and its small picture and gets a random pattern. Same code and maths in Kotlin (`Wraps` in `Gift.kt`) and Rust (`art::wrap_style`).
- **Reveal screens are full screen and have no cross.** A present or a hatched egg shows two choices: keep going, or use it now (put the accessory on, replacing what is in the same slot; or choose the cockatiel as mascot).
- **Lines about accessories.** Every accessory has 49+ lines for putting it on (36 general, 12 for its slot, 4 for its season, its own line) and 36 for taking it off (30 general, 6 for its slot); taking everything off has 40 lines. They are templates with `{o}`, `{O}`, `{do}`, `{no}` that become the name with its little word in Portuguese (`acc_g_<id>` gives m, f, mp or fp). The last 10 lines used are not repeated. Code: `AccSay.kt` and `acc_say.rs`.

## 8. The cockatiel and the sounds
- On the home screen she reacts to a tap (6 reactions), a double tap (twirl, dance, bounce), a long press (nuzzle) and, on touch screens, to being stroked (nuzzle, hearts, giggle, smile), each with its own chirp.
- She is a girl by default (a boy can be chosen in Settings; texts and the voice change). She breathes, blinks, looks around and has 18 acts (smile, wink, hop, hearts, stars, dance, twirl and more).
- Texts are short, in natural European Portuguese, with a big pool of lines for each situation (start, good move, curious, end, win, help, undo, thinking, times table) so they do not repeat. Human jokes are used only for affection.
- **No spoken voice.** Only text bubbles and synthesized sounds: 12 chirp kinds plus the egg crack and the rustle. Sounds are made on the spot, so they never repeat. A mute button sits next to Settings.
- When nobody touches the screen she chirps and thinks aloud only a few times, then goes quiet until the next touch. She stops singing alone after 90 seconds without touches.

## 9. Screens
**Layout.** A window is wide when it is at least 600 dp (logical px) across and at least 1.25 times wider than tall. Then the screen is split in two halves: the game or menu (at most 560 dp on Android, 440 px on Windows and web) in the half on the side of the hand the player uses, and the big cockatiel in the other half. On Home she can be played with as usual. In Play and Tabuada her bubble is under her. Other screens show her alone and a tap makes her react. The Wardrobe is centred and has no side. In a narrow window the old single centred column is used, and on Home the cockatiel and the buttons shrink to the height that is left.

Home, Levels, Games of a level (egg), Play, Win, Egg and hatch screens, Collection, Wardrobe, Tabuada, Help question, Settings, About, Parents gate and Parents menu (with Unlock everything), the full-screen present, and an update banner.

## 10. Settings
- Theme: automatic, light, dark, AMOLED.
- Language: automatic, Português (Portugal), English, Español, Français. Spanish and French live in their own packs (`levels/packs/lang-es.json`, `lang-fr.json`), copied to `common/resources/strings/<code>.json` and `phrases/<code>.json` by `tools/sync-lang.py <code>`. The flag accessory shows the flag of the chosen language.
- Cockatiel: girl or boy.
- Gentle hints from the cockatiel: on (default) or off. When on, if the player is slow, she sometimes says a light hint about the current game (random, 10 to 16 seconds apart, at most four in a row). Also used in Tabuada.
- Vibration: off, low, medium or high (default medium). Android and the browser on phones only (the row is hidden on Windows). It does not depend on mute. Only key moments buzz: each tap on an egg or a present (it follows the loudness of the shell or paper sound in steps of 20 ms: `Chirps.haptic` and `chirps::haptic`), three taps when the egg or present opens, a small tap for each correct step (the puzzle can still be solved), a longer buzz when the 24 is reached and at parties. The patterns and levels are pinned by the same numbers in both test suites. The browser can only switch on and off, so its levels differ only a little.
- Hand used to play: right (default) or left. Only changes a wide window (see section 9).
- Size: small, normal, large or huge. Android scales every dp by 0.85, 1, 1.15 or 1.3. Windows and web scale the whole picture the same way, but never so much that the layout no longer fits.
- Sounds on or off (also the mute button on Home).
- Daily update check on or off.
- About: version, licence, privacy note.

## 11. Parents
- Hidden menu: press and hold the Settings tile, then answer a small multiplication question.
- It holds: theme, show solutions, starting difficulty, erase progress.
- No ads, no accounts, no analytics. Progress is one local file with a backup copy.

## 12. Updates
Android and Windows check the latest release of this repository once a day (can be turned off). Android opens the download. Windows downloads the new file, checks its SHA-256 against `SHA256SUMS.txt` of the same release, swaps the file and restarts. Only links inside this repository are accepted. The browser version updates through its service worker. The Microsoft Store build never checks: the Store updates it.

## 13. Look
Square rounded tiles aligned to the width of the number grid, one font size for all choices, three themes, icons that move gently (disabled ones stay still). The Windows version draws its own title bar.

## 14. Privacy
Nothing is sent anywhere. The only network request is the update check, and it sends no data. The browser version keeps progress only in that browser. See `web/site/privacy.html`.

## 15. Not in the app
Ads, accounts, leaderboards, purchases, spoken voice, a report form, telemetry, downloaded content.

## Speech timing and context
- A line stays on screen `4.5 s + 0.09 s per character`, between 5.5 and 11 s. After a line, remarks about a move wait 7 s, and thoughts or hints come after 14 to 22 s of silence. A chirp always goes with a line.
- Category `Again` ("again") holds the lines said after undo or restart, so start lines are never said in the middle of a game.

## Size of the speech lists
- Every category has at least 143 parts (openers, middles and closers together) in Portuguese, English, Spanish and French. Categories with a single list (idea, Tabuada chat, Tabuada hint) have at least 143 lines. A test in both suites keeps this. New lines must fit a bubble (checked by the bubble-fit test) and must make sense where the category is used.
