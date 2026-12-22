//! Where a followed link puts the middle of the view (`View::centre_on`). Harness: `centring_on_a_point_keeps_the_middle_within_reach`.
use super::*;

/// `View::centre_on` from a view whose middle is **any** point within [`MAX_CENTER`] of the origin (its zoom, top and Fit flag any), to **any** point, NaN and both
/// infinities included: a point of numbers becomes the middle, each coordinate held to [`MAX_CENTER`], and the view is no longer Fit's; a point with a coordinate that is
/// no number changes nothing. The zoom and the top never change, and the middle stays a finite point within [`MAX_CENTER`].
#[kani::proof]
fn centring_on_a_point_keeps_the_middle_within_reach() {
    let middle: (f64, f64) = (kani::any(), kani::any());
    kani::assume((middle.0.abs() <= MAX_CENTER) & (middle.1.abs() <= MAX_CENTER));
    let before = View { zoom: kani::any(), center: middle, fitted: kani::any(), top: kani::any() };
    let p: (f64, f64) = (kani::any(), kani::any());
    let mut view = before;
    view.centre_on(p);
    assert!(view.center.0.is_finite() & view.center.1.is_finite());
    assert!((view.center.0.abs() <= MAX_CENTER) & (view.center.1.abs() <= MAX_CENTER));
    assert!((view.zoom.to_bits() == before.zoom.to_bits()) & (view.top.to_bits() == before.top.to_bits()));
    let held = |v: f64| {
        if v > MAX_CENTER {
            MAX_CENTER
        } else if v < -MAX_CENTER {
            -MAX_CENTER
        } else {
            v
        }
    };
    if p.0.is_finite() & p.1.is_finite() {
        assert!(view.center.0.to_bits() == held(p.0).to_bits());
        assert!(view.center.1.to_bits() == held(p.1).to_bits());
        assert!(!view.fitted);
    } else {
        assert!((view.center.0.to_bits() == middle.0.to_bits()) & (view.center.1.to_bits() == middle.1.to_bits()));
        assert!(view.fitted == before.fitted);
    }
    kani::cover!(p.0.is_nan() & p.1.is_finite(), "a point with a coordinate that is no number");
    kani::cover!(p.1 == f64::NEG_INFINITY, "a point infinitely far down");
    kani::cover!(p.0 > MAX_CENTER, "a point past the reach");
    kani::cover!((p.0.abs() <= MAX_CENTER) & (p.0 != 0.0) & before.fitted, "a point in reach, from a view made by Fit");
}
