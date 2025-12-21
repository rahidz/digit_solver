use digit_solver::{Digits, SolveConfig};

fn digits_in_expression(expr: &str) -> Vec<u8> {
    expr.chars()
        .filter_map(|c| c.to_digit(10).map(|d| d as u8))
        .collect()
}

#[test]
fn pct_start_enables_new_targets() {
    let digits = Digits::parse("5,0,2").unwrap();

    let mut base = SolveConfig::basic(digits.clone());
    base.min_target = 1;
    base.max_target = 1;
    base.pct_start = false;
    base.pct_after = false;

    let base_result = digit_solver::solve_best(&base);
    assert!(
        base_result.best.get(&1).and_then(|v| v.as_ref()).is_none(),
        "expected target 1 to be missing without percent(start)"
    );

    let mut with_pct = base;
    with_pct.pct_start = true;

    let result = digit_solver::solve_best(&with_pct);
    let expr = result
        .best
        .get(&1)
        .and_then(|v| v.as_ref())
        .expect("expected a solution for 1 with percent(start)");

    assert_eq!(expr.value().to_i64_if_integer(), Some(1));
    assert!(
        expr.rendered().contains('%'),
        "expected percent to appear in the expression"
    );

    let mut used = digits_in_expression(expr.rendered());
    used.sort_unstable();
    assert_eq!(used, vec![0, 2, 5]);
}

#[test]
fn pct_after_binary_enables_new_targets() {
    let digits = Digits::parse("5,5,2,2").unwrap();

    let mut base = SolveConfig::basic(digits.clone());
    base.min_target = 1;
    base.max_target = 1;
    base.ops.div = false;
    base.ops.sub = false;
    base.pct_start = false;
    base.pct_after = false;

    let base_result = digit_solver::solve_best(&base);
    assert!(
        base_result.best.get(&1).and_then(|v| v.as_ref()).is_none(),
        "expected target 1 to be missing without percent(after-binary) when division is disabled"
    );

    let mut with_pct = base;
    with_pct.pct_after = true;

    let result = digit_solver::solve_best(&with_pct);
    let expr = result
        .best
        .get(&1)
        .and_then(|v| v.as_ref())
        .expect("expected a solution for 1 with percent(after-binary)");

    assert_eq!(expr.value().to_i64_if_integer(), Some(1));
    assert!(
        expr.rendered().contains('%'),
        "expected percent to appear in the expression"
    );

    let mut used = digits_in_expression(expr.rendered());
    used.sort_unstable();
    assert_eq!(used, vec![2, 2, 5, 5]);
}
