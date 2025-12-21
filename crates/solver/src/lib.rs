#![forbid(unsafe_code)]

mod expr;
mod rational;
mod solve;

pub use crate::expr::{BinOp, Expr};
pub use crate::rational::Rational;
pub use crate::solve::{Digits, OpSet, SolveAllResult, SolveConfig, SolveResult, SolverStats};

/// Solve the configured digit-expression problem, returning the best expression
/// (by cost/length) per integer target.
pub fn solve_best(config: &SolveConfig) -> SolveResult {
    solve::solve_best(config)
}

/// Return (up to) multiple solutions per target integer.
///
/// Note: the number of solutions per target is ultimately bounded by
/// `config.keep_per_value` (the solver keeps only the top-K expressions per
/// value per DP state).
pub fn solve_all_limited(config: &SolveConfig, max_per_target: usize) -> SolveAllResult {
    solve::solve_all_limited(config, max_per_target)
}
