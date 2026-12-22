//! Kani harnesses for the size of a run in the HTML a copy offers: [`points`], the `font-size` of a size a file gives.

use super::*;

/// [`points`], for **every** size: a finite number of points from 0.5 to 1,638, and 12 for a size that is no finite number. Two-sided: every whole number of points in that
/// range is written as it is.
#[kani::proof]
fn the_points_of_any_size_are_finite_from_a_half_to_the_most_and_a_size_that_is_no_number_is_twelve() {
    let size: f64 = kani::any();
    let got = points(size);
    assert!(got.is_finite() && (0.5..=1_638.0).contains(&got));
    if !size.is_finite() {
        assert!(got == 12.0);
    }
    kani::cover!((got == 0.5) & (size < 0.0), "a size below 0");
    kani::cover!((got == 1_638.0) & (size > 1_638.0), "a size past the most");
    kani::cover!((got != size) & (got > 1.0) & (got < 2.0), "a size rounded to a hundredth");
}

/// [`points`] of a whole number of points, for **every** one from 1 to 1,638: it is written as it is.
#[kani::proof]
fn a_whole_number_of_points_in_range_is_written_as_it_is() {
    let k: u16 = kani::any();
    kani::assume((1..=1_638).contains(&k));
    let size = f64::from(k);
    assert!(points(size) == size);
}
