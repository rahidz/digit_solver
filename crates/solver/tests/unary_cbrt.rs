use digit_solver::{Digits, SolveConfig};

fn digits_in_expression(expr: &str) -> Vec<u8> {
    expr.chars()
        .filter_map(|c| c.to_digit(10).map(|d| d as u8))
        .collect()
}

#[test]
fn cbrt_start_enables_new_targets() {
    let digits = Digits::parse("3,4,3").unwrap();

    let mut base = SolveConfig::basic(digits.clone());
    base.min_target = 7;
    base.max_target = 7;
    base.cbrt_start = false;
    base.cbrt_after = false;

    let base_result = digit_solver::solve_best(&base);
    assert!(
        base_result.best.get(&7).and_then(|v| v.as_ref()).is_none(),
        "expected target 7 to be missing without cbrt(start)"
    );

    let mut with_cbrt = base;
    with_cbrt.cbrt_start = true;

    let result = digit_solver::solve_best(&with_cbrt);
    let expr = result
        .best
        .get(&7)
        .and_then(|v| v.as_ref())
        .expect("expected a solution for 7 with cbrt(start)");

    assert_eq!(expr.value().to_i64_if_integer(), Some(7));
    assert!(
        expr.rendered().contains("cbrt("),
        "expected cbrt to appear in the expression"
    );

    let mut used = digits_in_expression(expr.rendered());
    used.sort_unstable();
    assert_eq!(used, vec![3, 3, 4]);
}

#[test]
fn cbrt_after_binary_enables_new_targets() {
    let digits = Digits::parse("3,4,3").unwrap();

    let mut base = SolveConfig::basic(digits.clone());
    base.min_target = 7;
    base.max_target = 7;
    base.ops.pow = true;
    base.cbrt_start = false;
    base.cbrt_after = false;

    let base_result = digit_solver::solve_best(&base);
    assert!(
        base_result.best.get(&7).and_then(|v| v.as_ref()).is_none(),
        "expected target 7 to be missing without cbrt(after-binary)"
    );

    let mut with_cbrt = base;
    with_cbrt.cbrt_after = true;

    let result = digit_solver::solve_best(&with_cbrt);
    let expr = result
        .best
        .get(&7)
        .and_then(|v| v.as_ref())
        .expect("expected a solution for 7 with cbrt(after-binary)");

    assert_eq!(expr.value().to_i64_if_integer(), Some(7));
    assert!(
        expr.rendered().contains("cbrt("),
        "expected cbrt to appear in the expression"
    );

    let mut used = digits_in_expression(expr.rendered());
    used.sort_unstable();
    assert_eq!(used, vec![3, 3, 4]);
}
