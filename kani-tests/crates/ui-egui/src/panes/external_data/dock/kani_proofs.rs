//! The heights of the External Data window below the drawing (`below_sizes`). Harness:
//! `the_window_below_is_three_to_eight_lines_and_at_most_half_its_band`.
use super::*;

/// `below_sizes` for a band of **any** height an `f32` holds, NaN and both infinities included: three finite heights; the least is three lines with the headings and the tabs
/// (114 points); the window opens at eight lines (224) or at the most, if that is less; the most is half the band, never under the least. A band that is negative or no
/// finite number counts as none: every height is then the least.
#[kani::proof]
fn the_window_below_is_three_to_eight_lines_and_at_most_half_its_band() {
    let band: f32 = kani::any();
    let (first, least, most) = below_sizes(band);
    assert!(first.is_finite() & least.is_finite() & most.is_finite());
    assert!(least == 114.0);
    assert!((least <= first) & (first <= most));
    assert!(first == most.min(224.0));
    if band.is_finite() & (band >= 0.0) {
        assert!(most == (band * 0.5).max(least));
        assert!((most == least) | (most == band * 0.5));
    } else {
        assert!((first == least) & (most == least));
    }
    kani::cover!(band.is_nan(), "a band of no number");
    kani::cover!(band == f32::INFINITY, "a band of infinite height");
    kani::cover!(first == 224.0, "room for eight lines");
    kani::cover!((least < first) & (first < 224.0), "a band that holds fewer than eight lines");
    kani::cover!(most == f32::MAX * 0.5, "the tallest band");
}
