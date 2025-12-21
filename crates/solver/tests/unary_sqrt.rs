use digit_solver::{Digits, SolveConfig};

fn digits_in_expression(expr: &str) -> Vec<u8> {
    expr.chars()
        .filter_map(|c| c.to_digit(10).map(|d| d as u8))
        .collect()
}

#[test]
fn sqrt_start_enables_new_targets() {
    let digits = Digits::parse("444").unwrap();

    let mut base = SolveConfig::basic(digits.clone());
    base.min_target = 6;
    base.max_target = 6;
    base.sqrt_start_depth = 0;
    base.sqrt_after_depth = 0;

    let base_result = digit_solver::solve_best(&base);
    assert!(
        base_result.best.get(&6).and_then(|v| v.as_ref()).is_none(),
        "expected target 6 to be missing without sqrt"
    );

    let mut with_sqrt = base;
    with_sqrt.sqrt_start_depth = 1;

    let result = digit_solver::solve_best(&with_sqrt);
    let expr = result
        .best
        .get(&6)
        .and_then(|v| v.as_ref())
        .expect("expected a solution for 6 with sqrt(start)");

    assert_eq!(expr.value().to_i64_if_integer(), Some(6));
    assert!(
        expr.rendered().contains("sqrt("),
        "expected sqrt to appear in the expression"
    );

    let mut used = digits_in_expression(expr.rendered());
    used.sort_unstable();
    assert_eq!(used, vec![4, 4, 4]);
}

#[test]
fn sqrt_after_binary_enables_new_targets() {
    let digits = Digits::parse("444").unwrap();

    let mut base = SolveConfig::basic(digits.clone());
    base.min_target = 8;
    base.max_target = 8;
    base.sqrt_start_depth = 0;
    base.sqrt_after_depth = 0;

    let base_result = digit_solver::solve_best(&base);
    assert!(
        base_result.best.get(&8).and_then(|v| v.as_ref()).is_none(),
        "expected target 8 to be missing without sqrt"
    );

    let mut with_sqrt = base;
    with_sqrt.sqrt_after_depth = 1;

    let result = digit_solver::solve_best(&with_sqrt);
    let expr = result
        .best
        .get(&8)
        .and_then(|v| v.as_ref())
        .expect("expected a solution for 8 with sqrt(after-binary)");

    assert_eq!(expr.value().to_i64_if_integer(), Some(8));
    assert!(
        expr.rendered().contains("sqrt("),
        "expected sqrt to appear in the expression"
    );

    let mut used = digits_in_expression(expr.rendered());
    used.sort_unstable();
    assert_eq!(used, vec![4, 4, 4]);
}

#[test]
fn repeated_sqrt_after_binary_depth_2_works() {
    let digits = Digits::parse("444").unwrap();

    let mut depth_1 = SolveConfig::basic(digits.clone());
    depth_1.min_target = 6;
    depth_1.max_target = 6;
    depth_1.sqrt_start_depth = 0;
    depth_1.sqrt_after_depth = 1;

    let r1 = digit_solver::solve_best(&depth_1);
    assert!(
        r1.best.get(&6).and_then(|v| v.as_ref()).is_none(),
        "expected target 6 to be missing with sqrt(after-binary) depth 1"
    );

    let mut depth_2 = depth_1;
    depth_2.sqrt_after_depth = 2;

    let r2 = digit_solver::solve_best(&depth_2);
    let expr = r2
        .best
        .get(&6)
        .and_then(|v| v.as_ref())
        .expect("expected a solution for 6 with sqrt(after-binary) depth 2");

    assert_eq!(expr.value().to_i64_if_integer(), Some(6));
    assert!(
        expr.rendered().contains("sqrt(sqrt("),
        "expected a nested sqrt in the expression: {}",
        expr.rendered()
    );

    let mut used = digits_in_expression(expr.rendered());
    used.sort_unstable();
    assert_eq!(used, vec![4, 4, 4]);
}
