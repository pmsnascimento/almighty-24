//! Builds puzzles from a seed. It builds an expression that follows the tier rules and is worth
//! exactly 24, then checks it with the real solver and the difficulty score. No stored puzzle list.
//! The steps (and every call to the random generator) are the same as in the Android app.
use super::difficulty::{rate, Rated};
use super::expr::{Expr, Op, E};
use super::frac::Frac;
use super::rng::Rng;
use super::solver::TARGET;
use super::tier::Tier;
use std::collections::{HashMap, VecDeque};

const MAX_TRIES: usize = 2500;
const MAX_DRAWS: usize = 6000;

/// A puzzle: four cards, its tier, a difficulty score and its easiest solution.
pub struct Puzzle { pub cards: Vec<i32>, pub tier: i64, pub score: i32, pub solution_count: usize, pub easiest: E }

/// Makes puzzles one after another from a seed. It remembers recent puzzles so they do not repeat.
pub struct Generator<'a> {
    rnd: Rng,
    tiers: &'a [Tier],
    recent: VecDeque<Vec<i32>>,
    rated: HashMap<Vec<i32>, Option<Rated>>,
}

/// Choosing tiers and making puzzles.
impl<'a> Generator<'a> {
    /// Starts a generator. The same seed always gives the same puzzles.
    pub fn new(seed: i64, tiers: &'a [Tier]) -> Generator<'a> {
        Generator { rnd: Rng::new(seed), tiers, recent: VecDeque::new(), rated: HashMap::new() }
    }

    /// The rules for a tier. An id out of range gives the nearest tier.
    fn tier(&self, id: i64) -> &'a Tier {
        let i = (id - 1).clamp(0, self.tiers.len() as i64 - 1) as usize;
        &self.tiers[i]
    }

    /// The next puzzle for a tier. It tries many expressions until one fits the tier rules; if none fits, it takes the closest.
    pub fn next(&mut self, tier_id: i64) -> Puzzle {
        let tier = self.tier(tier_id);
        if tier.sampled { return self.next_sampled(tier); }
        let mut best: Option<Puzzle> = None;
        let mut best_gap = i32::MAX;
        for _ in 0..MAX_TRIES {
            let Some(expr) = self.construct(tier) else { continue };
            let mut cards = expr.leaves();
            cards.sort();
            if cards.contains(&24) || self.recent.contains(&cards) { continue; }
            let Some(d) = rate(&cards) else { continue };
            let gap = if d.score < tier.score_min { tier.score_min - d.score }
                else if d.score > tier.score_max { d.score - tier.score_max }
                else if d.solution_count < tier.min_solutions { 1 } else { 0 };
            let p = Puzzle { cards: self.rnd.shuffled(&cards), tier: tier.id, score: d.score, solution_count: d.solution_count, easiest: d.easiest };
            if gap == 0 { return self.remember(p, cards); }
            if gap < best_gap { best = Some(p); best_gap = gap; }
        }
        let p = best.expect("generator found no puzzle");
        let mut key = p.cards.clone();
        key.sort();
        self.remember(p, key)
    }

    /// Keeps the last 20 puzzles to avoid repeating them, and returns this one.
    fn remember(&mut self, p: Puzzle, key: Vec<i32>) -> Puzzle {
        self.recent.push_back(key);
        if self.recent.len() > 20 { self.recent.pop_front(); }
        p
    }

    /// Rare tiers: draw random cards and keep the first set the solver rates inside the band.
    fn next_sampled(&mut self, tier: &Tier) -> Puzzle {
        for _ in 0..MAX_DRAWS {
            let mut cards: Vec<i32> = (0..4).map(|_| self.rnd.range(tier.min_card, tier.max_card + 1) as i32).collect();
            cards.sort();
            if cards.contains(&24) || self.recent.contains(&cards) { continue; }
            let d = self.rated.entry(cards.clone()).or_insert_with(|| rate(&cards));
            let Some(d) = d.as_ref() else { continue };
            if d.score >= tier.score_min && d.score <= tier.score_max && d.solution_count >= tier.min_solutions {
                let (score, count, easiest) = (d.score, d.solution_count, d.easiest.clone());
                let p = Puzzle { cards: self.rnd.shuffled(&cards), tier: tier.id, score, solution_count: count, easiest };
                return self.remember(p, cards);
            }
        }
        // Safe fallback: a full scan of the card range.
        let pool = pool_for(tier);
        assert!(!pool.is_empty(), "empty pool for tier {}", tier.id);
        let window = 20.min(pool.len() / 2);
        let start = self.recent.len().saturating_sub(window);
        let last: Vec<&Vec<i32>> = self.recent.iter().skip(start).collect();
        let fresh: Vec<&(Vec<i32>, Rated)> = pool.iter().filter(|(c, _)| !last.contains(&c)).collect();
        let (cards, d) = fresh[self.rnd.below(fresh.len() as i64) as usize];
        let p = Puzzle { cards: self.rnd.shuffled(cards), tier: tier.id, score: d.score, solution_count: d.solution_count, easiest: d.easiest.clone() };
        self.remember(p, cards.clone())
    }

