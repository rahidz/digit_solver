use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::time::{Duration, Instant};

use crate::expr::{BinOp, Expr, ExprOrigin, UnaryOp};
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

    /// If true, treat `0^0` as `1` when exponentiation is enabled.
    ///
    /// Some puzzle variants (e.g. certain "year game" rules) explicitly allow this.
    /// By default we keep `0^0` invalid.
    pub pow_zero_zero_is_one: bool,
    pub concat: bool,
    pub order: bool,

    /// Enable `sqrt(x)` applied to digit literals / concatenations, up to this nesting depth.
    ///
    /// Examples:
    /// - depth 0: disabled
    /// - depth 1: `sqrt(x)`
    /// - depth 2: `sqrt(sqrt(x))`
    /// - depth 3: `sqrt(sqrt(sqrt(x)))`
    pub sqrt_start_depth: u8,

    /// Enable `sqrt(x)` applied after binary ops, up to this nesting depth.
    pub sqrt_after_depth: u8,

    /// Enable `x!` applied to digit literals / concatenations, up to this nesting depth.
    ///
    /// Example: with depth 2, the solver may generate `(x!)!`.
    pub fact_start_depth: u8,

    /// Enable `x!` applied after binary ops, up to this nesting depth.
    pub fact_after_depth: u8,

    /// Enable `x!!` (double factorial) applied to digit literals / concatenations.
    pub double_fact_start: bool,

    /// Enable `x!!` (double factorial) applied after binary ops.
    pub double_fact_after: bool,

    /// Enable `sqr(x)` (square) applied to digit literals / concatenations.
    pub sqr_start: bool,

    /// Enable `sqr(x)` (square) applied after binary ops.
    pub sqr_after: bool,

    /// Enable `cube(x)` applied to digit literals / concatenations.
    pub cube_start: bool,

    /// Enable `cube(x)` applied after binary ops.
    pub cube_after: bool,

    /// Enable `cbrt(x)` (cube root) applied to digit literals / concatenations.
    ///
    /// Exact-only: applied only when the value is an exact rational perfect cube.
    pub cbrt_start: bool,

    /// Enable `cbrt(x)` (cube root) applied after binary ops.
    pub cbrt_after: bool,

    /// Enable `inv(x)` (reciprocal / 1/x) applied to digit literals / concatenations.
    pub inv_start: bool,

    /// Enable `inv(x)` (reciprocal / 1/x) applied after binary ops.
    pub inv_after: bool,

    /// Enable percent `%` (divide by 100) applied to digit literals / concatenations.
    pub pct_start: bool,

    /// Enable percent `%` (divide by 100) applied after binary ops.
    pub pct_after: bool,

    /// Enable subfactorial `!n` (derangements) applied to digit literals / concatenations.
    ///
    /// Exact-only and integer-only: `!n` is generated only when the value is a non-negative integer
    /// within the solver's safety limits.
    pub subfact_start: bool,

    /// Enable subfactorial `!n` (derangements) applied after binary ops.
    pub subfact_after: bool,

    /// Enable gamma `gamma(x)` applied to digit literals / concatenations.
    ///
    /// Integer-only: for positive integers, `gamma(n) = (n-1)!`.
    pub gamma_start: bool,

    /// Enable gamma `gamma(x)` applied after binary ops.
    pub gamma_after: bool,

    /// Enable decimal literals formed from digit sequences, printed like `.8` or `.19`.
    ///
    /// Semantics: for digit string `d1d2..dk`, `.d1d2..dk = (d1d2..dk) / 10^k`.
    ///
    /// This is a Telraam-style "unary start number" operation: it is generated directly from
    /// digit literals / concatenations, not from arbitrary intermediate results.
    pub dec_start: bool,

    /// Enable repeating decimals formed from digit sequences, printed like `.7r`, `.19r`, or `.(189)r`.
    ///
    /// Semantics: for digit string `d1d2..dk`, `.d1d2..dkr = 0.d1d2..d(k-1)\overline{dk}`.
    /// In other words: the last digit repeats forever (e.g. `.79r = 0.7\overline{9} = 0.8`).
    ///
    /// The maximum pattern length allowed. Set to 0 to disable.
    pub repeat_start_max_len: u8,

    /// Enable repeating decimals where the whole block repeats, printed like `.(18)r` or `.(189)r`.
    ///
    /// Semantics: for digit string `d1d2..dk`, `.(d1d2..dk)r = 0.\overline{d1d2..dk} = (d1d2..dk) / (10^k - 1)`.
    ///
    /// The maximum pattern length allowed. Set to 0 to disable.
    pub repeat_block_max_len: u8,

    /// Keep up to K best expressions per value in each DP state.
    pub keep_per_value: usize,

    /// Optional pruning: drop expressions above this weighted op-cost.
    pub max_expr_cost: Option<i32>,

    /// Optional pruning: drop expressions whose rendered form exceeds this length.
    pub max_render_len: Option<usize>,

    /// Optional pruning: cap the total number of expressions stored per DP state (across all values).
    pub max_total_exprs_per_state: Option<usize>,

    /// Optional budget: stop after generating this many candidate expressions.
    ///
    /// Note: if this triggers, results may be incomplete.
    pub max_candidates_generated: Option<u64>,

    /// Optional budget: stop after visiting this many DP states.
    ///
    /// Note: if this triggers, results may be incomplete.
    pub max_states_visited: Option<u64>,

    /// Optional budget: stop after this wall-clock time limit (milliseconds).
    ///
    /// Note: if this triggers, results may be incomplete.
    pub time_limit_ms: Option<u64>,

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
            pow_zero_zero_is_one: false,
            concat: true,
            order: false,
            sqrt_start_depth: 0,
            sqrt_after_depth: 0,
            fact_start_depth: 0,
            fact_after_depth: 0,
            double_fact_start: false,
            double_fact_after: false,
            sqr_start: false,
            sqr_after: false,
            cube_start: false,
            cube_after: false,
            cbrt_start: false,
            cbrt_after: false,
            inv_start: false,
            inv_after: false,
            pct_start: false,
            pct_after: false,
            subfact_start: false,
            subfact_after: false,
            gamma_start: false,
            gamma_after: false,
            dec_start: false,
            repeat_start_max_len: 0,
            repeat_block_max_len: 0,
            keep_per_value: 6,
            max_expr_cost: None,
            max_render_len: None,
            max_total_exprs_per_state: None,
            max_candidates_generated: None,
            max_states_visited: None,
            time_limit_ms: None,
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
    pub seed_ms: u64,
    pub combine_ms: u64,
    pub prune_ms: u64,
    pub elapsed_ms: u64,
    pub stopped_early: bool,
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

