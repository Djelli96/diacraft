use super::*;

fn scale(paper: u32, drawing: u32) -> Option<Scale> {
    Some(Scale { paper, drawing })
}

#[test]
fn a_scale_is_two_whole_numbers_with_no_common_factor() {
    let cm = 1.0 / 2.54;
    for (paper, drawing, wanted) in [
        (1.0, 10.0, scale(1, 10)),
        (cm, 50.0 * cm, scale(1, 50)),
        (2.0 * cm, 50.0 * cm, scale(1, 25)),
        (0.125, 12.0, scale(1, 96)),
        (1.0, 1.1, scale(10, 11)),
        (1.0, 0.05, scale(20, 1)),
        (3.0, 7.0, scale(3, 7)),
        (1.0, 120.0, scale(1, 120)),
        (2.0, 2.0, None),
        (cm, cm, None),
        (1.0, 1.0 + 1e-12, None),
        (0.0, 5.0, None),
        (5.0, 0.0, None),
        (-1.0, 5.0, None),
        (f64::NAN, 1.0, None),
        (1.0, f64::INFINITY, None),
        (1.0, 1e12, None),
    ] {
        assert_eq!(Scale::of(paper, drawing), wanted, "{paper} to {drawing}");
    }
}
