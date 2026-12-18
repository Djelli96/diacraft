//! Kani harnesses for the clamps of a sketch's cells ([`Cells::clamped`]) and the count of the points a path needs ([`Sketcher::count_points`]).
//!
//! Kani gives the float remainder any value at all, so the harness of the seed stubs `f64::rem_euclid` by the exact remainder of whole numbers ([`whole_remainder`]),
//! which asserts what it is asked for. The harnesses of any lengths stub `Point::distance`, a square root, by the lengths the harness chose ([`chosen_length`]); one
//! harness takes real lines through the real root.

use std::sync::atomic::{AtomicU64, Ordering};

use super::*;

/// `SketchAmount` for **every** `f64`: 5 for one that is not a finite number, else the nearest whole number from 0 to 25, a half away from 0.
#[kani::proof]
fn a_sketchs_amount_is_the_nearest_whole_number_from_0_to_25_or_5() {
    let v: f64 = kani::any();
    let got = Cells::clamped(v, 0.25, 0.5, 0.125, 7.0).amount;
    assert!(got <= 25);
    if !v.is_finite() {
        assert!(got == 5);
        kani::cover!(v.is_nan(), "an amount that is no number");
    } else if v < 0.5 {
        assert!(got == 0);
        kani::cover!(v < 0.0, "an amount below 0");
    } else if v >= 24.5 {
        assert!(got == 25);
        kani::cover!(v > 1.0e300, "a huge amount");
    } else {
        // Both bounds are exact.
        let k = f64::from(got);
        assert!((k - 0.5 <= v) & (v < k + 0.5));
        kani::cover!((got == 12) & (v < 12.0), "an amount rounded up");
    }
}

/// A clamped cell of `most` that held `v`: 0 for one that is not a finite number or is below 0, `most` past it, and itself between.
fn held_law(v: f64, got: f64, most: f64) {
    assert!((0.0..=most).contains(&got));
    if !v.is_finite() || v <= 0.0 {
        assert!(got == 0.0);
    } else if v >= most {
        assert!(got == most);
    } else {
        assert!(got == v);
    }
    kani::cover!(v.is_nan(), "no number");
    kani::cover!(v == f64::INFINITY, "an infinity is 0, not the most");
    kani::cover!((v > most) & v.is_finite(), "a number past the most");
    kani::cover!((v > 0.0) & (v < most), "a number kept");
}

/// `SketchLineChange` for **every** `f64` is held to 0 to 1, and no other cell takes it.
#[kani::proof]
fn a_sketchs_line_change_is_held_from_0_to_1() {
    let v: f64 = kani::any();
    let got = Cells::clamped(3.0, v, 0.5, 0.125, 7.0);
    held_law(v, got.line_change, 1.0);
    assert!((got.amount == 3) & (got.fill_change == 0.5) & (got.line_weight == 0.125));
}

/// `SketchFillChange` for **every** `f64` is held to 0 to 1, and no other cell takes it.
#[kani::proof]
fn a_sketchs_fill_change_is_held_from_0_to_1() {
    let v: f64 = kani::any();
    let got = Cells::clamped(3.0, 0.25, v, 0.125, 7.0);
    held_law(v, got.fill_change, 1.0);
    assert!((got.amount == 3) & (got.line_change == 0.25) & (got.line_weight == 0.125));
}

/// `SketchLineWeight` for **every** `f64` is held to 0 to 50 pt, in inches, and no other cell takes it.
#[kani::proof]
fn a_sketchs_line_weight_is_held_from_0_to_50_points() {
    let v: f64 = kani::any();
    let got = Cells::clamped(3.0, 0.25, 0.5, v, 7.0);
    held_law(v, got.line_weight, 50.0 / 72.0);
    assert!((got.amount == 3) & (got.line_change == 0.25) & (got.fill_change == 0.5));
}

/// 2^127, the first number an `i128` does not hold.
const TWO_TO_127: f64 = (1_u128 << 127) as f64;

/// `f64::rem_euclid` of a whole number by 65,536, exactly: what is past 2^127 is a multiple of 65,536.
fn whole_remainder(x: f64, by: f64) -> f64 {
    assert!(by == 65_536.0);
    assert!(x.is_finite() && x == x.trunc());
    if x.abs() < TWO_TO_127 { f64::from((x as i128).rem_euclid(65_536) as u32) } else { 0.0 }
}

/// `SketchSeed` for **every** `f64`: 0 for one that is not a finite number, else its whole part modulo 65,536, a negative one's non-negative remainder: the low 16 bits of
/// the whole part as a two's complement number.
#[kani::proof]
#[kani::stub(f64::rem_euclid, whole_remainder)]
fn a_sketchs_seed_is_its_whole_part_modulo_65536_or_0() {
    let v: f64 = kani::any();
    let got = Cells::clamped(3.0, 0.25, 0.5, 0.125, v).seed;
    if !v.is_finite() {
        assert!(got == 0);
    } else if v.abs() < TWO_TO_127 {
        assert!(got == (v as i128) as u16);
        kani::cover!((v == -1.0) & (got == 65_535), "a seed below 0");
        kani::cover!((v > 65_536.5) & (got == 1), "a seed past 65,536 with a fraction");
    } else {
        assert!(got == 0);
        kani::cover!(v < 0.0, "a huge seed below 0");
    }
}

