//! What a file writes as a short word: a whole number as digits and nothing else, and a flag as `1`, `0`, `true` or `false`.

use std::str::FromStr;

/// The number `text` is when it is ASCII digits and nothing else: no sign, no blank, no separator, and not empty. `None` for any other text, and for digits that do not fit `T`.
///
/// Leading zeros are digits, so `00000000001` is 1 whatever its length: a caller that wants a longest text checks `text.len()` first.
#[must_use]
pub fn digits<T: FromStr>(text: &str) -> Option<T> {
    if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    text.parse().ok()
}

/// The flag `text` is: `1` or `true` is on, `0` or `false` is off, and any other text is no flag. Blanks are not trimmed: a caller whose format allows them trims
/// first.
#[must_use]
pub fn flag(text: &str) -> Option<bool> {
    match text {
        "1" | "true" => Some(true),
        "0" | "false" => Some(false),
        _ => None,
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/doc/src/digits/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../kani-tests/crates/doc/src/digits/kani_proofs.rs"]
mod kani_proofs;
