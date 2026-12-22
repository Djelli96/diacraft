//! A share of a chart's handle in whole per cents.
use super::*;

/// `whole_per_cent` for **every** number, NaN and both infinities included: a finite share from 0 to 1, 0 for a number that is not finite, 0 or 1 for one past either
/// end, and never more than half a per cent from a share inside.
#[kani::proof]
fn a_share_in_whole_per_cents_is_from_0_to_1() {
    let share: f64 = kani::any();
    let got = whole_per_cent(share);
    assert!(got.is_finite() && (0.0..=1.0).contains(&got));
    if !share.is_finite() || share <= 0.0 {
        assert!(got == 0.0);
    } else if share >= 1.0 {
        assert!(got == 1.0);
    } else {
        assert!((got - share).abs() <= 0.005 + 1e-12);
    }
    kani::cover!(share.is_nan(), "not a number");
    kani::cover!((share > 0.0) & (share < 1.0) & (got > 0.0), "a share inside");
    kani::cover!(share > 1.0, "past the end");
}
