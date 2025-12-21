use digit_solver::Rational;

#[test]
fn pow_int_works_for_integers_and_rationals() {
    let two = Rational::from_i64(2);
    assert_eq!(two.checked_pow_int(3).unwrap().to_string(), "8");
    assert!(two.checked_pow_int(0).is_some());

    let frac = Rational::from_i64(2)
        .checked_div(Rational::from_i64(3))
        .unwrap();
    assert_eq!(frac.to_string(), "2/3");
    assert_eq!(frac.checked_pow_int(2).unwrap().to_string(), "4/9");
    assert_eq!(frac.checked_pow_int(-2).unwrap().to_string(), "9/4");
}

#[test]
fn nth_root_exact_works_for_perfect_powers() {
    let eight = Rational::from_i64(8);
    assert_eq!(eight.checked_nth_root_int(3).unwrap().to_string(), "2");
    assert!(eight.checked_nth_root_int(2).is_none());

    let frac = Rational::from_i64(4)
        .checked_div(Rational::from_i64(9))
        .unwrap();
    assert_eq!(frac.checked_nth_root_int(2).unwrap().to_string(), "2/3");

    let neg = Rational::from_i64(-8);
    assert_eq!(neg.checked_nth_root_int(3).unwrap().to_string(), "-2");
    assert!(neg.checked_nth_root_int(2).is_none());
}

#[test]
fn pow_rejects_zero_to_zero() {
    let zero = Rational::from_i64(0);
    assert!(zero.checked_pow_int(0).is_none());
    assert_eq!(zero.checked_pow_int(2).unwrap().to_string(), "0");
}
