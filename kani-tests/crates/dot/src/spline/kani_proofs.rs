//! The counts of points that are a chain of curves.

use super::is_curve_count;

/// One start and three points for each curve, at least one curve, for every count.
#[kani::proof]
fn a_chain_of_curves_is_its_start_and_three_points_each() {
    let points: usize = kani::any();
    let curves = points.saturating_sub(1) / 3;
    assert_eq!(is_curve_count(points), curves >= 1 && curves * 3 + 1 == points);
    kani::cover!(is_curve_count(points), "a path");
    kani::cover!(points == usize::MAX, "the largest count");
}
