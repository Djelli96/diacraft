use super::*;

const SYMBOL_OPS: [BinaryOp; 6] = [BinaryOp::Eq, BinaryOp::Ne, BinaryOp::Ge, BinaryOp::Gt, BinaryOp::Le, BinaryOp::Lt];

/// The symbol comparisons follow IEEE whenever a number is infinite: an infinity equals itself and is neither above nor below itself,
/// and the other cases (an infinity against a number, or against the other one) are the plain order. The gap `inf - inf` is NaN, which made
/// `=`, `<>`, `>=` and `<=` of two equal infinities all false.
#[test]
fn an_infinite_number_compares_as_ieee() {
    let numbers = [f64::NEG_INFINITY, f64::MIN, -1.0, -0.0, 0.0, 1e-300, 1.0, f64::MAX, f64::INFINITY];
    for a in numbers {
        for b in numbers {
            if !(a.is_infinite() || b.is_infinite()) {
                continue;
            }
            let ieee = [a == b, a != b, a >= b, a > b, a <= b, a < b];
            for (op, want) in SYMBOL_OPS.into_iter().zip(ieee) {
                assert_eq!(compare(op, a, b), want, "{a} {op:?} {b}");
            }
        }
    }
}

/// A finite number is as before: the tolerance of 1E-9 (a number equal to itself, with it, is the same answer as the gap of zero gave).
#[test]
fn two_finite_numbers_keep_the_tolerance() {
    assert!(compare(BinaryOp::Eq, 3.0, 3.0 + 5e-10));
    assert!(!compare(BinaryOp::Eq, 3.0, 3.0 + 2e-9));
    assert!(compare(BinaryOp::Ge, 3.0, 3.0 + 5e-10) && compare(BinaryOp::Le, 3.0 + 5e-10, 3.0));
    assert!(!compare(BinaryOp::Gt, 3.0 + 5e-10, 3.0) && !compare(BinaryOp::Lt, 3.0, 3.0 + 5e-10));
    for x in [0.0, -0.0, 1.0, -7.5, f64::MAX, f64::MIN, 1e-320] {
        assert_eq!(SYMBOL_OPS.map(|op| compare(op, x, x)), [true, false, true, false, true, false], "{x}");
    }
    // A pair whose gap overflows is far apart, not equal.
    assert!(!compare(BinaryOp::Eq, f64::MAX, f64::MIN) && compare(BinaryOp::Ne, f64::MAX, f64::MIN));
    assert!(compare(BinaryOp::Gt, f64::MAX, f64::MIN) && compare(BinaryOp::Lt, f64::MIN, f64::MAX));
    assert!(!compare(BinaryOp::Le, f64::MAX, f64::MIN) && !compare(BinaryOp::Ge, f64::MIN, f64::MAX));
}

/// NaN, which no cell holds (`finish` makes `#NUM!` of one), is unchanged: every symbol comparison is false, `<>` too, because its gap is NaN.
#[test]
fn nan_compares_false_in_every_symbol_comparison_as_before() {
    for other in [f64::NAN, 0.0, 1.0, f64::INFINITY, f64::NEG_INFINITY] {
        for (a, b) in [(f64::NAN, other), (other, f64::NAN)] {
            assert_eq!(SYMBOL_OPS.map(|op| compare(op, a, b)), [false; 6], "{a} against {b}");
        }
    }
}
