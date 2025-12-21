use clap::Parser;
use digit_solver::{Digits, Expr, OpSet, SolveAllResult, SolveConfig, SolveResult, SolverStats};
use directories::ProjectDirs;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
enum UseMode {
    /// Use exactly the provided digits.
    Exact,

    /// If 4 digits are provided, also try all 3-digit subsets (drop one digit) and pick the best
    /// per-target result across them. (Expert option; can produce “partial digit” solutions.)
    DropOne,
}

impl UseMode {
    fn as_str(self) -> &'static str {
        match self {
            UseMode::Exact => "exact",
            UseMode::DropOne => "drop-one",
        }
    }
}

#[derive(Parser, Debug)]
#[command(
    name = "telraam",
    version,
    about = "Digit-expression solver (+ - * /, optional ^ and root, concatenation, order)"
)]
struct Cli {
    /// Digits to use, e.g. "1,7,8,9"
    #[arg(long)]
    digits: String,

    /// Digit-usage mode (expert). Default is `exact`.
    #[arg(long = "use", value_enum, default_value_t = UseMode::Exact)]
    use_mode: UseMode,

    /// Minimum target integer (inclusive)
    #[arg(long, default_value_t = 0)]
    min: i64,

    /// Maximum target integer (inclusive)
    #[arg(long, default_value_t = 200)]
    max: i64,

    /// Enable digit concatenation (e.g. 1 and 7 can form 17)
    #[arg(long, default_value_t = true, action = clap::ArgAction::Set)]
    concat: bool,

    /// Enforce digit order (Volgorde)
    #[arg(long, default_value_t = false, action = clap::ArgAction::Set)]
    order: bool,

    /// Disable addition (+)
    #[arg(long, default_value_t = false)]
    no_add: bool,

    /// Disable subtraction (-)
    #[arg(long, default_value_t = false)]
    no_sub: bool,

    /// Disable multiplication (*)
    #[arg(long, default_value_t = false)]
    no_mul: bool,

    /// Disable division (/)
    #[arg(long, default_value_t = false)]
    no_div: bool,

    /// Enable exponentiation (^)
    #[arg(long, default_value_t = false, action = clap::ArgAction::Set)]
    pow: bool,

    /// Treat `0^0` as `1` when exponentiation is enabled.
    ///
    /// Some puzzle variants explicitly allow this; by default this solver keeps `0^0` invalid.
    #[arg(long, default_value_t = false, action = clap::ArgAction::Set)]
    pow_zero_zero_is_one: bool,

    /// Enable nth root as root(n,x)
    #[arg(long, default_value_t = false, action = clap::ArgAction::Set)]
    root: bool,

