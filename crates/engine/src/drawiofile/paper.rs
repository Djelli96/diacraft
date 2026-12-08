//! Which family of paper a draw.io page's size is, which decides the units of a page that does not carry DiaCraft's units
//! attribute.

use crate::stencil::Units;

/// ISO 216 A0 to A10 and B0 to B10, and JIS B4 and B5 (the last two are DiaCraft's reading, Q-DU2), as width by height in millimetres.
const METRIC_MM: [(f64, f64); 24] = [
    (841.0, 1189.0),
    (594.0, 841.0),
    (420.0, 594.0),
    (297.0, 420.0),
    (210.0, 297.0),
    (148.0, 210.0),
    (105.0, 148.0),
    (74.0, 105.0),
    (52.0, 74.0),
    (37.0, 52.0),
    (26.0, 37.0),
    (1000.0, 1414.0),
    (707.0, 1000.0),
    (500.0, 707.0),
    (353.0, 500.0),
    (250.0, 353.0),
    (176.0, 250.0),
    (125.0, 176.0),
    (88.0, 125.0),
    (62.0, 88.0),
    (44.0, 62.0),
    (31.0, 44.0),
    (257.0, 364.0),
    (182.0, 257.0),
];

/// draw.io's own entries of its paper list that are more than a pixel from the metric size they name (A0, A1, A2, B4 and B5), in px.
const METRIC_PX: [(f64, f64); 5] = [(3300.0, 4681.0), (2339.0, 3300.0), (1654.0, 2336.0), (980.0, 1390.0), (690.0, 980.0)];

/// The US sizes, as width by height in inches: Letter, Legal and Tabloid, ANSI engineering C to E, ANSI architectural A to F, and Folio, Executive and Statement (Q-DU2).
const US_IN: [(f64, f64); 15] = [
    (8.5, 11.0),
    (8.5, 14.0),
    (11.0, 17.0),
    (17.0, 22.0),
    (22.0, 34.0),
    (34.0, 44.0),
    (9.0, 12.0),
    (12.0, 18.0),
    (18.0, 24.0),
    (24.0, 36.0),
    (30.0, 42.0),
    (36.0, 48.0),
    (8.5, 13.0),
    (7.25, 10.5),
    (5.5, 8.5),
];

/// draw.io's own US entry that is more than a pixel from the size it names ("US-Executive"), in px.
const US_PX: [(f64, f64); 1] = [(700.0, 1000.0)];

/// How far a side may be from an entry's, in px: one, with room for the rounding of the subtraction.
const WITHIN: f64 = 1.0 + 1e-6;

/// A length of `mm` millimetres in px (100 to the inch, 100 / 25.4 px a millimetre), kept to a hundredth, which is what DiaCraft's writer gives (A4 is 826.77 by 1169.29).
fn px(mm: f64) -> f64 {
    (mm * 10_000.0 / 25.4).round() / 100.0
}

/// Whether `width` by `height` px is the entry `of`, either way round, each side within a pixel.
fn is_entry(width: f64, height: f64, of: (f64, f64)) -> bool {
    let near = |a: f64, b: f64| (a - b).abs() <= WITHIN;
    (near(width, of.0) && near(height, of.1)) || (near(width, of.1) && near(height, of.0))
}

/// The family of the paper `width` by `height` px (100 to the inch), either way round, each side within 1 px of an entry of the table; `None` for any other size, and
/// for what is no number. No entry of one family lies within 2 px of an entry of the other on both sides, so no size is both.
pub(crate) fn paper_family(width: f64, height: f64) -> Option<Units> {
    let metric = METRIC_MM.iter().map(|&(w, h)| (px(w), px(h))).chain(METRIC_PX);
    if metric.into_iter().any(|of| is_entry(width, height, of)) {
        return Some(Units::Metric);
    }
    let us = US_IN.iter().map(|&(w, h)| (w * 100.0, h * 100.0)).chain(US_PX);
    us.into_iter().any(|of| is_entry(width, height, of)).then_some(Units::Us)
}

#[cfg(test)]
mod tests {
    use super::*;

    const METRIC: [(f64, f64); 24] = [
        (841.0, 1189.0),
        (594.0, 841.0),
        (420.0, 594.0),
        (297.0, 420.0),
        (210.0, 297.0),
        (148.0, 210.0),
        (105.0, 148.0),
        (74.0, 105.0),
        (52.0, 74.0),
        (37.0, 52.0),
        (26.0, 37.0),
        (1000.0, 1414.0),
        (707.0, 1000.0),
        (500.0, 707.0),
        (353.0, 500.0),
        (250.0, 353.0),
        (176.0, 250.0),
        (125.0, 176.0),
        (88.0, 125.0),
        (62.0, 88.0),
        (44.0, 62.0),
        (31.0, 44.0),
        (257.0, 364.0),
        (182.0, 257.0),
    ];

    const DRAWIO_METRIC_PX: [(f64, f64); 5] = [(3300.0, 4681.0), (2339.0, 3300.0), (1654.0, 2336.0), (980.0, 1390.0), (690.0, 980.0)];

    const US: [(f64, f64); 15] = [
        (8.5, 11.0),
        (8.5, 14.0),
        (11.0, 17.0),
        (17.0, 22.0),
        (22.0, 34.0),
        (34.0, 44.0),
        (9.0, 12.0),
        (12.0, 18.0),
        (18.0, 24.0),
        (24.0, 36.0),
        (30.0, 42.0),
        (36.0, 48.0),
        (8.5, 13.0),
        (7.25, 10.5),
        (5.5, 8.5),
    ];

    /// A millimetre size in px, kept to a hundredth, as the table gives it (100 / 25.4 px a millimetre).
    fn px(mm: f64) -> f64 {
        (mm * 10_000.0 / 25.4).round() / 100.0
    }

    fn metric_entries() -> Vec<(f64, f64)> {
        METRIC.iter().map(|(w, h)| (px(*w), px(*h))).chain(DRAWIO_METRIC_PX).collect()
    }

    fn us_entries() -> Vec<(f64, f64)> {
        US.iter().map(|(w, h)| (w * 100.0, h * 100.0)).chain([(700.0, 1000.0)]).collect()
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
        for (w, h) in [
            (828.5, 1169.0),
            (104.0, 146.0),
            (1000.0, 1000.0),
            (850.0, 1101.5),
            (851.5, 1100.0),
            (1.0, 1.0),
            (0.0, 0.0),
            (-850.0, -1100.0),
            (f64::NAN, 1100.0),
            (850.0, f64::INFINITY),
        ] {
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
}