    /// Makes a random expression with four cards and a value of 24.
    fn construct(&mut self, t: &Tier) -> Option<E> {
        let shape = if t.allow_pair_shape && self.rnd.below(100) < 45 { 22 } else if self.rnd.flip() { 13 } else { 31 };
        self.build(TARGET, 4, t, shape, true)
    }

    // shape: 13 = (1 leaf, 3 leaves), 31, 22. Only used at the top split.
    fn build(&mut self, value: Frac, leaves: u32, t: &Tier, shape: i32, top: bool) -> Option<E> {
        if leaves == 1 {
            if !value.is_int() { return None; }
            let n = value.num;
            return if n >= t.min_card && n <= t.max_card { Some(Expr::leaf(n as i32)) } else { None };
        }
        if !top {
            if value.is_negative() && !t.allow_negative { return None; }
            if !value.is_int() && !t.allow_fraction { return None; }
            if value.num.abs() > 200 || value.den > 12 { return None; }
        }
        let op = t.ops[self.rnd.below(t.ops.len() as i64) as usize];
        let (kl, kr) = match leaves {
            4 => match shape { 13 => (1, 3), 31 => (3, 1), _ => (2, 2) },
            3 => if self.rnd.flip() { (1, 2) } else { (2, 1) },
            _ => (1, 1),
        };
        let (x, y) = self.operands(op, value, kl, kr, t)?;
        let l = self.build(x, kl, t, 0, false)?;
        let r = self.build(y, kr, t, 0, false)?;
        Expr::bin(op, &l, &r)
    }

    /// A random number to use as one side of an operation.
    fn candidate(&mut self, k: u32, t: &Tier) -> Frac {
        if k == 1 { return Frac::int(self.rnd.range(t.min_card, t.max_card + 1)); }
        if t.allow_fraction && self.rnd.below(100) < 35 {
            let d = self.rnd.range(2, 5);
            return Frac::new(self.rnd.range(1, 6 * d), d);
        }
        Frac::int(self.rnd.range(2, 50))
    }

    /// Chooses the two sides of an operation so that it gives `value`. None when the choice would be useless, such as times 1.
    fn operands(&mut self, op: Op, value: Frac, kl: u32, kr: u32, t: &Tier) -> Option<(Frac, Frac)> {
        let one = Frac::int(1);
        let (x, y);
        match op {
            Op::Add => { x = self.candidate(kl, t); y = value.sub(x); }
            Op::Sub => { y = self.candidate(kr, t); x = value.add(y); }
            Op::Mul => { x = self.candidate(kl, t); y = value.div(x)?; }
            Op::Div => { y = self.candidate(kr, t); x = value.mul(y); }
        }
        if op == Op::Mul && (x == one || y == one) { return None; }
        if op == Op::Div && y == one { return None; }
        if op == Op::Add && (x == Frac::ZERO || y == Frac::ZERO) { return None; }
        if op == Op::Sub && y == Frac::ZERO { return None; }
        Some((x, y))
    }
}

/// Every set of four cards (in order) that fits the rules of a tier.
fn pool_for(t: &Tier) -> Vec<(Vec<i32>, Rated)> {
    let mut out = Vec::new();
    let (lo, hi) = (t.min_card as i32, t.max_card as i32);
    for a in lo..=hi { for b in a..=hi { for c in b..=hi { for d in c..=hi {
        if a == 24 || d == 24 { continue; }
        let Some(r) = rate(&[a, b, c, d]) else { continue };
        if r.score >= t.score_min && r.score <= t.score_max && r.solution_count >= t.min_solutions { out.push((vec![a, b, c, d], r)); }
    }}}}
    out
}
