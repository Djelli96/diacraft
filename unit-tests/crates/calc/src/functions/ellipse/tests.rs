use super::*;

/// A value that is not a number comes in as a number that is not finite: every function refuses it as `#NUM!`, never a panic or an infinity out.
#[test]
fn arguments_that_are_not_finite_are_invalid() {
    let good: Resize = [0.5, 2.0, 4.0, 2.0, 8.0, 2.0];
    assert!(theta(&good).is_ok() && ecc(&good, 0.0).is_ok());
    for i in 0..6 {
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let mut r = good;
            r[i] = bad;
            assert_eq!(theta(&r), Err(CellError::Num), "argument {i} = {bad}");
            assert_eq!(ecc(&r, 0.0), Err(CellError::Num), "argument {i} = {bad}");
        }
    }
    for bad in [f64::NAN, f64::INFINITY] {
        assert_eq!(ecc(&good, bad), Err(CellError::Num));
    }
}

/// Whatever finite arguments come in, the answer is a finite number in range or `#NUM!`: -pi to 0 for the angle, above 0 for the ratio.
#[test]
fn finite_arguments_give_an_answer_in_range_or_num() {
    let values = [0.0, 1e-300, 1e-12, 0.3, 1.0, 2.5, 1e12, 1e300, -1.0, -0.0];
    for &c in &values {
        for &d in &values {
            for &w0 in &values {
                for &w1 in &values {
                    let r: Resize = [c, d, w0, 1.5, w1, 0.7];
                    match theta(&r) {
                        Ok(t) => assert!((-PI..=0.0).contains(&t), "{r:?}: {t}"),
                        Err(e) => assert_eq!(e, CellError::Num, "{r:?}"),
                    }
                    match ecc(&r, c) {
                        Ok(x) => assert!(x.is_finite() && x >= 0.0, "{r:?}: {x}"),
                        Err(e) => assert_eq!(e, CellError::Num, "{r:?}"),
                    }
                }
            }
        }
    }
}
