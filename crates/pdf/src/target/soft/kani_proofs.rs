//! Kani harnesses for the greys of a soft mask, a premultiplied grey laid over another ([`over`]) and a gradient's stops made opaque greys ([`for_mask`]), and for the size of
//! the picture of a blur ([`Grid::covering`]) against what the walk counts for it ([`most_samples_covering`]).
//!
//! **Not proved here:** the count of a box with two sides or four free at once ran past 300 s, so each side is free in a harness of its own.

use diacraft_render::GradientKind;

use super::*;

/// [`over`] for **every** grey, alpha and grey under it (2^24 inputs). A grey no larger than its alpha, as a premultiplied one is, gives the grey plus the nearest whole
/// number to `under * (255 - a) / 255`, which is never past 255, so nothing is cut. Any other grey gives that sum held at 255.
#[kani::proof]
fn a_grey_over_another_is_their_sum_rounded_to_the_nearest_and_never_wraps() {
    let (grey, a, under): (u8, u8, u8) = (kani::any(), kani::any(), kani::any());
    let got = u32::from(over(grey, a, under));
    let shown = u32::from(under) * u32::from(255 - a);
    if grey <= a {
        assert!(got >= u32::from(grey));
        let rest = got - u32::from(grey);
        // The nearest whole number: 255 is odd, so no quotient is a half.
        assert!((rest * 255).abs_diff(shown) <= 127);
        kani::cover!((rest > 0) & (grey > 0), "a grey that lets some of the one under it through");
        kani::cover!((got == 255) & (a > 0) & (a < 255), "a sum of exactly 255");
    } else {
        assert!(got == 255 || (got >= u32::from(grey) && ((got - u32::from(grey)) * 255).abs_diff(shown) <= 127));
        kani::cover!(got == 255, "a grey past its alpha, held at 255");
    }
}

/// The ends of [`over`], for **every** grey: an opaque grey hides what is under it, and nothing laid over a grey leaves it as it is.
#[kani::proof]
fn an_opaque_grey_hides_the_one_under_it_and_a_clear_one_leaves_it() {
    let (grey, under): (u8, u8) = (kani::any(), kani::any());
    assert!(over(grey, 255, under) == grey);
    assert!(over(0, 0, under) == under);
}

/// [`over`] is **monotone**, for every input: with more alpha and the same grey it is no lighter, and with a lighter grey, or a lighter one under it, it is no darker.
#[kani::proof]
fn a_grey_over_another_is_no_lighter_with_more_alpha_and_no_darker_with_more_light() {
    let (grey, a, under): (u8, u8, u8) = (kani::any(), kani::any(), kani::any());
    let (other_grey, other_a, other_under): (u8, u8, u8) = (kani::any(), kani::any(), kani::any());
    let got = over(grey, a, under);
    if other_a >= a {
        let more = over(grey, other_a, under);
        assert!(more <= got);
        kani::cover!(more < got, "more alpha hides more of what is under it");
    }
    if other_grey >= grey {
        assert!(over(other_grey, a, under) >= got);
    }
    if other_under >= under {
        assert!(over(grey, a, other_under) >= got);
    }
}

/// [`for_mask`] of a gradient of one stop of **every** colour and alpha over **every** backdrop: an opaque grey at the stop's own offset, from the darker to the lighter of
/// the stop's grey and the backdrop, the stop's grey when it is opaque and the backdrop when it is clear.
#[kani::proof]
#[kani::unwind(3)]
fn a_masks_gradient_is_opaque_greys_between_its_own_and_the_backdrop() {
    let color = Rgba { r: kani::any(), g: kani::any(), b: kani::any(), a: kani::any() };
    let under: u8 = kani::any();
    let kind = GradientKind::Radial { center: kurbo::Point::ZERO, radius: 1.0 };
    let paint = Paint::Gradient(Gradient { kind, stops: vec![GradientStop { offset: 0.25, color }] });
    let made = for_mask(&paint, Some(under));
    let Cow::Owned(Paint::Gradient(g)) = &made else { panic!("a gradient over a backdrop is made anew") };
    assert!(g.stops.len() == 1 && g.stops[0].offset == 0.25);
    let Rgba { r, g: green, b, a } = g.stops[0].color;
    assert!((a == 255) & (r == green) & (r == b));
    let own = color.gray().r;
    assert!(r >= own.min(under) && r <= own.max(under));
    if color.a == 255 {
        assert!(r == own);
    }
    if color.a == 0 {
        assert!(r == under);
    }
    kani::cover!((r > under) & (r < own), "a grey between a darker backdrop and the stop's own");
    kani::cover!((r < under) & (r > own), "a grey between a lighter backdrop and the stop's own");
    std::mem::forget(made);
    std::mem::forget(paint);
}

