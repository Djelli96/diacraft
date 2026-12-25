//! Kani proofs of a kept connection as its element is read ([`KeptRow::read`]).
//!
//! **Not proved here:** [`KeptRow::attrs`] and the place `at` (texts made of numbers, and one split at a blank: traps of `docs/proofs.md`). Stand-ins take the text of a number as any number or none, and
//! look an attribute up by its name. The unit tests hold them.

use std::mem::ManuallyDrop;
use std::sync::atomic::{AtomicU64, Ordering};

use super::*;

macro_rules! a_word_is_one_of_those_written {
    ($($name:ident: $attr:ident, $n:literal, $unwind:literal, $want:expr);* $(;)?) => {
        $(
            #[kani::proof]
            #[kani::stub(diacraft_sheetxml::passthrough::canonical_u32, number_said)]
            #[kani::stub(diacraft_container::xml::El::attr, $attr)]
            #[kani::unwind($unwind)] // one more than the letters
            fn $name() {
                let taken = a_word_is_one_of_those_written::<$n>($want);
                kani::cover!(taken, "the word that is written");
                kani::cover!(!taken, "another word");
            }
        )*
    };
}

a_word_is_one_of_those_written! {
    a_missing_of_two_letters_is_to_or_no_row: missing_said, 2, 3, (b"to", false, [false, true]);
    a_missing_of_four_letters_is_from_or_no_row: missing_said, 4, 5, (b"from", false, [true, false]);
    a_missing_of_seven_letters_is_from_to_or_no_row: missing_said, 7, 8, (b"from to", false, [true, true]);
    a_by_of_seven_letters_is_element_or_no_row: by_said, 7, 8, (b"element", true, [false, false]);
}

/// What a text that is no number says: past the last number of 32 bits.
const NO_NUMBER: u64 = u64::MAX;

/// The numbers under proof, each named by a digit: the harness writes them and [`number_said`] reads them.
static SAID: [AtomicU64; 4] = [const { AtomicU64::new(0) }; 4];

/// Which attributes of [`attr_said`] the element has, a bit for each.
static THERE: AtomicU64 = AtomicU64::new(0);

/// In place of `canonical_u32`, which gives a number or none: the number in the slot that the text's digit names.
#[expect(dead_code, reason = "the stub's stand-in for `canonical_u32`: only `kani::stub` names it")]
fn number_said(text: &str) -> Option<u32> {
    let slot = text.as_bytes().first().and_then(|b| b.checked_sub(b'0')).and_then(|n| SAID.get(usize::from(n)))?;
    u32::try_from(slot.load(Ordering::Relaxed)).ok()
}

/// In place of `El::attr`, whose search compares every name: the attribute of this name of an element that has those the harness says.
#[expect(dead_code, reason = "the stub's stand-in for `El::attr`: only `kani::stub` names it")]
fn attr_said<'e>(_: &'e El, name: &str) -> Option<&'e str> {
    let (bit, text) = match name {
        "from" => (0b1, "0"),
        "to" => (0b10, "1"),
        "from-part" => (0b100, "2"),
        "to-part" => (0b1000, "3"),
        "from-cell" => (0b1_0000, "EndX"),
        "to-cell" => (0b10_0000, "PinX"),
        _ => return None,
    };
    (THERE.load(Ordering::Relaxed) & bit != 0).then_some(text)
}

/// In place of `El::attr`: an element of two shapes whose `missing` is the text of its one attribute.
#[expect(dead_code, reason = "the stub's stand-in for `El::attr`: only `kani::stub` names it")]
fn missing_said<'e>(el: &'e El, name: &str) -> Option<&'e str> {
    match name {
        "from" => Some("0"),
        "to" => Some("1"),
        "missing" => el.attrs.first().map(|(_, word)| word.as_str()),
        _ => None,
    }
}

