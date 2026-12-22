use super::*;

#[test]
fn the_lines_on_view_are_the_lines_that_fit_with_the_partly_seen_ones() {
    let h = 22 * SIXTEENTHS;
    // 100 points of view and 22-point lines: four and a half lines.
    assert_eq!(visible_lines(10, 0, 100 * SIXTEENTHS, h, 1000), (10, 15));
    // Scrolled half a line, the line at the top is partly seen and the view still ends in a partly seen one.
    assert_eq!(visible_lines(10, h / 2, 100 * SIXTEENTHS, h, 1000), (10, 16));
    // Never past the end, and never before the start.
    assert_eq!(visible_lines(998, 0, 100 * SIXTEENTHS, h, 1000), (998, 1000));
    assert_eq!(visible_lines(5000, 0, 100 * SIXTEENTHS, h, 1000), (1000, 1000), "a position past the list is the end");
    assert_eq!(visible_lines(0, 0, 0, h, 1000), (0, 0), "no room, no lines");
    assert_eq!(visible_lines(0, 0, 100, 0, 3), (0, 3), "a line of no height is one sixteenth: nothing divides by zero");
    assert_eq!(visible_lines(u64::MAX, u32::MAX, u32::MAX, 1, u64::MAX), (u64::MAX, u64::MAX));
    for first in [0, 1, 7, 30, 31] {
        for offset in [0, 1, h - 1] {
            let (start, end) = visible_lines(first, offset, 150 * SIXTEENTHS, h, 31);
            assert!(start <= end && end <= 31, "{first} {offset}: {start}..{end}");
            assert!(end - start <= u64::from((150 * SIXTEENTHS + offset).div_ceil(h)), "{first} {offset}: {start}..{end}");
        }
    }
}

#[test]
fn a_scroll_moves_by_sixteenths_and_stops_at_the_first_line_and_at_the_last_page() {
    let h = 22 * SIXTEENTHS;
    let top = Scroll::default();
    assert_eq!(top.by(-5, h, 100), top, "no further up than the top");
    assert_eq!(top.by(5, h, 100), Scroll { first: 0, offset: 5 });
    assert_eq!(top.by(i64::from(h) * 3 + 7, h, 100), Scroll { first: 3, offset: 7 }, "three lines and a little");
    assert_eq!(Scroll { first: 3, offset: 7 }.by(-i64::from(h), h, 100), Scroll { first: 2, offset: 7 });
    assert_eq!(top.by(i64::MAX, h, 100), Scroll { first: 100, offset: 0 }, "stops where the last page ends at the bottom");
    // No overflow at the ends of the integers: the position is worked out in a wider integer.
    let far = Scroll { first: u64::MAX, offset: 3 }.by(i64::MIN, h, u64::MAX);
    assert!(far.first < u64::MAX && far.offset < h, "{far:?}");
    let near = Scroll { first: u64::MAX, offset: 3 }.by(i64::MAX, h, u64::MAX);
    assert_eq!(near, Scroll { first: u64::MAX, offset: 0 }, "past the last page is the last page");
    assert_eq!(top.by(5, 0, 100), Scroll { first: 5, offset: 0 }, "a line of no height is one sixteenth");
    assert_eq!(Scroll { first: 200, offset: 4 }.by(0, h, 100), Scroll { first: 100, offset: 0 }, "a position past the last page is brought back");
    assert_eq!(Scroll { first: 100, offset: 9 }.clamped(100), Scroll { first: 100, offset: 0 });
    assert_eq!(Scroll { first: 99, offset: 9 }.clamped(100), Scroll { first: 99, offset: 9 });
}

#[test]
fn the_scroll_is_a_number_of_lines_and_back() {
    let h = 22 * SIXTEENTHS;
    assert_eq!(Scroll { first: 4, offset: h / 2 }.as_lines(h), 4.5);
    assert_eq!(Scroll::from_lines(4.5, h, 100), Scroll { first: 4, offset: h / 2 });
    assert_eq!(Scroll::from_lines(-3.0, h, 100), Scroll::default());
    assert_eq!(Scroll::from_lines(f64::NAN, h, 100), Scroll::default(), "not a number: the top");
    assert_eq!(Scroll::from_lines(1e300, h, 100), Scroll { first: 100, offset: 0 });
    assert_eq!(Scroll::from_lines(7.999_999, h, 100).first.min(8), Scroll::from_lines(7.999_999, h, 100).first, "never past the next line");
    assert!(Scroll::from_lines(7.999_999, h, 100).offset < h);
}

#[test]
fn the_thumb_is_in_the_track_and_the_whole_track_when_everything_shows() {
    assert_eq!(thumb(200.0, 100.0, 100.0, 0.0), (0.0, 200.0));
    assert_eq!(thumb(200.0, 50.0, 100.0, 0.0), (0.0, 200.0), "a list shorter than its page");
    let (top, len) = thumb(200.0, 1000.0, 10.0, 0.0);
    assert_eq!((top, len), (0.0, THUMB_MIN), "a long list has the least thumb");
    let (top, len) = thumb(200.0, 1000.0, 10.0, 990.0);
    assert!((top + len - 200.0).abs() < 0.01, "the thumb reaches the end of the track at the last page: {top} {len}");
    let (top, len) = thumb(200.0, 100.0, 50.0, 25.0);
    assert_eq!(len, 100.0);
    assert!((top - 50.0).abs() < 0.01, "half way through, the thumb is half way along: {top}");
    for bad in [f64::NAN, f64::INFINITY, -1.0] {
        let (top, len) = thumb(200.0, bad, 10.0, 5.0);
        assert!(top.is_finite() && len.is_finite() && top >= 0.0 && top + len <= 200.0 + 0.01, "{bad}: {top} {len}");
        let (top, len) = thumb(200.0, 100.0, 10.0, bad);
        assert!(top.is_finite() && len.is_finite() && top >= 0.0 && top + len <= 200.0 + 0.01, "{bad}: {top} {len}");
    }
    assert_eq!(thumb(f32::NAN, 100.0, 10.0, 5.0), (0.0, 0.0), "no track, no thumb");
    assert_eq!(thumb(10.0, 1000.0, 10.0, 0.0).1, 10.0, "a track shorter than the least thumb is all thumb");
}
