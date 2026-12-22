use super::*;

#[test]
fn a_line_belongs_to_the_last_section_that_begins_at_or_before_it() {
    let firsts = [0, 3, 4, 10];
    assert_eq!(line_at(&firsts, 12, 0), Some((0, 0)));
    assert_eq!(line_at(&firsts, 12, 2), Some((0, 2)));
    assert_eq!(line_at(&firsts, 12, 3), Some((1, 0)));
    assert_eq!(line_at(&firsts, 12, 4), Some((2, 0)));
    assert_eq!(line_at(&firsts, 12, 9), Some((2, 5)));
    assert_eq!(line_at(&firsts, 12, 11), Some((3, 1)));
    assert_eq!(line_at(&firsts, 12, 12), None, "past the last line");
    assert_eq!(line_at(&[], 0, 0), None);
    assert_eq!(line_at(&[], 5, 0), None, "no section to hold it");
    assert_eq!(line_at(&firsts, u64::MAX, u64::MAX - 1), Some((3, u64::MAX - 11)));
}

#[test]
fn a_name_matches_without_its_spaces_or_its_case() {
    assert_eq!(norm("Geometry 1"), norm("geometry1"));
    assert_ne!(norm("Geometry 1"), norm("Geometry 2"));
}
