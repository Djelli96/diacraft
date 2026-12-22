use super::*;

#[test]
fn a_date_is_the_days_from_the_epoch_and_the_part_of_the_day() {
    for (iso, formula) in [
        ("2026-03-04T00:00:00", "DATETIME(46085)"),
        ("2026-03-04T12:00:00", "DATETIME(46085.5)"),
        ("2026-03-04T18:00:00", "DATETIME(46085.75)"),
        ("1899-12-30T00:00:00", "DATETIME(0)"),
        ("1899-12-30T12:00:00", "DATETIME(0.5)"),
        ("1900-01-01T00:00:00", "DATETIME(2)"),
        ("2026-03-04T12:00:00Z", "DATETIME(46085.5)"),
        (" 2026-03-04T00:00:00 ", "DATETIME(46085)"),
    ] {
        assert_eq!(formula_of(iso).as_deref(), Some(formula), "{iso}");
    }
}

#[test]
fn a_date_below_the_epoch_has_its_time_counted_away_from_zero() {
    assert_eq!(formula_of("1899-12-29T06:00:00").as_deref(), Some("DATETIME(-1.25)"));
    assert_eq!(formula_of("1899-12-29T00:00:00").as_deref(), Some("DATETIME(-1)"));
    assert_eq!(formula_of("1899-12-28T12:00:00").as_deref(), Some("DATETIME(-2.5)"));
}

#[test]
fn a_text_that_is_no_date_has_no_formula() {
    for text in ["", "0", "yesterday", "2026-13-04T00:00:00", "2026-03-04T25:00:00", "12.5"] {
        assert_eq!(formula_of(text), None, "{text:?}");
    }
}
