//! Saved state. Written atomically with a .bak copy; a corrupt file is restored from the copy.
use crate::content::{Content, Skin};
use serde_json::{json, Map, Value};
use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

const OPEN_PERCENT: i64 = 90;

/// Everything the game remembers about the player: seeds, cockatiels, accessories and settings.
/// /// It saves itself to a file after each change.
pub struct Progress {
    file: PathBuf,
    bak: PathBuf,
    seeds: HashMap<String, i64>,
    /// 0 follow the system, 1 light, 2 dark, 3 AMOLED.
    pub theme: u8,
    pub show_solutions: bool,
    /// 0 follow the system, 1 Portuguese (Portugal), 2 English.
    pub language: u8,
    pub start_tier: i64,
    /// Look for new versions in the background (once a day).
    pub auto_update: bool,
    /// Sounds off.
    pub muted: bool,
    /// A boy cockatiel instead of a girl: other words in the texts and a lower voice.
    pub male: bool,
    /// True when the games and menus go on the left in a wide window.
    pub left_handed: bool,
    /// True when the cockatiel may give gentle hints on her own while the player is slow.
    pub indirect_help: bool,
    /// Vibration level: 0 off, 1 low, 2 medium, 3 high (phones only).
    pub haptics: u8,
    /// The size of everything: 0 small, 1 normal, 2 large, 3 huge.
    pub ui_size: u8,
    /// True after "unlock all" in the parents menu: everything is owned and every season is open.
    pub unlocked: bool,
    /// The accessories she owns (ids from 1) and the one she wears (0 is none).
    acc_owned: BTreeSet<u8>,
    /// Presents that were won but not opened yet. They wait in the accessories list.
    gifts_pending: BTreeSet<u8>,
    /// What each cockatiel wears: head, face, neck, wing (0 is nothing), by skin id.
    outfits: std::collections::BTreeMap<String, [u8; 4]>,
    /// Unix seconds of the last check.
    pub last_check: u64,
    owned: BTreeSet<String>,
    hatched: BTreeSet<String>,
    pub selected_skin: String,
    pub answered: u32,
    pub correct: u32,
    default_skin: String,
    /// The most seeds one game can give. Saved numbers above it (a changed file) are brought back to it.
    seeds_cap: i64,
    /// In the browser the page keeps the data: the text to store waits here until the page takes it.
    mem: bool,
    dirty: std::cell::RefCell<Option<String>>,
}

/// Reading, changing and saving the player progress.
impl Progress {
    /// Loads the progress from the folder, or starts new when there is nothing valid to read.
    pub fn open(dir: &Path, content: &Content) -> Progress {
        let mut p = Self::blank(dir, content);
        p.load();
        p
    }

    /// A new progress with default settings and only the first cockatiel.
    fn blank(dir: &Path, content: &Content) -> Progress {
        let mut p = Progress {
            file: dir.join("progress.json"), bak: dir.join("progress.json.bak"), seeds: HashMap::new(), theme: 0, show_solutions: false, language: 0,
            start_tier: 1, auto_update: true, muted: false, male: false, left_handed: false, indirect_help: true, haptics: 2, ui_size: 1, unlocked: false, acc_owned: BTreeSet::new(), gifts_pending: BTreeSet::new(), outfits: Default::default(), last_check: 0, owned: BTreeSet::new(), hatched: BTreeSet::new(), selected_skin: content.default_skin.clone(), answered: 0, correct: 0, default_skin: content.default_skin.clone(), seeds_cap: content.seeds_per_game as i64, mem: false, dirty: std::cell::RefCell::new(None),
        };
        p.owned.insert(p.default_skin.clone());
        p
    }

    /// Progress kept by the page (the browser version): starts from the stored text, if any.
    pub fn open_mem(stored: Option<&str>, content: &Content) -> Progress {
        let mut p = Self::blank(Path::new(""), content);
        p.mem = true;
        if let Some(t) = stored { p.apply(t); }
        p
    }

    /// The text to store, when something changed since the last call.
    pub fn take_dirty(&self) -> Option<String> { self.dirty.borrow_mut().take() }

