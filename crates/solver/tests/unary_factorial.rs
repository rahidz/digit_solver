use digit_solver::{Digits, SolveConfig};

fn digits_in_expression(expr: &str) -> Vec<u8> {
    expr.chars()
        .filter_map(|c| c.to_digit(10).map(|d| d as u8))
        .collect()
}

#[test]
fn factorial_start_enables_new_targets() {
    let digits = Digits::parse("444").unwrap();

    let mut base = SolveConfig::basic(digits.clone());
    base.min_target = 24;
    base.max_target = 24;
    base.fact_start_depth = 0;
    base.fact_after_depth = 0;

    let base_result = digit_solver::solve_best(&base);
    assert!(
        base_result.best.get(&24).and_then(|v| v.as_ref()).is_none(),
        "expected target 24 to be missing without factorial"
    );

    let mut with_fact = base;
    with_fact.fact_start_depth = 1;

    let result = digit_solver::solve_best(&with_fact);
    let expr = result
        .best
        .get(&24)
        .and_then(|v| v.as_ref())
        .expect("expected a solution for 24 with factorial(start)");

    assert_eq!(expr.value().to_i64_if_integer(), Some(24));
    assert!(
        expr.rendered().contains('!'),
        "expected factorial to appear in the expression"
    );

    let mut used = digits_in_expression(expr.rendered());
    used.sort_unstable();
    assert_eq!(used, vec![4, 4, 4]);
}

#[test]
fn factorial_after_binary_enables_new_targets() {
    let digits = Digits::parse("2,2,2,2").unwrap();

    let mut base = SolveConfig::basic(digits.clone());
    base.min_target = 24;
    base.max_target = 24;
    base.fact_start_depth = 0;
    base.fact_after_depth = 0;

    let base_result = digit_solver::solve_best(&base);
    assert!(
        base_result.best.get(&24).and_then(|v| v.as_ref()).is_none(),
        "expected target 24 to be missing without factorial(after-binary)"
    );

    let mut with_fact = base;
    with_fact.fact_after_depth = 1;

    let result = digit_solver::solve_best(&with_fact);
    let expr = result
        .best
        .get(&24)
        .and_then(|v| v.as_ref())
        .expect("expected a solution for 24 with factorial(after-binary)");

    assert_eq!(expr.value().to_i64_if_integer(), Some(24));
    assert!(
        expr.rendered().contains('!'),
        "expected factorial to appear in the expression"
    );

    let mut used = digits_in_expression(expr.rendered());
    used.sort_unstable();
    assert_eq!(used, vec![2, 2, 2, 2]);
}

#[test]
fn factorial_twice_depth_2_works() {
    let digits = Digits::parse("333").unwrap();

    let mut depth_1 = SolveConfig::basic(digits.clone());
    depth_1.min_target = 720;
    depth_1.max_target = 720;
    depth_1.fact_start_depth = 1;
    depth_1.fact_after_depth = 0;

    let r1 = digit_solver::solve_best(&depth_1);
    assert!(
        r1.best.get(&720).and_then(|v| v.as_ref()).is_none(),
        "expected target 720 to be missing with factorial depth 1"
    );

    let mut depth_2 = depth_1;
    depth_2.fact_start_depth = 2;

    let r2 = digit_solver::solve_best(&depth_2);
    let expr = r2
        .best
        .get(&720)
        .and_then(|v| v.as_ref())
        .expect("expected a solution for 720 with factorial depth 2");

    assert_eq!(expr.value().to_i64_if_integer(), Some(720));
    assert!(
        expr.rendered().contains("!)!"),
        "expected factorial-of-factorial rendering in the expression: {}",
        expr.rendered()
    );

    let mut used = digits_in_expression(expr.rendered());
    used.sort_unstable();
    assert_eq!(used, vec![3, 3, 3]);
}
