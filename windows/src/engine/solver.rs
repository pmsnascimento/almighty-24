//! Exhaustive solver. Four numbers are tiny, so a full search is fast.
use super::expr::{Expr, Op, E};
use super::frac::Frac;
use std::collections::HashSet;

pub const TARGET: Frac = Frac { num: 24, den: 1 };

/// All distinct solutions (by canonical form) that use every atom exactly once, in search order.
pub fn solutions(atoms: &[E]) -> Vec<E> {
    let mut out = Out { seen: HashSet::new(), list: Vec::new(), stop_at_first: false };
    search(atoms.to_vec(), &mut out);
    out.list
}

/// All solutions for plain numbers.
pub fn solutions_of(numbers: &[i32]) -> Vec<E> {
    let atoms: Vec<E> = numbers.iter().map(|&n| Expr::leaf(n)).collect();
    solutions(&atoms)
}

/// True when these cards can make 24. It stops at the first solution found.
pub fn is_solvable(atoms: &[E]) -> bool {
    let mut out = Out { seen: HashSet::new(), list: Vec::new(), stop_at_first: true };
    search(atoms.to_vec(), &mut out);
    !out.list.is_empty()
}

/// The results of a search. It collects solutions without repeats and can stop early.
struct Out { seen: HashSet<String>, list: Vec<E>, stop_at_first: bool }

/// Tries every pair of items and every operation, then searches again with the result in place of the pair.
fn search(items: Vec<E>, out: &mut Out) {
    if items.len() == 1 {
        let e = &items[0];
        if e.value() == TARGET && out.seen.insert(e.canonical()) { out.list.push(e.clone()); }
        return;
    }
    for i in 0..items.len() {
        for j in (i + 1)..items.len() {
            let (a, b) = (&items[i], &items[j]);
            let rest: Vec<E> = items.iter().enumerate().filter(|(k, _)| *k != i && *k != j).map(|(_, e)| e.clone()).collect();
            for op in Op::ALL {
                try_pair(op, a, b, &rest, out);
                if !op.commutative() { try_pair(op, b, a, &rest, out); }
                if out.stop_at_first && !out.list.is_empty() { return; }
            }
        }
    }
}

/// Joins `a` and `b` with `op` and, if the math works, continues the search with the new item.
fn try_pair(op: Op, a: &E, b: &E, rest: &[E], out: &mut Out) {
    if let Some(n) = Expr::bin(op, a, b) {
        let mut next = rest.to_vec();
        next.push(n);
        search(next, out);
    }
}
