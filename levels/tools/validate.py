#!/usr/bin/env python3
"""Checks every pack in levels/packs against the rules the apps enforce. Usage: python3 validate.py"""
import hashlib, json, re, sys, pathlib

ROOT = pathlib.Path(__file__).resolve().parent.parent
MAX_PACK = 256 * 1024
HEX = re.compile(r"^#[0-9A-Fa-f]{6}$")
errors = []

def err(pack, msg): errors.append(f"{pack}: {msg}")

def check(path):
    name = path.name
    if path.stat().st_size > MAX_PACK: err(name, "larger than 256 KB")
    p = json.loads(path.read_text(encoding="utf8"))
    for k in ("schema", "id", "version", "minApp", "engine"):
        if k not in p: err(name, f"missing {k}")
    if p.get("schema") != 1: err(name, "schema must be 1")
    skins = {s["id"] for s in p.get("skins", [])}
    if len(skins) != len(p.get("skins", [])): err(name, "duplicate skin id")
    for s in p.get("skins", []):
        for c in ("head", "crest", "cheek", "outline", "eye"):
            if c in s and not HEX.match(s[c]): err(name, f"skin {s['id']}: bad colour {c}")
        if s.get("mask") and not HEX.match(s["mask"]): err(name, f"skin {s['id']}: bad mask")
    langs = set(p.get("languages", {}))
    tier_ids = [t["id"] for t in p.get("tiers", [])]
    if len(tier_ids) != len(set(tier_ids)): err(name, "duplicate tier id")
    for t in p.get("tiers", []):
        if t["band"][0] > t["band"][1]: err(name, f"tier {t['id']}: band is backwards")
        if t["cards"][0] > t["cards"][1]: err(name, f"tier {t['id']}: cards range is backwards")
    for w in p.get("worlds", []):
        if "tier" in w and tier_ids and w["tier"] not in tier_ids and p["id"] == "base": err(name, f"world {w['id']}: unknown tier")
        for e in w["eggs"]:
            if e["skin"] not in skins and p["id"] == "base": err(name, f"world {w['id']}: unknown skin {e['skin']}")
        for l in langs:
            if l not in w["name"]: err(name, f"world {w['id']}: no {l} name")
    for s in p.get("skins", []):
        for l in langs:
            if l not in s["name"]: err(name, f"skin {s['id']}: no {l} name")
    for lang, sets in p.get("phrases", {}).items():
        for cat, ps in sets.items():
            for part in ("openers", "middles", "closers"):
                if not ps[part] and not (cat in ("tabchat", "idea", "tabhint") and part != "openers"): err(name, f"phrases {lang}/{cat}/{part} is empty")
    keys = None
    for lang, d in p.get("strings", {}).items():
        if keys is None: keys = set(d)
        elif set(d) != keys: err(name, f"strings {lang}: keys differ from the first language")
    text = path.read_text(encoding="utf8").lower()
    for bad in ("http://", "<script"):
        if bad in text: err(name, f"forbidden text: {bad}")
    return p

def main():
    index = json.loads((ROOT / "index.json").read_text(encoding="utf8"))
    listed = set()
    for e in index["packs"]:
        f = ROOT / e["file"]
        listed.add(f.name)
        digest = hashlib.sha256(f.read_bytes()).hexdigest()
        if digest != e["sha256"]: err(e["file"], f"sha256 in index.json is out of date (now {digest})")
        p = check(f)
        if p["version"] != e["version"]: err(e["file"], "version differs from index.json")
    for f in (ROOT / "packs").glob("*.json"):
        if f.name not in listed: err(f.name, "not listed in index.json")
    if errors:
        print("\n".join(errors)); sys.exit(1)
    print("all packs ok")

main()
