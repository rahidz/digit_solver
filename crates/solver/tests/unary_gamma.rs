use digit_solver::{Digits, SolveConfig};

fn digits_in_expression(expr: &str) -> Vec<u8> {
    expr.chars()
        .filter_map(|c| c.to_digit(10).map(|d| d as u8))
        .collect()
}

#[test]
fn gamma_start_enables_new_targets() {
    let digits = Digits::parse("4,4,4").unwrap();

    let mut base = SolveConfig::basic(digits.clone());
    base.min_target = 6;
    base.max_target = 6;
    base.gamma_start = false;
    base.gamma_after = false;

    let base_result = digit_solver::solve_best(&base);
    assert!(
        base_result.best.get(&6).and_then(|v| v.as_ref()).is_none(),
        "expected target 6 to be missing without gamma(start)"
    );

    let mut with_gamma = base;
    with_gamma.gamma_start = true;

    let result = digit_solver::solve_best(&with_gamma);
    let expr = result
        .best
        .get(&6)
        .and_then(|v| v.as_ref())
        .expect("expected a solution for 6 with gamma(start)");

    assert_eq!(expr.value().to_i64_if_integer(), Some(6));
    assert!(
        expr.rendered().contains("gamma("),
        "expected gamma to appear in the expression"
    );

    let mut used = digits_in_expression(expr.rendered());
    used.sort_unstable();
    assert_eq!(used, vec![4, 4, 4]);
}

#[test]
fn gamma_after_binary_enables_new_targets() {
    let digits = Digits::parse("5,0,2").unwrap();

    let mut base = SolveConfig::basic(digits.clone());
    base.min_target = 26;
    base.max_target = 26;
    base.concat = false;
    base.gamma_start = false;
    base.gamma_after = false;

    let base_result = digit_solver::solve_best(&base);
    assert!(
        base_result.best.get(&26).and_then(|v| v.as_ref()).is_none(),
        "expected target 26 to be missing without gamma(after-binary)"
    );

    let mut with_gamma = base;
    with_gamma.gamma_after = true;

    let result = digit_solver::solve_best(&with_gamma);
    let expr = result
        .best
        .get(&26)
        .and_then(|v| v.as_ref())
        .expect("expected a solution for 26 with gamma(after-binary)");

    assert_eq!(expr.value().to_i64_if_integer(), Some(26));
    assert!(
        expr.rendered().contains("gamma("),
        "expected gamma to appear in the expression"
    );

    let mut used = digits_in_expression(expr.rendered());
    used.sort_unstable();
    assert_eq!(used, vec![0, 2, 5]);
}