/// In place of `El::attr`: an element of two shapes whose `by` is the text of its one attribute.
#[expect(dead_code, reason = "the stub's stand-in for `El::attr`: only `kani::stub` names it")]
fn by_said<'e>(el: &'e El, name: &str) -> Option<&'e str> {
    match name {
        "from" => Some("0"),
        "to" => Some("1"),
        "by" => el.attrs.first().map(|(_, word)| word.as_str()),
        _ => None,
    }
}

/// What an element is read as, whose attributes are `attrs`. (Neither is dropped: an element and what a row holds beside its fields are dropped by glue that calls itself.)
fn read(attrs: Vec<(String, String)>) -> ManuallyDrop<Option<KeptRow>> {
    ManuallyDrop::new(KeptRow::read(&ManuallyDrop::new(El { name: String::new(), attrs, children: Vec::new() })))
}

/// [`KeptRow::read`] of an element with **any** of the two shapes, the two parts and the two cells, for **every** four numbers, each of them readable or not: each number and each cell is in its own place
/// of the row, and what the element does not have the row does not have. **There is no row at all** when a shape is not there or when a number that is there cannot be read. An element that says nothing
/// more is of a connection that no markup says, between two shapes that the page held.
#[kani::proof]
#[kani::stub(diacraft_sheetxml::passthrough::canonical_u32, number_said)]
#[kani::stub(diacraft_container::xml::El::attr, attr_said)]
#[kani::unwind(5)]
fn a_kept_row_has_each_number_in_its_place_and_is_none_when_one_cannot_be_read() {
    let numbers: [Option<u32>; 4] = kani::any();
    for (slot, number) in SAID.iter().zip(numbers) {
        slot.store(number.map_or(NO_NUMBER, u64::from), Ordering::Relaxed);
    }
    let there = u64::from(kani::any::<u8>());
    THERE.store(there, Ordering::Relaxed);
    let has = |nth: u32| there >> nth & 1 == 1;
    let [from, to, from_part, to_part] = numbers;
    let whole = has(0) & has(1) & from.is_some() & to.is_some() & (!has(2) | from_part.is_some()) & (!has(3) | to_part.is_some());
    let got = read(Vec::new());
    assert!(got.is_some() == whole);
    if let Some(got) = &*got {
        let row = &got.row;
        assert!(Some(row.from_sheet) == from && Some(row.to_sheet) == to);
        assert!(row.from_part == if has(2) { from_part } else { None });
        assert!(row.to_part == if has(3) { to_part } else { None });
        assert!(row.from_cell.as_deref() == has(4).then_some("EndX") && row.to_cell.as_deref() == has(5).then_some("PinX"));
        assert!(!got.by_element && got.missing == [false; 2] && got.at.is_none());
    }
    kani::cover!(whole & (there == 0b11_1111) & (from == Some(u32::MAX)), "everything, and the last number");
    kani::cover!(whole & (there == 0b11), "the two shapes alone");
    kani::cover!(!whole & (there == 0b1111) & from.is_some() & to.is_some() & from_part.is_some(), "a last part that is no number");
}

/// [`KeptRow::read`] for **every** word of `N` letters in an attribute that holds a flag: the one word of that length that is written has the flags it says, and **an element with any other is no row**, so
/// that it is kept as it is and not read as less than it says. `want`: the word that is written, whether the markup says the glue then, and which shapes the page lacked. → whether the word was that one.
fn a_word_is_one_of_those_written<const N: usize>(want: (&[u8; N], bool, [bool; 2])) -> bool {
    let raw: [u8; N] = kani::any();
    kani::assume(raw.iter().all(u8::is_ascii));
    let Ok(word) = String::from_utf8(raw.to_vec()) else { return false };
    let got = read(vec![(String::new(), word)]);
    let (written, by_element, missing) = want;
    let taken = raw == *written;
    assert!(got.as_ref().map(|got| (got.by_element, got.missing)) == taken.then_some((by_element, missing)));
    taken
}
