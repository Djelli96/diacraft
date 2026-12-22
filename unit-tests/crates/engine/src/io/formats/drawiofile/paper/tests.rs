
/// A millimetre size in px, kept to a hundredth, as the table gives it (100 / 25.4 px a millimetre).
fn px(mm: f64) -> f64 {
    (mm * 10_000.0 / 25.4).round() / 100.0
}

fn metric_entries() -> Vec<(f64, f64)> {
}

#[test]
fn every_size_of_the_table_is_its_family_either_way_round_within_a_pixel() {
    for (entries, family) in [(metric_entries(), Units::Metric), (us_entries(), Units::Us)] {
        for (w, h) in entries {
            for (w, h) in [(w, h), (h, w), (w + 1.0, h + 1.0), (w - 1.0, h), (w, h - 0.5)] {
                assert_eq!(paper_family(w, h), Some(family), "{w} by {h}");
            }
        }
    }
}

#[test]
fn a_size_that_is_no_entry_has_no_family() {
    // The near misses: 1.73 px off A4 and 1.64 px off A10; and a square, a side past an entry by more than a pixel, and what is no size.
        assert_eq!(paper_family(w, h), None, "{w} by {h}");
    }
    assert_eq!(paper_family(103.0, 146.0), Some(Units::Metric), "A10 is within a pixel");
    assert_eq!(paper_family(825.77, 1169.29), Some(Units::Metric), "a pixel off is within it");
    assert_eq!(paper_family(825.74, 1169.29), None, "more than a pixel off is not");
}

#[test]
fn the_two_families_never_match_one_size() {
    for (mw, mh) in metric_entries() {
        for (uw, uh) in us_entries() {
            for (uw, uh) in [(uw, uh), (uh, uw)] {
                assert!((mw - uw).abs() > 2.0 || (mh - uh).abs() > 2.0, "{mw} by {mh} and {uw} by {uh}");
            }
        }
    }
}
