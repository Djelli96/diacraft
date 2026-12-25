use super::*;

/// The ruler's unit is the `U` of the page's `DrawingScale`, which a cell holds whether or not its value is saved beside its formula.
#[test]
fn a_drawing_scale_that_is_a_formula_and_no_saved_value_counts_the_ruler_in_the_unit_of_its_cell() {
    let read = |value: Option<&str>| {
        let cell = diacraft_doc::Cell::with_formula("1 mm", value.map(diacraft_doc::Value::from_text)).with_unit("MM");
        let page = diacraft_testkit::build::PageBuilder::new().set(CellAddr::direct("DrawingScale"), cell);
        let doc = diacraft_testkit::build::DocBuilder::new().page(1, page).build();
        GridCells::read(&Reader::new(&doc), 1).ruler_unit
    };
    let saved = read(Some("0.0393700787401575"));
    assert_ne!(saved, Unit::Inch, "the control counts in millimetres");
    assert_eq!(read(None), saved);
}

/// The smallest of 1, 2 and 5 times a power of ten that is at least a number: that number itself when it is one, and 1 for what is not above 0.
#[test]
fn the_ladder_climbs_one_two_and_five_times_a_power_of_ten() {
    for (x, step) in [(1.0, 1.0), (1.1, 2.0), (2.0, 2.0), (3.0, 5.0), (7.0, 10.0), (0.3, 0.5), (120.0, 200.0), (0.02, 0.02)] {
        assert!((ladder_at_least(x) - step).abs() < step * 1e-9, "{x}: {}", ladder_at_least(x));
    }
    for x in [0.0, -3.0, f64::NAN, f64::INFINITY] {
        assert!((ladder_at_least(x) - 1.0).abs() < 1e-12, "{x}");
    }
}
