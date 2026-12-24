//! Content packs: worlds, eggs, skins, tiers, perks, phrases and texts, all read from JSON.
use crate::engine::tier::Tier;
use serde_json::Value;

pub const MAX_PACK_BYTES: usize = 256 * 1024;

/// The base pack that ships inside the program.
pub const BASE_PACK: &str = include_str!("../../levels/packs/base.json");

/// The language packs that ship inside the program. Each adds its own texts and phrases to the base pack.
pub const LANG_PACKS: [&str; 2] = [include_str!("../../levels/packs/lang-es.json"), include_str!("../../levels/packs/lang-fr.json")];

/// The languages the player can pick, after "Automatic": code and name in that language.
pub const LANGS: [(&str, &str); 4] = [("pt", "Português"), ("en", "English"), ("es", "Español"), ("fr", "Français")];

/// Reads pack text into JSON. Fails when the text is too big or the schema is not the known one.
pub fn parse(text: &str) -> Result<Value, String> {
    if text.len() > MAX_PACK_BYTES { return Err("pack is too large".into()); }
    let v: Value = serde_json::from_str(text).map_err(|e| format!("bad json: {e}"))?;
    if v["schema"].as_i64() != Some(1) { return Err("unknown schema".into()); }
    Ok(v)
}

/// The list of tiers in the pack. Entries that cannot be read are skipped.
pub fn tiers(pack: &Value) -> Vec<Tier> {
    pack["tiers"].as_array().map(|a| a.iter().filter_map(Tier::from_json).collect()).unwrap_or_default()
}
