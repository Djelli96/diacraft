//!
//! Called: `Cursor::quoted(&mut self) -> Option<&str>` and the cursor's field, and `number(&str) -> bool`.

macro_rules! a_bound_is_a_number {
    ($name:ident, $read:ident, $number:literal) => {
        #[kani::proof]
        #[kani::stub(diacraft_calc::parse_decimal, $read)]
        fn $name() {
            assert_eq!(number(" 2.5 "), $number);
        }
    };
}

a_bound_is_a_number!(a_bound_read_as_a_finite_number_is_a_number, any_finite, true);
a_bound_is_a_number!(a_bound_read_as_nan_or_an_infinity_is_no_number, not_finite, false);
a_bound_is_a_number!(a_bound_read_as_no_number_is_no_number, no_number, false);

/// A text of quotes round a letter, an empty text, a comma and a letter after: `'x'`, `''` and `','` are quoted texts of it.
const QUOTES: &str = "'x'','y";

#[kani::proof]
#[kani::unwind(10)]
fn a_quoted_text_is_what_lies_between_its_first_two_quotes() {
    let (from, to): (usize, usize) = (kani::any(), kani::any());
    kani::assume((from <= to) & (to <= QUOTES.len()));
    let Some(part) = QUOTES.get(from..to) else { return };
    let opens = part.starts_with('\'');
    let closes = part.get(1..).is_some_and(|inner| inner.contains('\''));
    let mut cursor = Cursor(part);
    match cursor.quoted() {
        Some(text) => {
            assert!(opens & closes);
            assert!(!text.contains('\''));
            assert!(part.get(1..1 + text.len()).is_some_and(|between| core::ptr::eq(between, text)));
            assert_eq!(part.as_bytes().get(1 + text.len()), Some(&b'\''));
            assert!(part.get(text.len() + 2..).is_some_and(|rest| core::ptr::eq(rest, cursor.0)));
            assert_eq!(text.len() + 2 + cursor.0.len(), part.len());
            kani::cover!(text.is_empty() & !cursor.0.is_empty(), "an empty text and more after it");
            kani::cover!(text == ",", "a comma between quotes");
        }
        None => {
            assert!(!(opens & closes));
            assert!(core::ptr::eq(cursor.0, part));
            kani::cover!(opens & !part.is_empty() & (part.len() > 1), "a quote never closed");
        }
    }
}

/// In place of `diacraft_calc::parse_decimal`: any finite number, whatever the text.
fn any_finite(_text: &str) -> Option<f64> {
    let n: f64 = kani::any();
    kani::assume(n.is_finite());
    Some(n)
}

/// In place of `diacraft_calc::parse_decimal`: NaN or an infinity, whatever the text.
fn not_finite(_text: &str) -> Option<f64> {
    let n: f64 = kani::any();
    kani::assume(!n.is_finite());
    Some(n)
}

/// In place of `diacraft_calc::parse_decimal`: no number.
fn no_number(_text: &str) -> Option<f64> {
    None
}
