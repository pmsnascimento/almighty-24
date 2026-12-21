//! State of one puzzle on the 2 x 2 grid. A move takes card a, card b and an operator.
//! The result stays on slot b, slot a becomes empty.
use super::expr::{Expr, Op, E};
use super::solver::TARGET;

/// One puzzle being played: the cards at the start, the cards now and the list of past states for undo.
pub struct Game {
    start: Vec<Option<E>>,
    slots: Vec<Option<E>>,
    history: Vec<Vec<Option<E>>>,
}

/// Playing, undoing and checking a puzzle.
impl Game {
    /// Starts a game with these card numbers.
    pub fn new(puzzle: &[i32]) -> Game {
        let start: Vec<Option<E>> = puzzle.iter().map(|&n| Some(Expr::leaf(n))).collect();
        Game { slots: start.clone(), start, history: Vec::new() }
    }
    /// The four slots. An empty slot is None.
    pub fn cards(&self) -> &[Option<E>] { &self.slots }
    /// How many cards are left on the table.
    pub fn remaining(&self) -> usize { self.slots.iter().filter(|c| c.is_some()).count() }
    /// How many moves were made.
    pub fn moves(&self) -> usize { self.history.len() }
    /// True when there is a move to take back.
    pub fn can_undo(&self) -> bool { !self.history.is_empty() }
    /// True when only one card is left.
    pub fn finished(&self) -> bool { self.remaining() == 1 }
    /// True when the last card is worth 24.
    pub fn won(&self) -> bool { self.finished() && self.slots.iter().flatten().next().map_or(false, |e| e.value() == TARGET) }

    /// Returns false (and changes nothing) for an invalid move.
    pub fn apply(&mut self, a: usize, b: usize, op: Op) -> bool {
        if self.finished() || a == b { return false; }
        let (Some(Some(x)), Some(Some(y))) = (self.slots.get(a), self.slots.get(b)) else { return false };
        let Some(r) = Expr::bin(op, x, y) else { return false };
        self.history.push(self.slots.clone());
        self.slots[a] = None;
        self.slots[b] = Some(r);
        true
    }

    /// Takes back the last move. Returns false when there is none.
    pub fn undo(&mut self) -> bool {
        match self.history.pop() { Some(s) => { self.slots = s; true } None => false }
    }

    /// Goes back to the first cards and forgets the moves.
    pub fn restart(&mut self) { self.history.clear(); self.slots = self.start.clone(); }

    /// Text of the finished expression, for the win message.
    pub fn expression(&self) -> Option<String> {
        if self.finished() { self.slots.iter().flatten().next().map(|e| e.to_string()) } else { None }
    }
}
