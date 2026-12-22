use super::*;

#[test]
fn long_labels_break_at_the_middle_space() {
    assert_eq!(two_lines("Paste"), ("Paste".to_owned(), None));
    assert_eq!(two_lines("Format Painter"), ("Format".to_owned(), Some("Painter".to_owned())));
    assert_eq!(two_lines("Apply Theme to New Shapes"), ("Apply Theme".to_owned(), Some("to New Shapes".to_owned())));
    assert_eq!(two_lines("Supercalifragilistic"), ("Supercalifragilistic".to_owned(), None));
}
