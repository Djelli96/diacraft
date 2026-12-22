use super::*;

fn axis(grid: GridKind, spacing: &str) -> AxisDraft {
    AxisDraft {
        grid,
        min_spacing: spacing.to_owned(),
        grid_origin: "0 in".to_owned(),
        subdivisions: Subdivisions::Fine,
        ruler_zero: "0 in".to_owned(),
    }
}

fn dialog(x: AxisDraft, unit: Unit) -> RulerGridDialog {
    let start = [axis(GridKind::Fine, "0 in"), axis(GridKind::Fine, "0 in")];
    RulerGridDialog { page: 1, unit, k: 1.0, draft: [x, start[1].clone()], start, error: None, column: COLUMN_W }
}

#[test]
fn only_what_was_changed_is_sent() {
    let d = dialog(axis(GridKind::Fine, " 0 in "), Unit::Inch);
    assert!(d.change(false).unwrap().is_empty(), "a text as it opened, give or take spaces, is no change");
    let d = dialog(axis(GridKind::Fixed, "0.5"), Unit::Inch);
    let x = d.change(false).unwrap();
    assert_eq!(x.grid, Some(GridKind::Fixed));
    assert_eq!(x.min_spacing, Some(0.5));
    assert_eq!((x.grid_origin, x.subdivisions, x.ruler_zero), (None, None, None));
    assert!(d.change(true).unwrap().is_empty());
}

#[test]
fn a_number_with_no_unit_is_in_the_pages_unit_and_a_text_that_is_no_length_is_refused_in_words() {
    let d = dialog(axis(GridKind::Fine, "5"), Unit::Millimetre);
    let x = d.change(false).unwrap();
    assert!((x.min_spacing.unwrap() - 5.0 / 25.4).abs() < 1e-12);
    let d = dialog(axis(GridKind::Fine, "abc"), Unit::Inch);
    let words = d.change(false).unwrap_err();
    assert!(words.starts_with("Minimum spacing (Horizontal): "), "{words}");
}

#[test]
fn the_params_are_paper_inches_with_the_axis_in_each_key() {
    let mut map = Map::new();
    let change = AxisChange { grid: Some(GridKind::Fixed), min_spacing: Some(3.0), ruler_zero: Some(-6.0), ..AxisChange::default() };
    axis_params(&mut map, "y", &change, 12.0);
    assert_eq!(Value::Object(map), json!({"grid_y": "fixed", "min_spacing_y": 0.25, "ruler_zero_y": -0.5}));
}