/// [`for_mask`] leaves **every** plain colour as it is, over a backdrop or none, and a gradient with no backdrop: the paint given back is the one it was given.
#[kani::proof]
#[kani::unwind(3)]
fn a_plain_colour_and_a_gradient_over_nothing_are_left_as_they_are() {
    let color = Rgba { r: kani::any(), g: kani::any(), b: kani::any(), a: kani::any() };
    let plain = Paint::Solid(color);
    assert!(matches!(for_mask(&plain, kani::any()), Cow::Borrowed(p) if core::ptr::eq(p, &plain)));
    let kind = GradientKind::Radial { center: kurbo::Point::ZERO, radius: 1.0 };
    let gradient = Paint::Gradient(Gradient { kind, stops: vec![GradientStop { offset: 0.25, color }] });
    assert!(matches!(for_mask(&gradient, None), Cow::Borrowed(p) if core::ptr::eq(p, &gradient)));
    std::mem::forget(gradient);
}

// ---- The samples of a blur's picture ----

/// Any root at all, from 0 up: less than is known of `f64::sqrt`, so what holds with it holds with the real one.
fn any_root(x: f64) -> f64 {
    assert!(x >= 0.0);
    let root: f64 = kani::any();
    kani::assume(root >= 0.0);
    root
}

/// A side the harnesses of any box stay within: past it a width times a height may have no finite `f64`. The code's quotient by an infinite width is 0, which is right, but
/// the checker reports every division by an infinity as one with no answer.
const FAR: f64 = 1.0e150;

/// [`Grid::covering`] of **any** box whose sides lie within 10^150 points of the page's corner: a picture of 1 to 16,384 samples along each side.
#[kani::proof]
#[kani::stub(f64::sqrt, any_root)]
fn a_blurs_picture_is_1_to_16384_samples_along_each_side_for_any_box() {
    let sides: [f64; 4] = kani::any();
    let [x0, y0, x1, y1] = sides;
    let near = |v: f64| v.abs() <= FAR;
    kani::assume(near(x0) && near(y0) && near(x1) && near(y1) && x1 > x0 && y1 > y0);
    let Grid { width, height, .. } = Grid::covering(Rect::new(x0, y0, x1, y1));
    assert!((1..=16_384).contains(&width) && (1..=16_384).contains(&height));
    kani::cover!((width == 16_384) & (height == 1), "as wide and as low as can be");
}

/// [`Grid::covering`] of a box from the page's corner to **any** right side and bottom: more than no samples to a point, so that the picture's place, a quotient by them, is
/// a number.
#[kani::proof]
#[kani::stub(f64::sqrt, root_above_nought)]
fn a_blurs_picture_has_a_density_above_nought() {
    let (x1, y1): (f64, f64) = (kani::any(), kani::any());
    kani::assume(x1 > 0.0 && x1 <= FAR && y1 > 0.0 && y1 <= FAR);
    assert!(Grid::covering(Rect::new(0.0, 0.0, x1, y1)).density > 0.0);
}

/// Any root that is 0 only for 0.
fn root_above_nought(x: f64) -> f64 {
    let root = any_root(x);
    kani::assume((root > 0.0) == (x > 0.0));
    root
}

/// [`Grid::covering`] of a box from the page's corner, 200 inches high and **any** whole number of inches wide up to 255, with the real root: no more samples than the soft
/// pixels of a frame and what rounding each side up to whole samples adds.
#[kani::proof]
fn a_blurs_picture_is_no_more_than_a_frames_soft_pixels_and_the_rounding_of_its_sides() {
    let inches: u8 = kani::any();
    kani::assume(inches > 0);
    let grid = Grid::covering(Rect::new(0.0, 0.0, f64::from(inches) * 72.0, 14_400.0));
    let (w, h) = (u64::from(grid.width), u64::from(grid.height));
    // (W + 1) * (H + 1) for the sides W and H before they are rounded up.
    assert!(w * h <= MAX_BLUR_PIXELS_PER_FRAME + w + h + 1);
}

/// The walk's count is no fewer than the samples of the picture, in a box an inch high.
fn count_law(x0: f64, x1: f64) -> Grid {
    let seen = Rect::new(x0, 0.0, x1, 72.0);
    let grid = Grid::covering(seen);
    assert!(most_samples_covering(seen) >= u64::from(grid.width) * u64::from(grid.height));
    grid
}

/// [`most_samples_covering`] counts no fewer samples than [`Grid::covering`] makes of a box an inch high from the page's corner to **any** right side.
#[kani::proof]
#[kani::stub(f64::sqrt, any_root)]
fn the_count_of_a_blurs_samples_is_no_fewer_than_its_picture_has_for_any_right_side() {
    let x1: f64 = kani::any();
    kani::assume(x1 > 0.0 && x1 <= FAR);
    let grid = count_law(0.0, x1);
    kani::cover!(grid.width == 16_384, "the widest");
}

/// [`most_samples_covering`] counts no fewer samples than [`Grid::covering`] makes of a box an inch high from **any** left side within 200 inches of the page's corner to the
/// right side of a page 8.5 in wide.
#[kani::proof]
#[kani::stub(f64::sqrt, any_root)]
fn the_count_of_a_blurs_samples_is_no_fewer_than_its_picture_has_for_any_left_side() {
    let x0: f64 = kani::any();
    kani::assume(x0 >= -14_400.0 && x0 < 612.0);
    let grid = count_law(x0, 612.0);
    kani::cover!(grid.width == 1, "the narrowest");
}