fn duration_ms_u64(duration: Duration) -> u64 {
    duration.as_millis().try_into().unwrap_or(u64::MAX)
}

fn solve_values(config: &SolveConfig) -> (HashMap<Rational, ExprList>, SolverStats) {
    if config.min_target > config.max_target {
        return (HashMap::new(), SolverStats::default());
    }

    let started = Instant::now();
    let deadline = config
        .time_limit_ms
        .map(|ms| started + Duration::from_millis(ms));
    let has_duplicate_digits = {
        let mut seen = [false; 10];
        let mut dup = false;
        for d in config.digits.iter() {
            let idx = d as usize;
            if idx < seen.len() {
                if seen[idx] {
                    dup = true;
                    break;
                }
                seen[idx] = true;
            }
        }
        dup
    };

    let mut ctx = SolveContext {
        deadline,
        has_duplicate_digits,
        stopped: false,
    };

    let mut stats = SolverStats::default();
    let expressions = if config.order {
        solve_ordered(config, &mut stats, &mut ctx)
    } else {
        solve_unordered(config, &mut stats, &mut ctx)
    };
    stats.elapsed_ms = duration_ms_u64(started.elapsed());
    stats.stopped_early = ctx.stopped;
    (expressions, stats)
}

struct SolveContext {
    deadline: Option<Instant>,
    has_duplicate_digits: bool,
    stopped: bool,
}

