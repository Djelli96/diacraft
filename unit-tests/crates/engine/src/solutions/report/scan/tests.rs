use super::*;

#[test]
fn a_cell_is_plain_text_cut_at_the_cap() {
    assert_eq!(plain("  <b>bold</b> & \"quotes\"  "), "<b>bold</b> & \"quotes\"", "markup is kept as the characters it is");
    assert_eq!(plain("a\u{0}b\u{7}c\td\ne\u{2028}f\u{fffc}g\u{ffff}"), "a b c d e f g");
    let long = "x".repeat(MAX_CELL_CHARS * 3);
    let cut = plain(&long);
    assert_eq!(cut.chars().count(), MAX_CELL_CHARS);
    assert!(cut.ends_with('\u{2026}'));
    let exact = "y".repeat(MAX_CELL_CHARS);
    assert_eq!(plain(&exact), exact, "a text of the cap's length is kept whole");
    assert_eq!(plain(""), "");
    assert_eq!(plain("\u{0}\u{1}"), "");
}
