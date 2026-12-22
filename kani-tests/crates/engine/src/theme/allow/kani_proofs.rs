//! A selector cell's whole number.
use super::*;

/// `whole` for **every** number, NaN and both infinities included: the number itself when it is a whole number from 0 to `u32::MAX`, else 0. Never a panic.
#[kani::proof]
fn a_selector_cells_number_is_its_whole_number_or_0() {
    let n: f64 = kani::any();
    let got = whole(n);
    let in_range = n.is_finite() && n >= 0.0 && n <= f64::from(u32::MAX) && n.fract() == 0.0;
    if in_range {
        assert!(f64::from(got) == n);
    } else {
        assert!(got == 0);
    }
    kani::cover!(in_range & (got == u32::MAX), "the largest");
    kani::cover!(n == 2.5, "not whole");
    kani::cover!(n == -1.0, "below 0");
    kani::cover!(n.is_nan(), "not a number");
}
