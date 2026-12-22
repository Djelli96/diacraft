use super::*;

#[test]
fn a_tag_is_capital_letters_a_hyphen_and_a_number() {
    let tag = |letter: &str, number| Some(Tag { letter: letter.to_owned(), number });
    assert_eq!(parse("V-0"), tag("V", 0));
    assert_eq!(parse(" E-12 "), tag("E", 12));
    assert_eq!(parse("ABCD-999999999"), tag("ABCD", 999_999_999));
    for other in ["", "-1", "V-", "V1", "v-1", "V-1a", "V- 1", "V--1", "ABCDE-1", "V-1000000000", "HV-101-A", "\u{c9}-1"] {
        assert_eq!(parse(other), None, "{other:?}");
    }
}
