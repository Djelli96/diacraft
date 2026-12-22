//! Kani proofs of this crate. The harnesses of a module are in the `kani_proofs.rs` beside it:
//!
//! - `base64/kani_proofs.rs`: the alphabet, one step of the decoder from any state it can be in, and the bytes of a whole group;
//! - `styles/kani_proofs.rs`: the links of three styles and the root, in which no circle is left.
//!
//! Here: the mark a document in UTF-16 is given.

use super::missing_mark;

/// A mark is given to a document that starts with `<` in UTF-16 and to no other, and it is the one of its byte order. Any four bytes.
#[kani::proof]
fn a_mark_is_missing_only_before_a_character_of_two_bytes() {
    let bytes: [u8; 4] = kani::any();
    let [a, b, c, d] = bytes;
    let little = a == b'<' && b == 0;
    let big = a == 0 && b == b'<';
    let declared = (little && c == b'?' && d == 0) || (big && c == 0 && d == b'?');
    let mark = missing_mark(&bytes);
    assert!(mark.is_some() == ((little || big) && !declared));
    assert!(mark != Some([0xFF, 0xFE]) || little);
    assert!(mark != Some([0xFE, 0xFF]) || big);
    kani::cover!(mark == Some([0xFF, 0xFE]), "little-endian");
    kani::cover!(mark == Some([0xFE, 0xFF]), "big-endian");
    kani::cover!(declared, "a declaration");
}

/// Fewer than four bytes are no document of this format, and nothing is read past them.
#[kani::proof]
fn a_text_shorter_than_four_bytes_gets_no_mark() {
    let bytes: [u8; 3] = kani::any();
    assert!(missing_mark(&bytes).is_none());
    assert!(missing_mark(&bytes[..2]).is_none());
    assert!(missing_mark(&[]).is_none());
}
