//! Kani harnesses for the numbers of a grid read from a page's cells: [`Marks::new`], [`Marks::nearest`] and [`times_in`], at any page scale.

use super::*;

/// [`Marks::new`], for **every** pitch, origin and scale: lines are made only from finite numbers with a pitch and a scale above 0, and then their pitch is finite and above
/// 0 and their origin finite, so a quotient that overflows or underflows to 0 makes none. Two-sided: at a scale of 1 every finite origin and pitch above 0 is kept as it is.
#[kani::proof]
fn lines_have_a_finite_pitch_above_zero_and_a_finite_origin_or_there_are_none() {
    let (pitch, origin, k): (f64, f64, f64) = (kani::any(), kani::any(), kani::any());
    let got = Marks::new(pitch, origin, k);
    let numbers = pitch.is_finite() && origin.is_finite() && k.is_finite() && pitch > 0.0 && k > 0.0;
    if !numbers {
        assert!(got.is_none());
    }
    if let Some(marks) = got {
        assert!(marks.pitch.is_finite() && marks.pitch > 0.0 && marks.origin.is_finite());
    }
    if numbers && k == 1.0 {
        assert!(got == Some(Marks { pitch, origin }));
    }
    kani::cover!(numbers & got.is_none() & (pitch > k), "a pitch that overflows at a small scale");
    kani::cover!(numbers & got.is_none() & (pitch < k), "a pitch that underflows to 0 at a large scale");
    kani::cover!(got.is_some() & (k != 1.0), "lines at a page scale");
}

/// [`Marks::nearest`], for **every** lines [`Marks::new`] can make (a finite pitch above 0, a finite origin) and every number: a line is given only for a finite number,
/// and it is finite.
#[kani::proof]
fn the_nearest_line_is_finite_and_only_of_a_finite_number() {
    let (pitch, origin, v): (f64, f64, f64) = (kani::any(), kani::any(), kani::any());
    kani::assume(pitch.is_finite() && pitch > 0.0 && origin.is_finite());
    let got = Marks { pitch, origin }.nearest(v);
    if !v.is_finite() {
        assert!(got.is_none());
    }
    if let Some(line) = got {
        assert!(line.is_finite());
    }
    kani::cover!(got.is_some() & (origin != 0.0), "a line of lines off the origin");
    kani::cover!(v.is_finite() & got.is_none(), "a number too many pitches away");
}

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

/// [`Marks::nearest`] of lines an inch apart through 0, for **every** number: the line is the number rounded to the nearest whole one (a half away from 0), within a half
/// of it, for every number within 10^12 of the origin; and none past that.
#[kani::proof]
fn on_lines_an_inch_apart_the_nearest_is_the_number_rounded() {
    let v: f64 = kani::any();
    let got = (Marks { pitch: 1.0, origin: 0.0 }).nearest(v);
    if v.is_finite() && v.abs() <= 1.0e12 {
        assert!(got == Some(v.round()));
        if let Some(line) = got {
            assert!((line - v).abs() <= 0.5);
        }
    }
    if v.abs() >= 1.0e12 + 0.5 {
        assert!(got.is_none());
    }
    kani::cover!(got == Some(-3.0), "a line below the origin");
    kani::cover!(got.is_some_and(|line| line != v), "a number between two lines");
}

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

/// [`times_in`] of the ruler's eighth of a unit ([`BASE_PITCH`]), for **every** whole count `m` from 1 to `u32::MAX`: `m` eighths are `m` times an eighth, exactly.
#[kani::proof]
fn every_whole_count_of_eighths_is_counted_exactly() {
    let m: u32 = kani::any();
    kani::assume(m >= 1);
    assert!(times_in(BASE_PITCH, f64::from(m) * BASE_PITCH) == Some(m));
    kani::cover!(m == u32::MAX, "the largest count");
}
