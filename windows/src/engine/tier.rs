//! Rules of one difficulty tier. They come from the content pack.
use super::expr::Op;
use serde_json::Value;

/// The rules of one tier: which operations, the card range, what is allowed and the difficulty band.
#[derive(Clone, Debug)]
pub struct Tier {
    pub id: i64,
    pub ops: Vec<Op>,
    pub min_card: i64,
    pub max_card: i64,
    pub allow_negative: bool,
    pub allow_fraction: bool,
    pub allow_pair_shape: bool,
    pub min_solutions: usize,
    pub score_min: i32,
    pub score_max: i32,
    /// Rare, hard puzzles: random cards are rated and kept when they fall in the band.
    pub sampled: bool,
}

/// Reading a tier from a pack.
impl Tier {
    /// Reads a tier from JSON. Returns None when a needed field is missing.
    pub fn from_json(v: &Value) -> Option<Tier> {
        let ops: Vec<Op> = v["ops"].as_array()?.iter().filter_map(|o| Op::from_name(o.as_str()?)).collect();
        if ops.is_empty() { return None; }
        let cards = v["cards"].as_array()?;
        let band = v["band"].as_array()?;
        Some(Tier {
            id: v["id"].as_i64()?,
            ops,
            min_card: cards.first()?.as_i64()?,
            max_card: cards.get(1)?.as_i64()?,
            allow_negative: v["negative"].as_bool().unwrap_or(false),
            allow_fraction: v["fraction"].as_bool().unwrap_or(false),
            allow_pair_shape: v["pairShape"].as_bool().unwrap_or(false),
            min_solutions: v["minSolutions"].as_u64().unwrap_or(1) as usize,
            score_min: band.first()?.as_i64()? as i32,
            score_max: band.get(1)?.as_i64()? as i32,
            sampled: v["sampled"].as_bool().unwrap_or(false),
        })
    }
}
