//! A place of a file is a place of the page.

use super::Plane;

/// A number of quarter units, as far from 0 as a coordinate may be.
fn coordinate() -> f64 {
    let quarters: i32 = kani::any();
    kani::assume(quarters.unsigned_abs() <= 720_000 * 4);
    f64::from(quarters) / 4.0
}

/// Every coordinate in reach is a finite length on the page, and none is left of a drawing's left side or under its foot.
#[kani::proof]
fn a_place_in_reach_is_on_the_page() {
    let (left, x) = (coordinate(), coordinate());
    kani::assume(left <= x);
    let (across, up) = Plane::new(left, x).on_page((x, left));
    assert!(across.is_finite() && up.is_finite());
    assert!(across >= 0.0 && up >= 0.0);
    kani::cover!(across > 0.0, "a place inside the page");
}
