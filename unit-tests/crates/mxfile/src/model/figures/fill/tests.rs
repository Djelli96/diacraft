use super::*;

#[test]
fn a_transparency_is_within_zero_and_one_for_every_input() {
    assert_eq!(transparency(100.0, 100.0), 0.0);
    assert_eq!(transparency(50.0, 50.0), 0.75);
    assert_eq!(transparency(0.0, 100.0), 1.0);
    assert_eq!(transparency(-50.0, 100.0), 1.0);
    assert_eq!(transparency(500.0, 500.0), 0.0);
    for (f, o) in [(f64::NAN, 1.0), (1.0, f64::INFINITY), (f64::INFINITY, f64::NEG_INFINITY), (f64::MAX, f64::MAX)] {
        let t = transparency(f, o);
        assert!((0.0..=1.0).contains(&t), "{f} {o}: {t}");
    }
}

#[test]
fn a_dash_of_two_numbers_is_one_of_four_codes_by_the_order_of_the_tests() {
    assert_eq!([dash_code(1.0, 1.0), dash_code(1.0, 3.0), dash_code(1.0, 4.0), dash_code(0.0, 0.0)], [10, 10, 3, 10]);
    assert_eq!([dash_code(2.0, 4.0), dash_code(4.0, 4.0), dash_code(4.5, 1.0), dash_code(2.0, 5.0)], [9, 9, 2, 2]);
    for (a, b) in [(f64::NAN, 1.0), (1.0, f64::NAN), (f64::INFINITY, 0.0)] {
        assert!([2, 3, 9, 10].contains(&dash_code(a, b)));
    }
}

#[test]
fn an_opacity_of_the_colour_is_part_of_the_transparency() {
    assert_eq!(with_alpha(0.0, 255), 0.0);
    assert_eq!(with_alpha(0.5, 255), 0.5);
    assert!((with_alpha(0.0, 128) - (1.0 - 128.0 / 255.0)).abs() < 1e-12);
    assert_eq!(with_alpha(1.0, 0), 1.0);
}
