//! Kani proofs of what the formats of a measured text are accounted to hold (`char_bytes`, `para_bytes`): the sum never wraps.
//!
//! A format holds `String`s and a `Vec` of stops, so the proofs reach the arithmetic through `char_bytes_for` and `para_bytes_for`, which take the
//! lengths alone. Each law is stated in `u128`, where the exact sum of any lengths fits, and says the charge is that sum when a `usize` holds it and
//! `usize::MAX` otherwise: never less than a part, so a text with long names is never charged less than it holds. The proofs run on a 64-bit host;
//! the same `usize` arithmetic gives the same law, with its own `usize::MAX`, on a 32-bit target.

use super::{CharFormat, FORMAT_ENTRY_BYTES, ParaFormat, TabStop, char_bytes_for, para_bytes_for};

/// The largest charge: what a saturated sum gives.
const CAP: u128 = usize::MAX as u128;

/// For any four text lengths, a character format is charged its own size, its map entry and the four texts, held at `usize::MAX`.
#[kani::proof]
fn a_character_format_is_charged_its_size_its_entry_and_its_texts_and_never_wraps() {
    let [font, asian, complex, lang]: [usize; 4] = kani::any();
    let fixed = (std::mem::size_of::<CharFormat>() + FORMAT_ENTRY_BYTES) as u128;
    let exact = fixed + font as u128 + asian as u128 + complex as u128 + lang as u128;
    let charged = u128::from(char_bytes_for([font, asian, complex, lang]));
    assert_eq!(charged, exact.min(CAP));
    kani::cover!(exact < CAP, "the exact sum");
    kani::cover!((font < usize::MAX) & (lang < usize::MAX) & (exact > CAP), "two long texts held at the cap");
}

/// For any two text lengths and any count of stops, a paragraph format is charged its own size, its map entry, the two texts and a stop's
/// size for each stop, held at `usize::MAX`.
#[kani::proof]
fn a_paragraph_format_is_charged_its_size_its_entry_its_texts_and_its_stops_and_never_wraps() {
    let [bullet_font, bullet, tabs]: [usize; 3] = kani::any();
    let fixed = (std::mem::size_of::<ParaFormat>() + FORMAT_ENTRY_BYTES) as u128;
    let stop = std::mem::size_of::<TabStop>() as u128;
    let exact = fixed + bullet_font as u128 + bullet as u128 + tabs as u128 * stop;
    let charged = u128::from(para_bytes_for([bullet_font, bullet], tabs));
    assert_eq!(charged, exact.min(CAP));
    kani::cover!(exact < CAP, "the exact sum");
    kani::cover!((tabs as u128 * stop > CAP) & (bullet_font == 0) & (bullet == 0), "stops alone held at the cap");
    kani::cover!((tabs as u128 * stop <= CAP) & (exact > CAP), "stops and texts together held at the cap");
}
