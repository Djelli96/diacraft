use super::*;

#[test]
fn numbers_are_short_and_never_negative_zero() {
    assert_eq!(num(1.5, 3), "1.5");
    assert_eq!(num(2.0, 3), "2");
    assert_eq!(num(-0.0001, 3), "0");
    assert_eq!(num(1234.56789, 3), "1234.568");
    assert_eq!(num(f64::NAN, 3), "0");
    assert_eq!(num(f64::INFINITY, 3), "0");
    assert_eq!(num(100.0, 0), "100");
}

#[test]
fn base64_matches_the_standard_vectors() {
}

#[test]
fn text_is_escaped_and_forbidden_characters_become_spaces() {
    assert_eq!(escape("a<b & \"c\" 'd' >"), "a&lt;b &amp; &quot;c&quot; &apos;d&apos; &gt;");
    assert_eq!(escape("x\u{0}y\u{1B}z\u{FFFE}"), "x y z ");
    assert_eq!(escape("tab\there"), "tab\there");
}