impl SolveContext {
    fn check_stop(&mut self, config: &SolveConfig, stats: &SolverStats) -> bool {
        if self.stopped {
            return true;
        }
        if let Some(limit) = config.max_candidates_generated
            && stats.candidates_generated >= limit
        {
            self.stopped = true;
            return true;
        }
        if let Some(limit) = config.max_states_visited
            && stats.states_visited >= limit
        {
            self.stopped = true;
            return true;
        }
        if let Some(deadline) = self.deadline
            && Instant::now() >= deadline
        {
            self.stopped = true;
            return true;
        }
        false
    }
}

fn solve_unordered(
    config: &SolveConfig,
    stats: &mut SolverStats,
    ctx: &mut SolveContext,
) -> HashMap<Rational, ExprList> {
    let n = config.digits.len();
    let full_mask = (1u16 << n) - 1;

    let mut dp: Vec<HashMap<Rational, ExprList>> = vec![HashMap::new(); (full_mask + 1) as usize];
    let mut subset_cache: HashMap<u64, HashMap<Rational, ExprList>> = HashMap::new();

    for mask in 1..=full_mask {
        if ctx.check_stop(config, stats) {
            break;
        }

        let subset_key = if ctx.has_duplicate_digits {
            let mut digits: [u8; 4] = [0; 4];
            let mut len: usize = 0;
            for (i, d) in config.digits.iter().enumerate() {
                if ((mask >> i) & 1) == 1 {
                    digits[len] = d;
                    len += 1;
                }
            }
            digits[..len].sort_unstable();
            let mut key: u64 = len as u64;
            for d in digits.into_iter().take(len) {
                key = (key << 4) | (d as u64);
            }
            Some(key)
        } else {
            None
        };

        if let Some(key) = subset_key
            && let Some(cached) = subset_cache.get(&key)
        {
            dp[mask as usize] = cached.clone();
            continue;
        }

        stats.states_visited += 1;
        let mut state: HashMap<Rational, ExprList> = HashMap::new();
        let seed_started = Instant::now();
        seed_literals_for_mask(config, mask, &mut state, stats, ctx);
        stats.seed_ms = stats
            .seed_ms
            .saturating_add(duration_ms_u64(seed_started.elapsed()));
        if ctx.check_stop(config, stats) {
            dp[mask as usize] = state;
            break;
        }

        // Combine partitions.
        let mut sub = (mask - 1) & mask;
        while sub > 0 {
            if ctx.check_stop(config, stats) {
                break;
            }
            let a = sub;
            let b = mask ^ a;
            if a < b {
                let combine_started = Instant::now();
                combine_states(
                    config,
                    &dp[a as usize],
                    &dp[b as usize],
                    &mut state,
                    stats,
                    /*preserve_order=*/ false,
                    ctx,
                );
                stats.combine_ms = stats
                    .combine_ms
                    .saturating_add(duration_ms_u64(combine_started.elapsed()));
            }
            sub = (sub - 1) & mask;
        }

        let prune_started = Instant::now();
        cap_total_exprs(config, &mut state);
        stats.prune_ms = stats
            .prune_ms
            .saturating_add(duration_ms_u64(prune_started.elapsed()));

        if let Some(key) = subset_key {
            subset_cache.insert(key, state.clone());
        }
        dp[mask as usize] = state;
        if ctx.check_stop(config, stats) {
            break;
        }
    }

    dp[full_mask as usize].clone()
}

