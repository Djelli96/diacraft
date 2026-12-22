//! The bytes of the packed scene as the letters of a JSON string, one byte to a character.
use super::*;

fn value(letter: u8) -> Option<u8> {
    match letter {
        b'0'..=b'9' => Some(letter - b'0'),
        b'a'..=b'f' => Some(letter - b'a' + 10),
        _ => None,
    }
}

/// For **every** byte: its letters hold no control character, and read as JSON reads them they are the byte: itself, after a backslash, or as `\u00XX`.
#[kani::proof]
fn a_byte_is_read_back_from_its_letters() {
    let byte: u8 = kani::any();
    let (letters, count) = letters(byte);
    assert!(count == 1 || count == 2 || count == 6);
    let [first, second, third, fourth, high, low] = letters;
    assert!(first >= 0x20 && first != b'"');
    let read = match count {
        1 => (first != b'\\').then_some(first),
        2 => (first == b'\\' && (second == b'"' || second == b'\\')).then_some(second),
        _ => {
            assert!(first == b'\\' && second == b'u' && third == b'0' && fourth == b'0');
            value(high).zip(value(low)).map(|(high, low)| high * 16 + low)
        }
    };
    assert!(read == Some(byte));
    kani::cover!((count == 1) & (byte == 0xff), "a byte past ASCII is itself");
    kani::cover!((count == 6) & (byte == 0), "a zero byte is written out");
}
