use digit_solver::{Digits, SolveConfig};

fn digits_in_expression(expr: &str) -> Vec<u8> {
    expr.chars()
        .filter_map(|c| c.to_digit(10).map(|d| d as u8))
        .collect()
}

#[test]
fn sqr_start_enables_new_targets() {
    let digits = Digits::parse("1,2,3,4").unwrap();

    let mut base = SolveConfig::basic(digits.clone());
    base.min_target = 1156;
    base.max_target = 1156;
    base.sqr_start = false;
    base.sqr_after = false;

    let base_result = digit_solver::solve_best(&base);
    assert!(
        base_result
            .best
            .get(&1156)
            .and_then(|v| v.as_ref())
            .is_none(),
        "expected target 1156 to be missing without sqr(start)"
    );

    let mut with_sqr = base;
    with_sqr.sqr_start = true;

    let result = digit_solver::solve_best(&with_sqr);
    let expr = result
        .best
        .get(&1156)
        .and_then(|v| v.as_ref())
        .expect("expected a solution for 1156 with sqr(start)");

    assert_eq!(expr.value().to_i64_if_integer(), Some(1156));
    assert!(
        expr.rendered().contains("sqr("),
        "expected sqr to appear in the expression"
    );

    let mut used = digits_in_expression(expr.rendered());
    used.sort_unstable();
    assert_eq!(used, vec![1, 2, 3, 4]);
}

#[test]
fn sqr_after_binary_enables_new_targets() {
    let digits = Digits::parse("1,2,3,4").unwrap();

    let mut base = SolveConfig::basic(digits.clone());
    base.min_target = 49;
    base.max_target = 49;
    base.sqr_start = false;
    base.sqr_after = false;

    let base_result = digit_solver::solve_best(&base);
    assert!(
        base_result.best.get(&49).and_then(|v| v.as_ref()).is_none(),
        "expected target 49 to be missing without sqr(after-binary)"
    );

    let mut with_sqr = base;
    with_sqr.sqr_after = true;

    let result = digit_solver::solve_best(&with_sqr);
    let expr = result
        .best
        .get(&49)
        .and_then(|v| v.as_ref())
        .expect("expected a solution for 49 with sqr(after-binary)");

    assert_eq!(expr.value().to_i64_if_integer(), Some(49));
    assert!(
        expr.rendered().contains("sqr("),
        "expected sqr to appear in the expression"
    );

    let mut used = digits_in_expression(expr.rendered());
    used.sort_unstable();
    assert_eq!(used, vec![1, 2, 3, 4]);
}
