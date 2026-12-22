//! The base64 decoder of an embedded picture's `dataURL`, on texts of up to eight ASCII bytes.
//!
//! **Not proved here:** longer texts, characters past ASCII (no such byte is a base64 digit, so the decoder refuses it; the unit
//! tests hold that), and the values of the decoded bytes. `dimensions` is out of reach: its JPEG segment walk is the shape of
//! the engine's `jpeg_size`, which ran past 300 s at 11 bytes.
use super::*;

macro_rules! decoded_length_harnesses {
    ($($name:ident: $n:literal, unwind $unwind:literal;)*) => {
        $(
            /// `b64` on **every** ASCII text of this many bytes, under the default limits: never an error. A decoded text gives 3
            /// bytes for every 4 characters less one for each `=` at its end (two at most), never more than `base64_bound`
            /// allows, and every character before those `=` is a base64 digit. A text of base64 digits only is always decoded.
            #[kani::proof]
            #[kani::unwind($unwind)]
            fn $name() {
                let bytes: [u8; $n] = kani::any();
                kani::assume(bytes.is_ascii());
                let Ok(s) = core::str::from_utf8(&bytes) else { return };
                let limits = crate::Limits::default();
                let mut b = Budget::new(&limits, crate::Form::Scene);
                let decoded = b64(s, &mut b);
                assert!(decoded.is_ok());
                let padding = match (bytes[$n - 2], bytes[$n - 1]) {
                    (b'=', b'=') => 2,
                    (_, b'=') => 1,
                    _ => 0,
                };
                let digits = bytes[..$n - padding].iter().all(|&c| is_digit(c));
                if let Ok(Some(out)) = &decoded {
                    assert_eq!(out.len(), $n / 4 * 3 - padding);
                    assert!(base64_bound($n).is_some_and(|max| out.len() <= max));
                    assert!(digits);
                }
                if digits & (padding == 0) {
                    assert!(matches!(decoded, Ok(Some(_))));
                }
                let some = matches!(decoded, Ok(Some(_)));
                kani::cover!(some & (padding == 1), "one = at the end");
                kani::cover!(some & (padding == 2), "two = at the end");
                kani::cover!(!some & digits & (padding > 0), "padding over bits that are not 0");
                kani::cover!(!some & !digits, "a character that is no base64 digit");
            }
        )*
    };
}

// No loop runs more often than once for each byte; the unwind is that and the look that ends it. The memory of the proof goes by it.
decoded_length_harnesses! {
    a_base64_text_of_four_bytes_decodes_to_three_less_its_padding: 4, unwind 5;
    a_base64_text_of_eight_bytes_decodes_to_six_less_its_padding: 8, unwind 9;
}

/// A base64 digit: `A` to `Z`, `a` to `z`, `0` to `9`, `+` or `/`.
fn is_digit(c: u8) -> bool {
    c.is_ascii_alphanumeric() | (c == b'+') | (c == b'/')
}

/// `b64` on **every** ASCII text of up to eight bytes whose length is not a multiple of 4: no picture, and no error.
#[kani::proof]
#[kani::unwind(10)]
fn a_base64_text_whose_length_is_not_a_multiple_of_four_is_no_picture() {
    let bytes: [u8; 8] = kani::any();
    let len: usize = kani::any();
    kani::assume(len <= 8 && len % 4 != 0);
    kani::assume(bytes.is_ascii());
    let Ok(s) = core::str::from_utf8(&bytes[..len]) else { return };
    let limits = crate::Limits::default();
    let mut b = Budget::new(&limits, crate::Form::Scene);
    assert!(matches!(b64(s, &mut b), Ok(None)));
    assert_eq!(b.report.work.total, 0);
}
