use digit_solver::{Digits, SolveConfig};

fn digits_in_expression(expr: &str) -> Vec<u8> {
    expr.chars()
        .filter_map(|c| c.to_digit(10).map(|d| d as u8))
        .collect()
}

#[test]
fn inv_start_enables_new_targets() {
    let digits = Digits::parse("3,3,3").unwrap();

    let mut base = SolveConfig::basic(digits.clone());
    base.min_target = 1;
    base.max_target = 1;
    base.inv_start = false;
    base.inv_after = false;

    let base_result = digit_solver::solve_best(&base);
    assert!(
        base_result.best.get(&1).and_then(|v| v.as_ref()).is_none(),
        "expected target 1 to be missing without inv(start)"
    );

    let mut with_inv = base;
    with_inv.inv_start = true;

    let result = digit_solver::solve_best(&with_inv);
    let expr = result
        .best
        .get(&1)
        .and_then(|v| v.as_ref())
        .expect("expected a solution for 1 with inv(start)");

    assert_eq!(expr.value().to_i64_if_integer(), Some(1));
    assert!(
        expr.rendered().contains("inv("),
        "expected inv to appear in the expression"
    );

    let mut used = digits_in_expression(expr.rendered());
    used.sort_unstable();
    assert_eq!(used, vec![3, 3, 3]);
}

#[test]
fn inv_after_binary_enables_new_targets() {
    let digits = Digits::parse("3,3,3,3").unwrap();

    let mut base = SolveConfig::basic(digits.clone());
    base.min_target = 1;
    base.max_target = 1;
    base.ops.div = false;
    base.inv_start = false;
    base.inv_after = false;

    let base_result = digit_solver::solve_best(&base);
    assert!(
        base_result.best.get(&1).and_then(|v| v.as_ref()).is_none(),
        "expected target 1 to be missing without inv(after-binary) when division is disabled"
    );

    let mut with_inv = base;
    with_inv.inv_after = true;

    let result = digit_solver::solve_best(&with_inv);
    let expr = result
        .best
        .get(&1)
        .and_then(|v| v.as_ref())
        .expect("expected a solution for 1 with inv(after-binary)");

    assert_eq!(expr.value().to_i64_if_integer(), Some(1));
    assert!(
        expr.rendered().contains("inv("),
        "expected inv to appear in the expression"
    );

    let mut used = digits_in_expression(expr.rendered());
    used.sort_unstable();
    assert_eq!(used, vec![3, 3, 3, 3]);
}