    /// Apply sqrt() to digit literals / concatenations up to this nesting depth (0-3)
    #[arg(
        long,
        default_value_t = 0,
        value_parser = clap::value_parser!(u8).range(0..=3)
    )]
    sqrt_start_depth: u8,

    /// Apply sqrt() after binary ops up to this nesting depth (0-3)
    #[arg(
        long,
        default_value_t = 0,
        value_parser = clap::value_parser!(u8).range(0..=3)
    )]
    sqrt_after_depth: u8,

    /// Apply factorial (x!) to digit literals / concatenations up to this nesting depth (0-2)
    #[arg(
        long,
        default_value_t = 0,
        value_parser = clap::value_parser!(u8).range(0..=2)
    )]
    fact_start_depth: u8,

    /// Apply factorial (x!) after binary ops up to this nesting depth (0-2)
    #[arg(
        long,
        default_value_t = 0,
        value_parser = clap::value_parser!(u8).range(0..=2)
    )]
    fact_after_depth: u8,

    /// Enable double factorial (x!!) on digit literals / concatenations
    #[arg(long, default_value_t = false, action = clap::ArgAction::Set)]
    double_fact_start: bool,

    /// Enable double factorial (x!!) after binary ops
    #[arg(long, default_value_t = false, action = clap::ArgAction::Set)]
    double_fact_after: bool,

    /// Enable square `sqr(x)` on digit literals / concatenations
    #[arg(long, default_value_t = false, action = clap::ArgAction::Set)]
    sqr_start: bool,

    /// Enable square `sqr(x)` after binary ops
    #[arg(long, default_value_t = false, action = clap::ArgAction::Set)]
    sqr_after: bool,

    /// Enable cube `cube(x)` on digit literals / concatenations
    #[arg(long, default_value_t = false, action = clap::ArgAction::Set)]
    cube_start: bool,

    /// Enable cube `cube(x)` after binary ops
    #[arg(long, default_value_t = false, action = clap::ArgAction::Set)]
    cube_after: bool,

    /// Enable cube root `cbrt(x)` on digit literals / concatenations (exact-only)
    #[arg(long, default_value_t = false, action = clap::ArgAction::Set)]
    cbrt_start: bool,

    /// Enable cube root `cbrt(x)` after binary ops (exact-only)
    #[arg(long, default_value_t = false, action = clap::ArgAction::Set)]
    cbrt_after: bool,

    /// Enable reciprocal `inv(x)` (1/x) on digit literals / concatenations
    #[arg(long, default_value_t = false, action = clap::ArgAction::Set)]
    inv_start: bool,

    /// Enable reciprocal `inv(x)` (1/x) after binary ops
    #[arg(long, default_value_t = false, action = clap::ArgAction::Set)]
    inv_after: bool,

    /// Enable percent `x%` on digit literals / concatenations (divide by 100)
    #[arg(long, default_value_t = false, action = clap::ArgAction::Set)]
    pct_start: bool,

    /// Enable percent `x%` after binary ops (divide by 100)
    #[arg(long, default_value_t = false, action = clap::ArgAction::Set)]
    pct_after: bool,

    /// Enable subfactorial `!n` (derangements) on digit literals / concatenations
    #[arg(long, default_value_t = false, action = clap::ArgAction::Set)]
    subfact_start: bool,

    /// Enable subfactorial `!n` (derangements) after binary ops
    #[arg(long, default_value_t = false, action = clap::ArgAction::Set)]
    subfact_after: bool,

    /// Enable gamma `gamma(n) = (n-1)!` on digit literals / concatenations
    #[arg(long, default_value_t = false, action = clap::ArgAction::Set)]
    gamma_start: bool,

    /// Enable gamma `gamma(n) = (n-1)!` after binary ops
    #[arg(long, default_value_t = false, action = clap::ArgAction::Set)]
    gamma_after: bool,

    /// Enable decimal start numbers like `.8` or `.19`
    #[arg(long, default_value_t = false, action = clap::ArgAction::Set)]
    dec_start: bool,

    /// Enable repeating decimal start numbers like `.7r` or `.19r` (tail-repeat form)
    ///
    /// This value is the maximum pattern length allowed for the `.xxr` form (0-4). 0 disables.
    #[arg(
        long,
        default_value_t = 0,
        value_parser = clap::value_parser!(u8).range(0..=4)
    )]
    repeat_start_max_len: u8,

    /// Enable repeating decimal start numbers where the whole block repeats (like `.(18)r`).
    ///
    /// This value is the maximum pattern length allowed for the `.(xx)r` form (0-4). 0 disables.
    #[arg(
        long,
        default_value_t = 0,
        value_parser = clap::value_parser!(u8).range(0..=4)
    )]
    repeat_block_max_len: u8,

    /// Output file path (omit to print to stdout)
    #[arg(long)]
    output: Option<PathBuf>,

    /// Keep up to K best expressions per value per DP state
    #[arg(long, default_value_t = 6)]
    keep_per_value: usize,

    /// Stop after generating this many candidate expressions (budget).
    ///
    /// Note: results may be incomplete if this triggers.
    #[arg(long)]
    max_candidates_generated: Option<u64>,

    /// Stop after visiting this many DP states (budget).
    ///
    /// Note: results may be incomplete if this triggers.
    #[arg(long)]
    max_states_visited: Option<u64>,

    /// Stop after this many milliseconds (budget).
    ///
    /// Note: results may be incomplete if this triggers.
    #[arg(long)]
    time_limit_ms: Option<u64>,

    /// Print multiple solutions per target (bounded)
    #[arg(long, default_value_t = false, action = clap::ArgAction::Set)]
    all: bool,

    /// Maximum number of solutions to print per target when --all is enabled
    #[arg(long, default_value_t = 25)]
    max_per_target: usize,

    /// Enable on-disk caching for best-only runs (skipped when budgets are enabled).
    #[arg(long, default_value_t = false, action = clap::ArgAction::Set)]
    cache: bool,

    /// Cache directory override (defaults to an OS-specific cache directory).
    #[arg(long)]
    cache_dir: Option<PathBuf>,
}

