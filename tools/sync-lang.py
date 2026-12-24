#!/usr/bin/env python3
"""Copies the texts of a language pack (levels/packs/lang-<code>.json) to the files the Android app reads:
common/resources/strings/<code>.json and common/resources/phrases/<code>.json. Usage: python3 tools/sync-lang.py es"""
import hashlib, json, pathlib, re, sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
code = sys.argv[1]
pack = json.loads((ROOT / f"levels/packs/lang-{code}.json").read_text(encoding="utf8"))
strings = pack["strings"][code]
(ROOT / f"common/resources/strings/{code}.json").write_text(json.dumps(strings, indent=1, ensure_ascii=False) + "\n", encoding="utf8")
(ROOT / f"common/resources/phrases/{code}.json").write_text(json.dumps(pack["phrases"][code], ensure_ascii=False, separators=(",", ":")), encoding="utf8")
print(code, len(strings), "strings,", sum(len(v) for c in pack["phrases"][code].values() for v in c.values()), "phrase parts")
