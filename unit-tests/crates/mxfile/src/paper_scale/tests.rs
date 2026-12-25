use super::*;

/// The scales a page may have, and some past their ends.
const SCALES: [f64; 9] = [0.001, 0.02, 0.5, 1.0, 2.0, 48.0, 50.0, 1_000.0, 96.0];

#[test]
fn a_page_with_no_scale_has_a_hundredth_of_an_inch_to_the_px_exactly() {
    let plain = PaperScale::default();
    for px in [0.0, 1.0, 11.11, 12.0, 500.0, -3.0, 0.347_222_2] {
        assert_eq!(plain.inches(px).to_bits(), (px / 100.0_f64).to_bits(), "{px}");
        assert_eq!(plain.px(px).to_bits(), (px * 100.0_f64).to_bits(), "{px}");
        assert_eq!(plain.number(px), number(px));
        assert_eq!(plain.letters(px), px.clamp(1.0, 500.0));
    }
}

#[test]
fn the_two_ways_undo_each_other_within_a_rounding_at_every_scale() {
    for scale in SCALES {
        let paper = PaperScale::of(scale);
        for size in [1.0e-6, 0.003, 0.138_888_888_888_888_9, 5.0, -0.25, 12_345.678] {
            for back in [paper.inches(paper.px(size)), paper.px(paper.inches(size))] {
                assert!((back - size).abs() <= size.abs() * 1.0e-15, "{size} at {scale} comes back as {back}");
            }
        }
        assert!((paper.px(0.12) - 12.0 * scale).abs() <= 1.0e-12 * scale, "12 px on paper at {scale}");
    }
}

#[test]
fn no_number_gives_a_size_that_is_none() {
    let hostile = [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, f64::MAX, f64::MIN, f64::MIN_POSITIVE, 0.0, -0.0];
    for scale in SCALES.into_iter().chain(hostile) {
        for paper in [PaperScale::of(scale), PaperScale::as_written(scale)] {
            for n in hostile {
                assert!(paper.inches(n).is_finite() && paper.px(n).is_finite() && paper.letters(n).is_finite(), "{n} at {scale}");
                assert!(!paper.number(n).contains(['N', 'i']), "{n} at {scale}: {}", paper.number(n));
            }
        }
    }
    assert_eq!((PaperScale::of(f64::NAN), PaperScale::as_written(f64::NAN)), (PaperScale::default(), PaperScale::default()));
    assert_eq!((PaperScale::of(0.0), PaperScale::of(1.0e9)), (PaperScale::of(0.001), PaperScale::of(1_000.0)), "held to the range a file holds");
}

#[test]
fn letters_are_held_to_one_range_on_paper() {
    for scale in SCALES {
        let paper = PaperScale::of(scale);
        for (points, held) in [(12.0, 12.0), (0.1, 0.72), (0.72, 0.72), (360.0, 360.0), (900.0, 360.0)] {
            let got = paper.inches(paper.letters(paper.px(points / 72.0))) * 72.0;
            assert!((got - held).abs() < 1.0e-9, "{points} points at {scale} are {got}");
        }
    }
}

#[test]
fn a_scale_is_taken_as_the_file_holds_it() {
    assert_eq!(PaperScale::as_written(1.0 / 6.0), PaperScale::of(0.1667));
    assert_eq!(PaperScale::as_written(50.000_000_000_1), PaperScale::of(50.0));
    assert_eq!(PaperScale::as_written(1.000_01), PaperScale::default(), "a page written with no scale scales nothing");
}

#[test]
fn a_page_that_enlarges_its_drawing_has_five_decimals_and_every_other_two() {
    assert_eq!(PaperScale::of(50.0).number(694.444_444), "694.44");
    assert_eq!(PaperScale::of(1.0).number(0.347_222), "0.35");
    // A line of a quarter of a point on a page of 50 to 1 would be 0.01 px, half as thick again.
    assert_eq!(PaperScale::of(0.02).number(0.006_944_444), "0.00694");
    assert_eq!(PaperScale::of(0.5).number(6.0), "6");
}