// ---- The points a path needs ----

/// [`Sketcher::measure`] of a line, for the harnesses that count: what the code does for one, as [`line_law`] proves. The arm of
/// the curves, which no harness asks for, measures an arc by dividing it again and again, and the checker follows it for every element it reads from a path.
fn measured_line(sketcher: &Sketcher, segment: &Segment) -> Option<Measured> {
    assert!(matches!(segment.el, PathEl::LineTo(_) | PathEl::ClosePath));
    let length = segment.from.distance(segment.to);
    sketcher.long_enough(length).then_some(Measured::Line { from: segment.from, to: segment.to, length })
}

/// The bits of the lengths [`chosen_length`] gives for the lines that start at x 0, 1 and 2.
static LENGTHS: [AtomicU64; 3] = [const { AtomicU64::new(0) }; 3];

/// The length of a line of [`three_lines`]: what the harness chose for it, by where it starts.
fn chosen_length(from: Point, _to: Point) -> f64 {
    let which = if from.x == 0.0 {
        0
    } else if from.x == 1.0 {
        1
    } else {
        2
    };
    f64::from_bits(LENGTHS[which].load(Ordering::Relaxed))
}

/// Two lines and the one that closes them: three segments, which start at x 0, 1 and 2.
fn three_lines() -> BezPath {
    let at = |x: f64| Point::new(x, 0.0);
    BezPath::from_vec(vec![PathEl::MoveTo(at(0.0)), PathEl::LineTo(at(1.0)), PathEl::LineTo(at(2.0)), PathEl::ClosePath])
}

/// [`Sketcher::measure`] of the line that `el` draws from 0, 0 to 1, 0, of **any** length (NaN, the infinities and negative numbers too): the line as it is with its length,
/// exactly when that is finite and 0.05 in or more.
fn line_law(el: PathEl) {
    let length: f64 = kani::any();
    LENGTHS[0].store(length.to_bits(), Ordering::Relaxed);
    let (from, to) = (Point::ZERO, Point::new(1.0, 0.0));
    let cells = Cells { amount: 25, line_change: 0.5, fill_change: 0.25, line_weight: 0.0, seed: 0 };
    let sketcher = Sketcher { cells, seed: 0, paper_per_unit: 1.0 };
    let long = length.is_finite() & (length >= MIN_SEGMENT_IN);
    match sketcher.measure(&Segment { el, from, to, closing: matches!(el, PathEl::ClosePath) }) {
        Some(Measured::Line { from: a, to: b, length: got }) => {
            assert!(long & (got == length) & (a == from) & (b == to));
            kani::cover!(got == MIN_SEGMENT_IN, "the shortest line that gets points");
        }
        Some(Measured::Curve { .. }) => panic!("a line is no curve"),
        None => {
            assert!(!long);
            kani::cover!(length == f64::INFINITY, "a line with no finite length");
        }
    }
}

/// [`line_law`] of a line. The bound stops the checker in the arm of the curves, which no line reaches.
#[kani::proof]
#[kani::unwind(2)]
#[kani::stub(Point::distance, chosen_length)]
fn a_line_gets_points_exactly_when_it_is_long_enough() {
    line_law(PathEl::LineTo(Point::new(1.0, 0.0)));
}

/// [`line_law`] of the line that closes a subpath.
#[kani::proof]
#[kani::unwind(2)]
#[kani::stub(Point::distance, chosen_length)]
fn a_closing_line_gets_points_exactly_when_it_is_long_enough() {
    line_law(PathEl::ClosePath);
}

