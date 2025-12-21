use digit_solver::{Digits, SolveConfig};

fn digits_in_expression(expr: &str) -> Vec<u8> {
    expr.chars()
        .filter_map(|c| c.to_digit(10).map(|d| d as u8))
        .collect()
}

#[test]
fn subfact_start_enables_new_targets() {
    let digits = Digits::parse("4,4,4").unwrap();

    let mut base = SolveConfig::basic(digits.clone());
    base.min_target = 9;
    base.max_target = 9;
    base.subfact_start = false;
    base.subfact_after = false;

    let base_result = digit_solver::solve_best(&base);
    assert!(
        base_result.best.get(&9).and_then(|v| v.as_ref()).is_none(),
        "expected target 9 to be missing without subfactorial(start)"
    );

    let mut with_subfact = base;
    with_subfact.subfact_start = true;

    let result = digit_solver::solve_best(&with_subfact);
    let expr = result
        .best
        .get(&9)
        .and_then(|v| v.as_ref())
        .expect("expected a solution for 9 with subfactorial(start)");

    assert_eq!(expr.value().to_i64_if_integer(), Some(9));
    assert!(
        expr.rendered().contains('!'),
        "expected subfactorial to appear in the expression"
    );

    let mut used = digits_in_expression(expr.rendered());
    used.sort_unstable();
    assert_eq!(used, vec![4, 4, 4]);
}

#[test]
fn subfact_after_binary_enables_new_targets() {
    let digits = Digits::parse("5,0,2").unwrap();

    let mut base = SolveConfig::basic(digits.clone());
    base.min_target = 46;
    base.max_target = 46;
    base.concat = false;
    base.subfact_start = false;
    base.subfact_after = false;

    let base_result = digit_solver::solve_best(&base);
    assert!(
        base_result.best.get(&46).and_then(|v| v.as_ref()).is_none(),
        "expected target 46 to be missing without subfactorial(after-binary)"
    );

    let mut with_subfact = base;
    with_subfact.subfact_after = true;

    let result = digit_solver::solve_best(&with_subfact);
    let expr = result
        .best
        .get(&46)
        .and_then(|v| v.as_ref())
        .expect("expected a solution for 46 with subfactorial(after-binary)");

    assert_eq!(expr.value().to_i64_if_integer(), Some(46));
    assert!(
        expr.rendered().contains('!'),
        "expected subfactorial to appear in the expression"
    );

    let mut used = digits_in_expression(expr.rendered());
    used.sort_unstable();
    assert_eq!(used, vec![0, 2, 5]);
}
