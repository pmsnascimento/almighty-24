//! Everything the game shows or plays with, read from the content packs.
use crate::engine::rng::Rng;
use crate::engine::tier::Tier;
use crate::pack;
use serde_json::Value;
use std::collections::HashMap;

pub type Rgb = [u8; 3];

/// One cockatiel look: its names and colors.
#[derive(Clone, Debug)]
pub struct Skin {
    pub id: String,
    pub names: HashMap<String, String>,
    pub head: Rgb,
    pub crest: Rgb,
    pub mask: Option<Rgb>,
    pub cheek: Rgb,
    pub outline: Rgb,
    pub eye: Rgb,
    pub metal: bool,
}

/// An egg: the cockatiel inside and how many games fill it.
#[derive(Clone, Debug)]
pub struct EggDef { pub skin: String, pub games: usize }

/// A world is one tier with a list of eggs.
#[derive(Clone, Debug)]
pub struct World { pub id: String, pub tier: i64, pub names: HashMap<String, String>, pub eggs: Vec<EggDef> }

/// Counting games and eggs in a world.
impl World {
    /// The number of games in the whole world.
    pub fn games(&self) -> usize { self.eggs.iter().map(|e| e.games).sum() }
    /// Index of the egg that holds this game (levels start at 1).
    pub fn egg_of(&self, level: usize) -> usize {
        let mut left = level;
        for (i, e) in self.eggs.iter().enumerate() { if left <= e.games { return i; } left -= e.games; }
        self.eggs.len() - 1
    }
    /// Number of the first game of an egg (games start at 1).
    pub fn first_level(&self, egg: usize) -> usize { self.eggs.iter().take(egg).map(|e| e.games).sum::<usize>() + 1 }
}

/// The kinds of phrases the cockatiel can say.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Cat { Start, Good, Curious, End, Win, Help, Undo, Think, TabStart, TabGood, TabBad, TabStreak, TabThink, TabChat, TabMilestone, Idea, TabHint, Nudge, Again }

/// Names and the full list of phrase kinds.
impl Cat {
    /// The name of the kind as written in the pack file.
    fn key(self) -> &'static str {
        match self { Cat::Start => "start", Cat::Good => "good", Cat::Curious => "curious", Cat::End => "end", Cat::Win => "win", Cat::Help => "help", Cat::Undo => "undo", Cat::Think => "think",
            Cat::TabStart => "tabstart", Cat::TabGood => "tabgood", Cat::TabBad => "tabbad", Cat::TabStreak => "tabstreak", Cat::TabThink => "tabthink", Cat::TabChat => "tabchat", Cat::TabMilestone => "tabmilestone", Cat::Idea => "idea", Cat::TabHint => "tabhint", Cat::Nudge => "nudge", Cat::Again => "again" }
    }
    pub const ALL: [Cat; 19] = [Cat::Start, Cat::Good, Cat::Curious, Cat::End, Cat::Win, Cat::Help, Cat::Undo, Cat::Think, Cat::TabStart, Cat::TabGood, Cat::TabBad, Cat::TabStreak, Cat::TabThink, Cat::TabChat, Cat::TabMilestone, Cat::Idea, Cat::TabHint, Cat::Nudge, Cat::Again];
}

/// A phrase built from three lists. Any opener, middle and closer can be joined.
#[derive(Clone, Debug, Default)]
pub struct Parts { pub openers: Vec<String>, pub middles: Vec<String>, pub closers: Vec<String> }

/// Counting and building phrases.
impl Parts {
    /// How many different phrases the three lists can make.
    pub fn size(&self) -> usize { self.openers.len() * self.middles.len().max(1) * self.closers.len().max(1) }
    /// Builds phrase number i by choosing one part from each list, then cleans the spaces.
    pub fn at(&self, i: usize) -> String {
        let (o, m) = (self.openers.len(), self.middles.len().max(1));
        let mid = if self.middles.is_empty() { "" } else { &self.middles[(i / o) % m] };
        let clo = if self.closers.is_empty() { "" } else { &self.closers[(i / (o * m)) % self.closers.len()] };
        format!("{} {} {}", self.openers[i % o], mid, clo).split_whitespace().collect::<Vec<_>>().join(" ")
    }
}

/// A reward with an id, a kind, a value and the egg it belongs to (if any).
#[derive(Clone, Debug)]
pub struct Perk { pub id: String, pub kind: String, pub value: i64, pub egg: Option<String> }

/// All the game content after the packs are joined.
pub struct Content {
    pub default_skin: String,
    pub seeds_per_game: usize,
    pub languages: Vec<(String, String)>,
    pub tiers: Vec<Tier>,
    pub skins: Vec<Skin>,
    pub worlds: Vec<World>,
    pub perks: Vec<Perk>,
    phrases: HashMap<String, HashMap<Cat, Parts>>,
    strings: HashMap<String, HashMap<String, String>>,
}

