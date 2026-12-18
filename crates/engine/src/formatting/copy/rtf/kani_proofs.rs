//! Kani harnesses for the size of a run in the Rich Text Format a copy offers: [`half_points`], the `\fs` of a size a file gives.

use super::*;

/// [`half_points`], for **every** size: `\fs` is always 1 to [`MAX_HALF_POINTS`], and 24 (12 points) for a size whose double is no finite number. Two-sided: every whole
/// number of half-points in that range is written as it is.
#[kani::proof]
fn the_half_points_of_any_size_are_one_to_the_most_and_a_size_that_is_no_number_is_twelve_points() {
    let points: f64 = kani::any();
    let got = half_points(points);
    assert!((1..=3_276).contains(&got));
    if !(points * 2.0).is_finite() {
        assert!(got == 24);
    }
    let k: u16 = kani::any();
    kani::assume((1..=3_276).contains(&k));
    assert!(half_points(f64::from(k) * 0.5) == u32::from(k));
    kani::cover!((got == 3_276) & points.is_finite(), "a size past the most");
    kani::cover!((got == 1) & (points < 0.0), "a size below 0");
    kani::cover!((got == 24) & points.is_finite(), "a size so large its double overflows");
}