/// [`Sketcher::count_points`] of a closed path of three lines of **any** lengths (NaN, the infinities and negative numbers too), for every amount from 0 to 25, either
/// change and every count `allowed`: the amount for each line of a finite length of 0.05 in or more, exactly when that is no more than `allowed`, and refused exactly when
/// it is more. A path whose amount or change is 0 needs none, whatever is allowed.
#[kani::proof]
#[kani::unwind(6)]
#[kani::stub(Point::distance, chosen_length)]
#[kani::stub(Sketcher::measure, measured_line)]
fn a_paths_points_are_counted_by_its_long_segments_and_refused_exactly_past_what_is_allowed() {
    let lengths: [f64; 3] = kani::any();
    for (slot, length) in LENGTHS.iter().zip(lengths) {
        slot.store(length.to_bits(), Ordering::Relaxed);
    }
    let (amount, still): (u8, bool) = (kani::any(), kani::any());
    kani::assume(amount <= 25);
    let cells = Cells { amount, line_change: if still { 0.0 } else { 0.5 }, fill_change: 0.25, line_weight: 0.0, seed: 0 };
    let sketcher = Sketcher { cells, seed: 0, paper_per_unit: 1.0 };
    let allowed: usize = kani::any();
    let path = three_lines();
    let got = sketcher.count_points(&path, Channel::Stroke, allowed);
    std::mem::forget(path);
    let long = lengths.iter().filter(|l| l.is_finite() & (**l >= MIN_SEGMENT_IN)).count();
    let needed = if still { 0 } else { long * usize::from(amount) };
    match got {
        Ok(points) => {
            assert!(points == needed);
            assert!((points <= allowed) & (points <= MAX_POINTS));
            kani::cover!((points == 75) & (allowed == 75), "three long lines of 25 points, exactly what is allowed");
            kani::cover!((long == 2) & (points > 0), "a line too short for points among three");
            kani::cover!(still & (allowed == 0), "a path whose change is 0");
        }
        Err(TooManyPoints) => {
            assert!(needed > allowed);
            kani::cover!((long == 3) & (allowed >= 50), "refused at the last line");
            kani::cover!((allowed == 0) & (long == 1), "none allowed");
        }
    }
}

/// [`Sketcher::count_points`] through the real square root: a triangle of 3, 4 and 5 in, closed by its last line, with 25 points a line, for **every** count `allowed` and
/// on both channels.
#[kani::proof]
#[kani::unwind(6)]
#[kani::stub(Sketcher::measure, measured_line)]
fn a_triangle_needs_75_points_and_is_refused_for_fewer() {
    let path = BezPath::from_vec(vec![
        PathEl::MoveTo(Point::new(0.0, 0.0)),
        PathEl::LineTo(Point::new(3.0, 0.0)),
        PathEl::LineTo(Point::new(3.0, 4.0)),
        PathEl::ClosePath,
    ]);
    let cells = Cells { amount: 25, line_change: 0.5, fill_change: 0.25, line_weight: 0.0, seed: 0 };
    let sketcher = Sketcher { cells, seed: 0, paper_per_unit: 1.0 };
    let allowed: usize = kani::any();
    let channel = if kani::any() { Channel::Stroke } else { Channel::Fill };
    let got = sketcher.count_points(&path, channel, allowed);
    std::mem::forget(path);
    if allowed >= 75 {
        assert!(got == Ok(75));
    } else {
        assert!(got == Err(TooManyPoints));
    }
    kani::cover!(allowed == 75, "exactly what it needs");
    kani::cover!(allowed == 74, "one too few");
}

/// Every line long enough for points.
fn an_inch(_from: Point, _to: Point) -> f64 {
    1.0
}

/// [`Sketcher::count_points`] of `N` lines of 25 points each that are all long enough, for any count `allowed`.
fn many_lines<const N: usize>(allowed: usize) -> Result<usize, TooManyPoints> {
    let mut elements = [PathEl::LineTo(Point::new(1.0, 0.0)); N];
    elements[0] = PathEl::MoveTo(Point::ZERO);
    let path = BezPath::from_vec(elements.to_vec());
    let cells = Cells { amount: 25, line_change: 0.5, fill_change: 0.25, line_weight: 0.0, seed: 0 };
    let got = Sketcher { cells, seed: 0, paper_per_unit: 1.0 }.count_points(&path, Channel::Stroke, allowed);
    std::mem::forget(path);
    got
}

/// **The cap of a shape** ([`MAX_POINTS`]): 80 lines of 25 points need exactly the 2,000 a shape may move, and are refused for every count `allowed` below it.
#[kani::proof]
#[kani::unwind(83)]
#[kani::stub(Point::distance, an_inch)]
#[kani::stub(Sketcher::measure, measured_line)]
fn eighty_lines_of_25_points_are_the_most_a_shape_may_move() {
    let allowed: usize = kani::any();
    let got = many_lines::<81>(allowed);
    if allowed >= MAX_POINTS {
        assert!(got == Ok(2_000));
    } else {
        assert!(got == Err(TooManyPoints));
    }
    kani::cover!(allowed == 2_000, "exactly what is allowed");
    kani::cover!(allowed == 1_999, "one too few");
}

/// **The cap of a shape**: 81 lines of 25 points are refused whatever is `allowed`.
#[kani::proof]
#[kani::unwind(84)]
#[kani::stub(Point::distance, an_inch)]
#[kani::stub(Sketcher::measure, measured_line)]
fn eighty_one_lines_of_25_points_are_refused_whatever_is_allowed() {
    let allowed: usize = kani::any();
    assert!(many_lines::<82>(allowed) == Err(TooManyPoints));
    kani::cover!(allowed == usize::MAX, "any count allowed");
}
