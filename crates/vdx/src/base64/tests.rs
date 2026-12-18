use super::*;

fn bytes(text: &str) -> Result<Vec<u8>, Refused> {
    decode([text].into_iter(), 64)
}

/// The vectors of RFC 4648 section 10, with and without their padding.
#[test]
fn the_standard_s_vectors_decode_with_padding_and_without() {
    for (text, want) in
        [("", ""), ("Zg==", "f"), ("Zm8=", "fo"), ("Zm9v", "foo"), ("Zm9vYg==", "foob"), ("Zm9vYmE=", "fooba"), ("Zm9vYmFy", "foobar")]
    {
        assert_eq!(bytes(text).unwrap(), want.as_bytes(), "{text}");
        assert_eq!(bytes(text.trim_end_matches('=')).unwrap(), want.as_bytes(), "{text} with no padding");
    }
}

#[test]
fn white_space_is_skipped_wherever_it_is_and_the_text_may_come_in_pieces() {
    assert_eq!(bytes(" Z\r\ng =\n= \t").unwrap(), b"f");
    assert_eq!(decode(["Zm9", "vYm", "Fy"].into_iter(), 64).unwrap(), b"foobar");
}

#[test]
fn any_other_character_padding_in_the_middle_and_a_lone_character_are_refused() {
    for text in ["Zm9*", "Zm-_", "Zg==Zg==", "Z", "Zm9vY", "=", "Z===", "Zg=", "Zm9v=", "Zm8==", "Zg===", "\u{e9}"] {
        assert_eq!(bytes(text), Err(Refused::Invalid), "{text}");
    }
}

#[test]
fn an_item_past_the_most_is_refused_and_one_at_it_is_not() {
    assert_eq!(decode(["Zm9v"].into_iter(), 3).unwrap(), b"foo");
    assert_eq!(decode(["Zm9v"].into_iter(), 2), Err(Refused::TooLong));
}