fn solve_ordered(
    config: &SolveConfig,
    stats: &mut SolverStats,
    ctx: &mut SolveContext,
) -> HashMap<Rational, ExprList> {
    let digits = config.digits.as_slice();
    let n = digits.len();
    let mut dp: Vec<Vec<HashMap<Rational, ExprList>>> = vec![vec![HashMap::new(); n]; n];

    for len in 1..=n {
        for i in 0..=(n - len) {
            if ctx.check_stop(config, stats) {
                break;
            }
            let j = i + len - 1;
            stats.states_visited += 1;

            let mut state: HashMap<Rational, ExprList> = HashMap::new();
            let seed_started = Instant::now();
            seed_literals_for_interval(config, i, j, &mut state, stats, ctx);
            stats.seed_ms = stats
                .seed_ms
                .saturating_add(duration_ms_u64(seed_started.elapsed()));
            if ctx.check_stop(config, stats) {
                dp[i][j] = state;
                break;
            }

            for k in i..j {
                if ctx.check_stop(config, stats) {
                    break;
                }
                let left = &dp[i][k];
                let right = &dp[k + 1][j];
                let combine_started = Instant::now();
                combine_states(
                    config, left, right, &mut state, stats, /*preserve_order=*/ true, ctx,
                );
                stats.combine_ms = stats
                    .combine_ms
                    .saturating_add(duration_ms_u64(combine_started.elapsed()));
            }

            let prune_started = Instant::now();
            cap_total_exprs(config, &mut state);
            stats.prune_ms = stats
                .prune_ms
                .saturating_add(duration_ms_u64(prune_started.elapsed()));
            dp[i][j] = state;
        }
        if ctx.check_stop(config, stats) {
            break;
        }
    }

    dp[0][n - 1].clone()
}

fn seed_literals_for_mask(
    config: &SolveConfig,
    mask: u16,
    out: &mut HashMap<Rational, ExprList>,
    stats: &mut SolverStats,
    ctx: &mut SolveContext,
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
        if ctx.check_stop(config, stats) {
            return;
        }
        let d = digits[0];
        let lit = Expr::lit(d.to_string(), Rational::from_i64(d as i64));
        stats.candidates_generated += 1;
        insert_expr(config, out, lit.clone(), stats, ctx);
        emit_unary_start(config, lit.clone(), out, stats, ctx);

        if config.dec_start
            && let Some(dec_value) = UnaryOp::Dec.apply(&lit)
        {
            let dec = Expr::unary(UnaryOp::Dec, lit.clone(), dec_value, ExprOrigin::Start);
            stats.candidates_generated += 1;
            insert_expr(config, out, dec.clone(), stats, ctx);
            emit_unary_start(config, dec, out, stats, ctx);
        }

        if config.repeat_start_max_len >= 1
            && let Some(rep_value) = UnaryOp::RepeatTail.apply(&lit)
        {
            let rep = Expr::unary(UnaryOp::RepeatTail, lit, rep_value, ExprOrigin::Start);
            stats.candidates_generated += 1;
            insert_expr(config, out, rep.clone(), stats, ctx);
            emit_unary_start(config, rep, out, stats, ctx);
        }
        return;
    }

    let wants_sequences = config.concat
        || config.dec_start
        || (config.repeat_start_max_len as usize) >= digits.len()
        || (config.repeat_block_max_len as usize) >= digits.len();
    if !wants_sequences {
        return;
    }

    for perm in permutations(&digits) {
        if ctx.check_stop(config, stats) {
            break;
        }
        let (text, value) = concat_digits(&perm);
        if config.concat && !(perm.len() > 1 && perm[0] == 0) {
            let lit = Expr::lit(text.clone(), value);
            stats.candidates_generated += 1;
            insert_expr(config, out, lit.clone(), stats, ctx);
            emit_unary_start(config, lit, out, stats, ctx);
        }

        if config.dec_start {
            let inner = Expr::lit(text.clone(), value);
            let Some(dec_value) = UnaryOp::Dec.apply(&inner) else {
                continue;
            };
            let dec = Expr::unary(UnaryOp::Dec, inner, dec_value, ExprOrigin::Start);
            stats.candidates_generated += 1;
            insert_expr(config, out, dec.clone(), stats, ctx);
            emit_unary_start(config, dec, out, stats, ctx);
        }

        if config.repeat_start_max_len > 0 && perm.len() <= config.repeat_start_max_len as usize {
            let inner = Expr::lit(text.clone(), value);
            let Some(rep_value) = UnaryOp::RepeatTail.apply(&inner) else {
                continue;
            };
            let rep = Expr::unary(UnaryOp::RepeatTail, inner, rep_value, ExprOrigin::Start);
            stats.candidates_generated += 1;
            insert_expr(config, out, rep.clone(), stats, ctx);
            emit_unary_start(config, rep, out, stats, ctx);
        }

        if config.repeat_block_max_len > 0
            && perm.len() >= 2
            && perm.len() <= config.repeat_block_max_len as usize
        {
            let inner = Expr::lit(text.clone(), value);
            let Some(rep_value) = UnaryOp::RepeatBlock.apply(&inner) else {
                continue;
            };
            let rep = Expr::unary(UnaryOp::RepeatBlock, inner, rep_value, ExprOrigin::Start);
            stats.candidates_generated += 1;
            insert_expr(config, out, rep.clone(), stats, ctx);
            emit_unary_start(config, rep, out, stats, ctx);
        }
    }
}

