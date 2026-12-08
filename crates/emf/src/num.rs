//! Small number rules the whole writer shares: rounding, colours, sizes. Integer and one-float functions, each a candidate for a Kani proof.

use diacraft_color::Rgba;

/// `v` rounded half away from zero to a whole number, or `None` when it is not finite or lies past `limit` either way. Never wraps.
pub(crate) fn round_within(v: f64, limit: f64) -> Option<i32> {
    if !v.is_finite() {
        return None;
    }
    // `f64::round` rounds half away from zero, as every rounding of the spec does.
    let r = v.round();
    if r.abs() > limit || r.abs() > f64::from(i32::MAX) {
        return None;
    }
    Some(r as i32)
}

/// A `ColorRef` (MS-WMF §2.2.2.8): the bytes red, green, blue and 0, as a little-endian `u32`.
pub(crate) fn color_ref(c: Rgba) -> u32 {
    u32::from(c.r) | (u32::from(c.g) << 8) | (u32::from(c.b) << 16)
}

/// One channel of a colour of alpha `a` laid over an opaque channel `under` (source over destination): (a × c + (255 − a) × under) / 255,
/// rounded to the nearest whole number. A sum over 255 never ends in a half, so no rounding rule is needed for ties.
pub(crate) fn over_channel(c: u8, a: u8, under: u8) -> u8 {
    let (c, a, d) = (u32::from(c), u32::from(a), u32::from(under));
    // At most 255 × 255, so nothing wraps; the result is at most 255.
    let sum = a * c + (255 - a) * d;
    u8::try_from((2 * sum + 255) / 510).unwrap_or(u8::MAX)
}

/// `c` laid over the opaque colour `under`: an opaque colour, each channel by [`over_channel`] (as amends it).
pub(crate) fn over(c: Rgba, under: Rgba) -> Rgba {
    Rgba { r: over_channel(c.r, c.a, under.r), g: over_channel(c.g, c.a, under.g), b: over_channel(c.b, c.a, under.b), a: 255 }
}

/// `n` bytes rounded up to a whole number of 4-byte words, or `None` past `u32`.
pub(crate) fn padded(n: usize) -> Option<usize> {
    let p = n.checked_add(3)? & !3usize;
    u32::try_from(p).ok()?;
    Some(p)
}

/// The frame's edge in hundredths of a millimetre for `pixels` at 96 to the inch: round(pixels × 2540 / 96), half away from zero.
pub(crate) fn frame_edge(pixels: u32) -> i32 {
    let hundredths = (u64::from(pixels) * 2540 + 48) / 96;
    i32::try_from(hundredths).unwrap_or(i32::MAX)
}

/// The count of each of `n` stretches of a run of `total` points cut into records of at most `max`: how many records, and the points of the
/// last. `max` is never 0 (the callers pass [`crate::limits::MAX_LINE_POINTS`] or [`crate::limits::MAX_CURVE_POINTS`]).
#[cfg(test)]
pub(crate) fn split(total: usize, max: usize) -> Vec<usize> {
    let mut out = Vec::new();
    let mut left = total;
    while left > 0 && max > 0 {
        let n = left.min(max);
        out.push(n);
        left -= n;
    }
    out
}

/// The slot of the next object of a kind whose slots are `first` and `first + 1`: the other of the one in use, else `first`.
pub(crate) fn next_slot(first: u32, current: Option<u32>) -> u32 {
    match current {
        Some(s) if s == first => first.saturating_add(1),
        _ => first,
    }
}