fn main() {
    let cli = Cli::parse();
    let digits = Digits::parse(&cli.digits).unwrap_or_else(|e| fatal(&e));

    let mut ops = OpSet::all_basic();
    if cli.no_add {
        ops.add = false;
    }
    if cli.no_sub {
        ops.sub = false;
    }
    if cli.no_mul {
        ops.mul = false;
    }
    if cli.no_div {
        ops.div = false;
    }
    ops.pow = cli.pow;
    ops.root = cli.root;

    let config = SolveConfig {
        digits: digits.clone(),
        min_target: cli.min,
        max_target: cli.max,
        ops,
        pow_zero_zero_is_one: cli.pow_zero_zero_is_one,
        concat: cli.concat,
        order: cli.order,
        sqrt_start_depth: cli.sqrt_start_depth,
        sqrt_after_depth: cli.sqrt_after_depth,
        fact_start_depth: cli.fact_start_depth,
        fact_after_depth: cli.fact_after_depth,
        double_fact_start: cli.double_fact_start,
        double_fact_after: cli.double_fact_after,
        sqr_start: cli.sqr_start,
        sqr_after: cli.sqr_after,
        cube_start: cli.cube_start,
        cube_after: cli.cube_after,
        cbrt_start: cli.cbrt_start,
        cbrt_after: cli.cbrt_after,
        inv_start: cli.inv_start,
        inv_after: cli.inv_after,
        pct_start: cli.pct_start,
        pct_after: cli.pct_after,
        subfact_start: cli.subfact_start,
        subfact_after: cli.subfact_after,
        gamma_start: cli.gamma_start,
        gamma_after: cli.gamma_after,
        dec_start: cli.dec_start,
        repeat_start_max_len: cli.repeat_start_max_len,
        repeat_block_max_len: cli.repeat_block_max_len,
        keep_per_value: cli.keep_per_value,
        max_expr_cost: None,
        max_render_len: None,
        max_total_exprs_per_state: None,
        max_candidates_generated: cli.max_candidates_generated,
        max_states_visited: cli.max_states_visited,
        time_limit_ms: cli.time_limit_ms,
        max_abs_numer: 1_000_000_000,
        max_abs_denom: 1_000_000_000,
    };

    let digit_sets = digit_sets_for_use_mode(&digits, cli.use_mode, config.order);

    if cli.all {
        let result = solve_all_multi(&config, &digit_sets, cli.max_per_target);
        let rendered = render_text_report_all(&config, cli.use_mode, digit_sets.len(), &result);
        write_output(&cli.output, rendered);
        return;
    }

    let cache_enabled = cli.cache
        && cli.max_candidates_generated.is_none()
        && cli.max_states_visited.is_none()
        && cli.time_limit_ms.is_none();

    let cache_dir = if cache_enabled {
        cache_dir(cli.cache_dir.as_ref())
    } else {
        PathBuf::new()
    };

    let cache_key = if cache_enabled {
        Some(CacheKey::from_request(&config, cli.use_mode, &digit_sets))
    } else {
        None
    };

    if let (true, Some(key)) = (cache_enabled, cache_key.as_ref()) {
        let cache_path = cache_path_for_key(&cache_dir, key);
        if let Some(report) = try_load_cached_report(&cache_path, key) {
            eprintln!("cache hit: {}", cache_path.display());
            write_output(&cli.output, report);
            return;
        }
        eprintln!("cache miss: {}", cache_path.display());
    }

    let result = solve_best_multi(&config, &digit_sets);
    let rendered = render_text_report_best(&config, cli.use_mode, digit_sets.len(), &result);

    write_output(&cli.output, rendered.clone());

    if cache_enabled
        && !result.stats.stopped_early
        && let Some(key) = cache_key
    {
        let cache_path = cache_path_for_key(&cache_dir, &key);
        if let Err(e) = write_cached_report(&cache_path, &key, &rendered) {
            eprintln!("cache write failed: {}: {e}", cache_path.display());
        }
    }
}

fn fatal(message: &str) -> ! {
    eprintln!("error: {message}");
    std::process::exit(2);
}

