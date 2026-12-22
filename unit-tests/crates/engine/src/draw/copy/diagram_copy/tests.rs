use super::*;

#[test]
fn every_mark_of_the_table_reads_back_as_its_end() {
    for (end, name, filled) in [
        (0.0, "none", true),
        (5.0, "classic", true),
        (17.0, "classic", false),
        (22.0, "diamond", false),
        (f64::NAN, "none", true),
        (999.0, "none", true),
    ] {
        assert_eq!(arrow(end), (name, filled), "{end}");
    }
    assert_eq!(arrow(13.0), ("classic", true), "a mark the reader has no name for is the default one");
    for end in [0.0, 1.0, 5.0, 17.0, 22.0, 40.0] {
        assert!(has_mark(end), "{end}");
    }
    for end in [2.0, 13.0, 41.0] {
        assert!(!has_mark(end), "{end}");
    }
}
