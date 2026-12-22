use diacraft_units::Unit;

use super::length_of;

#[test]
fn a_typed_length_is_a_number_and_a_length_unit_or_a_bare_number_in_the_drawing_unit() {
    let close = |a: Option<f64>, b: f64| a.is_some_and(|a| (a - b).abs() < 1e-9);
    assert!(close(length_of("4 m", Unit::Inch), 4000.0 / 25.4));
    assert!(close(length_of("3500mm", Unit::Inch), 3500.0 / 25.4));
    assert!(close(length_of("2500", Unit::Millimetre), 2500.0 / 25.4));
    assert!(close(length_of("12 ft", Unit::Inch), 144.0));
    for not in ["", "four", "4 deg", "0 m", "-3 m", "4 m 2", "1e400"] {
        assert_eq!(length_of(not, Unit::Inch), None, "{not}");
    }
}