fn write_output(output: &Option<PathBuf>, rendered: String) {
    match output {
        Some(path) => {
            std::fs::write(path, rendered)
                .unwrap_or_else(|e| fatal(&format!("failed to write {path:?}: {e}")));
        }
        None => print!("{rendered}"),
    }
}

fn digits_key(digits: &[u8], preserve_order: bool) -> String {
    let mut v: Vec<u8> = digits.to_vec();
    if !preserve_order {
        v.sort_unstable();
    }
    v.iter()
        .map(|d| d.to_string())
        .collect::<Vec<_>>()
        .join(",")
}

fn digit_sets_for_use_mode(
    digits: &Digits,
    use_mode: UseMode,
    preserve_order: bool,
) -> Vec<Digits> {
    let full = digits.as_slice();
    let mut out: Vec<Digits> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();

    let mut push = |ds: &[u8]| {
        let key = digits_key(ds, preserve_order);
        if !seen.insert(key.clone()) {
            return;
        }
        let parsed = Digits::parse(&key).expect("expected 3 or 4 digits");
        out.push(parsed);
    };

    push(full);

    if use_mode == UseMode::DropOne && full.len() == 4 {
        for drop_i in 0..full.len() {
            let mut subset: Vec<u8> = Vec::with_capacity(3);
            for (i, d) in full.iter().enumerate() {
                if i != drop_i {
                    subset.push(*d);
                }
            }
            push(&subset);
        }
    }

    out
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
struct CacheKey {
    cache_version: u32,
    mode: String,
    use_mode: String,
    digit_sets: Vec<String>,
    min_target: i64,
    max_target: i64,
    concat: bool,
    order: bool,
    #[serde(default)]
    pow_zero_zero_is_one: bool,
    ops: CacheOps,
    unary: CacheUnary,
    keep_per_value: usize,
    max_expr_cost: Option<u32>,
    max_render_len: Option<u32>,
    max_total_exprs_per_state: Option<u32>,
    max_abs_numer: i128,
    max_abs_denom: i128,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
struct CacheOps {
    add: bool,
    sub: bool,
    mul: bool,
    div: bool,
    pow: bool,
    root: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
struct CacheUnary {
    sqrt_start_depth: u8,
    sqrt_after_depth: u8,
    fact_start_depth: u8,
    fact_after_depth: u8,
    double_fact_start: bool,
    double_fact_after: bool,
    sqr_start: bool,
    sqr_after: bool,
    cube_start: bool,
    cube_after: bool,
    cbrt_start: bool,
    cbrt_after: bool,
    inv_start: bool,
    inv_after: bool,
    pct_start: bool,
    pct_after: bool,
    subfact_start: bool,
    subfact_after: bool,
    gamma_start: bool,
    gamma_after: bool,
    dec_start: bool,
    repeat_start_max_len: u8,
    repeat_block_max_len: u8,
}

impl CacheKey {
    fn from_request(config: &SolveConfig, use_mode: UseMode, digit_sets: &[Digits]) -> Self {
        Self {
            cache_version: 1,
            mode: "best".to_string(),
            use_mode: use_mode.as_str().to_string(),
            digit_sets: digit_sets
                .iter()
                .map(|d| digits_key(d.as_slice(), config.order))
                .collect(),
            min_target: config.min_target,
            max_target: config.max_target,
            concat: config.concat,
            order: config.order,
            pow_zero_zero_is_one: config.pow_zero_zero_is_one,
            ops: CacheOps {
                add: config.ops.add,
                sub: config.ops.sub,
                mul: config.ops.mul,
                div: config.ops.div,
                pow: config.ops.pow,
                root: config.ops.root,
            },
            unary: CacheUnary {
                sqrt_start_depth: config.sqrt_start_depth,
                sqrt_after_depth: config.sqrt_after_depth,
                fact_start_depth: config.fact_start_depth,
                fact_after_depth: config.fact_after_depth,
                double_fact_start: config.double_fact_start,
                double_fact_after: config.double_fact_after,
                sqr_start: config.sqr_start,
                sqr_after: config.sqr_after,
                cube_start: config.cube_start,
                cube_after: config.cube_after,
                cbrt_start: config.cbrt_start,
                cbrt_after: config.cbrt_after,
                inv_start: config.inv_start,
                inv_after: config.inv_after,
                pct_start: config.pct_start,
                pct_after: config.pct_after,
                subfact_start: config.subfact_start,
                subfact_after: config.subfact_after,
                gamma_start: config.gamma_start,
                gamma_after: config.gamma_after,
                dec_start: config.dec_start,
                repeat_start_max_len: config.repeat_start_max_len,
                repeat_block_max_len: config.repeat_block_max_len,
            },
            keep_per_value: config.keep_per_value,
            max_expr_cost: config.max_expr_cost.map(|v| v as u32),
            max_render_len: config.max_render_len.map(|v| v as u32),
            max_total_exprs_per_state: config.max_total_exprs_per_state.map(|v| v as u32),
            max_abs_numer: config.max_abs_numer,
            max_abs_denom: config.max_abs_denom,
        }
    }

    fn hash_hex(&self) -> String {
        let bytes =
            serde_json::to_vec(self).expect("cache key must be JSON-serializable (internal error)");
        blake3::hash(&bytes).to_hex().to_string()
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct CachedReportV1 {
    version: u32,
    key: CacheKey,
    report: String,
}

fn cache_dir(override_dir: Option<&PathBuf>) -> PathBuf {
    if let Some(dir) = override_dir {
        return dir.clone();
    }

    if let Some(proj) = ProjectDirs::from("com", "rahidz", "telraam") {
        return proj.cache_dir().join("cli");
    }

    PathBuf::from(".telraam-cache")
}

fn cache_path_for_key(cache_dir: &Path, key: &CacheKey) -> PathBuf {
    cache_dir.join(format!("best_{}.json", key.hash_hex()))
}

fn try_load_cached_report(cache_path: &Path, expected_key: &CacheKey) -> Option<String> {
    let contents = std::fs::read_to_string(cache_path).ok()?;
    let cached: CachedReportV1 = serde_json::from_str(&contents).ok()?;
    if cached.version != 1 {
        return None;
    }
    if cached.key != *expected_key {
        return None;
    }
    Some(cached.report)
}

fn write_cached_report(cache_path: &Path, key: &CacheKey, report: &str) -> std::io::Result<()> {
    if let Some(parent) = cache_path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let cached = CachedReportV1 {
        version: 1,
        key: key.clone(),
        report: report.to_string(),
    };

    let json = serde_json::to_vec_pretty(&cached)
        .expect("cache file must be JSON-serializable (internal error)");

    let tmp = cache_path.with_extension("json.tmp");
    std::fs::write(&tmp, json)?;
    if let Err(e) = std::fs::rename(&tmp, cache_path) {
        // Windows rename fails if destination exists; fall back to replace.
        let _ = std::fs::remove_file(cache_path);
        std::fs::rename(&tmp, cache_path).map_err(|_| e)?;
    }
    Ok(())
}

fn sum_stats(mut acc: SolverStats, stats: SolverStats) -> SolverStats {
    acc.candidates_generated = acc
        .candidates_generated
        .saturating_add(stats.candidates_generated);
    acc.candidates_kept = acc.candidates_kept.saturating_add(stats.candidates_kept);
    acc.states_visited = acc.states_visited.saturating_add(stats.states_visited);
    acc.seed_ms = acc.seed_ms.saturating_add(stats.seed_ms);
    acc.combine_ms = acc.combine_ms.saturating_add(stats.combine_ms);
    acc.prune_ms = acc.prune_ms.saturating_add(stats.prune_ms);
    acc.elapsed_ms = acc.elapsed_ms.saturating_add(stats.elapsed_ms);
    acc.stopped_early = acc.stopped_early || stats.stopped_early;
    acc
}

fn solve_best_multi(base: &SolveConfig, digit_sets: &[Digits]) -> SolveResult {
    let mut best: BTreeMap<i64, Option<Expr>> = (base.min_target..=base.max_target)
        .map(|n| (n, None))
        .collect();
    let mut stats = SolverStats::default();

    let results: Vec<SolveResult> = if digit_sets.len() <= 1 {
        digit_sets
            .iter()
            .map(|digits| {
                let mut config = base.clone();
                config.digits = digits.clone();
                digit_solver::solve_best(&config)
            })
            .collect()
    } else {
        digit_sets
            .par_iter()
            .map(|digits| {
                let mut config = base.clone();
                config.digits = digits.clone();
                digit_solver::solve_best(&config)
            })
            .collect()
    };

    for result in results {
        stats = sum_stats(stats, result.stats);

        for (n, candidate) in result.best {
            let Some(candidate) = candidate else {
                continue;
            };
            let slot = best.get_mut(&n).expect("target exists");
            let replace = match slot {
                None => true,
                Some(existing) => candidate.cmp_score_then_render(existing) == Ordering::Less,
            };
            if replace {
                *slot = Some(candidate);
            }
        }
    }

    SolveResult { best, stats }
}

fn solve_all_multi(
    base: &SolveConfig,
    digit_sets: &[Digits],
    max_per_target: usize,
) -> SolveAllResult {
    let mut solutions: BTreeMap<i64, Vec<Expr>> = (base.min_target..=base.max_target)
        .map(|n| (n, Vec::new()))
        .collect();
    let mut stats = SolverStats::default();

    // Ask each run for more than `max_per_target` so that after merging/deduping we can still keep
    // a full list when the same solution appears in multiple runs.
    let per_run_limit = max_per_target
        .saturating_mul(digit_sets.len().max(1))
        .max(max_per_target);

    let results: Vec<SolveAllResult> = if digit_sets.len() <= 1 {
        digit_sets
            .iter()
            .map(|digits| {
                let mut config = base.clone();
                config.digits = digits.clone();
                digit_solver::solve_all_limited(&config, per_run_limit)
            })
            .collect()
    } else {
        digit_sets
            .par_iter()
            .map(|digits| {
                let mut config = base.clone();
                config.digits = digits.clone();
                digit_solver::solve_all_limited(&config, per_run_limit)
            })
            .collect()
    };

    for result in results {
        stats = sum_stats(stats, result.stats);

        for (n, mut exprs) in result.solutions {
            solutions
                .get_mut(&n)
                .expect("target exists")
                .append(&mut exprs);
        }
    }

    for exprs in solutions.values_mut() {
        exprs.sort_by(|a, b| a.cmp_score_then_render(b));

        let mut seen: HashSet<String> = HashSet::new();
        exprs.retain(|e| seen.insert(e.rendered().to_string()));

        exprs.truncate(max_per_target.max(1));
    }

    SolveAllResult { solutions, stats }
}

fn render_text_report_best(
    config: &SolveConfig,
    use_mode: UseMode,
    digit_set_count: usize,
    result: &SolveResult,
) -> String {
    let mut out = String::new();

    out.push_str("Telraam (digit-solver)\n");
    out.push_str("=====================\n\n");

    out.push_str(&format!("Digits: {}\n", config.digits));
    out.push_str(&format!(
        "Use digits: {} (sets={})\n",
        use_mode.as_str(),
        digit_set_count
    ));
    out.push_str(&format!(
        "Ops: {}{}{}{}{}{}\n",
        if config.ops.add { "+" } else { "" },
        if config.ops.sub { "-" } else { "" },
        if config.ops.mul { "*" } else { "" },
        if config.ops.div { "/" } else { "" },
        if config.ops.pow { "^" } else { "" },
        if config.ops.root { "root" } else { "" },
    ));
    out.push_str(&format!(
        "Pow 0^0=1: {}\n",
        if config.pow_zero_zero_is_one {
            "yes"
        } else {
            "no"
        }
    ));
    out.push_str(&format!(
        "Concatenation: {}\n",
        if config.concat { "yes" } else { "no" }
    ));
    out.push_str(&format!(
        "Order (Volgorde): {}\n",
        if config.order { "yes" } else { "no" }
    ));
    out.push_str(&format!(
        "Unary sqrt: start_depth={}, after_depth={}\n",
        config.sqrt_start_depth, config.sqrt_after_depth
    ));
    out.push_str(&format!(
        "Unary factorial: start_depth={}, after_depth={}\n",
        config.fact_start_depth, config.fact_after_depth
    ));
    out.push_str(&format!(
        "Unary double factorial: start={}, after={}\n",
        config.double_fact_start, config.double_fact_after
    ));
    out.push_str(&format!(
        "Unary square: start={}, after={}\n",
        config.sqr_start, config.sqr_after
    ));
    out.push_str(&format!(
        "Unary cube: start={}, after={}\n",
        config.cube_start, config.cube_after
    ));
    out.push_str(&format!(
        "Unary cube root: start={}, after={}\n",
        config.cbrt_start, config.cbrt_after
    ));
    out.push_str(&format!(
        "Unary inv: start={}, after={}\n",
        config.inv_start, config.inv_after
    ));
    out.push_str(&format!(
        "Unary percent: start={}, after={}\n",
        config.pct_start, config.pct_after
    ));
    out.push_str(&format!(
        "Unary subfactorial: start={}, after={}\n",
        config.subfact_start, config.subfact_after
    ));
    out.push_str(&format!(
        "Unary gamma: start={}, after={}\n",
        config.gamma_start, config.gamma_after
    ));
    out.push_str(&format!(
        "Decimal start: {}\n",
        if config.dec_start { "yes" } else { "no" }
    ));
    out.push_str(&format!(
        "Repeating decimal max len (.xxr): {}\n",
        config.repeat_start_max_len
    ));
    out.push_str(&format!(
        "Repeating decimal block max len (.(xx)r): {}\n",
        config.repeat_block_max_len
    ));
    out.push_str(&format!(
        "Budget: max_candidates_generated={}, max_states_visited={}, time_limit_ms={}\n",
        config
            .max_candidates_generated
            .map(|v| v.to_string())
            .unwrap_or_else(|| "(none)".to_string()),
        config
            .max_states_visited
            .map(|v| v.to_string())
            .unwrap_or_else(|| "(none)".to_string()),
        config
            .time_limit_ms
            .map(|v| v.to_string())
            .unwrap_or_else(|| "(none)".to_string()),
    ));
    out.push_str(&format!(
        "Range: {}..{}\n",
        config.min_target, config.max_target
    ));

    let count_found = result.best.values().filter(|v| v.is_some()).count() as i64;
    let smallest_missing = (config.min_target..=config.max_target)
        .find(|n| result.best.get(n).and_then(|v| v.as_ref()).is_none());

    out.push_str(&format!("Found: {count_found}\n"));
    out.push_str(&format!(
        "Smallest missing: {}\n",
        smallest_missing
            .map(|n| n.to_string())
            .unwrap_or_else(|| "(none)".to_string())
    ));
    out.push_str(&format!(
        "Candidates generated: {}\n",
        result.stats.candidates_generated
    ));
    out.push_str(&format!(
        "Candidates kept: {}\n",
        result.stats.candidates_kept
    ));
    out.push_str(&format!(
        "States visited: {}\n\n",
        result.stats.states_visited
    ));
    out.push_str(&format!(
        "Timing (ms): seed={}, combine={}, prune={}\n",
        result.stats.seed_ms, result.stats.combine_ms, result.stats.prune_ms
    ));
    out.push_str(&format!("Elapsed: {} ms\n", result.stats.elapsed_ms));
    out.push_str(&format!(
        "Stopped early: {}\n\n",
        if result.stats.stopped_early {
            "yes"
        } else {
            "no"
        }
    ));

    let width = std::cmp::max(
        config.min_target.abs().to_string().len(),
        config.max_target.abs().to_string().len(),
    );

    for (n, expr) in &result.best {
        let rhs = match expr {
            Some(e) => e.rendered(),
            None => "?",
        };
        out.push_str(&format!("{n:>width$} = {rhs}\n"));
    }

    out
}

fn render_text_report_all(
    config: &SolveConfig,
    use_mode: UseMode,
    digit_set_count: usize,
    result: &SolveAllResult,
) -> String {
    let mut out = String::new();

    out.push_str("Telraam (digit-solver)\n");
    out.push_str("=====================\n\n");

    out.push_str(&format!("Digits: {}\n", config.digits));
    out.push_str(&format!(
        "Use digits: {} (sets={})\n",
        use_mode.as_str(),
        digit_set_count
    ));
    out.push_str(&format!(
        "Ops: {}{}{}{}{}{}\n",
        if config.ops.add { "+" } else { "" },
        if config.ops.sub { "-" } else { "" },
        if config.ops.mul { "*" } else { "" },
        if config.ops.div { "/" } else { "" },
        if config.ops.pow { "^" } else { "" },
        if config.ops.root { "root" } else { "" },
    ));
    out.push_str(&format!(
        "Pow 0^0=1: {}\n",
        if config.pow_zero_zero_is_one {
            "yes"
        } else {
            "no"
        }
    ));
    out.push_str(&format!(
        "Concatenation: {}\n",
        if config.concat { "yes" } else { "no" }
    ));
    out.push_str(&format!(
        "Order (Volgorde): {}\n",
        if config.order { "yes" } else { "no" }
    ));
    out.push_str(&format!(
        "Unary sqrt: start_depth={}, after_depth={}\n",
        config.sqrt_start_depth, config.sqrt_after_depth
    ));
    out.push_str(&format!(
        "Unary factorial: start_depth={}, after_depth={}\n",
        config.fact_start_depth, config.fact_after_depth
    ));
    out.push_str(&format!(
        "Unary double factorial: start={}, after={}\n",
        config.double_fact_start, config.double_fact_after
    ));
    out.push_str(&format!(
        "Unary square: start={}, after={}\n",
        config.sqr_start, config.sqr_after
    ));
    out.push_str(&format!(
        "Unary cube: start={}, after={}\n",
        config.cube_start, config.cube_after
    ));
    out.push_str(&format!(
        "Unary cube root: start={}, after={}\n",
        config.cbrt_start, config.cbrt_after
    ));
    out.push_str(&format!(
        "Unary inv: start={}, after={}\n",
        config.inv_start, config.inv_after
    ));
    out.push_str(&format!(
        "Unary percent: start={}, after={}\n",
        config.pct_start, config.pct_after
    ));
    out.push_str(&format!(
        "Unary subfactorial: start={}, after={}\n",
        config.subfact_start, config.subfact_after
    ));
    out.push_str(&format!(
        "Unary gamma: start={}, after={}\n",
        config.gamma_start, config.gamma_after
    ));
    out.push_str(&format!(
        "Decimal start: {}\n",
        if config.dec_start { "yes" } else { "no" }
    ));
    out.push_str(&format!(
        "Repeating decimal max len (.xxr): {}\n",
        config.repeat_start_max_len
    ));
    out.push_str(&format!(
        "Repeating decimal block max len (.(xx)r): {}\n",
        config.repeat_block_max_len
    ));
    out.push_str(&format!(
        "Budget: max_candidates_generated={}, max_states_visited={}, time_limit_ms={}\n",
        config
            .max_candidates_generated
            .map(|v| v.to_string())
            .unwrap_or_else(|| "(none)".to_string()),
        config
            .max_states_visited
            .map(|v| v.to_string())
            .unwrap_or_else(|| "(none)".to_string()),
        config
            .time_limit_ms
            .map(|v| v.to_string())
            .unwrap_or_else(|| "(none)".to_string()),
    ));
    out.push_str(&format!(
        "Range: {}..{}\n",
        config.min_target, config.max_target
    ));

    let count_found = result.solutions.values().filter(|v| !v.is_empty()).count() as i64;
    let smallest_missing = (config.min_target..=config.max_target).find(|n| {
        result
            .solutions
            .get(n)
            .map(|v| v.is_empty())
            .unwrap_or(true)
    });

    out.push_str(&format!("Found: {count_found}\n"));
    out.push_str(&format!(
        "Smallest missing: {}\n",
        smallest_missing
            .map(|n| n.to_string())
            .unwrap_or_else(|| "(none)".to_string())
    ));
    out.push_str(&format!(
        "Candidates generated: {}\n",
        result.stats.candidates_generated
    ));
    out.push_str(&format!(
        "Candidates kept: {}\n",
        result.stats.candidates_kept
    ));
    out.push_str(&format!(
        "States visited: {}\n\n",
        result.stats.states_visited
    ));
    out.push_str(&format!(
        "Timing (ms): seed={}, combine={}, prune={}\n",
        result.stats.seed_ms, result.stats.combine_ms, result.stats.prune_ms
    ));
    out.push_str(&format!("Elapsed: {} ms\n", result.stats.elapsed_ms));
    out.push_str(&format!(
        "Stopped early: {}\n\n",
        if result.stats.stopped_early {
            "yes"
        } else {
            "no"
        }
    ));

    let width = std::cmp::max(
        config.min_target.abs().to_string().len(),
        config.max_target.abs().to_string().len(),
    );

    for (n, exprs) in &result.solutions {
        let rhs = exprs.first().map(|e| e.rendered()).unwrap_or("?");
        out.push_str(&format!("{n:>width$} = {rhs}\n"));
    }

    out.push_str("\n====================================\n\n");

    for (n, exprs) in &result.solutions {
        for e in exprs {
            out.push_str(&format!("{n:>width$} = {}\n", e.rendered()));
        }
    }

    out
}
