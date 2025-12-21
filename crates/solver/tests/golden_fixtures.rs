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

fn assert_best_matches_fixture(mut config: SolveConfig, fixture_contents: &str) {
    let expected = parse_expected_map(fixture_contents);
    config.min_target = expected.first().map(|(n, _)| *n).unwrap_or(0);
    config.max_target = expected.last().map(|(n, _)| *n).unwrap_or(0);

    let result = digit_solver::solve_best(&config);

    let expected_digits_sorted = {
        let mut ds: Vec<u8> = config.digits.iter().collect();
        ds.sort_unstable();
        ds
    };

    for (n, expected_expr) in expected {
        let actual = result
            .best
            .get(&n)
            .unwrap_or_else(|| panic!("missing target {n} in result map"))
            .clone();

        if expected_expr == "?" {
            assert!(actual.is_none(), "expected no solution for {n}, got one");
            continue;
        }

        let actual = actual.unwrap_or_else(|| panic!("expected solution for {n}, got none"));
        assert_eq!(
            actual.value().to_i64_if_integer(),
            Some(n),
            "expression does not evaluate to target"
        );
        assert_eq!(
            actual.rendered(),
            expected_expr,
            "unexpected best expression for {n}"
        );

        let mut used_digits = digits_in_expression(actual.rendered());
        used_digits.sort_unstable();
        assert_eq!(
            used_digits, expected_digits_sorted,
            "expression uses the wrong digits"
        );
    }
}

#[test]
fn golden_basic_2_0_2_5_0_50() {
    let digits = Digits::parse("2,0,2,5").unwrap();
    let mut config = SolveConfig::basic(digits);
    config.order = false;
    config.concat = true;

    let expected_fixture = include_str!("../../../fixtures/golden_2-0-2-5_basic_0-50.txt");
    assert_best_matches_fixture(config, expected_fixture);
}

#[test]
fn golden_basic_4_4_4_0_50() {
    let digits = Digits::parse("4,4,4").unwrap();
    let mut config = SolveConfig::basic(digits);
    config.order = false;
    config.concat = true;

    let expected_fixture = include_str!("../../../fixtures/golden_4-4-4_basic_0-50.txt");
    assert_best_matches_fixture(config, expected_fixture);
}
