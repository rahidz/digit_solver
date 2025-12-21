use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tauri::Emitter;

#[derive(Clone, Default)]
struct BestSolveState {
    inner: Arc<Mutex<Option<ActiveBestSolve>>>,
}

struct ActiveBestSolve {
    run_id: u64,
    cancel: Arc<AtomicBool>,
}

#[derive(Debug, Deserialize)]
struct SolveRequest {
    digits: String,
    min: i64,
    max: i64,
    concat: bool,
    order: bool,
    pow_zero_zero_is_one: bool,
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
    ops: OpRequest,
    keep_per_value: usize,
    max_candidates_generated: u64,
    max_states_visited: u64,
    time_limit_ms: u64,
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

#[derive(Debug, Serialize, Clone)]
struct SolveResponse {
    results: Vec<SolveLine>,
    found: i64,
    smallest_missing: Option<i64>,
    stats: StatsResponse,
}

#[derive(Debug, Serialize, Clone)]
struct SolveLine {
    n: i64,
    expr: Option<String>,
}

#[derive(Debug, Serialize, Clone)]
struct StatsResponse {
    candidates_generated: u64,
    candidates_kept: u64,
    states_visited: u64,
    seed_ms: u64,
    combine_ms: u64,
    prune_ms: u64,
    elapsed_ms: u64,
    stopped_early: bool,
}

#[derive(Debug, Serialize, Clone)]
struct SolveAllResponse {
    results: Vec<SolveAllLine>,
    found: i64,
    smallest_missing: Option<i64>,
    stats: StatsResponse,
}

#[derive(Debug, Serialize, Clone)]
struct SolveAllLine {
    n: i64,
    exprs: Vec<String>,
}

#[derive(Debug, Serialize, Clone)]
struct SolveBestProgressPayload {
    run_id: u64,
    cost_limit: i32,
    done: bool,
    cancelled: bool,
    response: SolveResponse,
}

fn build_config(request: &SolveRequest) -> Result<digit_solver::SolveConfig, String> {
    let digits = digit_solver::Digits::parse(&request.digits).map_err(|e| e.to_string())?;

    let ops = digit_solver::OpSet {
        add: request.ops.add,
        sub: request.ops.sub,
        mul: request.ops.mul,
        div: request.ops.div,
        pow: request.ops.pow,
        root: request.ops.root,
    };

    Ok(digit_solver::SolveConfig {
        digits,
        min_target: request.min,
        max_target: request.max,
        ops,
        pow_zero_zero_is_one: request.pow_zero_zero_is_one,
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
        cbrt_start: request.cbrt_start,
        cbrt_after: request.cbrt_after,
        inv_start: request.inv_start,
        inv_after: request.inv_after,
        pct_start: request.pct_start,
        pct_after: request.pct_after,
        subfact_start: request.subfact_start,
        subfact_after: request.subfact_after,
        gamma_start: request.gamma_start,
        gamma_after: request.gamma_after,
        dec_start: request.dec_start,
        repeat_start_max_len: request.repeat_start_max_len,
        repeat_block_max_len: request.repeat_block_max_len,
        keep_per_value: request.keep_per_value,
        max_expr_cost: None,
        max_render_len: None,
        max_total_exprs_per_state: None,
        max_candidates_generated: (request.max_candidates_generated > 0)
            .then_some(request.max_candidates_generated),
        max_states_visited: (request.max_states_visited > 0).then_some(request.max_states_visited),
        time_limit_ms: (request.time_limit_ms > 0).then_some(request.time_limit_ms),
        max_abs_numer: 1_000_000_000,
        max_abs_denom: 1_000_000_000,
    })
}

fn solve_best_response(config: &digit_solver::SolveConfig) -> SolveResponse {
    let result = digit_solver::solve_best(config);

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

    SolveResponse {
        results,
        found,
        smallest_missing,
        stats: StatsResponse {
            candidates_generated: result.stats.candidates_generated,
            candidates_kept: result.stats.candidates_kept,
            states_visited: result.stats.states_visited,
            seed_ms: result.stats.seed_ms,
            combine_ms: result.stats.combine_ms,
            prune_ms: result.stats.prune_ms,
            elapsed_ms: result.stats.elapsed_ms,
            stopped_early: result.stats.stopped_early,
        },
    }
}

#[tauri::command]
fn solve_best(request: SolveRequest) -> Result<SolveResponse, String> {
    let config = build_config(&request)?;
    Ok(solve_best_response(&config))
}

#[tauri::command]
fn start_solve_best_progressive(
    window: tauri::Window,
    state: tauri::State<BestSolveState>,
    run_id: u64,
    request: SolveRequest,
) -> Result<(), String> {
    let base_config = build_config(&request)?;

    let cancel = Arc::new(AtomicBool::new(false));
    {
        let mut guard = state.inner.lock().map_err(|_| "state poisoned")?;
        if guard.is_some() {
            return Err("a solve is already running".to_string());
        }
        *guard = Some(ActiveBestSolve {
            run_id,
            cancel: cancel.clone(),
        });
    }

    let state_inner = state.inner.clone();

    tauri::async_runtime::spawn_blocking(move || {
        let mut cancelled = false;
        let mut last_cost: i32 = 0;
        let mut config0 = base_config.clone();
        config0.max_expr_cost = Some(0);
        let mut last_response = solve_best_response(&config0);

        let total_targets = (base_config.max_target - base_config.min_target + 1).max(0);

        let done0 = last_response.found >= total_targets;
        let payload0 = SolveBestProgressPayload {
            run_id,
            cost_limit: 0,
            done: done0,
            cancelled: false,
            response: last_response.clone(),
        };
        let _ = window.emit("solve_best_progress", payload0);
        if done0 {
            let done_payload = SolveBestProgressPayload {
                run_id,
                cost_limit: 0,
                done: true,
                cancelled: false,
                response: last_response,
            };
            let _ = window.emit("solve_best_done", done_payload);

            if let Ok(mut guard) = state_inner.lock() {
                if guard.as_ref().is_some_and(|active| active.run_id == run_id) {
                    *guard = None;
                }
            }
            return;
        }

        let mut cost_limits: Vec<i32> = (2..=20).step_by(2).map(|v| v as i32).collect();
        for v in (25..=50).step_by(5) {
            cost_limits.push(v as i32);
        }
        cost_limits.push(60);
        cost_limits.sort_unstable();
        cost_limits.dedup();

        for cost_limit in cost_limits {
            if cancel.load(Ordering::Relaxed) {
                cancelled = true;
                break;
            }

            let mut config = base_config.clone();
            config.max_expr_cost = Some(cost_limit);

            last_cost = cost_limit;
            last_response = solve_best_response(&config);

            let done = last_response.found >= total_targets;
            let payload = SolveBestProgressPayload {
                run_id,
                cost_limit,
                done,
                cancelled: false,
                response: last_response.clone(),
            };
            let _ = window.emit("solve_best_progress", payload);

            if done {
                break;
            }
        }

        if cancel.load(Ordering::Relaxed) {
            cancelled = true;
        }

        let done_payload = SolveBestProgressPayload {
            run_id,
            cost_limit: last_cost,
            done: true,
            cancelled,
            response: last_response,
        };
        let _ = window.emit("solve_best_done", done_payload);

        if let Ok(mut guard) = state_inner.lock() {
            if guard.as_ref().is_some_and(|active| active.run_id == run_id) {
                *guard = None;
            }
        }
    });

    Ok(())
}

#[tauri::command]
fn cancel_solve_best(state: tauri::State<BestSolveState>, run_id: u64) -> Result<(), String> {
    let guard = state.inner.lock().map_err(|_| "state poisoned")?;
    let Some(active) = guard.as_ref() else {
        return Err("no active solve".to_string());
    };
    if active.run_id != run_id {
        return Err("run id mismatch (stale cancel)".to_string());
    }
    active.cancel.store(true, Ordering::Relaxed);
    Ok(())
}

#[tauri::command]
fn solve_all(request: SolveRequest) -> Result<SolveAllResponse, String> {
    let config = build_config(&request)?;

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
            seed_ms: result.stats.seed_ms,
            combine_ms: result.stats.combine_ms,
            prune_ms: result.stats.prune_ms,
            elapsed_ms: result.stats.elapsed_ms,
            stopped_early: result.stats.stopped_early,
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
        .manage(BestSolveState::default())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            solve_best,
            start_solve_best_progressive,
            cancel_solve_best,
            solve_all,
            save_text_file
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
