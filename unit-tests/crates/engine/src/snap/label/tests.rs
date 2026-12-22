use super::*;

#[test]
fn labels_of_lines_that_meet_go_apart_and_a_long_line_carries_its_label_in_the_middle() {
    let size = (30.0, 14.0);
    // A long line: the label is centred on it. Two short lines at one place: the second label is not on the first.
    let placed = place(&[((0.0, 50.0), (200.0, 50.0), size)], &[]);
    assert_eq!(placed, vec![[85.0, 43.0, 115.0, 57.0]]);
    let placed = place(&[((0.0, 0.0), (10.0, 0.0), size), ((0.0, 0.0), (10.0, 0.0), size)], &[]);
    assert_eq!(placed.len(), 2);
    let overlap = |a: &LabelBox, b: &LabelBox| a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3];
    assert!(!overlap(&placed[0], &placed[1]), "{placed:?}");
    // A box to avoid: the label of a long line that would be on it goes elsewhere.
    let placed = place(&[((0.0, 50.0), (200.0, 50.0), size)], &[[85.0, 43.0, 115.0, 57.0]]);
    assert!(!overlap(&placed[0], &[85.0, 43.0, 115.0, 57.0]), "{placed:?}");
    // A line that is not a line (a number that is not finite) has no label; nothing to label has none.
    assert!(place(&[((f64::NAN, 0.0), (1.0, 0.0), size)], &[]).is_empty());
    assert!(place(&[], &[]).is_empty());
}

#[test]
fn a_length_is_shown_in_its_unit_with_that_units_short_name_and_an_unlisted_unit_in_inches() {
    // One of each unit, as the inches it is.
    for (unit, inches, want) in [
        (Unit::Foot, 12.0, "1 ft"),
        (Unit::FeetInches, 12.0, "1 ft"),
        (Unit::Yard, 36.0, "1 yd"),
        (Unit::Mile, 63_360.0, "1 mi"),
        (Unit::MileFine, 63_360.0, "1 mi"),
        (Unit::Millimetre, 1.0 / 25.4, "1 mm"),
        (Unit::Centimetre, 1.0 / 2.54, "1 cm"),
        (Unit::Metre, 1.0 / 0.0254, "1 m"),
        (Unit::Kilometre, 1.0 / 0.0000254, "1 km"),
        (Unit::Point, 1.0 / 72.0, "1 pt"),
        (Unit::Inch, 1.0, "1 in"),
    ] {
        assert_eq!(length(inches, 1.0, unit), want, "{unit:?}");
    }
}

#[test]
fn a_page_scale_that_is_no_scale_is_a_scale_of_1() {
    for k in [0.0, -2.0, f64::NAN, f64::INFINITY] {
        assert_eq!(length(1.5, k, Unit::Inch), "1.5 in", "{k}");
    }
    assert_eq!(length(1.5, 2.0, Unit::Inch), "3 in");
}

#[test]
fn lengths_in_inches_have_at_most_three_places() {
    // 1/3 as "0.333 in", 2.5 as "2.5 in", 2 as "2 in", 0.0004 as "0 in", and minus zero as "0 in".
    for (v, want) in [
        (1.0 / 3.0, "0.333 in"),
        (2.5, "2.5 in"),
        (2.0, "2 in"),
        (0.0004, "0 in"),
        (-0.0, "0 in"),
        (-0.0004, "0 in"),
        (0.0625, "0.063 in"),
        (-0.0625, "-0.063 in"),
    ] {
        assert_eq!(length(v, 1.0, Unit::Inch), want, "{v}");
    }
    // Naive: four places gave "0.3333 in".
    assert_ne!(length(1.0 / 3.0, 1.0, Unit::Inch), "0.3333 in");
}

#[test]
fn lengths_are_in_the_drawing_units_of_the_page() {
    // A paper inch on a page at 1 inch to 1 foot is 12 drawing inches, shown as 1 ft; in millimetres at 1:1, 25.4 mm; a compound unit shows in its larger.
    assert_eq!(length(1.0, 12.0, Unit::Foot), "1 ft");
    assert_eq!(length(1.0, 1.0, Unit::Millimetre), "25.4 mm");
    assert_eq!(length(1.0, 1.0, Unit::FeetInches), "0.083 ft");
    assert_eq!(length(42.0, 1.0, Unit::FeetInches), "3.5 ft");
    assert_eq!(length(1.0, 1.0, Unit::Point), "72 pt");
    assert_eq!(length(1.0, 1.0, Unit::DrawingDefault), "1 in");
    // A scale that is not a number is no scale.
    assert_eq!(length(2.0, f64::NAN, Unit::Inch), "2 in");
    assert_eq!(length(2.0, -3.0, Unit::Inch), "2 in");
    assert_eq!(length(f64::NAN, 1.0, Unit::Inch), "0 in");
}

/// A page in a typographic unit or a unit of time labels its marks in it (a day is a drawing inch).
#[test]
fn the_typographic_units_and_the_units_of_time_label_in_themselves() {
    assert_eq!(length(1.0, 1.0, Unit::Pica), "6 p");
    assert_eq!(length(Unit::Cicero.to_internal(1.0), 1.0, Unit::Cicero), "1 c");
    assert_eq!(length(Unit::Didot.to_internal(3.0), 1.0, Unit::Didot), "3 d");
    assert_eq!(length(14.0, 1.0, Unit::ElapsedWeek), "2 ew.");
    assert_eq!(length(1.0, 1.0, Unit::ElapsedDay), "1 ed.");
    assert_eq!(length(1.0, 1.0, Unit::ElapsedHour), "24 eh.");
    assert_eq!(length(1.0, 1.0, Unit::InchFine), "1 in");
    assert_eq!(length(1.0, 1.0, Unit::NauticalMile), "1 in", "a unit of no list shows in inches");
}

#[test]
fn angles_are_signed_from_just_over_minus_180_to_180() {
    for (v, want) in [
        (33.0, "33 deg"),
        (-30.0, "-30 deg"),
        (330.0, "-30 deg"),
        (180.0, "180 deg"),
        (-180.0, "180 deg"),
        (-0.0625, "-0.063 deg"),
        (33.3333, "33.333 deg"),
        (-0.0004, "0 deg"),
        (720.0 + 33.0, "33 deg"),
    ] {
        assert_eq!(angle(v), want, "{v}");
    }
    // Naive: 0 to 360 gave "330 deg"; two places for angles gave "-0.06 deg".
    assert_ne!(angle(-30.0), "330 deg");
    assert_ne!(angle(-0.0625), "-0.06 deg");
    assert_eq!(angle(f64::INFINITY), "0 deg");
}

#[test]
fn a_value_of_a_trillion_or_more_is_written_with_a_power_of_ten() {
    assert_eq!(length(1.0e12, 1.0, Unit::Inch), "1e12 in");
    assert_eq!(length(-2.5e15, 1.0, Unit::Inch), "-2.5e15 in");
    assert_eq!(length(9.99e11, 1.0, Unit::Inch), "999000000000 in");
}
