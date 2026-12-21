//! Hints never show the full solution, only the next step.
use super::difficulty::cost;
use super::expr::{Expr, Op, E};
use super::game::Game;
use super::solver;
use std::rc::Rc;

/// A hint for the player. A higher level tells more.
#[derive(Debug, PartialEq)]
pub enum Hint {
    /// Level 1: only the kind of operation to look at.
    Family(Op),
    /// Level 2: two cards (slot numbers) to combine.
    Pair(usize, usize),
    /// Level 3: the two cards and the operator. The player still makes the move.
    Step(usize, usize, Op),
    /// The cards on the table can no longer make 24.
    Undo,
}

/// Finds the easiest full solution and tells its first step, as much as the level allows (1 to 3).
pub fn next(game: &Game, level: i32) -> Hint {
    let slots = game.cards();
    let atoms: Vec<E> = slots.iter().flatten().cloned().collect();
    let solutions = solver::solutions(&atoms);
    let Some(best) = solutions.iter().min_by_key(|s| cost(s)) else { return Hint::Undo };
    let node = best.nodes().into_iter().find(|n| match &**n {
        Expr::Bin { left, right, .. } => atoms.iter().any(|a| Rc::ptr_eq(a, left)) && atoms.iter().any(|a| Rc::ptr_eq(a, right)),
        _ => false,
    }).expect("a solution has a first step");
    let Expr::Bin { op, left, right, .. } = &*node else { unreachable!() };
    let pos = |e: &E| slots.iter().position(|s| s.as_ref().map_or(false, |x| Rc::ptr_eq(x, e))).unwrap();
    let (a, b) = (pos(left), pos(right));
    match level.clamp(1, 3) { 1 => Hint::Family(*op), 2 => Hint::Pair(a, b), _ => Hint::Step(a, b, *op) }
}
