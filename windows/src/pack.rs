//! Content packs: worlds, eggs, skins, tiers, perks, phrases and texts, all read from JSON.
use crate::engine::tier::Tier;
use serde_json::Value;

pub const MAX_PACK_BYTES: usize = 256 * 1024;

/// The base pack that ships inside the program.
pub const BASE_PACK: &str = include_str!("../../levels/packs/base.json");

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
