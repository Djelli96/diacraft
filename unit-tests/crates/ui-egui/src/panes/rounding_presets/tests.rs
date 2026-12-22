//! The two lists of the Rounding presets, and the unit that picks one.

use super::*;

#[test]
fn the_metric_presets_are_millimetres_in_inches_to_six_places() {
    for (preset, mm) in METRIC.iter().zip([0.0, 1.0, 2.0, 4.0, 6.0, 10.0]) {
        assert_eq!(micro(preset.inches), micro((mm / 25.4_f64 * 1.0e6).round() / 1.0e6), "{}", preset.label);
    }
    assert_eq!(micro(METRIC[2].inches), 78_740, "2 mm is 0.078740 in");
}

#[test]
fn the_imperial_presets_are_sixteenths_of_an_inch_on_paper() {
    let want = [0, 1, 2, 4, 6, 8];
    for (preset, sixteenths) in IMPERIAL.iter().zip(want) {
        assert_eq!(micro(preset.inches), micro(f64::from(sixteenths) / 16.0), "{}", preset.label);
    }
}

#[test]
fn a_page_in_inches_or_feet_offers_inches_and_a_metric_one_millimetres() {
    for unit in [Unit::Inch, Unit::Foot, Unit::InchFine] {
        assert_eq!(presets_for(unit)[1].label, "1/16 in", "{unit:?}");
    }
    for unit in [Unit::Millimetre, Unit::Centimetre, Unit::Metre] {
        assert_eq!(presets_for(unit)[1].label, "1 mm", "{unit:?}");
    }
}

#[test]
fn a_length_that_is_not_a_number_compares_as_nothing() {
    assert_eq!(micro(f64::NAN), 0);
    assert_eq!(micro(0.125), 125_000);
}
