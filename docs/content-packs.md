# Content packs

Worlds, eggs, skins, tiers, phrases and texts are data, not code. The format is described by `levels/schema/pack.schema.json` (schema 1) and explained in `levels/README.md`.

## How it is used today
- The base pack `levels/packs/base.json` is bundled inside the Windows and browser program.
- The Android app keeps the same data in Kotlin (`Skins.kt`, `Worlds.kt`, `Phrases.kt`) and in `common/resources/strings/`.
- The apps do not download packs. The only network use is the daily check for a newer app version.
- Tests keep both sides equal: `pack_texts_equal_the_android_string_files`, the puzzle vectors and the pinned sound lengths (see `docs/testing.md`).

## Pack format (schema 1)
```json
{
  "schema": 1, "id": "base", "version": "1.0.0", "minApp": "0.9.0", "engine": 1,
  "tiers":   [{ "id": 1, "ops": ["add", "sub"], "cards": [1, 12], "band": [0, 7] }],
  "skins":   [{ "id": "lutina", "name": {"pt": "Lutina", "en": "Lutino"}, "head": "#F7DC4F", "metal": false }],
  "worlds":  [{ "id": "w1", "tier": 1, "name": {"pt": "Primeiras Penas", "en": "First Feathers"}, "eggs": [{ "skin": "cinzenta", "games": 6 }] }],
  "phrases": { "pt": { "win": { "openers": ["Parabéns!"], "middles": ["..."], "closers": ["..."] } } },
  "strings": { "pt": { "key": "texto" }, "en": { "key": "text" } }
}
```
- Every text is a map from language code to text. A missing language falls back to English.
- A tier is only a set of rules and a score band. Puzzles are always made by the generator, never stored.
- Seeds, eggs and levels: a game gives up to 3 seeds, an egg (a level in the app) holds 6 games (12 for the metal ones), and a world (a group of levels with one difficulty step) has one egg for each cockatiel skin of its tier.

## Language packs

A language other than Portuguese and English lives in its own pack, `levels/packs/lang-<code>.json` (it has `languages`, `strings` and `phrases` for that code only). The Windows and web apps merge it with the base pack when they start; a missing text falls back to English. For Android run `python3 tools/sync-lang.py <code>`: it copies the texts to `common/resources/strings/<code>.json` and `common/resources/phrases/<code>.json`. Add the pack to `levels/index.json` and run `python3 levels/tools/validate.py`. Rules: the same text keys as Portuguese, at least 143 phrase parts in every category, and every phrase must fit in a speech bubble (a test checks it).
