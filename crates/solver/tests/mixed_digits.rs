use digit_solver::{Digits, SolveConfig};

fn digits_in_expression(expr: &str) -> Vec<u8> {
    expr.chars()
        .filter_map(|c| c.to_digit(10).map(|d| d as u8))
        .collect()
}

#[test]
fn runs_with_zero_and_duplicates() {
    // Combo requested: {2,0,2,5}
    let digits = Digits::parse("2,0,2,5").unwrap();
    let mut config = SolveConfig::basic(digits);
    config.min_target = 0;
    config.max_target = 50;
    config.concat = true;
    config.order = false;
    config.ops.pow = true;
    config.ops.root = true;

    let result = digit_solver::solve_best(&config);

    let mut expected_digits: Vec<u8> = config.digits.iter().collect();
    expected_digits.sort_unstable();

    // Ensure at least some results exist, and they all evaluate correctly and use only the digits.
    let mut any_found = false;
    for (n, expr) in &result.best {
        let Some(expr) = expr else {
            continue;
        };
        any_found = true;
        assert_eq!(expr.value().to_i64_if_integer(), Some(*n));

        let mut used = digits_in_expression(expr.rendered());
        used.sort_unstable();
        assert_eq!(used, expected_digits, "wrong digits for target {n}");
    }

    assert!(any_found, "expected to find at least one solution");
}

#[test]
fn runs_with_all_same_digit() {
    // Combo requested: {4,4,4}
    let digits = Digits::parse("444").unwrap();
    let mut config = SolveConfig::basic(digits);
    config.min_target = 0;
    config.max_target = 50;
    config.concat = true;
    config.order = false;
    config.ops.pow = true;
    config.ops.root = true;

    let result = digit_solver::solve_best(&config);

    let expected_digits: Vec<u8> = vec![4, 4, 4];

    let mut any_found = false;
    for (n, expr) in &result.best {
        let Some(expr) = expr else {
            continue;
        };
        any_found = true;
        assert_eq!(expr.value().to_i64_if_integer(), Some(*n));

        let mut used = digits_in_expression(expr.rendered());
        used.sort_unstable();
        assert_eq!(used, expected_digits, "wrong digits for target {n}");
    }

    assert!(any_found, "expected to find at least one solution");
}