    /// Seeds earned in one game (0 when it was never played).
    pub fn seeds_for(&self, tier: i64, level: usize) -> i64 { *self.seeds.get(&format!("{tier}-{level}")).unwrap_or(&0) }
    /// All seeds earned in every game.
    pub fn total_seeds(&self) -> i64 { self.seeds.values().sum() }

    /// The game numbers (levels) that belong to one egg.
    fn egg_range(c: &Content, tier: i64, egg: usize) -> std::ops::Range<usize> {
        let w = c.world_of_tier(tier);
        let first = w.first_level(egg);
        first..first + w.eggs[egg].games
    }
    /// Seeds earned in a whole world.
    pub fn world_seeds(&self, c: &Content, tier: i64) -> i64 { (1..=c.world_of_tier(tier).games()).map(|l| self.seeds_for(tier, l)).sum() }
    /// Seeds earned in the games of one egg.
    pub fn egg_seeds(&self, c: &Content, tier: i64, egg: usize) -> i64 { Self::egg_range(c, tier, egg).map(|l| self.seeds_for(tier, l)).sum() }
    /// The most seeds the games of one egg can give.
    pub fn egg_max_seeds(&self, c: &Content, tier: i64, egg: usize) -> i64 { Self::egg_range(c, tier, egg).len() as i64 * c.seeds_per_game as i64 }
    /// True when every game of the egg was won at least once, with any number of seeds.
    pub fn egg_full(&self, c: &Content, tier: i64, egg: usize) -> bool { Self::egg_range(c, tier, egg).all(|l| self.seeds_for(tier, l) > 0) }
    /// True when the cockatiel of this egg has already hatched.
    pub fn egg_hatched(&self, tier: i64, egg: usize) -> bool { self.hatched.contains(&format!("{tier}-{egg}")) }
    /// True when every egg of the world is full.
    pub fn world_done(&self, c: &Content, tier: i64) -> bool { (0..c.world_of_tier(tier).eggs.len()).all(|e| self.egg_full(c, tier, e)) }

    /// How full the egg is, from 0 to 100.
    pub fn egg_percent(&self, c: &Content, tier: i64, egg: usize) -> i64 { self.egg_seeds(c, tier, egg) * 100 / self.egg_max_seeds(c, tier, egg) }

    /// An egg opens when the one before it has 90% of its seeds. The cockatiel only hatches at 100%.
    pub fn egg_open(&self, c: &Content, tier: i64, egg: usize) -> bool {
        if tier < self.start_tier || (tier == self.start_tier && egg == 0) { return true; }
        if egg > 0 { return self.egg_percent(c, tier, egg - 1) >= OPEN_PERCENT; }
        tier <= 1 || self.egg_percent(c, tier - 1, c.world_of_tier(tier - 1).eggs.len() - 1) >= OPEN_PERCENT
    }
    /// A world is open when its first egg is open.
    pub fn world_open(&self, c: &Content, tier: i64) -> bool { self.egg_open(c, tier, 0) }
    /// A game is open when its egg is open and the game before it has at least one seed.
    pub fn level_open(&self, c: &Content, tier: i64, level: usize) -> bool {
        let w = c.world_of_tier(tier);
        let egg = w.egg_of(level);
        self.egg_open(c, tier, egg) && (level == w.first_level(egg) || self.seeds_for(tier, level - 1) > 0 || tier < self.start_tier)
    }
    /// True when the player owns this cockatiel.
    pub fn owns(&self, id: &str) -> bool { self.owned.contains(id) }

    /// True when the egg is full but still closed. It stays so until the player opens it, even after leaving the game.
    pub fn egg_pending(&self, c: &Content, tier: i64, egg: usize) -> bool { self.egg_full(c, tier, egg) && !self.egg_hatched(tier, egg) }

    /// The cockatiel waiting in the full egg of this game, when that egg was not opened yet.
    pub fn pending_egg(&self, c: &Content, tier: i64, level: usize) -> Option<Skin> {
        let w = c.world_of_tier(tier);
        let egg = w.egg_of(level);
        if self.egg_pending(c, tier, egg) { Some(c.skin(&w.eggs[egg].skin).clone()) } else { None }
    }

    /// Opens the egg that holds this game: its cockatiel is owned from now on. Returns None when it is not full or was opened before.
    pub fn claim_egg(&mut self, c: &Content, tier: i64, level: usize) -> Option<Skin> {
        let egg = c.world_of_tier(tier).egg_of(level);
        self.hatch_egg(c, tier, egg)
    }

