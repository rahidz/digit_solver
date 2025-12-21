use digit_solver::{Digits, SolveConfig};

fn digits_in_expression(expr: &str) -> Vec<u8> {
    expr.chars()
        .filter_map(|c| c.to_digit(10).map(|d| d as u8))
        .collect()
}

fn parse_expected_map(contents: &str) -> Vec<(i64, String)> {
    let mut out = Vec::new();
    for (line_no, line) in contents.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let Some((lhs, rhs)) = line.split_once('=') else {
            panic!("bad fixture line {line_no}: {line:?}");
        };
        let n: i64 = lhs
            .parse()
            .unwrap_or_else(|_| panic!("bad fixture number {lhs:?}"));
        out.push((n, rhs.to_string()));
    }
    out
}

#[test]
fn unordered_concat_basic_ops_matches_fixture_0_to_20() {
    let digits = Digits::parse("1,7,8,9").unwrap();
    let mut config = SolveConfig::basic(digits);
    config.min_target = 0;
    config.max_target = 20;
    config.order = false;
    config.concat = true;

    let result = digit_solver::solve_best(&config);

    let expected_fixture = include_str!("../../../fixtures/mvp_1-7-8-9_basic_0-20.txt");
    let expected = parse_expected_map(expected_fixture);

    let expected_digits_sorted = {
        let mut ds: Vec<u8> = config.digits.iter().collect();
        ds.sort_unstable();
        ds
    };

    for (n, expected_expr) in expected {
        let expr = result
            .best
            .get(&n)
            .unwrap_or_else(|| panic!("missing target {n} in result map"))
            .clone()
            .unwrap_or_else(|| panic!("expected solution for {n}, got none"));

        assert_eq!(
            expr.value().to_i64_if_integer(),
            Some(n),
            "expression does not evaluate to target"
        );
        assert_eq!(
            expr.rendered(),
            expected_expr,
            "unexpected best expression for {n}"
        );

        let mut used_digits = digits_in_expression(expr.rendered());
        used_digits.sort_unstable();
        assert_eq!(
            used_digits, expected_digits_sorted,
            "expression uses the wrong digits"
        );
    }
}

#[test]
fn all_mode_keeps_best_first_and_returns_multiple_solutions() {
    let digits = Digits::parse("1,7,8,9").unwrap();
    let mut config = SolveConfig::basic(digits);
    config.min_target = 0;
    config.max_target = 5;
    config.order = false;
    config.concat = true;

    let all = digit_solver::solve_all_limited(&config, 5);

    // Sanity: at least one target should have multiple solutions in basic mode.
    assert!(
        all.solutions.values().any(|v| v.len() > 1),
        "expected at least one target to have multiple solutions"
    );

    // Best solution in all-mode must match best-only mode.
    let best = digit_solver::solve_best(&config);
    for (n, best_expr) in &best.best {
        let best_expr = best_expr.as_ref().unwrap();
        let all_best = all.solutions.get(n).unwrap().first().unwrap();
        assert_eq!(
            all_best.rendered(),
            best_expr.rendered(),
            "all-mode first solution differs from best-only for {n}"
        );
    }

    // Also match the known best fixture for 0..5.
    let expected_fixture = include_str!("../../../fixtures/mvp_1-7-8-9_basic_0-20.txt");
    let expected = parse_expected_map(expected_fixture);
    for (n, expected_expr) in expected.into_iter().filter(|(n, _)| *n <= 5) {
        let all_best = all.solutions.get(&n).unwrap().first().unwrap();
        assert_eq!(all_best.rendered(), expected_expr);
    }
}

#[test]
fn ordered_mode_preserves_digit_sequence() {
    let digits = Digits::parse("1-7-8-9").unwrap();
    let mut config = SolveConfig::basic(digits);
    config.min_target = 0;
    config.max_target = 10;
    config.order = true;
    config.concat = true;

    let result = digit_solver::solve_best(&config);

    let expected_digits: Vec<u8> = config.digits.iter().collect();

    for (n, expr) in &result.best {
        let Some(expr) = expr else {
            continue;
        };

        assert_eq!(
            expr.value().to_i64_if_integer(),
            Some(*n),
            "expression does not evaluate to target"
        );
        assert_eq!(
            digits_in_expression(expr.rendered()),
            expected_digits,
            "ordered-mode expression does not preserve digit sequence"
        );
    }
}
