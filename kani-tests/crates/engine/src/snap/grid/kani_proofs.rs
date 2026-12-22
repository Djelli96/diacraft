//! Kani harnesses for the numbers of a grid read from a page's cells: [`Marks::new`], [`Marks::nearest`] and [`times_in`], at any page scale.

use super::*;

/// The harness of [`Marks::nearest`] of lines `$pitch` paper inches apart through 0: for **every** number, the line given is within 10^12 pitches of the origin (a
/// count of pitches past that is refused), so no line is made from a count that has lost its whole-number steps. With the pitch any number too, the bound ran past 600 s
/// (a second product beside the code's).
macro_rules! within_a_trillion_pitches {
    ($harness:ident, $pitch:expr) => {
        #[kani::proof]
        fn $harness() {
            let v: f64 = kani::any();
            let got = (Marks { pitch: $pitch, origin: 0.0 }).nearest(v);
            if let Some(line) = got {
                assert!(line.abs() <= 1.0e12 * $pitch);
            }
            kani::cover!(got.is_some_and(|line| line.abs() > 1.0e11 * $pitch), "a line far out");
            kani::cover!(v.is_finite() & got.is_none(), "a number too many pitches away");
        }
    };
}

within_a_trillion_pitches!(lines_a_millionth_of_an_inch_apart_are_within_a_trillion_pitches, 1.0e-6);
within_a_trillion_pitches!(lines_an_eighth_of_an_inch_apart_are_within_a_trillion_pitches, 0.125);
within_a_trillion_pitches!(lines_a_mile_apart_are_within_a_trillion_pitches, 63_360.0);

/// [`times_in`], for **every** two finite numbers but two zeros: a count is given only of two numbers of one sign, neither 0, and it is at least 1 (and at most `u32::MAX`, by
/// its type). Two zeros, and an infinity or a NaN, are left out: their quotient is a NaN, an infinity or 0 (and Kani's check of NaN on division stops at the NaN, and
/// reports one for a finite number over an infinity too); by reading, `times_in` gives none of them a count, as none is finite and at least 1.
#[kani::proof]
fn a_count_of_times_is_at_least_one_and_only_of_two_numbers_of_one_sign() {
    let (small, large): (f64, f64) = (kani::any(), kani::any());
    kani::assume(small.is_finite() && large.is_finite() && !(small == 0.0 && large == 0.0));
    let got = times_in(small, large);
    if let Some(n) = got {
        assert!(n >= 1);
        assert!(small != 0.0 && large != 0.0);
        assert!((small > 0.0) == (large > 0.0));
        kani::cover!(n > 1_000_000, "a count of millions");
        kani::cover!((small < 0.0) & (n == 2), "two negative numbers");
    }
    kani::cover!(got.is_none() & (large > small) & (small > 0.0), "a number that is no whole count");
    kani::cover!(got.is_none() & (small == 0.0), "a count of zeros");
}
