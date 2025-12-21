use std::collections::{BTreeMap, HashMap};
use std::fmt;

use crate::expr::{BinOp, Expr};
use crate::rational::Rational;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Digits(Vec<u8>);

impl Digits {
    /// Parse a digit list from inputs like:
    /// - `"1,7,8,9"`
    /// - `"1-7-8-9"`
    /// - `"1789"`
    pub fn parse(input: &str) -> Result<Self, String> {
        let mut digits = Vec::new();
        for ch in input.chars() {
            if ch.is_ascii_digit() {
                digits.push(ch.to_digit(10).expect("ascii_digit") as u8);
            } else if ch == ',' || ch == '-' || ch.is_whitespace() {
                continue;
            } else {
                return Err(format!("invalid character in digits: {ch:?}"));
            }
        }

        match digits.len() {
            3 | 4 => Ok(Self(digits)),
            0 => Err("no digits provided".to_string()),
            n => Err(format!(
                "expected 3 or 4 digits, but got {n} (input: {input:?})"
            )),
        }
    }

    pub fn as_slice(&self) -> &[u8] {
        &self.0
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = u8> + '_ {
        self.0.iter().copied()
    }
}

impl fmt::Display for Digits {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, d) in self.0.iter().enumerate() {
            if i > 0 {
                write!(f, "-")?;
            }
            write!(f, "{d}")?;
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct OpSet {
    pub add: bool,
    pub sub: bool,
    pub mul: bool,
    pub div: bool,
    pub pow: bool,
    pub root: bool,
}

impl OpSet {
    pub fn all_basic() -> Self {
        Self {
            add: true,
            sub: true,
            mul: true,
            div: true,
            pow: false,
            root: false,
        }
    }

    pub fn enabled_ops(self) -> impl Iterator<Item = BinOp> {
        let mut ops = Vec::with_capacity(6);
        if self.add {
            ops.push(BinOp::Add);
        }
        if self.sub {
            ops.push(BinOp::Sub);
        }
        if self.mul {
            ops.push(BinOp::Mul);
        }
        if self.div {
            ops.push(BinOp::Div);
        }
        if self.pow {
            ops.push(BinOp::Pow);
        }
        if self.root {
            ops.push(BinOp::Root);
        }
        ops.into_iter()
    }
}

#[derive(Clone, Debug)]
pub struct SolveConfig {
    pub digits: Digits,
    pub min_target: i64,
    pub max_target: i64,
    pub ops: OpSet,
    pub concat: bool,
    pub order: bool,

    /// Keep up to K best expressions per value in each DP state.
    pub keep_per_value: usize,

