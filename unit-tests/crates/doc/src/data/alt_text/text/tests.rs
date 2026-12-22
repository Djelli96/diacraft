use super::*;

#[test]
fn white_space_is_unicodes_and_a_dot_above_is_not() {
    for blank in ["", " ", "\t\n", "\u{a0}", "\u{2003}\u{3000}", "\u{85}", "\u{2028}"] {
        assert!(is_blank(blank), "{blank:?}");
    }
    for text in ["a", " a ", "\u{b7}", "0", ".", "\u{200b}", "\u{feff}"] {
        assert!(!is_blank(text), "{text:?}");
    }
}
