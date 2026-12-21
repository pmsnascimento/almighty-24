//! Times-table questions. Always three options.
use super::rng::Rng;

/// A times-table question with its right answer and three options.
pub struct Question { pub text: String, pub answer: i64, pub options: Vec<i64> }

/// Makes times-table questions from a seed.
pub struct Tabuada { rnd: Rng }

/// Creating questions.
impl Tabuada {
    /// Starts the question maker. The same seed gives the same questions.
    pub fn new(seed: i64) -> Tabuada { Tabuada { rnd: Rng::new(seed) } }

    /// Level 1 is the easy tables, level 6 is the whole table up to 12 with reverse and division questions.
    pub fn question(&mut self, level: i64) -> Question {
        let l = level.clamp(1, 6);
        let tables: Vec<i64> = match l { 1 => vec![2, 5, 10], 2 => vec![1, 2, 3, 4, 5, 10], 3 => (1..=10).collect(), _ => (1..=12).collect() };
        let b = tables[self.rnd.below(tables.len() as i64) as usize];
        let a = self.rnd.range(1, if l <= 2 { 6 } else if l <= 3 { 11 } else { 13 });
        let product = a * b;
        let kind = match l { 1..=3 => 0, 4 => self.rnd.below(2), 5 => 2, _ => self.rnd.below(3) };
        match kind {
            0 => self.make(format!("{a} × {b} = ?"), product, &[product + b, product - b, (a + 1) * b, product + a, product + 1, product - 1, product + 2]),
            1 => self.make(format!("? × {b} = {product}"), a, &[a + 1, a - 1, a + 2, a - 2, b, a * 2]),
            _ => self.make(format!("{product} ÷ {b} = ?"), a, &[a + 1, a - 1, a + 2, a - 2, b, product - b]),
        }
    }

    /// The one question that unlocks the help: table 2 to 9, answer picked from three options.
    pub fn help_question(&mut self) -> Question {
        let b = self.rnd.range(2, 10);
        let a = self.rnd.range(1, 11);
        let product = a * b;
        self.make(format!("{a} × {b} = ?"), product, &[product + b, product - b, (a + 1) * b, (a - 1) * b, product + a, product + 1, product - 1])
    }

    /// Builds a question with the right answer and two wrong options taken from `distractors`. The options are shuffled.
    fn make(&mut self, text: String, answer: i64, distractors: &[i64]) -> Question {
        let mut unique: Vec<i64> = Vec::new();
        for &d in distractors { if d > 0 && d != answer && !unique.contains(&d) { unique.push(d); } }
        let mut pool = self.rnd.shuffled(&unique);
        let mut extra = 1;
        while pool.len() < 2 {
            if answer + extra > 0 && !pool.contains(&(answer + extra)) { pool.push(answer + extra); }
            extra += 1;
        }
        let mut chosen = vec![answer];
        chosen.extend(pool.iter().take(2));
        Question { text, answer, options: self.rnd.shuffled(&chosen) }
    }
}
