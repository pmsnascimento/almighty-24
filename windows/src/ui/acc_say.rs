//! What the cockatiel says when something is put on, taken off, or everything is taken off.
//!
//! There are dozens of lines for each accessory: general lines, lines for the place of the body (head, face, neck, wing),
//! lines for its season and its own line. The name of the accessory is put into the line, with the right little word in
//! Portuguese (o, a, os, as). The same lines and rules are used in the Android app (`AccSay.kt`).

use super::acc;
use crate::engine::rng::Rng;
use std::cell::RefCell;

/// How many general lines, place lines, season lines, take-off lines, place take-off lines and take-all-off lines exist.
pub const WEAR: usize = 36;
pub const WEAR_SLOT: usize = 12;
pub const WEAR_SEASON: usize = 4;
pub const OFF: usize = 30;
pub const OFF_SLOT: usize = 6;
pub const OFF_ALL: usize = 40;
const SLOT_KEY: [&str; 4] = ["h", "f", "n", "w"];
/// English first words that keep their capital letter.
const KEEP: [&str; 9] = ["Santa", "Christmas", "Carnival", "Easter", "St", "King's", "Dad's", "Cupid's", "New"];

thread_local! { static RECENT: RefCell<Vec<String>> = RefCell::new(Vec::new()); }

/// Keys of every wear line for this accessory.
pub fn wear_keys(id: u8) -> Vec<String> {
    let slot = acc::slot_of(id).map_or(0, |s| s.index());
    let mut v: Vec<String> = (1..=WEAR).map(|i| format!("wsay_{i}")).collect();
    v.extend((1..=WEAR_SLOT).map(|i| format!("wsay_{}_{i}", SLOT_KEY[slot])));
    if let Some(sea) = acc::season_of(id) { v.extend((1..=WEAR_SEASON).map(|i| format!("wsay_s_{sea}_{i}"))); }
    v.push(format!("acc_say_{id}"));
    v
}
/// Keys of every take-off line for this accessory.
pub fn off_keys(id: u8) -> Vec<String> {
    let slot = acc::slot_of(id).map_or(0, |s| s.index());
    let mut v: Vec<String> = (1..=OFF).map(|i| format!("osay_{i}")).collect();
    v.extend((1..=OFF_SLOT).map(|i| format!("osay_{}_{i}", SLOT_KEY[slot])));
    v
}
/// Keys of every take-all-off line.
pub fn off_all_keys() -> Vec<String> { (1..=OFF_ALL).map(|i| format!("oall_{i}")).collect() }

/// A line for putting an accessory on. `text` finds a text by its key.
pub fn wear(text: &dyn Fn(&str) -> String, lang: &str, id: u8, male: bool, rng: &mut Rng) -> String { say(text, lang, &wear_keys(id), id, male, rng) }
/// A line for taking an accessory off.
pub fn off(text: &dyn Fn(&str) -> String, lang: &str, id: u8, male: bool, rng: &mut Rng) -> String { say(text, lang, &off_keys(id), id, male, rng) }
/// A line for taking everything off.
pub fn off_all(text: &dyn Fn(&str) -> String, lang: &str, male: bool, rng: &mut Rng) -> String { say(text, lang, &off_all_keys(), 0, male, rng) }

fn say(text: &dyn Fn(&str) -> String, lang: &str, keys: &[String], id: u8, male: bool, rng: &mut Rng) -> String {
    let key = RECENT.with(|r| {
        let mut r = r.borrow_mut();
        let fresh: Vec<&String> = keys.iter().filter(|k| !r.contains(k)).collect();
        let pool: Vec<&String> = if fresh.is_empty() { keys.iter().collect() } else { fresh };
        let k = pool[rng.below(pool.len() as i64) as usize].clone();
        r.push(k.clone()); if r.len() > 10 { r.remove(0); }
        k
    });
    let line = fill(text, lang, &text(&key), id);
    if male && lang == "pt" { crate::content::masculine(&line) } else { line }
}

fn upper_first(s: &str) -> String { let mut c = s.chars(); c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str()) }
fn lower_first(s: &str) -> String { let mut c = s.chars(); c.next().map_or(String::new(), |f| f.to_lowercase().collect::<String>() + c.as_str()) }

/// The name of the accessory with its little word: "o gorro de Natal", or "the Santa hat".
pub fn fill(text: &dyn Fn(&str) -> String, lang: &str, line: &str, id: u8) -> String {
    if id == 0 || !line.contains('{') { return line.to_string(); }
    let raw = text(&format!("acc_{id}"));
    let first = raw.split(' ').next().unwrap_or("");
    let name = if lang != "en" || !KEEP.contains(&first) { lower_first(&raw) } else { raw.clone() };
    let (o, d, n) = if lang == "pt" {
        match text(&format!("acc_g_{id}")).as_str() { "f" => ("a", "da", "na"), "mp" => ("os", "dos", "nos"), "fp" => ("as", "das", "nas"), _ => ("o", "do", "no") }
    } else if lang == "es" {
        match text(&format!("acc_g_{id}")).as_str() { "f" => ("la", "de la", "en la"), "mp" => ("los", "de los", "en los"), "fp" => ("las", "de las", "en las"), _ => ("el", "del", "en el") }
    } else if lang == "fr" {
        // "le", "la", "l'" before a vowel or a mute h, "les" for plurals.
        let g = text(&format!("acc_g_{id}"));
        let vowel = name.chars().next().map_or(false, |c| "aeiouyàâäéèêëîïôöûüœh".contains(c)) && !name.starts_with("haut") && !name.starts_with("houx");
        match g.as_str() {
            "mp" | "fp" => ("les", "des", "dans les"),
            _ if vowel => ("l'", "de l'", "dans l'"),
            "f" => ("la", "de la", "dans la"),
            _ => ("le", "du", "dans le"),
        }
    } else { ("the", "the", "the") };
    let join = |a: &str| if a.ends_with('\'') { format!("{a}{name}") } else { format!("{a} {name}") };
    let one = join(o);
    line.replace("{O}", &upper_first(&one)).replace("{o}", &one).replace("{do}", &join(d)).replace("{no}", &join(n))
}
