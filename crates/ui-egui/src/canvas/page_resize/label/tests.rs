//! The words of the page-edge drag's label in each unit of measure.

use diacraft_units::Unit;

use super::words;

#[test]
fn the_label_names_the_unit_of_the_page() {
    assert_eq!(words(250.0 / 25.4, 140.0 / 25.4, Unit::Millimetre), "250.00 × 140.00 mm");
    assert_eq!(words(8.0, 6.0, Unit::Inch), "8.00 × 6.00 in");
    assert_eq!(words(8.5, 11.0, Unit::Centimetre), "21.59 × 27.94 cm");
    assert_eq!(words(1.0, 2.0, Unit::Point), "72.00 × 144.00 pt");
}
