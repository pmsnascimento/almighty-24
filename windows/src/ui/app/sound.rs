//! Her voice: which bird sound goes with which moment, and the lines she says.

use super::*;

/// Sounds and words.
impl App {
    /// A random phrase of a kind, in the language in use. Nothing else happens.
    pub(super) fn say_raw(&mut self, cat: Cat) -> String {
        let lang = self.lang();
        self.content.say(&lang, cat, "", &mut self.rng, &mut self.recent, self.progress.male)
    }

    /// Asks the shell to play a bird sound (nothing when muted). A small sound never cuts a big one that is still playing.
    pub(super) fn sound(&mut self, kind: Kind) {
        if self.progress.muted { return; }
        let prio = match kind { Kind::Win => 3, Kind::Crack => 2, Kind::Rustle => 0, Kind::Whistle | Kind::Warble | Kind::Cheer | Kind::Happy => 2, Kind::Peep => 0, _ => 1 };
        if self.now < self.busy_until && prio < self.busy_prio { return; }
        let secs = match kind { Kind::Win => 3.3, Kind::Whistle => 2.6, Kind::Warble => 2.2, Kind::Call => 1.5, Kind::Happy => 0.8, Kind::Cheer => 0.9, Kind::Trill => 0.7, Kind::Tweet => 0.6, Kind::Pet => 0.5, Kind::Piu => 0.4, Kind::Soft => 0.3, Kind::Peep => 0.15, Kind::Crack => 0.2, Kind::Rustle => 0.1 };
        self.busy_until = self.now + secs;
        self.busy_prio = prio;
        self.pending_sound = Some((kind, clock_seed()));
    }

    /// A random item from a list.
    pub(super) fn pick<T: Copy>(&mut self, list: &[T]) -> T { list[self.rng.below(list.len() as i64) as usize] }
    /// Plays a random sound from a list.
    pub(super) fn pick_sound(&mut self, list: &[Kind]) { let k = self.pick(list); self.sound(k); }
    // What she says with her voice. Every time she speaks there is at least a small chirp.
    pub(super) fn v_greet(&mut self) { self.pick_sound(&[Kind::Piu, Kind::Call, Kind::Peep, Kind::Whistle, Kind::Tweet]) }
    /// A happy sound for a good move.
    pub(super) fn v_good(&mut self) { self.pick_sound(&[Kind::Cheer, Kind::Happy, Kind::Cheer, Kind::Tweet, Kind::Piu]) }
    /// A soft sound for a gentle moment.
    pub(super) fn v_soft(&mut self) { self.pick_sound(&[Kind::Soft, Kind::Peep, Kind::Pet, Kind::Soft]) }
    /// A calling sound for a hint.
    pub(super) fn v_help(&mut self) { self.pick_sound(&[Kind::Piu, Kind::Call, Kind::Peep]) }
    /// A long happy sound for a streak of right answers.
    pub(super) fn v_streak(&mut self) { self.pick_sound(&[Kind::Warble, Kind::Whistle, Kind::Happy, Kind::Cheer]) }
    /// A sound for when she is alone and thinks out loud.
    pub(super) fn v_idle(&mut self) { self.pick_sound(&[Kind::Piu, Kind::Peep, Kind::Tweet, Kind::Call, Kind::Whistle, Kind::Warble, Kind::Trill, Kind::Peep]) }
    /// A soft sound when the player pets her.
    pub(super) fn v_pet(&mut self) { self.pick_sound(&[Kind::Pet, Kind::Pet, Kind::Soft, Kind::Peep]) }
    /// A short sound when the player taps her.
    pub(super) fn v_tap(&mut self) { self.pick_sound(&[Kind::Piu, Kind::Peep, Kind::Tweet, Kind::Call]) }
    /// A joyful sound for a big moment.
    pub(super) fn v_delight(&mut self) { self.pick_sound(&[Kind::Happy, Kind::Trill, Kind::Cheer, Kind::Warble]) }

    /// The sound that goes with an act.
    pub(super) fn kind_for(&mut self, act: Act) -> Option<Kind> {
        Some(match act {
            Act::Sing => self.pick(&[Kind::Whistle, Kind::Tweet, Kind::Warble, Kind::Trill]),
            Act::Dance => Kind::Warble, Act::Giggle => Kind::Trill, Act::Twirl => Kind::Happy,
            Act::Bounce | Act::Stars => Kind::Cheer, Act::Hearts | Act::Nuzzle => Kind::Pet, Act::Wow => Kind::Call,
            Act::Hop | Act::Wink | Act::Nod => Kind::Peep,
            _ => return None,
        })
    }

    /// A reaction in the game screen or the times table: the mascot does one of the acts at once.
    pub(super) fn cue_one(&mut self, acts: &[Act]) {
        let a = self.pick(acts);
        let now = self.now;
        if let Some(pl) = self.play.as_mut() { pl.anim.cue(a, now, &mut self.rng); }
        if let Some(t) = self.tabuada.as_mut() { if self.screen == Screen::Tabuada { t.anim.cue(a, now, &mut self.rng); } }
    }

    /// The sound waiting to be played, if any.
    pub fn take_sound(&mut self) -> Option<(Kind, i64)> { self.pending_sound.take() }
    /// The vibration waiting to be played, already made weaker or stronger for the chosen level. Empty when there is none.
    pub fn take_buzz(&mut self) -> Vec<u8> {
        let raw = std::mem::take(&mut self.pending_buzz);
        crate::chirps::buzz_scaled(&raw, self.progress.haptics)
    }
    /// Asks for a vibration at a key moment (nothing when the level is off).
    pub(super) fn buzz(&mut self, steps: &[u8]) { if self.progress.haptics > 0 { self.pending_buzz = steps.to_vec(); } }
    /// Plays a sound and also asks for a vibration that follows its loudness. The buzz does not depend on mute.
    pub(super) fn sound_buzz(&mut self, kind: Kind) {
        self.sound(kind);
        if self.progress.haptics > 0 {
            let seed = self.pending_sound.map(|s| s.1).unwrap_or_else(clock_seed);
            self.pending_buzz = crate::chirps::haptic(&crate::chirps::render_voice(kind, seed, self.progress.male), kind);
        }
    }

    /// Picks a phrase of a kind, shows it and also plays a sound and an act that fit the kind.
    pub(super) fn say(&mut self, cat: Cat, arg: &str) -> String {
        match cat {
            Cat::Start => { if self.rng.below(100) < 70 { self.v_greet(); } }
            Cat::Good => { if self.rng.below(100) < 55 { self.v_good(); } self.cue_one(&[Act::Hop, Act::Bounce, Act::Nod, Act::Smile, Act::Wink, Act::Hearts, Act::Stars, Act::Dance, Act::Giggle]); }
            Cat::Help => { self.v_help(); self.cue_one(&[Act::Wink, Act::Nod, Act::Crest]); }
            Cat::Win => { self.sound(Kind::Win); self.buzz(&crate::chirps::BUZZ_FINISH); }
            Cat::Curious | Cat::End | Cat::Undo => { self.v_soft(); self.cue_one(&[Act::Left, Act::Right, Act::Crest, Act::Nod]); }
            _ => {}
        }
        let lang = self.lang();
        self.content.say(&lang, cat, arg, &mut self.rng, &mut self.recent, self.progress.male)
    }
}
