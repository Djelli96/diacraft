//! Text in the systems' forms.

use diacraft_clipboard::text::{from_latin1, from_system, to_latin1, to_windows};

#[test]
fn windows_text_ends_its_lines_with_cr_lf_and_holds_no_nul() {
    assert_eq!(to_windows("a\nb\r\nc\rd"), "a\r\nb\r\nc\r\nd");
    assert_eq!(to_windows("a\0b"), "ab");
    assert_eq!(to_windows("A\r\0\nB"), "A\r\n\r\nB", "a NUL between CR and LF leaves two breaks");
    assert_eq!(to_windows(""), "");
}

#[test]
fn a_systems_text_leaves_no_cr_and_nothing_after_its_nul() {
    assert_eq!(from_system("a\r\nb\rc\nd\0garbage"), "a\nb\nc\nd");
    assert_eq!(from_system("Ünï\0"), "Ünï");
    assert_eq!(from_system("\0"), "");
}

#[test]
fn latin_1_holds_its_own_characters_and_marks_the_rest() {
    assert_eq!(to_latin1("aÜ✓"), [b'a', 0xdc, b'?']);
    assert_eq!(from_latin1(&[b'a', 0xdc, 0xff]), "aÜÿ");
}