/// Reads a color written as "#rrggbb". Returns None when the text is not valid.
fn rgb(v: &Value) -> Option<Rgb> {
    let s = v.as_str()?.strip_prefix('#')?;
    if s.len() != 6 { return None; }
    Some([u8::from_str_radix(&s[0..2], 16).ok()?, u8::from_str_radix(&s[2..4], 16).ok()?, u8::from_str_radix(&s[4..6], 16).ok()?])
}

/// Reads a JSON object of texts, one per language.
fn text_map(v: &Value) -> HashMap<String, String> {
    v.as_object().map(|o| o.iter().filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_string()))).collect()).unwrap_or_default()
}

/// Reads a JSON list of texts. Items that are not texts are skipped.
fn list(v: &Value) -> Vec<String> { v.as_array().map(|a| a.iter().filter_map(|s| s.as_str().map(String::from)).collect()).unwrap_or_default() }

/// Building the content and looking things up in it.
impl Content {
    /// The base pack that ships in the program.
    pub fn base() -> Content { {
        let mut packs = vec![pack::parse(pack::BASE_PACK).expect("base pack")];
        for p in pack::LANG_PACKS { packs.push(pack::parse(p).expect("language pack")); }
        Content::from_packs(&packs)
    } }

    /// Packs are added in order. The first one is the base. Later packs only add: a skin, world, tier or perk
    /// with a known id is skipped, new texts and phrases are merged.
    pub fn from_packs(packs: &[Value]) -> Content {
        let mut c = Content { default_skin: "lutina".into(), seeds_per_game: 3, languages: vec![], tiers: vec![], skins: vec![], worlds: vec![], perks: vec![], phrases: HashMap::new(), strings: HashMap::new() };
        for (n, p) in packs.iter().enumerate() {
            if n == 0 {
                if let Some(d) = p["defaultSkin"].as_str() { c.default_skin = d.to_string(); }
                c.seeds_per_game = p["seedsPerGame"].as_u64().unwrap_or(3) as usize;
            }
            if let Some(o) = p["languages"].as_object() {
                for (k, v) in o { if !c.languages.iter().any(|(l, _)| l == k) { c.languages.push((k.clone(), v.as_str().unwrap_or(k).to_string())); } }
            }
            for t in pack::tiers(p) { if !c.tiers.iter().any(|x| x.id == t.id) { c.tiers.push(t); } }
            for s in p["skins"].as_array().into_iter().flatten() {
                let (Some(id), Some(head), Some(crest), Some(cheek)) = (s["id"].as_str(), rgb(&s["head"]), rgb(&s["crest"]), rgb(&s["cheek"])) else { continue };
                if c.skins.iter().any(|x| x.id == id) { continue; }
                c.skins.push(Skin { id: id.into(), names: text_map(&s["name"]), head, crest, mask: rgb(&s["mask"]), cheek, outline: rgb(&s["outline"]).unwrap_or([0x7A, 0x5A, 0x3A]), eye: rgb(&s["eye"]).unwrap_or([0x3A, 0x1F, 0x1E]), metal: s["metal"].as_bool().unwrap_or(false) });
            }
            for w in p["worlds"].as_array().into_iter().flatten() {
                let (Some(id), Some(tier)) = (w["id"].as_str(), w["tier"].as_i64()) else { continue };
                if c.worlds.iter().any(|x| x.id == id) { continue; }
                let eggs: Vec<EggDef> = w["eggs"].as_array().into_iter().flatten().filter_map(|e| Some(EggDef { skin: e["skin"].as_str()?.into(), games: e["games"].as_u64()? as usize })).collect();
                if !eggs.is_empty() { c.worlds.push(World { id: id.into(), tier, names: text_map(&w["name"]), eggs }); }
            }
            for k in p["perks"].as_array().into_iter().flatten() {
                let (Some(id), Some(kind)) = (k["id"].as_str(), k["kind"].as_str()) else { continue };
                if !c.perks.iter().any(|x| x.id == id) { c.perks.push(Perk { id: id.into(), kind: kind.into(), value: k["value"].as_i64().unwrap_or(1), egg: k["unlock"]["egg"].as_str().map(String::from) }); }
            }
            for (lang, cats) in p["phrases"].as_object().into_iter().flatten() {
                for cat in Cat::ALL {
                    let s = &cats[cat.key()];
                    if s.is_null() { continue; }
                    c.phrases.entry(lang.clone()).or_default().entry(cat).or_insert_with(|| Parts { openers: list(&s["openers"]), middles: list(&s["middles"]), closers: list(&s["closers"]) });
                }
            }
            for (lang, d) in p["strings"].as_object().into_iter().flatten() {
                let m = c.strings.entry(lang.clone()).or_default();
                for (k, v) in text_map(d) { m.entry(k).or_insert(v); }
            }
        }
        c
    }

