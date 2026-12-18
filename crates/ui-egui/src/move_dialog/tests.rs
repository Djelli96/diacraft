use super::*;

fn draft(polar: bool, a: &str, b: &str) -> Draft {
    Draft { polar, x: a.to_owned(), y: b.to_owned(), distance: a.to_owned(), angle: b.to_owned(), duplicate: false }
}

fn dialog(unit: Unit, k: f64, draft: Draft) -> MoveDialog {
    MoveDialog { unit, k, draft, applied: None, error: None }
}

#[test]
fn the_lengths_are_the_drawings_and_the_command_takes_paper_inches() {
    let p = dialog(Unit::Inch, 4.0, draft(false, "2", "-1")).params(&[3], 1).unwrap();
    assert_eq!(p, json!({"ids": [3], "page": 1, "duplicate": false, "dx": 0.5, "dy": -0.25}));
    let p = dialog(Unit::Millimetre, 1.0, draft(true, "25.4", "90 deg")).params(&[3], 2).unwrap();
    // 25.4 mm is an inch, to the last digit a conversion keeps.
    assert!((p["distance"].as_f64().unwrap() - 1.0).abs() < 1.0e-9, "{p}");
    assert_eq!((&p["ids"], &p["page"], &p["duplicate"], &p["angle"]), (&json!([3]), &json!(2), &json!(false), &json!(90.0)));
}

#[test]
fn a_field_that_is_no_number_is_refused_in_words_that_name_it() {
    for (polar, a, b, field) in
        [(false, "x", "0", "Horizontal"), (false, "0", "x", "Vertical"), (true, "x", "0", "Distance"), (true, "0", "x", "Angle")]
    {
        let words = dialog(Unit::Inch, 1.0, draft(polar, a, b)).params(&[1], 1).unwrap_err();
        assert!(words.starts_with(&format!("{field}: ")), "{words}");
    }
}

#[test]
fn what_apply_made_is_what_the_fields_still_hold() {
    let mut d = dialog(Unit::Inch, 1.0, draft(false, "1", "0"));
    assert!(!d.made(), "nothing was applied");
    d.applied = Some(d.draft.clone());
    assert!(d.made());
    d.draft.duplicate = true;
    assert!(!d.made(), "a box ticked is a change");
}

#[test]
fn it_opens_with_an_inch_across_and_half_an_inch_up_and_the_same_offset_as_a_distance_and_an_angle() {
    let d = Draft::starting(false, Unit::Inch, false);
    assert_eq!(
        (d.x.as_str(), d.y.as_str(), d.distance.as_str(), d.angle.as_str(), d.polar, d.duplicate),
        ("1 in", "0.5 in", "1.11803 in", "26.56505 deg", false, false)
    );
}

#[test]
fn a_metric_page_opens_at_25_mm_and_12_5_mm_on_the_direction_kept() {
    let d = Draft::starting(true, Unit::Millimetre, true);
    assert_eq!(
        (d.x.as_str(), d.y.as_str(), d.distance.as_str(), d.angle.as_str(), d.polar),
        ("25 mm", "12.5 mm", "27.95085 mm", "26.56505 deg", true)
    );
}

#[test]
fn the_offer_in_feet_and_inches_reads_back_as_the_same_offset() {
    let d = Draft::starting(false, Unit::FeetInches, false);
    let across = parse_length(&d.x, Unit::FeetInches).unwrap();
    let distance = parse_length(&d.distance, Unit::FeetInches).unwrap();
    assert!((across - 1.0).abs() < 1.0e-9 && (distance - 1.118).abs() < 1.0e-3, "{} / {}", d.x, d.distance);
}
