use super::*;

fn curve_with_knots(knots: &[f64]) -> NurbsCurve {
    NurbsCurve {
        degree: 2,
        points: vec![Point::new(0.0, 0.0), Point::new(1.0, 2.0), Point::new(2.0, 0.0)],
        weights: vec![1.0; 3],
        knots: knots.to_vec(),
    }
}

#[test]
fn a_curve_with_knots_that_fall_or_are_not_numbers_does_not_panic() {
    for knots in [
        [3.0, 2.0, 1.0, 0.0, -1.0, -2.0],
        [0.0, 0.0, 5.0, 4.0, 4.0, 4.0],
        [f64::NAN, 0.0, 0.0, 1.0, 1.0, 1.0],
        [0.0, 0.0, f64::NAN, f64::NAN, 1.0, 1.0],
        [0.0, 0.0, 0.0, f64::INFINITY, f64::INFINITY, f64::INFINITY],
        [f64::NEG_INFINITY, 0.0, 1.0, f64::INFINITY, 1.0, 0.0],
    ] {
        let curve = curve_with_knots(&knots);
        for t in [0.0, 0.5, 1.0, -7.0, 1e300, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let _ = curve.eval(t);
        }
        let _ = curve.domain();
        let _ = curve.start();
        let _ = curve.is_clamped();
        let mut budget = MAX_CURVE_WORK;
        let _ = curve.segments(&mut budget);
    }
}
