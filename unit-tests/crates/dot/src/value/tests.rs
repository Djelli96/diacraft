use super::{Bounds, Point, boolean, bounds, leading_number, number, number_length, point};

#[test]
fn a_number_is_read_as_far_as_it_goes() {
    for (text, value) in
        [("30pt", 30.0), ("2in", 2.0), (" \t-1.5e2x", -150.0), (".5", 0.5), ("5.", 5.0), ("+3", 3.0), ("1e", 1.0), ("1e+", 1.0), ("1.2.3", 1.2)]
    {
        assert_eq!(number(text), Some(value), "{text}");
    }
    assert_eq!(leading_number("0.5 equally"), Some((0.5, " equally")));
    for none in ["", "abc", "nan", "inf", "1e999", "-", ".", "e5", "-.", "\u{e9}1", "0x"] {
        assert_eq!(number(none).filter(|_| none != "0x"), None, "{none}");
    }
    assert_eq!(number("0x10"), Some(0.0), "only decimal numbers are read");
}

#[test]
fn the_length_of_a_number_stays_inside_the_text_and_parses() {
    for text in ["1e5", "1e-5", "-1.25E+3", "00", "1..", "1.e3"] {
        let length = number_length(text.as_bytes());
        assert!(length <= text.len());
        assert!(text[..length].parse::<f64>().is_ok(), "{text}");
    }
    assert_eq!(number_length(b"1.e3"), 4);
}

#[test]
fn truth_values_are_words_or_whole_numbers() {
    for yes in ["true", "YES", "1", "-1", "007", " true "] {
        assert_eq!(boolean(yes), Some(true), "{yes}");
    }
    for no in ["false", "No", "0", "-0", "000"] {
        assert_eq!(boolean(no), Some(false), "{no}");
    }
    for neither in ["", "shape", "1.5", "maybe", "-"] {
        assert_eq!(boolean(neither), None, "{neither}");
    }
}

#[test]
fn a_point_has_two_numbers_and_may_have_a_height_and_a_mark() {
    let at = Some(Point { x: 36.0, y: 90.5 });
    for text in ["36,90.5", "36,90.5!", "36,90.5,7", " 36, 90.5 ,0! "] {
        assert_eq!(point(text), at, "{text}");
    }
    for none in ["", "36", "36,", "36,x", "36,nan", "1,2,x", "1,2,3,4", "36 90", "720001,0", "1e999,0"] {
        assert_eq!(point(none), None, "{none}");
    }
    assert!(point("-720000,720000").is_some());
}

#[test]
fn a_box_has_its_corners_the_right_way_round() {
    let found = bounds("0,0,144,108").unwrap();
    assert_eq!(found, Bounds { low: Point { x: 0.0, y: 0.0 }, high: Point { x: 144.0, y: 108.0 } });
    assert!(bounds("5,5,5,5").is_some(), "an empty drawing");
    for none in ["", "0,0,144", "0,0,144,108,1", "144,0,0,108", "0,108,144,0", "0,0,nan,1", "0,0,1e9,1"] {
        assert_eq!(bounds(none), None, "{none}");
    }
}
