//! The links of a statement are counted without an overflow, before one is made.

use super::joined;
use crate::limits::{MAX_FILE_BYTES, MAX_LINKS};

/// The lists on the two sides of a link have no more nodes than the text has bytes. Their product and the links so far are the new count, and one past the most is refused.
#[kani::proof]
fn the_links_of_a_statement_are_counted_exactly() {
    let (first, from, to): (usize, usize, usize) = (kani::any(), kani::any(), kani::any());
    kani::assume(first <= MAX_LINKS && from <= MAX_FILE_BYTES && to <= MAX_FILE_BYTES);
    let all = first as u64 + from as u64 * to as u64;
    let found = joined(first, from, to);
    assert_eq!(found, (all <= MAX_LINKS as u64).then_some(all as usize));
    kani::cover!((found == Some(MAX_LINKS)) & (from > 1) & (to > 1), "the most");
    kani::cover!(found.is_none() & (first == 0), "a product past it");
}

/// Any three counts are refused or counted within the most, with no overflow.
#[kani::proof]
fn no_count_overflows() {
    let found = joined(kani::any(), kani::any(), kani::any());
    assert!(found.is_none_or(|count| count <= MAX_LINKS));
    kani::cover!(found.is_some(), "counted");
    kani::cover!(found.is_none(), "refused");
}