    /// Finds a cockatiel look by id. The first one is used when the id is not known.
    pub fn skin(&self, id: &str) -> &Skin { self.skins.iter().find(|s| s.id == id).unwrap_or(&self.skins[0]) }
    /// Finds the world of a tier. The first world is used when there is none.
    pub fn world_of_tier(&self, tier: i64) -> &World { self.worlds.iter().find(|w| w.tier == tier).unwrap_or(&self.worlds[0]) }
    /// Number of an egg in the whole list of levels, from 1.
    pub fn egg_number(&self, tier: i64, egg: usize) -> usize {
        self.worlds.iter().filter(|w| w.tier < tier).map(|w| w.eggs.len()).sum::<usize>() + egg + 1
    }
    /// Level number of the egg that holds this skin, or 0 for the first cockatiel.
    pub fn number_of_skin(&self, id: &str) -> usize {
        self.worlds.iter().find_map(|w| w.eggs.iter().position(|e| e.skin == id).map(|i| self.egg_number(w.tier, i))).unwrap_or(0)
    }
    /// The number of tiers.
    pub fn tier_count(&self) -> i64 { self.tiers.len() as i64 }

    /// Text for a key. A missing key falls back to English, then to the key. `%1$d` and `%1$s` are replaced by the arguments.
    pub fn text(&self, lang: &str, key: &str, args: &[&str]) -> String {
        let s = self.strings.get(lang).and_then(|m| m.get(key)).or_else(|| self.strings.get("en").and_then(|m| m.get(key))).cloned().unwrap_or_else(|| key.to_string());
        fill(&s, args)
    }

    /// Picks the name in this language, or in English when it is missing.
    pub fn name(&self, names: &HashMap<String, String>, lang: &str) -> String {
        names.get(lang).or_else(|| names.get("en")).cloned().unwrap_or_default()
    }

    /// The phrase lists for a language and kind, with English as the fallback.
    pub(crate) fn parts(&self, lang: &str, cat: Cat) -> Option<&Parts> {
        self.phrases.get(lang).and_then(|m| m.get(&cat)).or_else(|| self.phrases.get("en").and_then(|m| m.get(&cat)))
    }

    /// How many different phrases exist in this language.
    pub fn phrase_count(&self, lang: &str) -> usize {
        Cat::ALL.iter().filter_map(|c| self.parts(lang, *c)).map(|p| p.size()).sum()
    }

    /// Only the short exclamation of a category, for places where the whole sentence would not fit.
    pub fn opener(&self, lang: &str, cat: Cat, rnd: &mut Rng) -> String {
        match self.parts(lang, cat) { Some(p) if !p.openers.is_empty() => p.openers[rnd.below(p.openers.len() as i64) as usize].clone(), _ => String::new() }
    }

    /// A message for the situation. `arg` is the operation name for the help message.
    pub fn say(&self, lang: &str, cat: Cat, arg: &str, rnd: &mut Rng, recent: &mut Vec<(Cat, usize)>, male: bool) -> String {
        let Some(p) = self.parts(lang, cat) else { return String::new() };
        let n = p.size();
        if n == 0 { return String::new(); }
        let mut i;
        loop { i = rnd.below(n as i64) as usize; if !(recent.contains(&(cat, i)) && n > 8) { break; } }
        recent.push((cat, i));
        if recent.len() > 12 { recent.remove(0); }
        let text = p.at(i).replace("{op}", arg);
        if male && lang == "pt" { masculine(&text) } else { text }
    }
}

/// The words a girl cockatiel says about herself, in their boy form (European Portuguese).
const MASCULINE: [(&str, &str); 7] = [
    ("orgulhosa", "orgulhoso"), ("curiosa", "curioso"), ("Pronta para", "Pronto para"), ("estou pronta", "estou pronto"), ("toda contente", "todo contente"),
    ("A caturra mais feliz", "O caturro mais feliz"), ("Até a caturra", "Até o caturro"),
];

/// Changes feminine words in a text to the masculine form, for the boy cockatiel.
pub fn masculine(text: &str) -> String {
    let mut s = text.to_string();
    for (f, m) in MASCULINE { s = s.replace(f, m); }
    s
}

/// Puts the arguments into the text where it has markers like %1$d or %2$s.
fn fill(s: &str, args: &[&str]) -> String {
    let mut out = String::new();
    let b: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < b.len() {
        if b[i] == '%' && i + 3 < b.len() + 1 && b.get(i + 1).map_or(false, |c| c.is_ascii_digit()) && b.get(i + 2) == Some(&'$') && matches!(b.get(i + 3), Some('d') | Some('s')) {
            let n = b[i + 1].to_digit(10).unwrap() as usize;
            out.push_str(args.get(n.wrapping_sub(1)).copied().unwrap_or(""));
            i += 4;
        } else { out.push(b[i]); i += 1; }
    }
    out
}