    /// Opens a full egg by its number.
    pub fn hatch_egg(&mut self, c: &Content, tier: i64, egg: usize) -> Option<Skin> {
        let w = c.world_of_tier(tier);
        if !self.egg_pending(c, tier, egg) { return None; }
        let skin = c.skin(&w.eggs[egg].skin).clone();
        self.owned.insert(skin.id.clone());
        self.hatched.insert(format!("{tier}-{egg}"));
        self.save();
        Some(skin)
    }

    /// Perk value of one kind, summed over the perks the player has unlocked.
    pub fn perk_total(&self, c: &Content, kind: &str) -> i64 {
        c.perks.iter().filter(|p| p.kind == kind).filter(|p| match &p.egg {
            None => true,
            Some(e) => e.split_once('e').map_or(false, |(w, n)| {
                let tier = c.worlds.iter().find(|x| x.id == w).map(|x| x.tier);
                tier.map_or(false, |t| n.parse::<usize>().map_or(false, |n| n >= 1 && self.egg_hatched(t, n - 1)))
            }),
        }).map(|p| p.value).sum()
    }

    /// Chooses the cockatiel that is the mascot. Cockatiels the player does not own are ignored.
    pub fn select(&mut self, id: &str) { if self.owned.contains(id) { self.selected_skin = id.into(); self.save(); } }
    /// Keeps the best seed count of a game. The count is limited to the maximum per game.
    pub fn finish_level(&mut self, tier: i64, level: usize, earned: i64) {
        let earned = earned.clamp(0, self.seeds_cap);
        let e = self.seeds.entry(format!("{tier}-{level}")).or_insert(0);
        if earned > *e { *e = earned; }
        self.save();
    }
    /// Counts one answer, and one more correct answer when it was right.
    pub fn record_answer(&mut self, right: bool) { self.answered += 1; if right { self.correct += 1; } self.save(); }
    /// Sets the language: 0 system, then the languages in `pack::LANGS` from 1.
    pub fn set_language(&mut self, l: u8) { self.language = l.min(crate::pack::LANGS.len() as u8); self.save(); }
    /// Sets the theme: 0 system, 1 light, 2 dark, 3 AMOLED.
    pub fn set_theme(&mut self, t: u8) { self.theme = t.min(3); self.save(); }
    /// Turns the "show solutions" setting on or off.
    pub fn set_show_solutions(&mut self, on: bool) { self.show_solutions = on; self.save(); }
    /// Turns all sounds off or on.
    pub fn set_muted(&mut self, on: bool) { self.muted = on; self.save(); }
    /// Chooses a boy or a girl cockatiel.
    pub fn set_male(&mut self, on: bool) { self.male = on; self.save(); }
    /// Chooses which side the games and menus use in a wide window.
    pub fn set_left_handed(&mut self, on: bool) { self.left_handed = on; self.save(); }
    /// Chooses the size of everything (0 to 3).
    /// Turns the gentle hints of the cockatiel on or off.
    pub fn set_indirect_help(&mut self, on: bool) { self.indirect_help = on; self.save(); }
    pub fn set_haptics(&mut self, level: u8) { self.haptics = level.min(3); self.save(); }
    pub fn set_ui_size(&mut self, i: u8) { self.ui_size = i.min(3); self.save(); }
    /// True when the player owns this accessory.
    pub fn owns_acc(&self, id: u8) -> bool { self.acc_owned.contains(&id) }
    /// For the picture tests only: owns a cockatiel without hatching it.
    #[doc(hidden)]
    pub fn give_skin(&mut self, id: &str) { self.owned.insert(id.into()); self.save(); }
    /// For looking at everything: gives every accessory and the given cockatiels, and opens every season. Reset undoes it.
    pub fn unlock_all(&mut self, skins: &[String]) {
        for a in crate::ui::acc::all() { self.acc_owned.insert(a.id); }
        for s in skins { self.owned.insert(s.clone()); }
        self.unlocked = true; crate::ui::acc::set_show_all(true); self.save();
    }
    /// Gives an accessory to the player.
    pub fn give_acc(&mut self, id: u8) { self.acc_owned.insert(id); self.gifts_pending.remove(&id); self.save(); }
    /// A present that was won and waits, wrapped, until the player opens it.
    pub fn add_pending_gift(&mut self, id: u8) { if !self.acc_owned.contains(&id) { self.gifts_pending.insert(id); self.save(); } }
    /// True when this present was won and not opened yet.
    pub fn has_pending_gift(&self, id: u8) -> bool { self.gifts_pending.contains(&id) && !self.acc_owned.contains(&id) }
    /// What a cockatiel wears now: head, face, neck, wing.
    pub fn outfit(&self, skin: &str) -> [u8; 4] { self.outfits.get(skin).copied().unwrap_or([0; 4]) }
    /// Puts an accessory on a cockatiel, or takes it off when it is already on. It goes to its own place.
    pub fn wear(&mut self, skin: &str, id: u8) {
        let Some(slot) = crate::ui::acc::slot_of(id) else { return };
        if !self.acc_owned.contains(&id) { return; }
        let o = self.outfits.entry(skin.into()).or_insert([0; 4]);
        let i = slot.index();
        o[i] = if o[i] == id { 0 } else { id };
        self.save();
    }
    /// Puts an accessory on without taking it off.
    pub fn put_on(&mut self, skin: &str, id: u8) {
        let Some(slot) = crate::ui::acc::slot_of(id) else { return };
        if !self.acc_owned.contains(&id) { return; }
        self.outfits.entry(skin.into()).or_insert([0; 4])[slot.index()] = id;
        self.save();
    }
    /// Takes all accessories off one cockatiel.
    pub fn strip(&mut self, skin: &str) { self.outfits.remove(skin); self.save(); }
    /// How many accessories the player owns.
    pub fn acc_count(&self) -> usize { self.acc_owned.len() }
    /// Turns the daily check for new versions on or off.
    pub fn set_auto_update(&mut self, on: bool) { self.auto_update = on; self.save(); }
    /// Remembers the time of the last version check.
    pub fn checked(&mut self, now: u64) { self.last_check = now; self.save(); }
    /// Sets the level the player starts at, between 1 and max.
    pub fn set_start_tier(&mut self, t: i64, max: i64) { self.start_tier = t.clamp(1, max); self.save(); }
    /// Erases the progress and the cockatiels, and goes back to the start. Settings stay.
    pub fn reset(&mut self) {
        self.seeds.clear(); self.owned.clear(); self.owned.insert(self.default_skin.clone()); self.hatched.clear();
        self.selected_skin = self.default_skin.clone(); self.start_tier = 1; self.answered = 0; self.correct = 0; self.acc_owned.clear(); self.gifts_pending.clear(); self.outfits.clear(); self.unlocked = false; crate::ui::acc::set_show_all(false); self.save();
    }

