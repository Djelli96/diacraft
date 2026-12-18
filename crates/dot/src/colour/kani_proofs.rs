//! The digits of a colour.

use super::{hex, hex_digit};

fn digit(byte: u8) -> u8 {
    hex_digit(byte).unwrap_or(0)
}

/// `#rrggbb`: a colour for six hexadecimal digits and for no other six bytes, each pair its channel.
#[kani::proof]
#[kani::unwind(8)]
fn six_digits_are_three_channels() {
    let bytes: [u8; 6] = kani::any();
    let found = hex(&bytes);
    let all = bytes.iter().all(u8::is_ascii_hexdigit);
    assert_eq!(found.is_some(), all);
    if let Some(colour) = found {
        let pair = |at: usize| digit(bytes[at]) * 16 + digit(bytes[at + 1]);
        assert!(colour.r == pair(0) && colour.g == pair(2) && colour.b == pair(4) && colour.a == 255);
    }
    kani::cover!(all, "a colour");
    kani::cover!(!all, "no colour");
}

/// `#rgb`: each digit doubled.
#[kani::proof]
#[kani::unwind(5)]
fn three_digits_are_doubled() {
    let bytes: [u8; 3] = kani::any();
    let found = hex(&bytes);
    assert_eq!(found.is_some(), bytes.iter().all(u8::is_ascii_hexdigit));
    if let Some(colour) = found {
        assert!(colour.r == digit(bytes[0]) * 17 && colour.g == digit(bytes[1]) * 17 && colour.b == digit(bytes[2]) * 17 && colour.a == 255);
    }
    kani::cover!(found.is_some(), "a colour");
}

/// Any eight bytes: no digit and no white space is no colour, and eight digits end in the opacity.
#[kani::proof]
#[kani::unwind(10)]
fn eight_bytes_are_four_channels_or_three_with_spaces() {
    let bytes: [u8; 8] = kani::any();
    let found = hex(&bytes);
    if bytes.iter().any(|byte| !byte.is_ascii_hexdigit() && !byte.is_ascii_whitespace()) {
        assert!(found.is_none());
    }
    let all = bytes.iter().all(u8::is_ascii_hexdigit);
    if all {
        assert_eq!(found.map(|colour| colour.a), Some(digit(bytes[6]) * 16 + digit(bytes[7])));
    }
    kani::cover!(all, "eight digits");
    kani::cover!(!all & found.is_some(), "three pairs and two spaces");
}
