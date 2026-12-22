//! A length in pixels is a length in points.

use super::pixels_to_points;

/// Three quarters of any length that a style may write are a length too: finite, not below 0 and not larger.
#[kani::proof]
fn a_length_in_points_is_finite_and_no_larger() {
    let pixels: f64 = kani::any();
    kani::assume(pixels.is_finite() && pixels >= 0.0);
    let points = pixels_to_points(pixels);
    assert!(points.is_finite() && points >= 0.0 && points <= pixels);
    kani::cover!(points == 3.0, "4 px");
    kani::cover!(pixels == f64::MAX, "the longest");
}
