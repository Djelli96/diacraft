use super::*;

const M: Measure = Measure { percent_of: 200.0, font_size: 10.0 };

#[test]
fn a_length_is_in_css_pixels_whatever_its_unit() {
    for (text, px) in [("12", 12.0), ("12px", 12.0), ("1in", 96.0), ("2.54cm", 96.0), ("25.4mm", 96.0), ("72pt", 96.0), ("6pc", 96.0)] {
        let got = length(text, M).unwrap();
        assert!((got - px).abs() < 1e-9, "{text}: {got}");
    }
    assert_eq!(length("50%", M), Some(100.0));
    assert_eq!(length("2em", M), Some(20.0));
    assert_eq!(length("2ex", M), Some(10.0));
}

#[test]
fn what_is_not_a_length_or_is_out_of_reach_is_none() {
    for text in ["", "px", "1 2", "1e999", "1e10", "NaN", "inf", "12q", "auto", "calc(1px + 2px)"] {
        assert_eq!(length(text, M), None, "{text:?}");
    }
}

#[test]
fn a_list_of_numbers_stops_at_its_cap_and_at_what_is_no_number() {
    assert_eq!(numbers("1,2 3", 8), Some(vec![1.0, 2.0, 3.0]));
    assert_eq!(numbers("", 8), Some(vec![]));
    assert_eq!(numbers("1 2 3", 2), None);
    assert_eq!(numbers("1 two", 8), None);
    assert_eq!(numbers("1e30", 8), None);
}

#[test]
fn a_transform_list_composes_in_order_and_stays_bounded() {
    let t = transform("translate(10 20) scale(2)").unwrap();
    assert_eq!(t.as_coeffs(), [2.0, 0.0, 0.0, 2.0, 10.0, 20.0]);
    assert_eq!(transform("rotate(oops)"), None);
    assert_eq!(transform("scale(1e8) scale(1e8)"), None, "past what a drawing may hold");
    assert_eq!(transform(&"scale(1) ".repeat(1000)), None, "too long");
}
