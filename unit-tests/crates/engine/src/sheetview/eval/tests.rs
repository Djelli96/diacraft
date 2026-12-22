use super::*;

#[test]
fn a_text_is_cut_as_a_write_cuts_it_and_the_front_is_counted() {
    assert_eq!(cut_text("  =1+2 "), ("1+2", 3));
    assert_eq!(cut_text("=1"), ("1", 1));
    assert_eq!(cut_text("1"), ("1", 0));
    assert_eq!(cut_text("   "), ("", 3));
    assert_eq!(cut_text("==1"), ("=1", 1), "only one `=` goes");
    assert_eq!(cut_text("= 1"), (" 1", 1));
    assert_eq!(cut_text(""), ("", 0));
}

#[test]
fn the_words_of_a_fault_name_the_character_and_never_cut_a_character() {
    assert_eq!(fault_words(ParseErrorKind::ExpectedOperand, "1+*2", 2), "a value is due at character 3");
    assert_eq!(fault_words(ParseErrorKind::UnexpectedEnd, "é+", 3), "the formula ends too soon: something is due at character 3");
    // An offset inside a character, or past the end, is read as the end.
    assert!(fault_words(ParseErrorKind::BadName, "é", 1).contains("character 2"));
    assert!(fault_words(ParseErrorKind::BadName, "ab", 99).contains("character 3"));
}
