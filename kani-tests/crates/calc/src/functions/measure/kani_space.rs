//! Kani proofs of the width of the space that ends a measured text ([`width_of_space`], the sum of [`Evaluator::space_width`]).
//!
//! **Which numbers come here.** A face's units to the em are a whole number above 0, and its advances are within 2^17 units either way: a font's tables
//! state an advance in 16 bits and change it by less than 2^15. The size, the scale and the letter spacing are cells, finite as the evaluator reads
//! them (`format_number`), and the layout refuses the text before the space is measured where a size or a letter spacing is past 1E7 inch or a scale
//! past 1E6.
//!
//! **A negative width.** The space is never narrower than the letter spacing, so it is below 0 only where the letter spacing is: the cover of the
//! second law is such a space. Whether `TEXTWIDTH` should then take it from the text's width is not for a proof to say.

use super::*;

/// Any finite number.
fn finite() -> f64 {
    let x: f64 = kani::any();
    kani::assume(x.is_finite());
    x
}

/// Any units to the em, and any advance from 0 that a font can state.
fn units() -> (f64, f64) {
    let (advance, upem): (f64, u16) = kani::any();
    kani::assume((advance >= 0.0) & (advance <= 131_072.0) & (upem > 0));
    (advance, f64::from(upem))
}

/// A size at or below 0, an infinity or NaN gives the letter spacing alone, for every scale (NaN and the infinities too) and every advance, to either side.
#[kani::proof]
fn a_size_that_is_not_above_0_and_finite_gives_the_letter_spacing_alone() {
    let (advance, upem) = units();
    let advance = if kani::any() { advance } else { -advance };
    let (size, scale): (f64, f64) = kani::any();
    kani::assume(!((size > 0.0) & size.is_finite()));
    let letterspace = finite();
    assert!(width_of_space(advance, upem, size, scale, letterspace) == letterspace);
    kani::cover!(size.is_nan() & scale.is_nan(), "no size and no scale");
    kani::cover!((size == f64::INFINITY) & (letterspace < 0.0), "an infinite size and a negative letter spacing");
    kani::cover!((size == -1.0) & (letterspace == 0.0), "a negative size");
}

/// For every finite size, scale and letter spacing that the layout takes, the width is finite and never below the letter spacing.
#[kani::proof]
fn a_space_the_layout_takes_is_finite_and_no_narrower_than_its_letter_spacing() {
    let (advance, upem) = units();
    let (size, scale, letterspace) = (finite(), finite(), finite());
    kani::assume((size.abs() <= 1e7) & (scale.abs() <= 1e6) & (letterspace.abs() <= 1e7));
    let width = width_of_space(advance, upem, size, scale, letterspace);
    assert!(width.is_finite());
    assert!(width >= letterspace);
    kani::cover!((width < 0.0) & (size > 0.0) & (advance > 0.0), "a negative letter spacing makes a negative width");
    kani::cover!((width > 0.0) & (letterspace < 0.0), "a space wider than its negative letter spacing");
    kani::cover!((scale == 0.0) & (width > letterspace), "a scale of 0 counts as 1");
}

/// Past the layout's bounds, for every finite number, the width is still never NaN nor below the letter spacing; it may be infinite, which `measure`
/// answers with an error.
#[kani::proof]
fn a_space_of_any_finite_numbers_is_never_nan() {
    let (advance, upem) = units();
    let (size, scale, letterspace) = (finite(), finite(), finite());
    let width = width_of_space(advance, upem, size, scale, letterspace);
    assert!(!width.is_nan());
    assert!(width >= letterspace);
    kani::cover!(width == f64::INFINITY, "a size and a scale of 1E300");
}
