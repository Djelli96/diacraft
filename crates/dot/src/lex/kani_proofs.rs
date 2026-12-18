//! The two lengths the lexer goes on by are inside the text, and are the ones the language means.

use super::{html_length, numeral_length};

/// An optional `-`, then digits with at most one point among them, at least one digit, and as far as that goes.
#[kani::proof]
#[kani::unwind(10)]
fn a_numeral_is_the_longest_match_and_stays_inside_the_text() {
    let bytes: [u8; 8] = kani::any();
    let length = numeral_length(&bytes);
    assert!(length <= bytes.len());
    let start = usize::from(bytes[0] == b'-');
    let (mut digits, mut points, mut at) = (0_u32, 0_u32, start);
    while at < length {
        assert!(bytes[at].is_ascii_digit() || bytes[at] == b'.');
        digits += u32::from(bytes[at].is_ascii_digit());
        points += u32::from(bytes[at] == b'.');
        at += 1;
    }
    if length > 0 {
        assert!(digits > 0 && points <= 1);
        if length < bytes.len() {
            let next = bytes[length];
            assert!(!next.is_ascii_digit() && (next != b'.' || points == 1));
        }
    } else {
        let first = bytes[start];
        assert!(!first.is_ascii_digit() && (first != b'.' || !bytes[start + 1].is_ascii_digit()));
    }
    kani::cover!(length == 8, "the whole text");
    kani::cover!(length == 0, "no numeral");
    kani::cover!(length == 2, "a short one");
}

/// With neither a comment nor a quoted value: the string ends where as many `>` as `<` have passed.
#[kani::proof]
#[kani::unwind(10)]
fn an_html_string_ends_where_its_marks_balance() {
    let mut bytes: [u8; 8] = kani::any();
    bytes[0] = b'<';
    let plain = |byte: &u8| !matches!(*byte, b'"' | b'\'' | b'!');
    kani::assume(bytes.iter().all(plain));
    let length = html_length(&bytes);
    let (mut depth, mut wanted, mut at) = (0_i32, None, 0_usize);
    while at < bytes.len() && wanted.is_none() {
        depth += i32::from(bytes[at] == b'<') - i32::from(bytes[at] == b'>');
        at += 1;
        if depth == 0 {
            wanted = Some(at);
        }
    }
    assert_eq!(length, wanted);
    kani::cover!(length == Some(8), "the whole text");
    kani::cover!(length.is_none(), "nothing balances it");
}

/// Whatever is in the text, comments and quoted values too, the end is a `>` inside it.
#[kani::proof]
#[kani::unwind(11)]
fn an_html_string_ends_at_a_mark_inside_the_text() {
    let mut bytes: [u8; 9] = kani::any();
    bytes[0] = b'<';
    let length = html_length(&bytes);
    if let Some(length) = length {
        assert!((2..=bytes.len()).contains(&length) && bytes[length - 1] == b'>');
    }
    kani::cover!(length == Some(9), "a comment or a value may be inside");
    kani::cover!(length.is_none(), "nothing closes it");
}