    /// Pruning: drop intermediate rationals with huge denominators/numerators.
    pub max_abs_numer: i128,
    pub max_abs_denom: i128,
}

impl SolveConfig {
    pub fn basic(digits: Digits) -> Self {
        Self {
            digits,
            min_target: 0,
            max_target: 200,
            ops: OpSet::all_basic(),
            concat: true,
            order: false,
            keep_per_value: 6,
            max_abs_numer: 1_000_000_000,
            max_abs_denom: 1_000_000_000,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct SolverStats {
    pub candidates_generated: u64,
    pub candidates_kept: u64,
    pub states_visited: u64,
}

#[derive(Clone, Debug)]
pub struct SolveResult {
    pub best: BTreeMap<i64, Option<Expr>>,
    pub stats: SolverStats,
}

pub(crate) fn solve_best(config: &SolveConfig) -> SolveResult {
    let (expressions, stats) = solve_values(config);

    let best = (config.min_target..=config.max_target)
        .map(|target| {
            let key = Rational::from_i64(target);
            let expr = expressions.get(&key).and_then(|list| list.first().cloned());
            (target, expr)
        })
        .collect();

    SolveResult { best, stats }
}

#[derive(Clone, Debug)]
pub struct SolveAllResult {
    pub solutions: BTreeMap<i64, Vec<Expr>>,
    pub stats: SolverStats,
}

pub(crate) fn solve_all_limited(config: &SolveConfig, max_per_target: usize) -> SolveAllResult {
    let (expressions, stats) = solve_values(config);
    let max_per_target = max_per_target.max(1);

    let solutions = (config.min_target..=config.max_target)
        .map(|target| {
            let key = Rational::from_i64(target);
            let list = expressions
                .get(&key)
                .cloned()
                .unwrap_or_default()
                .into_iter()
                .take(max_per_target)
                .collect::<Vec<_>>();
            (target, list)
        })
        .collect();

    SolveAllResult { solutions, stats }
}

type ExprList = Vec<Expr>;

fn solve_values(config: &SolveConfig) -> (HashMap<Rational, ExprList>, SolverStats) {
    if config.min_target > config.max_target {
        return (HashMap::new(), SolverStats::default());
    }

    let mut stats = SolverStats::default();
    let expressions = if config.order {
        solve_ordered(config, &mut stats)
    } else {
        solve_unordered(config, &mut stats)
    };
    (expressions, stats)
}

fn solve_unordered(config: &SolveConfig, stats: &mut SolverStats) -> HashMap<Rational, ExprList> {
    let n = config.digits.len();
    let full_mask = (1u16 << n) - 1;

    let mut dp: Vec<HashMap<Rational, ExprList>> = vec![HashMap::new(); (full_mask + 1) as usize];

    for mask in 1..=full_mask {
        stats.states_visited += 1;
        let mut state: HashMap<Rational, ExprList> = HashMap::new();
        seed_literals_for_mask(config, mask, &mut state, stats);

        // Combine partitions.
        let mut sub = (mask - 1) & mask;
        while sub > 0 {
            let a = sub;
            let b = mask ^ a;
            if a < b {
                combine_states(
                    config,
                    &dp[a as usize],
                    &dp[b as usize],
                    &mut state,
                    stats,
                    /*preserve_order=*/ false,
                );
            }
            sub = (sub - 1) & mask;
        }

        dp[mask as usize] = state;
    }

    dp[full_mask as usize].clone()
}

fn solve_ordered(config: &SolveConfig, stats: &mut SolverStats) -> HashMap<Rational, ExprList> {
    let digits = config.digits.as_slice();
    let n = digits.len();
    let mut dp: Vec<Vec<HashMap<Rational, ExprList>>> = vec![vec![HashMap::new(); n]; n];

    for len in 1..=n {
        for i in 0..=(n - len) {
            let j = i + len - 1;
            stats.states_visited += 1;

            let mut state: HashMap<Rational, ExprList> = HashMap::new();
            seed_literals_for_interval(config, i, j, &mut state, stats);

            for k in i..j {
                let left = &dp[i][k];
                let right = &dp[k + 1][j];
                combine_states(
                    config, left, right, &mut state, stats, /*preserve_order=*/ true,
                );
            }

            dp[i][j] = state;
        }
    }

    dp[0][n - 1].clone()
}

fn seed_literals_for_mask(
    config: &SolveConfig,
    mask: u16,
    out: &mut HashMap<Rational, ExprList>,
    stats: &mut SolverStats,
) {
    let digits: Vec<u8> = config
        .digits
        .iter()
        .enumerate()
        .filter_map(|(i, d)| ((mask >> i) & 1 == 1).then_some(d))
        .collect();

    if digits.is_empty() {
        return;
    }

    if digits.len() == 1 {
        let d = digits[0];
        let lit = Expr::lit(d.to_string(), Rational::from_i64(d as i64));
        stats.candidates_generated += 1;
        insert_expr(out, lit, config.keep_per_value, stats);
        return;
    }

    if !config.concat {
        return;
    }

    for perm in permutations(&digits) {
        if perm.len() > 1 && perm[0] == 0 {
            continue;
        }
        let (text, value) = concat_digits(&perm);
        let lit = Expr::lit(text, value);
        stats.candidates_generated += 1;
        insert_expr(out, lit, config.keep_per_value, stats);
    }
}

fn seed_literals_for_interval(
    config: &SolveConfig,
    i: usize,
    j: usize,
    out: &mut HashMap<Rational, ExprList>,
    stats: &mut SolverStats,
) {
    let digits = config.digits.as_slice();
    if i == j {
        let d = digits[i];
        let lit = Expr::lit(d.to_string(), Rational::from_i64(d as i64));
        stats.candidates_generated += 1;
        insert_expr(out, lit, config.keep_per_value, stats);
        return;
    }

    if !config.concat {
        return;
    }

    let slice = &digits[i..=j];
    if slice.len() > 1 && slice[0] == 0 {
        return;
    }
    let (text, value) = concat_digits(slice);
    let lit = Expr::lit(text, value);
    stats.candidates_generated += 1;
    insert_expr(out, lit, config.keep_per_value, stats);
}

fn concat_digits(digits: &[u8]) -> (String, Rational) {
    let mut text = String::with_capacity(digits.len());
    let mut acc: i64 = 0;
    for d in digits {
        text.push(char::from(b'0' + *d));
        acc = acc * 10 + (*d as i64);
    }
    (text, Rational::from_i64(acc))
}

fn combine_states(
    config: &SolveConfig,
    left: &HashMap<Rational, ExprList>,
    right: &HashMap<Rational, ExprList>,
    out: &mut HashMap<Rational, ExprList>,
    stats: &mut SolverStats,
    preserve_order: bool,
) {
    for lexprs in left.values() {
        for rexprs in right.values() {
            for le in lexprs {
                for re in rexprs {
                    for op in config.ops.enabled_ops() {
                        // For ordered mode, we do not commute operands even for +/*.
                        if !preserve_order && op.is_commutative() {
                            let (l2, r2) = if le.sort_key() <= re.sort_key() {
                                (le, re)
                            } else {
                                (re, le)
                            };
                            maybe_emit(config, op, l2, r2, out, stats);
                        } else {
                            maybe_emit(config, op, le, re, out, stats);

                            // Also emit swapped for non-commutative ops in unordered mode.
                            if !preserve_order && !op.is_commutative() {
                                maybe_emit(config, op, re, le, out, stats);
                            }
                        }
                    }
                }
            }
        }
    }
}

fn maybe_emit(
    config: &SolveConfig,
    op: BinOp,
    left: &Expr,
    right: &Expr,
    out: &mut HashMap<Rational, ExprList>,
    stats: &mut SolverStats,
) {
    let Some(value) = op.apply(left.value(), right.value()) else {
        return;
    };
    if value.abs_numer() > config.max_abs_numer || value.abs_denom() > config.max_abs_denom {
        return;
    }

    let expr = Expr::bin(op, left.clone(), right.clone(), value);
    stats.candidates_generated += 1;
    insert_expr(out, expr, config.keep_per_value, stats);
}

fn insert_expr(
    out: &mut HashMap<Rational, ExprList>,
    expr: Expr,
    keep_per_value: usize,
    stats: &mut SolverStats,
) {
    let entry = out.entry(expr.value()).or_default();

    // Avoid exact duplicates.
    if entry.iter().any(|e| e.rendered() == expr.rendered()) {
        return;
    }

    entry.push(expr);
    entry.sort_by(|a, b| a.cmp_score_then_render(b));
    if entry.len() > keep_per_value {
        entry.truncate(keep_per_value);
    }
    stats.candidates_kept += 1;
}

fn permutations(digits: &[u8]) -> Vec<Vec<u8>> {
    let mut items = digits.to_vec();
    items.sort_unstable();

    let mut out = Vec::new();
    loop {
        out.push(items.clone());
        if !next_permutation(&mut items) {
            break;
        }
    }
    out
}

fn next_permutation(items: &mut [u8]) -> bool {
    // Standard lexicographic next_permutation.
    if items.len() < 2 {
        return false;
    }

    let mut i = items.len() - 2;
    while items[i] >= items[i + 1] {
        if i == 0 {
            return false;
        }
        i -= 1;
    }

    let mut j = items.len() - 1;
    while items[j] <= items[i] {
        j -= 1;
    }

    items.swap(i, j);
    items[i + 1..].reverse();
    true
}
