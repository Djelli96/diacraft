//! Kani proofs of the whole-number colour arithmetic and of the test for a selected theme.
//!
//! The colour arithmetic is `i64` on small numbers, so Kani checks every overflow and every division by zero on the way beside the laws
//! asserted. `from_hls`'s hue is proved from -160 to 400: what its callers give (0 to 240: `HSL` holds a larger hue at 240, and `to_hls` gives
//! less than 240), and as far as the code's single fold of a hue keeps the three parts on the scale. Its parts are reached through
//! `hls_parts`, before the clamp that puts them on 0 to 255. `step`'s amount is proved from -32768 to 32768: `vSignedInt` for `TINT`, and its
//! negation for `SHADE` and `TONE`.

use super::{Rgb, from_hls, hls_parts, step, theme_selected, to_hls};

/// The hues `from_hls` is proved for.
const HUES: std::ops::RangeInclusive<i64> = -160..=400;

/// The amounts `step` is given: `vSignedInt`, and its negation.
const AMOUNTS: std::ops::RangeInclusive<i64> = -32_768..=32_768;

/// Every colour: a hue from 0 to below 240, a lightness and a saturation from 0 to 240, and no division by zero; the hue in the
/// third of the circle of the largest channel; and a saturation of 0 exactly for a grey, whose hue is 160.
#[kani::proof]
fn every_colour_has_a_hue_below_240_and_a_lightness_and_saturation_from_0_to_240() {
    let c = Rgb { r: kani::any(), g: kani::any(), b: kani::any() };
    let (h, l, s) = to_hls(c);
    assert!((0..240).contains(&h));
    assert!((0..=240).contains(&l));
    assert!((0..=240).contains(&s));
    let grey = (c.r == c.g) & (c.g == c.b);
    assert!((s == 0) == grey);
    if grey {
        assert!(h == 160);
    } else if (c.r >= c.g) & (c.r >= c.b) {
        assert!((h <= 40) | (h >= 200));
    } else if c.g >= c.b {
        assert!((40..=120).contains(&h));
    } else {
        assert!((120..=200).contains(&h));
    }
    kani::cover!(grey & (l == 240), "white");
    kani::cover!(grey & (l == 0), "black");
    kani::cover!(!grey & (h == 0), "a red");
    kani::cover!(h == 239, "the largest hue");
    kani::cover!((s == 240) & (l > 120), "a full saturation above the middle lightness");
    kani::cover!((s == 1) & (l <= 120), "the least saturation below the middle lightness");
}

/// For every hue the callers give and every lightness and saturation `from_hls` passes on (held to 0 to 240, a saturation of 0 being
/// a grey it makes itself): each part is on 0 to 240 before the last clamp, so that clamp never cuts one.
#[kani::proof]
fn every_part_of_a_colour_made_from_hue_lightness_and_saturation_is_from_0_to_240_before_the_last_clamp() {
    let (h, l, s): (i64, i64, i64) = kani::any();
    kani::assume(HUES.contains(&h) & (0..=240).contains(&l) & (1..=240).contains(&s));
    let [r, g, b] = hls_parts(h, l, s);
    assert!((0..=240).contains(&r));
    assert!((0..=240).contains(&g));
    assert!((0..=240).contains(&b));
    kani::cover!((r == 240) & (g == 0), "a full red with no green");
    kani::cover!((b == 240) & (r == 0) & (g == 0), "a full blue");
    kani::cover!((h < 0) & (r != g), "a hue below 0 folded");
    kani::cover!((h > 240) & (r != g), "a hue above 240 folded");
}

/// At its ends, for every lightness and saturation and every hue the callers give: a lightness of 0 or less is black and one of 240
/// or more is white, and a saturation of 0 or less is a grey.
#[kani::proof]
fn lightness_0_is_black_lightness_240_is_white_and_saturation_0_is_a_grey() {
    let (h, l, s): (i64, i64, i64) = kani::any();
    kani::assume(HUES.contains(&h));
    let c = from_hls(h, l, s);
    if l <= 0 {
        assert!(c == Rgb { r: 0, g: 0, b: 0 });
    }
    if l >= 240 {
        assert!(c == Rgb { r: 255, g: 255, b: 255 });
    }
    if s <= 0 {
        assert!((c.r == c.g) & (c.g == c.b));
    }
    kani::cover!((s <= 0) & (c.r == 128), "a middle grey");
    kani::cover!((l == i64::MIN) & (s == i64::MAX), "the farthest numbers held to the scale");
}

/// A grey from lightness alone grows with its lightness, from black at 0 to white at 240.
#[kani::proof]
fn a_grey_grows_with_its_lightness() {
    let (h, l, m): (i64, i64, i64) = kani::any();
    kani::assume(HUES.contains(&h) & (0..=240).contains(&l) & (0..=240).contains(&m) & (l <= m));
    let (a, b) = (from_hls(h, l, 0), from_hls(h, m, 0));
    assert!(a.r <= b.r);
    kani::cover!((l + 1 == m) & (a.r < b.r), "one step lighter");
    kani::cover!((l + 1 == m) & (u16::from(b.r) == u16::from(a.r) + 2), "one step of two bytes");
}

/// For every part from 0 to 240 and every two amounts the callers give: a step stays on 0 to 240, a larger amount never gives less,
/// and an amount of 0 leaves the part as it is.
#[kani::proof]
fn a_step_stays_from_0_to_240_grows_with_its_amount_and_moves_nothing_by_0() {
    let (v, d, e): (i64, i64, i64) = kani::any();
    kani::assume((0..=240).contains(&v) & AMOUNTS.contains(&d) & AMOUNTS.contains(&e) & (d <= e));
    let (a, b) = (step(v, d), step(v, e));
    assert!((0..=240).contains(&a));
    assert!((0..=240).contains(&b));
    assert!(a <= b);
    if d == 0 {
        assert!(a == v);
    }
    kani::cover!((a == 0) & (v > 0), "down to 0");
    kani::cover!((b == 240) & (v < 240), "up to 240");
    kani::cover!((0 < e) & (e < 100) & (v < b) & (b < 240), "a small amount, less than the room");
    kani::cover!((d < 0) & (a == v), "an amount that rounds to nothing");
}

/// For every five numbers, NaN and both zeros included: no theme is selected exactly when the theme, colour scheme or font
/// scheme cell is 0, and the effect and connector scheme cells have no say.
#[kani::proof]
fn no_theme_is_selected_exactly_when_the_theme_colour_or_font_scheme_cell_is_0() {
    let cells: [f64; 5] = kani::any();
    let selected = theme_selected(cells);
    assert!(selected == !((cells[0] == 0.0) | (cells[1] == 0.0) | (cells[4] == 0.0)));
    let (effect, connector): (f64, f64) = kani::any();
    assert!(theme_selected([cells[0], cells[1], effect, connector, cells[4]]) == selected);
    kani::cover!(!selected & (cells[0].to_bits() == (-0.0f64).to_bits()), "a negative zero is 0");
    kani::cover!(selected & cells[1].is_nan(), "a NaN is not 0");
    kani::cover!(selected & (cells[2] == 0.0) & (cells[3] == 0.0), "effect and connector cells of 0, and a theme all the same");
}
