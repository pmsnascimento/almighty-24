# Content pack

`packs/base.json` holds the content that Windows and the browser read at start: difficulty tiers, cockatiel skins, worlds and eggs, chirp phrases and interface texts in Portuguese and English. It is bundled inside the program. The Android app keeps the same content in Kotlin code and in `common/resources/strings/`; tests check that both sides agree.

## Files
- `index.json`: pack id, version, minimum app version and SHA-256.
- `packs/base.json`: the pack. At most 256 KB.
- `schema/pack.schema.json`: the format (schema 1).
- `tools/validate.py`: checks the schema, the text lengths and the SHA-256. Run it after every edit of the pack.
- `tests/vectors.json`: puzzles, solver counts and times-table questions made by the Kotlin code. The Rust tests must give the same results.

## Change a text or a phrase
1. Edit `packs/base.json` (and the matching file in `common/resources/strings/` for interface texts, or `Phrases.kt` for phrases).
2. Raise the pack `version` and update the SHA-256 in `index.json` (`validate.py` prints the right value).
3. Run `python3 tools/validate.py`, then `sh tools/test-all.sh`.

Rules: plain text, at most 200 characters, European Portuguese for `pt`. A pack never holds links, images or code.
