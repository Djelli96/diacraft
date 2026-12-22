use super::*;

#[test]
fn numbers_have_four_decimals_in_one_view_and_at_most_four_in_the_other() {
    assert_eq!((fixed4(2.5), trimmed4(2.5)), ("2.5000".to_owned(), "2.5".to_owned()));
    assert_eq!((fixed4(0.666_666), trimmed4(0.666_666)), ("0.6667".to_owned(), "0.6667".to_owned()));
    assert_eq!((fixed4(-0.000_01), trimmed4(-0.000_01)), ("0.0000".to_owned(), "0".to_owned()), "no negative zero");
    assert_eq!((fixed4(3.0), trimmed4(3.0)), ("3.0000".to_owned(), "3".to_owned()));
    assert_eq!(fixed4(f64::INFINITY), "1.#INF");
    assert_eq!(fixed4(f64::NAN), "#NUM!");
    assert!(fixed4(1e300).contains('e'), "a huge number is not written in 300 digits: {}", fixed4(1e300));
}

#[test]
fn a_value_is_typed_by_its_unit_and_its_kind() {
    let mm = typed(&Unit::Millimetre.to_internal(44.5).to_string(), Some("MM"), ValueKind::Length);
    assert_eq!((mm.shown.as_str(), mm.literal.as_str(), mm.unit), ("44.5000 mm", "44.5 mm", Some("MM")));
    assert_eq!(mm.value, CellValue::Number(44.5));
    let inch = typed("2", None, ValueKind::Length);
    assert_eq!((inch.shown.as_str(), inch.unit), ("2.0000 in", Some("IN")), "the implicit unit of a length is the inch");
    let angle = typed("0", None, ValueKind::Angle);
    assert_eq!((angle.shown.as_str(), angle.unit), ("0.0000 deg", Some("DEG")));
    let percent = typed("0.25", Some("PER"), ValueKind::Scalar);
    assert_eq!((percent.shown.as_str(), percent.value), ("25.0000%", CellValue::Number(25.0)));
    assert_eq!(typed("1", None, ValueKind::Scalar).shown, "1");
    assert_eq!(typed("0.5", None, ValueKind::Scalar).shown, "0.5000");
    assert_eq!(typed("1", Some("BOOL"), ValueKind::Scalar).shown, "TRUE");
    assert_eq!(typed("#FF8000", None, ValueKind::Color).shown, "RGB(255, 128, 0)");
    let text = typed("say \"hi\"", None, ValueKind::Text);
    assert_eq!((text.shown.as_str(), text.literal.as_str()), ("say \"hi\"", "\"say \"\"hi\"\"\""));
    assert_eq!(typed("", None, ValueKind::Scalar).value, CellValue::None);
    assert_eq!(typed("1.#INF", None, ValueKind::Length).value, CellValue::None);
    assert_eq!(typed("Themed", None, ValueKind::Color).shown, "Themed");
    // A unit the model does not know leaves the number alone.
    assert_eq!(typed("4", Some("NURBS"), ValueKind::Scalar).shown, "4");
}

#[test]
fn a_text_is_cut_at_a_character_and_never_inside_one() {
    assert_eq!(cut("héllo", 2), ("hé".to_owned(), true));
    assert_eq!(cut("héllo", 5), ("héllo".to_owned(), false));
    assert_eq!(cut("", 0), (String::new(), false));
    assert_eq!(cut("ab", 0), (String::new(), true));
}

#[test]
fn a_number_is_tidied_of_the_noise_of_a_unit_conversion() {
    assert_eq!(tidy(50.000_000_000_000_01), 50.0);
    assert_eq!(tidy(0.0), 0.0);
    assert_eq!(tidy(1.0 / 3.0), 0.333_333_333_333);
    assert!(tidy(f64::NAN).is_nan());
}
