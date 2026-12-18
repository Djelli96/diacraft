//! Kani harnesses for the flags of an `ObjType` cell read from a file: [`flags_of`], a cell's number as a byte, and [`obj_kind`], what the byte says.

use super::*;

/// [`flags_of`], for **every** number a cell holds: the byte it rounds to, when that is a byte, and 0 for anything else. Two-sided: every number within a half of a byte
/// below it, and short of a half above it, gives that byte (a half rounds away from zero, so `k + 0.5` is `k + 1`'s); a number that is none, an infinity, one that rounds
/// below 0 and one that rounds past 255 give 0.
#[kani::proof]
fn a_cells_number_gives_the_byte_it_rounds_to_and_anything_else_gives_no_flags() {
    let value: f64 = kani::any();
    let k: u8 = kani::any();
    let byte = f64::from(k);
    let got = flags_of(value);
    if byte - 0.5 <= value && value < byte + 0.5 {
        assert!(got == k);
    }
    if !value.is_finite() || value < -0.5 || value >= 255.5 {
        assert!(got == 0);
    }
    kani::cover!((got == 255) & (value > 255.0), "a hair above 255 still reads 255");
    kani::cover!((got == 0) & (value > 255.0) & value.is_finite(), "a number past a byte reads no flags");
    kani::cover!((got == 3) & (value != 3.0), "a number that is not whole rounds to its byte");
}

/// [`obj_kind`], for **every** byte: flag 4 outranks 1 and 2 (neither placeable nor routable with it), 8 combines with each, and "undecided" is exactly none of 1, 2 and 4.
/// Each of the five answers is the plain test of its bits, so no byte is both placeable and neither, and an undecided byte is none of the three kinds.
#[kani::proof]
fn four_outranks_one_and_two_eight_combines_and_undecided_is_none_of_the_three() {
    let flags: u8 = kani::any();
    let kind = obj_kind(flags);
    let bit = |b: u8| flags & b != 0;
    assert!(kind.neither == bit(NEITHER));
    assert!(kind.placeable == (bit(PLACEABLE) && !bit(NEITHER)));
    assert!(kind.routable == (bit(ROUTABLE) && !bit(NEITHER)));
    assert!(kind.members == bit(MEMBERS));
    assert!(kind.undecided == !(bit(PLACEABLE) || bit(ROUTABLE) || bit(NEITHER)));
    assert!(!(kind.undecided && (kind.placeable || kind.routable || kind.neither)));
    assert!(!(kind.neither && (kind.placeable || kind.routable)));
    kani::cover!(kind.placeable & kind.routable & kind.members, "a group that is placeable and routable");
    kani::cover!(kind.neither & bit(PLACEABLE) & bit(ROUTABLE), "4 outranks 1 and 2 held with it");
    kani::cover!(kind.undecided & kind.members, "a group of 8 alone decides nothing");
}
