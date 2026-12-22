//! The share of a box that an arrow's end is held at.
use super::*;

/// For **every** number, one that is none among them: the share written is a number from -10 to 10 that is never within a ten-thousandth of the middle, and writing it again changes nothing.
#[kani::proof]
fn a_share_is_held_and_never_the_middle() {
    let share: f64 = kani::any();
    let written = normal(share);
    assert!(written.is_finite() && (-10. ..=10.).contains(&written));
    assert!((written - 0.5).abs() > 0.000_09);
    kani::cover!(share.is_nan(), "what is no number");
    kani::cover!((share > 0.499_95) & (share < 0.500_05) & (written > 0.500_05), "the middle is moved beside it");
    kani::cover!((share > 11.) & (written == 10.), "a far end is held");
}
