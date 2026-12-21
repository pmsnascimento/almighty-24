//! The pure game rules: numbers, expressions, solving and rounds. Nothing here draws.

/// How hard each level is.
pub mod difficulty;
/// Math expressions and their values.
pub mod expr;
/// Exact fractions.
pub mod frac;
/// The state of one game round.
pub mod game;
/// Makes number sets that can reach 24.
pub mod generator;
/// Hints for stuck players.
pub mod hints;
/// A small random number generator.
pub mod rng;
/// Finds ways to reach 24.
pub mod solver;
/// The times-table practice mode.
pub mod tabuada;
/// Player levels (tiers).
pub mod tier;