    /// The progress as JSON text, ready to be saved.
    fn to_json(&self) -> String {
        let seeds: Map<String, Value> = self.seeds.iter().map(|(k, v)| (k.clone(), json!(v))).collect();
        json!({"theme": self.theme, "language": self.language, "showSolutions": self.show_solutions, "startTier": self.start_tier, "autoUpdate": self.auto_update, "muted": self.muted, "hapticLevel": self.haptics, "unlocked": self.unlocked, "male": self.male, "leftHanded": self.left_handed, "indirectHelp": self.indirect_help, "uiSize": self.ui_size, "acc": self.acc_owned, "giftsPending": self.gifts_pending, "outfit": self.outfits, "lastCheck": self.last_check,
            "answered": self.answered, "correct": self.correct, "skins": self.owned, "hatched": self.hatched, "selected": self.selected_skin, "seeds": seeds}).to_string()
    }

    /// Reads the main file. If it is broken, it is renamed and the backup copy is used instead.
    fn load(&mut self) {
        for f in [self.file.clone(), self.bak.clone()] {
            let Ok(text) = fs::read_to_string(&f) else { continue };
            if !self.apply(&text) { let _ = fs::rename(&f, f.with_extension("bad")); continue; }
            if f == self.bak { let _ = fs::write(&self.file, text); }
            return;
        }
    }

