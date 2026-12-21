//! Difficulty score of a puzzle, computed from its real solutions. Higher is harder. Engine version 1.
use super::expr::{Expr, Op, E};
use super::solver;

/// The result of rating a puzzle: its score, how many solutions it has and the easiest one.
pub struct Rated { pub score: i32, pub solution_count: usize, pub easiest: E }

/// How hard one solution is to find. Harder operations, fractions, negatives and big numbers cost more.
pub fn cost(e: &E) -> i32 {
    let mut c = 0;
    for n in e.nodes() {
        if let Expr::Bin { op, value, .. } = &*n {
            c += match op { Op::Add => 1, Op::Sub => 2, Op::Mul => 3, Op::Div => 5 };
            if !value.is_int() { c += 8; }
            if value.is_negative() { c += 3; }
            if value.num.abs() > 100 { c += 2; }
        }
    }
    for l in e.leaves() { if l > 10 { c += 1; } }
    if let Expr::Bin { left, right, .. } = &**e {
        if matches!(**left, Expr::Bin { .. }) && matches!(**right, Expr::Bin { .. }) { c += 2; }
    }
    c
}

/// Extra score when a puzzle has few solutions.
fn scarcity(count: usize) -> i32 {
    match count { 0 | 1 => 6, 2 => 4, 3 | 4 => 2, _ => 0 }
}

/// None when the numbers cannot make 24.
pub fn rate(numbers: &[i32]) -> Option<Rated> {
    let sols = solver::solutions_of(numbers);
    if sols.is_empty() { return None; }
    let easiest = sols.iter().min_by_key(|s| cost(s)).unwrap().clone();
    Some(Rated { score: cost(&easiest) + scarcity(sols.len()), solution_count: sols.len(), easiest })
}
