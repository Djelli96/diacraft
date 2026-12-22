//! Kani proofs of the viewport extent of a run's units of text, beside the writer: each side of the picture times the twips to a
//! unit, saturating, and within the writer's own bounds exact and a positive `SizeL`.

use super::*;
use crate::limits::MAX_LOW_TWIPS_PER_UNIT;

/// `text_extent` of **any** sides and twips: each side times `twips` exactly, or the largest `u32` when that passes it; never wrapped.
#[kani::proof]
#[kani::unwind(3)]
fn a_text_extent_is_each_side_times_the_twips_or_the_largest_u32_never_a_wrapped_product() {
    let (width, height, twips): (u32, u32, u32) = (kani::any(), kani::any(), kani::any());
    let extent = text_extent(width, height, twips);
    for (side, e) in [(width, extent[0]), (height, extent[1])] {
        let exact = u64::from(side) * u64::from(twips);
        if exact <= u64::from(u32::MAX) {
            assert!(u64::from(e) == exact);
        } else {
            assert!(e == u32::MAX);
        }
    }
    kani::cover!((extent[0] == u32::MAX) & (width > 0) & (twips > 1), "a width that saturates");
    kani::cover!((extent[1] > 0) & (extent[1] < u32::MAX), "an exact height");
}

/// `text_extent` within the writer's bounds, a side of at most [`MAX_INCHES`] × [`PIXELS_PER_INCH`] pixels and at most 2 ×
/// [`MAX_LOW_TWIPS_PER_UNIT`] + 2 twips to a unit (the most `text_units` gives): each side times the twips exactly, and at most an
/// `i32`, so the record's `SizeL` reads back positive.
#[kani::proof]
#[kani::unwind(3)]
fn a_text_extent_within_the_writer_s_bounds_is_exact_and_a_positive_size() {
    let (width, height, twips): (u32, u32, u32) = (kani::any(), kani::any(), kani::any());
    let side = MAX_INCHES * PIXELS_PER_INCH;
    let most = u32::try_from(2 * MAX_LOW_TWIPS_PER_UNIT + 2).unwrap_or(0);
    kani::assume(width <= side && height <= side && twips <= most);
    let extent = text_extent(width, height, twips);
    for (s, e) in [(width, extent[0]), (height, extent[1])] {
        assert!(u64::from(e) == u64::from(s) * u64::from(twips));
        assert!(i32::try_from(e).is_ok());
    }
    kani::cover!(extent[0] == side * most, "the widest picture at the most twips to a unit");
}