/// The advances of text from places along the baseline: `places` are the rounded places of each glyph from the first, `end` the
/// rounded end of the last. The advance of each is the next one's place less its own, and of the last the end less its place: rounding the
/// places, not the steps, keeps the error from adding up.
pub(crate) fn advances(places: &[i32], end: i32) -> Vec<i32> {
    let mut out = Vec::with_capacity(places.len());
    for (i, at) in places.iter().enumerate() {
        let next = places.get(i + 1).copied().unwrap_or(end);
        out.push(next.saturating_sub(*at));
    }
    out
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    #[test]
    fn rounding_is_half_away_from_zero_and_refuses_what_is_out_of_range() {
        assert_eq!(round_within(2.5, 1.0e9), Some(3));
        assert_eq!(round_within(-2.5, 1.0e9), Some(-3));
        assert_eq!(round_within(2.4999, 1.0e9), Some(2));
        assert_eq!(round_within(1.0e9, 1.0e9), Some(1_000_000_000));
        assert_eq!(round_within(1.0e9 + 1.0, 1.0e9), None);
        assert_eq!(round_within(f64::NAN, 1.0e9), None);
        assert_eq!(round_within(f64::INFINITY, 1.0e9), None);
    }

    #[test]
    fn a_colour_ref_is_red_green_blue_and_zero() {
        assert_eq!(color_ref(Rgba { r: 255, g: 0, b: 0, a: 128 }), 0x0000_00FF);
        assert_eq!(color_ref(Rgba { r: 0, g: 0, b: 255, a: 255 }), 0x00FF_0000);
        assert_eq!(color_ref(Rgba { r: 1, g: 2, b: 3, a: 4 }), 0x0003_0201);
    }

    #[test]
    fn a_colour_over_another_mixes_each_channel_and_rounds_to_the_nearest() {
        assert_eq!(over_channel(0, 128, 255), 127);
        assert_eq!(over_channel(128, 128, 255), 191);
        assert_eq!(over_channel(200, 0, 17), 17, "alpha 0 leaves what is under");
        assert_eq!(over_channel(200, 255, 17), 200, "alpha 255 covers it");
        // Every channel, alpha and colour under: the result lies between the two, within a half of the exact mix.
        for a in [1u8, 64, 127, 128, 200, 254] {
            for c in [0u8, 1, 100, 254, 255] {
                for d in [0u8, 3, 128, 255] {
                    let v = over_channel(c, a, d);
                    let exact = (f64::from(a) * f64::from(c) + f64::from(255 - a) * f64::from(d)) / 255.0;
                    assert!((f64::from(v) - exact).abs() <= 0.5, "{c} at {a} over {d}: {v}, exactly {exact}");
                    assert!(v >= c.min(d) && v <= c.max(d));
                }
            }
        }
        let c = over(Rgba { r: 0, g: 128, b: 0, a: 128 }, Rgba::WHITE);
        assert_eq!(c, Rgba { r: 127, g: 191, b: 127, a: 255 });
    }

    #[test]
    fn records_pad_to_words_and_frames_round() {
        assert_eq!(padded(0), Some(0));
        assert_eq!(padded(1), Some(4));
        assert_eq!(padded(8), Some(8));
        assert_eq!(padded(usize::MAX), None);
        assert_eq!(frame_edge(192), 5080);
        assert_eq!(frame_edge(96), 2540);
        assert_eq!(frame_edge(1), 26);
        assert_eq!(frame_edge(u32::MAX), i32::MAX);
    }

    #[test]
    fn runs_split_at_the_record_caps() {
        assert_eq!(split(3_000, 1_360), vec![1_360, 1_360, 280]);
        assert_eq!(split(1_500, 1_359), vec![1_359, 141]);
        assert_eq!(split(0, 1_360), Vec::<usize>::new());
    }

    #[test]
    fn slots_alternate_within_a_kind() {
        assert_eq!(next_slot(3, None), 3);
        assert_eq!(next_slot(3, Some(3)), 4);
        assert_eq!(next_slot(3, Some(4)), 3);
    }

    #[test]
    fn advances_come_from_rounded_places() {
        // Ten glyphs 14.4 twips apart, the last advance 14.4: the places round, not the steps.
        let places: Vec<i32> = (0..10).map(|i| (f64::from(i) * 14.4).round() as i32).collect();
        let a = advances(&places, (9.0f64 * 14.4 + 14.4).round() as i32);
        assert_eq!(a, vec![14, 15, 14, 15, 14, 14, 15, 14, 15, 14]);
        assert_eq!(a.iter().sum::<i32>(), 144);
    }
}