fn seed_literals_for_interval(
    config: &SolveConfig,
    i: usize,
    j: usize,
    out: &mut HashMap<Rational, ExprList>,
    stats: &mut SolverStats,
    ctx: &mut SolveContext,
) {
    let digits = config.digits.as_slice();
    if i == j {
        if ctx.check_stop(config, stats) {
            return;
        }
        let d = digits[i];
        let lit = Expr::lit(d.to_string(), Rational::from_i64(d as i64));
        stats.candidates_generated += 1;
        insert_expr(config, out, lit.clone(), stats, ctx);
        emit_unary_start(config, lit.clone(), out, stats, ctx);

        if config.dec_start
            && let Some(dec_value) = UnaryOp::Dec.apply(&lit)
        {
            let dec = Expr::unary(UnaryOp::Dec, lit.clone(), dec_value, ExprOrigin::Start);
            stats.candidates_generated += 1;
            insert_expr(config, out, dec.clone(), stats, ctx);
            emit_unary_start(config, dec, out, stats, ctx);
        }

        if config.repeat_start_max_len >= 1
            && let Some(rep_value) = UnaryOp::RepeatTail.apply(&lit)
        {
            let rep = Expr::unary(UnaryOp::RepeatTail, lit, rep_value, ExprOrigin::Start);
            stats.candidates_generated += 1;
            insert_expr(config, out, rep.clone(), stats, ctx);
            emit_unary_start(config, rep, out, stats, ctx);
        }
        return;
    }

    let slice = &digits[i..=j];
    let wants_sequences = config.concat
        || config.dec_start
        || (config.repeat_start_max_len as usize) >= slice.len()
        || (config.repeat_block_max_len as usize) >= slice.len();
    if !wants_sequences {
        return;
    }

    let (text, value) = concat_digits(slice);
    if config.concat && !(slice.len() > 1 && slice[0] == 0) {
        let lit = Expr::lit(text.clone(), value);
        stats.candidates_generated += 1;
        insert_expr(config, out, lit.clone(), stats, ctx);
        emit_unary_start(config, lit, out, stats, ctx);
    }

    if config.dec_start {
        let inner = Expr::lit(text.clone(), value);
        if let Some(dec_value) = UnaryOp::Dec.apply(&inner) {
            let dec = Expr::unary(UnaryOp::Dec, inner, dec_value, ExprOrigin::Start);
            stats.candidates_generated += 1;
            insert_expr(config, out, dec.clone(), stats, ctx);
            emit_unary_start(config, dec, out, stats, ctx);
        }
    }

    if config.repeat_start_max_len > 0 && slice.len() <= config.repeat_start_max_len as usize {
        let inner = Expr::lit(text.clone(), value);
        if let Some(rep_value) = UnaryOp::RepeatTail.apply(&inner) {
            let rep = Expr::unary(UnaryOp::RepeatTail, inner, rep_value, ExprOrigin::Start);
            stats.candidates_generated += 1;
            insert_expr(config, out, rep.clone(), stats, ctx);
            emit_unary_start(config, rep, out, stats, ctx);
        }
    }

    if config.repeat_block_max_len > 0
        && slice.len() >= 2
        && slice.len() <= config.repeat_block_max_len as usize
    {
        let inner = Expr::lit(text, value);
        if let Some(rep_value) = UnaryOp::RepeatBlock.apply(&inner) {
            let rep = Expr::unary(UnaryOp::RepeatBlock, inner, rep_value, ExprOrigin::Start);
            stats.candidates_generated += 1;
            insert_expr(config, out, rep.clone(), stats, ctx);
            emit_unary_start(config, rep, out, stats, ctx);
        }
    }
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
    ctx: &mut SolveContext,
) {
    for lexprs in left.values() {
        if ctx.check_stop(config, stats) {
            return;
        }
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
                            maybe_emit(config, op, l2, r2, out, stats, ctx);
                        } else {
                            maybe_emit(config, op, le, re, out, stats, ctx);

                            // Also emit swapped for non-commutative ops in unordered mode.
                            if !preserve_order
                                && !op.is_commutative()
                                && le.rendered() != re.rendered()
                            {
                                maybe_emit(config, op, re, le, out, stats, ctx);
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
    ctx: &mut SolveContext,
) {
    if ctx.check_stop(config, stats) {
        return;
    }
    let Some(value) = (match op {
        BinOp::Pow => {
            const MAX_ABS_POW_EXP: i64 = 12;
            let Some(exp) = right.value().to_i64_if_integer() else {
                return;
            };
            if exp.abs() > MAX_ABS_POW_EXP {
                return;
            }
            let base = left.value();
            if exp == 0 && base.numer() == 0 {
                config.pow_zero_zero_is_one.then_some(Rational::from_i64(1))
            } else {
                base.checked_pow_int(exp)
            }
        }
        _ => op.apply(left.value(), right.value()),
    }) else {
        return;
    };
    if value.abs_numer() > config.max_abs_numer || value.abs_denom() > config.max_abs_denom {
        return;
    }

    let expr = Expr::bin(op, left.clone(), right.clone(), value);
    stats.candidates_generated += 1;
    insert_expr(config, out, expr.clone(), stats, ctx);
    emit_unary_after_binary(config, expr, out, stats, ctx);
}

fn emit_unary_start(
    config: &SolveConfig,
    base: Expr,
    out: &mut HashMap<Rational, ExprList>,
    stats: &mut SolverStats,
    ctx: &mut SolveContext,
) {
    emit_unary_chain(
        config,
        base.clone(),
        UnaryOp::Sqrt,
        config.sqrt_start_depth,
        ExprOrigin::Start,
        out,
        stats,
        ctx,
    );
    emit_unary_chain(
        config,
        base.clone(),
        UnaryOp::Fact,
        config.fact_start_depth,
        ExprOrigin::Start,
        out,
        stats,
        ctx,
    );
    emit_unary_chain(
        config,
        base.clone(),
        UnaryOp::Sqr,
        if config.sqr_start { 1 } else { 0 },
        ExprOrigin::Start,
        out,
        stats,
        ctx,
    );
    emit_unary_chain(
        config,
        base.clone(),
        UnaryOp::Cube,
        if config.cube_start { 1 } else { 0 },
        ExprOrigin::Start,
        out,
        stats,
        ctx,
    );
    emit_unary_chain(
        config,
        base.clone(),
        UnaryOp::Cbrt,
        if config.cbrt_start { 1 } else { 0 },
        ExprOrigin::Start,
        out,
        stats,
        ctx,
    );
    emit_unary_chain(
        config,
        base.clone(),
        UnaryOp::Inv,
        if config.inv_start { 1 } else { 0 },
        ExprOrigin::Start,
        out,
        stats,
        ctx,
    );
    emit_unary_chain(
        config,
        base.clone(),
        UnaryOp::Pct,
        if config.pct_start { 1 } else { 0 },
        ExprOrigin::Start,
        out,
        stats,
        ctx,
    );
    emit_unary_chain(
        config,
        base.clone(),
        UnaryOp::Subfact,
        if config.subfact_start { 1 } else { 0 },
        ExprOrigin::Start,
        out,
        stats,
        ctx,
    );
    emit_unary_chain(
        config,
        base.clone(),
        UnaryOp::Gamma,
        if config.gamma_start { 1 } else { 0 },
        ExprOrigin::Start,
        out,
        stats,
        ctx,
    );
    emit_unary_chain(
        config,
        base,
        UnaryOp::DoubleFact,
        if config.double_fact_start { 1 } else { 0 },
        ExprOrigin::Start,
        out,
        stats,
        ctx,
    );
}

fn emit_unary_after_binary(
    config: &SolveConfig,
    base: Expr,
    out: &mut HashMap<Rational, ExprList>,
    stats: &mut SolverStats,
    ctx: &mut SolveContext,
) {
    emit_unary_chain(
        config,
        base.clone(),
        UnaryOp::Sqrt,
        config.sqrt_after_depth,
        ExprOrigin::AfterBinary,
        out,
        stats,
        ctx,
    );
    emit_unary_chain(
        config,
        base.clone(),
        UnaryOp::Fact,
        config.fact_after_depth,
        ExprOrigin::AfterBinary,
        out,
        stats,
        ctx,
    );
    emit_unary_chain(
        config,
        base.clone(),
        UnaryOp::Sqr,
        if config.sqr_after { 1 } else { 0 },
        ExprOrigin::AfterBinary,
        out,
        stats,
        ctx,
    );
    emit_unary_chain(
        config,
        base.clone(),
        UnaryOp::Cube,
        if config.cube_after { 1 } else { 0 },
        ExprOrigin::AfterBinary,
        out,
        stats,
        ctx,
    );
    emit_unary_chain(
        config,
        base.clone(),
        UnaryOp::Cbrt,
        if config.cbrt_after { 1 } else { 0 },
        ExprOrigin::AfterBinary,
        out,
        stats,
        ctx,
    );
    emit_unary_chain(
        config,
        base.clone(),
        UnaryOp::Inv,
        if config.inv_after { 1 } else { 0 },
        ExprOrigin::AfterBinary,
        out,
        stats,
        ctx,
    );
    emit_unary_chain(
        config,
        base.clone(),
        UnaryOp::Pct,
        if config.pct_after { 1 } else { 0 },
        ExprOrigin::AfterBinary,
        out,
        stats,
        ctx,
    );
    emit_unary_chain(
        config,
        base.clone(),
        UnaryOp::Subfact,
        if config.subfact_after { 1 } else { 0 },
        ExprOrigin::AfterBinary,
        out,
        stats,
        ctx,
    );
    emit_unary_chain(
        config,
        base.clone(),
        UnaryOp::Gamma,
        if config.gamma_after { 1 } else { 0 },
        ExprOrigin::AfterBinary,
        out,
        stats,
        ctx,
    );
    emit_unary_chain(
        config,
        base,
        UnaryOp::DoubleFact,
        if config.double_fact_after { 1 } else { 0 },
        ExprOrigin::AfterBinary,
        out,
        stats,
        ctx,
    );
}

#[allow(clippy::too_many_arguments)]
fn emit_unary_chain(
    config: &SolveConfig,
    base: Expr,
    op: UnaryOp,
    max_depth: u8,
    origin: ExprOrigin,
    out: &mut HashMap<Rational, ExprList>,
    stats: &mut SolverStats,
    ctx: &mut SolveContext,
) {
    if max_depth == 0 {
        return;
    }

    let mut current = base;
    for _ in 0..max_depth {
        if ctx.check_stop(config, stats) {
            return;
        }
        let Some(value) = op.apply(&current) else {
            break;
        };
        if value.abs_numer() > config.max_abs_numer || value.abs_denom() > config.max_abs_denom {
            break;
        }

        let next = Expr::unary(op, current, value, origin);
        stats.candidates_generated += 1;
        insert_expr(config, out, next.clone(), stats, ctx);
        current = next;
    }
}

fn insert_expr(
    config: &SolveConfig,
    out: &mut HashMap<Rational, ExprList>,
    expr: Expr,
    stats: &mut SolverStats,
    ctx: &mut SolveContext,
) {
    if ctx.stopped {
        return;
    }
    if let Some(max_cost) = config.max_expr_cost
        && expr.op_cost() > max_cost
    {
        ctx.check_stop(config, stats);
        return;
    }
    if let Some(max_len) = config.max_render_len
        && expr.rendered().len() > max_len
    {
        ctx.check_stop(config, stats);
        return;
    }
    if !rendered_uses_only_input_digits(config.digits.as_slice(), expr.rendered()) {
        ctx.check_stop(config, stats);
        return;
    }

    let entry = out.entry(expr.value()).or_default();

    // Avoid exact duplicates.
    if entry.iter().any(|e| e.rendered() == expr.rendered()) {
        ctx.check_stop(config, stats);
        return;
    }

    entry.push(expr);
    entry.sort_by(|a, b| a.cmp_score_then_render(b));
    if entry.len() > config.keep_per_value {
        entry.truncate(config.keep_per_value);
    }
    stats.candidates_kept += 1;
    ctx.check_stop(config, stats);
}

fn rendered_uses_only_input_digits(digits: &[u8], rendered: &str) -> bool {
    let mut allowed = [false; 10];
    for d in digits {
        if let Some(slot) = allowed.get_mut(*d as usize) {
            *slot = true;
        }
    }
    for b in rendered.bytes() {
        if b.is_ascii_digit() {
            let idx = (b - b'0') as usize;
            if !allowed.get(idx).copied().unwrap_or(false) {
                return false;
            }
        }
    }
    true
}

fn cap_total_exprs(config: &SolveConfig, state: &mut HashMap<Rational, ExprList>) {
    let Some(max_total) = config.max_total_exprs_per_state else {
        return;
    };
    if max_total == 0 {
        state.clear();
        return;
    }

    let total: usize = state.values().map(|v| v.len()).sum();
    if total <= max_total {
        return;
    }

    let mut all: Vec<Expr> = Vec::with_capacity(total);
    for list in state.values_mut() {
        all.append(list);
    }

    all.sort_by(|a, b| a.cmp_score_then_render(b));
    all.truncate(max_total);

    state.clear();
    for expr in all {
        state.entry(expr.value()).or_default().push(expr);
    }

    for list in state.values_mut() {
        list.sort_by(|a, b| a.cmp_score_then_render(b));
        if list.len() > config.keep_per_value {
            list.truncate(config.keep_per_value);
        }
    }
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

#[cfg(test)]
mod tests {
    use super::rendered_uses_only_input_digits;

    #[test]
    fn rendered_digit_guard_allows_only_input_digits() {
        let digits = [1, 7, 8, 9];

        assert!(rendered_uses_only_input_digits(&digits, "17/(8+9)"));
        assert!(rendered_uses_only_input_digits(&digits, "sqrt(98-17)"));
        assert!(rendered_uses_only_input_digits(&digits, ".19r"));

        assert!(!rendered_uses_only_input_digits(&digits, "2+7"));
        assert!(!rendered_uses_only_input_digits(&digits, "inv(10)"));
        assert!(!rendered_uses_only_input_digits(&digits, ".0"));
    }
}
