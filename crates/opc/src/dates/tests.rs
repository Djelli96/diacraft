use super::*;

/// What the schema of the core properties says of each text (`xmllint`, 2026-12-12): whether it is a creation date, and whether it is a date and time.
const TEXTS: [(&str, bool, bool); 31] = [
    ("2026-11-03T09:15:00Z", true, true),
    ("2026-11-03T09:15:00.5", true, true),
    ("2026-11-03T09:15:00.5+14:00", true, true),
    (" 2026-11-03T09:15:00Z ", true, true),
    ("2026-11-03T24:00:00Z", true, true),
    ("12026-11-03T09:15:00Z", true, true),
    ("-2026-11-03T09:15:00Z", true, true),
    ("2026", true, false),
    ("2026Z", true, false),
    ("2026-11", true, false),
    ("2026-05:00", true, false),
    ("2026-11-05:00", true, false),
    ("2026-11-20", true, false),
    ("2000-02-29", true, false),
    ("-0004-02-29", true, false),
    ("", false, false),
    ("yesterday", false, false),
    ("2026-02-29", false, false),
    ("2100-02-29", false, false),
    ("12026-02-29", false, false),
    ("2026-13", false, false),
    ("0000-01-01", false, false),
    ("02026-01-01", false, false),
    ("26-01-01", false, false),
    ("2026-11-03T09:15Z", false, false),
    ("2026-11-03T09:15:60Z", false, false),
    ("2026-11-03T24:00:01Z", false, false),
    ("2026-11-03T09:15:00.Z", false, false),
    ("2026-11-03T09:15:00+14:30", false, false),
    ("2026-11-03T09:15:00Z.", false, false),
    ("\u{662}026-11-03", false, false),
];

#[test]
fn a_date_is_judged_as_the_schema_judges_it() {
    for (text, created, printed) in TEXTS {
        assert_eq!(is_w3cdtf(text), created, "creation date {text:?}");
        assert_eq!(is_date_time(text), printed, "date and time {text:?}");
    }
}

#[test]
fn a_year_of_any_length_is_read() {
    let long = "9".repeat(100_000);
    assert!(is_w3cdtf(&long));
}