    /// Reads the saved text. False when it is not valid.
    fn apply(&mut self, text: &str) -> bool {
        {
            let Ok(o) = serde_json::from_str::<Value>(text) else { return false };
            self.theme = o["theme"].as_u64().unwrap_or(0).min(3) as u8;
            self.language = o["language"].as_u64().unwrap_or(0).min(crate::pack::LANGS.len() as u64) as u8;
            self.show_solutions = o["showSolutions"].as_bool().unwrap_or(false);
            self.start_tier = o["startTier"].as_i64().unwrap_or(1).max(1);
            self.auto_update = o["autoUpdate"].as_bool().unwrap_or(true);
            self.muted = o["muted"].as_bool().unwrap_or(false);
            self.male = o["male"].as_bool().unwrap_or(false);
            self.left_handed = o["leftHanded"].as_bool().unwrap_or(false);
            self.indirect_help = o["indirectHelp"].as_bool().unwrap_or(true);
            self.haptics = match o["hapticLevel"].as_u64() { Some(l) => l.min(3) as u8, None => if o["haptics"].as_bool().unwrap_or(true) { 2 } else { 0 } };
            self.ui_size = (o["uiSize"].as_u64().unwrap_or(1) as u8).min(3);
            self.unlocked = o["unlocked"].as_bool().unwrap_or(false); crate::ui::acc::set_show_all(self.unlocked);
            for a in o["giftsPending"].as_array().into_iter().flatten().filter_map(|a| a.as_u64()) { if crate::ui::acc::get(a as u8).is_some() { self.gifts_pending.insert(a as u8); } }
            for a in o["acc"].as_array().into_iter().flatten().filter_map(|a| a.as_u64()) { if crate::ui::acc::get(a as u8).is_some() { self.acc_owned.insert(a as u8); } }
            self.outfits.clear();
            if let Some(m) = o["outfit"].as_object() {
                for (k, v) in m {
                    let mut d = [0u8; 4];
                    for (i, id) in v.as_array().into_iter().flatten().take(4).enumerate() { let id = id.as_u64().unwrap_or(0) as u8; if self.acc_owned.contains(&id) && crate::ui::acc::slot_of(id).map(|s| s.index()) == Some(i) { d[i] = id; } }
                    if d != [0; 4] { self.outfits.insert(k.clone(), d); }
                }
            } else if let Some(w) = o["worn"].as_u64().map(|w| w as u8).filter(|w| self.acc_owned.contains(w)) {
                // Older saves had one worn thing for the selected cockatiel.
                if let Some(sl) = crate::ui::acc::slot_of(w) { let mut d = [0u8; 4]; d[sl.index()] = w; self.outfits.insert(o["selected"].as_str().unwrap_or("").into(), d); }
            }
            self.last_check = o["lastCheck"].as_u64().unwrap_or(0);
            self.answered = o["answered"].as_u64().unwrap_or(0) as u32;
            self.correct = o["correct"].as_u64().unwrap_or(0) as u32;
            for s in o["skins"].as_array().into_iter().flatten().filter_map(|s| s.as_str()) { self.owned.insert(s.into()); }
            for s in o["hatched"].as_array().into_iter().flatten().filter_map(|s| s.as_str()) { self.hatched.insert(s.into()); }
            if let Some(m) = o["seeds"].as_object() { for (k, v) in m { if let Some(n) = v.as_i64() { self.seeds.insert(k.clone(), n.clamp(0, self.seeds_cap)); } } }
            let sel = o["selected"].as_str().unwrap_or("");
            self.selected_skin = if self.owned.contains(sel) { sel.into() } else { self.default_skin.clone() };
            return true;
        }
    }

    /// Saves the progress. It writes a temporary file first, keeps a backup, then swaps the files, so a crash cannot destroy the data.
    fn save(&self) {
        if self.mem { *self.dirty.borrow_mut() = Some(self.to_json()); return; }
        let tmp = self.file.with_extension("json.tmp");
        let ok = fs::File::create(&tmp).and_then(|mut f| { f.write_all(self.to_json().as_bytes())?; f.sync_all() }).is_ok();
        if !ok { return; }
        if self.file.exists() { let _ = fs::copy(&self.file, &self.bak); }
        if fs::rename(&tmp, &self.file).is_err() { let _ = fs::remove_file(&self.file); let _ = fs::rename(&tmp, &self.file); }
    }
}
