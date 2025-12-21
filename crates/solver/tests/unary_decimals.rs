use digit_solver::{Digits, SolveConfig};

fn digits_in_expression(expr: &str) -> Vec<u8> {
    expr.chars()
        .filter_map(|c| c.to_digit(10).map(|d| d as u8))
        .collect()
}

#[test]
fn tail_repeat_and_dec_enable_target_31_without_concat() {
    // Matches legacy Telraam example:
    // 31 = (7-.8)/.19r where `.19r` means 0.1\overline{9} = 0.2.
    let digits = Digits::parse("1,7,8,9").unwrap();

    let mut base = SolveConfig::basic(digits.clone());
    base.min_target = 31;
    base.max_target = 31;
    base.concat = false;
    base.dec_start = false;
    base.repeat_start_max_len = 0;
    base.repeat_block_max_len = 0;

    let base_result = digit_solver::solve_best(&base);
    assert!(
        base_result.best.get(&31).and_then(|v| v.as_ref()).is_none(),
        "expected 31 to be missing without decimals/repeats when concat=false"
    );

    let mut with_ops = base;
    with_ops.dec_start = true;
    with_ops.repeat_start_max_len = 2;

    let result = digit_solver::solve_best(&with_ops);
    let expr = result
        .best
        .get(&31)
        .and_then(|v| v.as_ref())
        .expect("expected 31 to be solvable with decimal + tail-repeat");

    assert_eq!(expr.value().to_i64_if_integer(), Some(31));
    assert_eq!(expr.rendered(), "(7-.8)/.19r");

    let mut used = digits_in_expression(expr.rendered());
    used.sort_unstable();
    assert_eq!(used, vec![1, 7, 8, 9]);
}

#[test]
fn block_repeat_enables_target_37_without_concat() {
    // Matches legacy Telraam example:
    // 37 = 7/.(189)r where `.(189)r` means 0.\overline{189} = 189/999.
    let digits = Digits::parse("1,7,8,9").unwrap();

    let mut config = SolveConfig::basic(digits);
    config.min_target = 37;
    config.max_target = 37;
    config.concat = false;
    config.dec_start = false;
    config.repeat_start_max_len = 0;
    config.repeat_block_max_len = 3;

    let result = digit_solver::solve_best(&config);
    let expr = result
        .best
        .get(&37)
        .and_then(|v| v.as_ref())
        .expect("expected 37 to be solvable with block-repeat");

    assert_eq!(expr.value().to_i64_if_integer(), Some(37));
    assert_eq!(expr.rendered(), "7/.(189)r");

    let mut used = digits_in_expression(expr.rendered());
    used.sort_unstable();
    assert_eq!(used, vec![1, 7, 8, 9]);
}
