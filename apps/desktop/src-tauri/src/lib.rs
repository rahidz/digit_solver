use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
struct SolveRequest {
    digits: String,
    min: i64,
    max: i64,
    concat: bool,
    order: bool,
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
    dec_start: bool,
    repeat_start_max_len: u8,
    repeat_block_max_len: u8,
    ops: OpRequest,
    keep_per_value: usize,
}

#[derive(Debug, Deserialize)]
struct OpRequest {
    add: bool,
    sub: bool,
    mul: bool,
    div: bool,
    pow: bool,
    root: bool,
}

#[derive(Debug, Serialize)]
struct SolveResponse {
    results: Vec<SolveLine>,
    found: i64,
    smallest_missing: Option<i64>,
    stats: StatsResponse,
}

#[derive(Debug, Serialize)]
struct SolveLine {
    n: i64,
    expr: Option<String>,
}

#[derive(Debug, Serialize)]
struct StatsResponse {
    candidates_generated: u64,
    candidates_kept: u64,
    states_visited: u64,
}

#[derive(Debug, Serialize)]
struct SolveAllResponse {
    results: Vec<SolveAllLine>,
    found: i64,
    smallest_missing: Option<i64>,
    stats: StatsResponse,
}

#[derive(Debug, Serialize)]
struct SolveAllLine {
    n: i64,
    exprs: Vec<String>,
}

#[tauri::command]
fn solve_best(request: SolveRequest) -> Result<SolveResponse, String> {
    let digits = digit_solver::Digits::parse(&request.digits).map_err(|e| e.to_string())?;

    let ops = digit_solver::OpSet {
        add: request.ops.add,
        sub: request.ops.sub,
        mul: request.ops.mul,
        div: request.ops.div,
        pow: request.ops.pow,
        root: request.ops.root,
    };

    let config = digit_solver::SolveConfig {
        digits,
        min_target: request.min,
        max_target: request.max,
        ops,
        concat: request.concat,
        order: request.order,
        sqrt_start_depth: request.sqrt_start_depth,
        sqrt_after_depth: request.sqrt_after_depth,
        fact_start_depth: request.fact_start_depth,
        fact_after_depth: request.fact_after_depth,
        double_fact_start: request.double_fact_start,
        double_fact_after: request.double_fact_after,
        sqr_start: request.sqr_start,
        sqr_after: request.sqr_after,
        cube_start: request.cube_start,
        cube_after: request.cube_after,
        dec_start: request.dec_start,
        repeat_start_max_len: request.repeat_start_max_len,
        repeat_block_max_len: request.repeat_block_max_len,
        keep_per_value: request.keep_per_value,
        max_expr_cost: None,
        max_render_len: None,
        max_total_exprs_per_state: None,
        max_abs_numer: 1_000_000_000,
        max_abs_denom: 1_000_000_000,
    };

    let result = digit_solver::solve_best(&config);

    let found = result.best.values().filter(|v| v.is_some()).count() as i64;
    let smallest_missing = (config.min_target..=config.max_target)
        .find(|n| result.best.get(n).and_then(|v| v.as_ref()).is_none());

    let results = result
        .best
        .into_iter()
        .map(|(n, expr)| SolveLine {
            n,
            expr: expr.map(|e| e.rendered().to_string()),
        })
        .collect();

    Ok(SolveResponse {
        results,
        found,
        smallest_missing,
        stats: StatsResponse {
            candidates_generated: result.stats.candidates_generated,
            candidates_kept: result.stats.candidates_kept,
            states_visited: result.stats.states_visited,
        },
    })
}

#[tauri::command]
fn solve_all(request: SolveRequest) -> Result<SolveAllResponse, String> {
    let digits = digit_solver::Digits::parse(&request.digits).map_err(|e| e.to_string())?;

    let ops = digit_solver::OpSet {
        add: request.ops.add,
        sub: request.ops.sub,
        mul: request.ops.mul,
        div: request.ops.div,
        pow: request.ops.pow,
        root: request.ops.root,
    };

    let config = digit_solver::SolveConfig {
        digits,
        min_target: request.min,
        max_target: request.max,
        ops,
        concat: request.concat,
        order: request.order,
        sqrt_start_depth: request.sqrt_start_depth,
        sqrt_after_depth: request.sqrt_after_depth,
        fact_start_depth: request.fact_start_depth,
        fact_after_depth: request.fact_after_depth,
        double_fact_start: request.double_fact_start,
        double_fact_after: request.double_fact_after,
        sqr_start: request.sqr_start,
        sqr_after: request.sqr_after,
        cube_start: request.cube_start,
        cube_after: request.cube_after,
        dec_start: request.dec_start,
        repeat_start_max_len: request.repeat_start_max_len,
        repeat_block_max_len: request.repeat_block_max_len,
        keep_per_value: request.keep_per_value,
        max_expr_cost: None,
        max_render_len: None,
        max_total_exprs_per_state: None,
        max_abs_numer: 1_000_000_000,
        max_abs_denom: 1_000_000_000,
    };

    let result = digit_solver::solve_all_limited(&config, request.keep_per_value);

    let found = result.solutions.values().filter(|v| !v.is_empty()).count() as i64;
    let smallest_missing = (config.min_target..=config.max_target).find(|n| {
        result
            .solutions
            .get(n)
            .map(|v| v.is_empty())
            .unwrap_or(true)
    });

    let results = result
        .solutions
        .into_iter()
        .map(|(n, exprs)| SolveAllLine {
            n,
            exprs: exprs
                .into_iter()
                .map(|e| e.rendered().to_string())
                .collect(),
        })
        .collect();

    Ok(SolveAllResponse {
        results,
        found,
        smallest_missing,
        stats: StatsResponse {
            candidates_generated: result.stats.candidates_generated,
            candidates_kept: result.stats.candidates_kept,
            states_visited: result.stats.states_visited,
        },
    })
}

#[tauri::command]
fn save_text_file(path: String, contents: String) -> Result<(), String> {
    std::fs::write(&path, contents).map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            solve_best,
            solve_all,
            save_text_file
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
