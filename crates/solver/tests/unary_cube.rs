use digit_solver::{Digits, SolveConfig};

fn digits_in_expression(expr: &str) -> Vec<u8> {
    expr.chars()
        .filter_map(|c| c.to_digit(10).map(|d| d as u8))
        .collect()
}

#[test]
fn cube_start_enables_new_targets() {
    let digits = Digits::parse("1,2,3,4").unwrap();

    let mut base = SolveConfig::basic(digits.clone());
    base.min_target = 39_304;
    base.max_target = 39_304;
    base.cube_start = false;
    base.cube_after = false;

    let base_result = digit_solver::solve_best(&base);
    assert!(
        base_result
            .best
            .get(&39_304)
            .and_then(|v| v.as_ref())
            .is_none(),
        "expected target 39304 to be missing without cube(start)"
    );

    let mut with_cube = base;
    with_cube.cube_start = true;

    let result = digit_solver::solve_best(&with_cube);
    let expr = result
        .best
        .get(&39_304)
        .and_then(|v| v.as_ref())
        .expect("expected a solution for 39304 with cube(start)");

    assert_eq!(expr.value().to_i64_if_integer(), Some(39_304));
    assert!(
        expr.rendered().contains("cube("),
        "expected cube to appear in the expression"
    );

    let mut used = digits_in_expression(expr.rendered());
    used.sort_unstable();
    assert_eq!(used, vec![1, 2, 3, 4]);
}

#[test]
fn cube_after_binary_enables_new_targets() {
    let digits = Digits::parse("1,2,3,4").unwrap();

    let mut base = SolveConfig::basic(digits.clone());
    base.min_target = 10_648;
    base.max_target = 10_648;
    base.cube_start = false;
    base.cube_after = false;

    let base_result = digit_solver::solve_best(&base);
    assert!(
        base_result
            .best
            .get(&10_648)
            .and_then(|v| v.as_ref())
            .is_none(),
        "expected target 10648 to be missing without cube(after-binary)"
    );

    let mut with_cube = base;
    with_cube.cube_after = true;

    let result = digit_solver::solve_best(&with_cube);
    let expr = result
        .best
        .get(&10_648)
        .and_then(|v| v.as_ref())
        .expect("expected a solution for 10648 with cube(after-binary)");

    assert_eq!(expr.value().to_i64_if_integer(), Some(10_648));
    assert!(
        expr.rendered().contains("cube("),
        "expected cube to appear in the expression"
    );

    let mut used = digits_in_expression(expr.rendered());
    used.sort_unstable();
    assert_eq!(used, vec![1, 2, 3, 4]);
}
