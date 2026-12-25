//! Where the number of a `Sheet.<id>` qualifier sits in a formula's text, for a program that gives shapes other numbers.
//!
//! A formula names a shape of its own page or master by `Sheet.<id>!` before a reference or a call. The program that numbers shapes again, a copy or
//! a writer, replaces those digits and keeps every other byte of the formula: [`crate::qualifier_chains`] gives the qualifiers and [`sheet_id`] tells which of them holds a number.

use crate::PathQualifier;

/// The longest `ID` in digits (`u32::MAX` has ten).
const MAX_DIGITS: usize = 10;

/// Whether the text can hold a `Sheet.<id>!`: a `!` and the word "sheet" in any case. Only such a formula need be given to the parser.
#[must_use]
pub fn may_name_a_sheet(source: &str) -> bool {
    source.contains('!') && source.as_bytes().windows(b"sheet".len()).any(|word| word.eq_ignore_ascii_case(b"sheet"))
}

/// The `ID` of a qualifier `Sheet.<id>`, with where its digits sit in `source`, the text it was read from: the word "Sheet" in any case, then one to ten
/// digits, neither with a row number. `None` for any other qualifier.
#[must_use]
pub fn sheet_id(source: &str, qualifier: &PathQualifier) -> Option<(usize, usize, u32)> {
    let ([word, number], [_, place]) = (qualifier.path.as_slice(), qualifier.segments.as_slice()) else { return None };
    let digits: &str = &number.name;
    if !word.name.eq_ignore_ascii_case("sheet") || word.index.is_some() || number.index.is_some() {
        return None;
    }
    if !(1..=MAX_DIGITS).contains(&digits.len()) || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    // A quoted name holds its digits one byte in.
    let start = place.name.start + usize::from(source.get(place.name.clone())?.starts_with('\''));
    Some((start, start + digits.len(), digits.parse().ok()?))
}
