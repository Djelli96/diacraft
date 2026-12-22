use super::*;

#[test]
fn a_long_location_loses_its_middle_and_keeps_the_ends() {
    assert_eq!(middle_cut("/home/ada/parts.csv", 56), "/home/ada/parts.csv");
    let cut = middle_cut("/home/ada/a-very-long-folder-name/another-long-folder/and-one-more/parts-list-2026.csv", 30);
    assert_eq!(cut.chars().count(), 30);
    assert!(cut.starts_with("/home/ada/a") && cut.ends_with("-2026.csv") && cut.contains('\u{2026}'), "{cut}");
    assert_eq!(middle_cut("", 0), "");
    assert_eq!(middle_cut("abc", 0).chars().count(), 1, "nothing is left of the ends, only the ellipsis");
    assert_eq!(middle_cut("åäö-日本語-ñ", 5).chars().count(), 5, "characters, not bytes");
}

#[test]
fn the_time_refreshed_is_told_in_the_zone_given_and_a_missing_one_is_never() {
    let utc = jiff::tz::TimeZone::UTC;
    let plus_five = jiff::tz::TimeZone::fixed(jiff::tz::Offset::from_seconds(5 * 3_600).unwrap());
    assert_eq!(refreshed_words(Some("2026-12-11T08:30:00"), &utc), "2026-12-11 08:30");
    assert_eq!(refreshed_words(Some("2026-12-11T23:30:00"), &plus_five), "2026-12-12 04:30", "across midnight");
    assert_eq!(refreshed_words(Some("2026-12-11T08:30:00Z"), &utc), "2026-12-11 08:30");
    assert_eq!(refreshed_words(None, &utc), "Never");
    assert_eq!(refreshed_words(Some("  "), &utc), "Never");
    assert_eq!(refreshed_words(Some("last Tuesday"), &utc), "last Tuesday", "a text that is no time stays as it is");
}
