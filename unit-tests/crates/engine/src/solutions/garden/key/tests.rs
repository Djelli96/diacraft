use jiff::civil::date;

use super::*;

#[test]
fn the_windows_of_the_design() {
    let w = |lang, from, to| window_words(lang, (from, to));
    assert_eq!(w(0, date(2027, 5, 8), date(2027, 5, 11)), "May 8–11");
    assert_eq!(w(0, date(2027, 5, 11), date(2027, 5, 14)), "May 11–14");
    assert_eq!(w(0, date(2027, 4, 28), date(2027, 5, 5)), "Apr 28–May 5");
    assert_eq!(w(0, date(2027, 12, 28), date(2028, 1, 4)), "Dec 28, 2027–Jan 4, 2028");
    assert_eq!(w(0, date(2027, 5, 8), date(2027, 5, 8)), "May 8");
    assert_eq!(w(3, date(2027, 5, 8), date(2027, 5, 11)), "8–11 mai");
    assert_eq!(w(3, date(2027, 12, 28), date(2028, 1, 4)), "28 déc 2027–4 jan 2028");
    assert_eq!(sown_words(0, date(2027, 5, 1)), "May 1, 2027");
    assert_eq!(sown_words(1, date(2027, 3, 1)), "1 März 2027");
}

#[test]
fn a_name_is_one_line_of_a_bounded_length() {
    assert_eq!(shown_name("  "), "(no name)");
    assert_eq!(shown_name("a\nb\u{2028}c"), "a b c");
    let long = shown_name(&"x".repeat(5_000));
    assert_eq!(long.chars().count(), MAX_NAME_SHOWN);
    assert!(long.ends_with('…'));
    assert_eq!(first_letter("  'parsley'"), "P");
    assert_eq!(first_letter(""), "?");
}

#[test]
fn two_places_drop_the_zeros() {
    assert_eq!(two_places(6.0), "6");
    assert_eq!(two_places(15.0000001), "15");
    assert_eq!(two_places(0.25), "0.25");
    assert_eq!(two_places(100.0), "100");
}
