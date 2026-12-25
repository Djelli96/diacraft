//! Kani proofs of what a row of glue says by itself: the end it is from ([`end_of`]) and whether a number is that of a row of a section ([`is_row`]).
//!
//! **Not proved here:** `point_of`, `target_of`, `said_row` and [`EndGlue::gives`] (texts searched for a text, and the hash map of a page's shapes: traps of `docs/proofs.md`). The unit tests hold them.

use std::mem::ManuallyDrop;

use super::*;

macro_rules! the_cell_says_the_end {
    ($($name:ident: $n:literal),* $(,)?) => {
        $(
            #[kani::proof]
            #[kani::unwind(8)]
            fn $name() {
                let got = the_cell_says_the_end::<$n>();
                kani::cover!(got.is_some(), "a cell of an end");
                kani::cover!(got.is_none(), "a cell of no end");
            }
        )*
    };
}

the_cell_says_the_end! {
    a_cell_of_four_letters_says_the_end_when_it_is_end_x_or_end_y: 4,
    a_cell_of_six_letters_says_the_begin_when_it_is_begin_x_or_begin_y: 6,
}

/// The end that a row from the cell `cell` and the part `part` is from. (The row is not dropped: what it holds beside its fields is dropped by glue that calls itself.)
fn end_from(cell: Option<Arc<str>>, part: Option<u32>) -> Option<bool> {
    end_of(&ManuallyDrop::new(Connect { from_cell: cell, from_part: part, ..Connect::default() }))
}

/// [`end_of`] for a row that names a cell of `N` letters, for **every** such cell and **every** part: `BeginX` and `BeginY` are the begin's, `EndX` and `EndY` the end's, and any other cell is of no end,
/// whatever the part says.
fn the_cell_says_the_end<const N: usize>() -> Option<bool> {
    let raw: [u8; N] = kani::any();
    kani::assume(raw.iter().all(u8::is_ascii));
    let Ok(cell) = String::from_utf8(raw.to_vec()) else { return None };
    let got = end_from(Some(Arc::from(cell)), kani::any());
    let want = match raw.split_last() {
        Some((b'X' | b'Y', b"Begin")) => Some(true),
        Some((b'X' | b'Y', b"End")) => Some(false),
        _ => None,
    };
    assert!(got == want);
    got
}

/// [`end_of`] for a row that names no cell, or an empty one, for **every** part and none: the three parts from 7 are the begin's, the three after them the end's, and any other is of no end.
#[kani::proof]
#[kani::unwind(3)]
fn a_row_that_names_no_cell_is_from_the_end_that_its_part_says() {
    let part: Option<u32> = kani::any();
    let empty: bool = kani::any();
    let got = end_from(empty.then(|| Arc::from("")), part);
    let want = part.and_then(|part| part.checked_sub(7)).filter(|nth| *nth < 6).map(|nth| nth < 3);
    assert!(got == want);
    kani::cover!(empty & (part == Some(9)) & (got == Some(true)), "the last part of the begin");
    kani::cover!(!empty & (part == Some(10)) & (got == Some(false)), "the first part of the end");
    kani::cover!(part.is_none(), "neither a cell nor a part");
}

/// [`is_row`] for **every** number: true exactly for the rows a section may hold, and the part that says such a row (100 and the row) is a number that says it again.
#[kani::proof]
fn a_point_is_a_row_exactly_when_a_section_may_hold_it_and_its_part_says_it_again() {
    let point: u32 = kani::any();
    let got = is_row(point);
    assert!(got == (u64::from(point) < MAX_ROWS_PER_SECTION as u64));
    if got {
        assert!(point.checked_add(FIRST_ROW_PART).and_then(|part| part.checked_sub(FIRST_ROW_PART)) == Some(point));
    }
    kani::cover!(got & (point as usize + 1 == MAX_ROWS_PER_SECTION), "the last row");
    kani::cover!(!got & (point as usize == MAX_ROWS_PER_SECTION), "one past the last row");
}
