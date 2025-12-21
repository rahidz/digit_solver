use clap::Parser;
use digit_solver::{Digits, OpSet, SolveConfig};
use std::path::PathBuf;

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

    /// Print multiple solutions per target (bounded)
    #[arg(long, default_value_t = false, action = clap::ArgAction::Set)]
    all: bool,

    /// Maximum number of solutions to print per target when --all is enabled
    #[arg(long, default_value_t = 25)]
    max_per_target: usize,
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
        digits,
        min_target: cli.min,
        max_target: cli.max,
        ops,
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
        dec_start: cli.dec_start,
        repeat_start_max_len: cli.repeat_start_max_len,
        repeat_block_max_len: cli.repeat_block_max_len,
        keep_per_value: cli.keep_per_value,
        max_expr_cost: None,
        max_render_len: None,
        max_total_exprs_per_state: None,
        max_abs_numer: 1_000_000_000,
        max_abs_denom: 1_000_000_000,
    };

    let rendered = if cli.all {
        let result = digit_solver::solve_all_limited(&config, cli.max_per_target);
        render_text_report_all(&config, &result)
    } else {
        let result = digit_solver::solve_best(&config);
        render_text_report_best(&config, &result)
    };

    match cli.output {
        Some(path) => {
            std::fs::write(&path, rendered)
                .unwrap_or_else(|e| fatal(&format!("failed to write {path:?}: {e}")));
        }
        None => print!("{rendered}"),
    }
}

fn fatal(message: &str) -> ! {
    eprintln!("error: {message}");
    std::process::exit(2);
}

fn render_text_report_best(config: &SolveConfig, result: &digit_solver::SolveResult) -> String {
    let mut out = String::new();

    out.push_str("Telraam (digit-solver)\n");
    out.push_str("=====================\n\n");

    out.push_str(&format!("Digits: {}\n", config.digits));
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

fn render_text_report_all(config: &SolveConfig, result: &digit_solver::SolveAllResult) -> String {
    let mut out = String::new();

    out.push_str("Telraam (digit-solver)\n");
    out.push_str("=====================\n\n");

    out.push_str(&format!("Digits: {}\n", config.digits));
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
