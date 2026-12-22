use super::*;

fn row(cells: &[(&str, Cell)]) -> Row {
    let mut row = Row { ix: Some(0), ..Row::default() };
    for (name, cell) in cells {
        row.cells.insert(CellName::new(name), cell.clone());
    }
    row
}

fn times() -> Times {
    Times { own: Some("2026-03-04T10:30:00".to_owned()) }
}

fn cell_of(row: &Row, name: &str) -> (Option<String>, Option<String>) {
    row.cells.get(name).map_or((None, None), |c| (c.value.as_ref().map(|v| v.text().to_owned()), c.unit.as_deref().map(str::to_owned)))
}

#[test]
fn the_kind_of_a_formula_is_a_number_a_date_or_a_text() {
    assert_eq!(kind_of_formula("PAGENUMBER()"), Kind::Number);
    assert_eq!(kind_of_formula(" pagecount() "), Kind::Number);
    assert_eq!(kind_of_formula("NOW()"), Kind::Date);
    assert_eq!(kind_of_formula("DOCLASTEDIT()"), Kind::Date);
    assert_eq!(kind_of_formula("FILENAME()"), Kind::Text);
    assert_eq!(kind_of_formula("Prop.Name"), Kind::Text);
}

#[test]
fn a_time_is_a_clock_with_no_day() {
    assert!(time_only("3:28 PM") && time_only("15:28:03"));
    assert!(!time_only("11/27/2026 3:28 PM") && !time_only("27.11.2026 15:28") && !time_only("Page 3") && !time_only("2026-11-27 15:28"));
}

#[test]
fn a_date_is_read_from_its_text_and_else_from_the_drawings_times() {
    assert_eq!(date_of("11/27/2026 3:28 PM", &times()).as_deref(), Some("2026-11-27T15:28:00"));
    assert_eq!(date_of("3:28 PM", &times()).as_deref(), Some("2026-03-04T10:30:00"));
    assert_eq!(date_of("13/45/2026", &times()).as_deref(), Some("2026-03-04T10:30:00"), "a day the calendar does not have");
    assert_eq!(date_of("3:28 PM", &Times { own: None }), None);
}

#[test]
fn a_row_with_a_value_alone_is_given_its_kind_its_picture_and_its_unit() {
    let page = row(&[("Value", Cell::with_formula("PAGENUMBER()", Some(Value::from_text("5"))))]);
    let got = fitted_row(&page, false, &times()).expect("given a type and a picture");
    assert_eq!((cell_of(&got, "Type"), cell_of(&got, "Format")), ((Some("2".into()), None), (Some("esc(0)".into()), Some("STR".into()))));
    assert_eq!(cell_of(&got, "Value"), (Some("5".into()), None), "a number says no unit");
    let name = row(&[("Value", Cell::with_formula("FILENAME()", Some(Value::from_text(""))))]);
    let got = fitted_row(&name, false, &times()).expect("given a text's picture");
    assert_eq!(
        (cell_of(&got, "Type"), cell_of(&got, "Format"), cell_of(&got, "Value")),
        ((Some("0".into()), None), (Some("@".into()), Some("STR".into())), (Some(String::new()), Some("STR".into())))
    );
    let date = row(&[("Value", Cell::with_formula("NOW()", Some(Value::from_text("11/27/2026 3:28 PM"))))]);
    let got = fitted_row(&date, false, &times()).expect("given a date");
    assert_eq!(cell_of(&got, "Value"), (Some("2026-11-27T15:28:00".into()), Some("DATE".into())));
    assert_eq!(cell_of(&got, "Format").0.as_deref(), Some("{<211>}"));
    let time = row(&[("Value", Cell::with_formula("NOW()", Some(Value::from_text("3:28 PM"))))]);
    assert_eq!(cell_of(&fitted_row(&time, false, &times()).expect("given a time"), "Format").0.as_deref(), Some("h:mm tt"));
}

#[test]
fn what_a_row_says_is_kept_and_a_row_that_inherits_takes_its_type_and_picture_from_the_master() {
    // A picture, a type and a unit that are there stay.
    let whole = row(&[
        ("Value", Cell::with_formula("Prop.Name", Some(Value::from_text("Ann"))).with_unit("STR")),
        ("Format", Cell::constant(Value::from_text("@+"))),
        ("Type", Cell::constant(Value::from_text("0"))),
    ]);
    assert_eq!(fitted_row(&whole, false, &times()), None);
    // A date that is specified already (the `.odg` reader's, from the field's own value) is not read again from the text or the drawing's times.
    let dated = row(&[
        ("Value", Cell::with_formula("NOW()", Some(Value::from_text("2025-01-02T08:00:00"))).with_unit("DATE")),
        ("Format", Cell::constant(Value::from_text("{<211>}"))),
        ("Type", Cell::constant(Value::from_text("5"))),
    ]);
    assert_eq!(fitted_row(&dated, false, &times()), None);
    // A format that holds a formula is not an empty constant.
    let formula = row(&[
        ("Value", Cell::constant(Value::from_text("x")).with_unit("STR")),
        ("Format", Cell::with_formula("FIELDPICTURE(37)", None)),
        ("Type", Cell::constant(Value::from_text("0"))),
    ]);
    assert_eq!(fitted_row(&formula, false, &times()), None);
    // An instance's row of a cached text: only the unit.
    let inherited = row(&[("Value", Cell::inherited(Some(Value::from_text("Ann Lee"))))]);
    let got = fitted_row(&inherited, true, &times()).expect("the text says STR");
    assert_eq!(cell_of(&got, "Value"), (Some("Ann Lee".into()), Some("STR".into())));
    assert!(!got.cells.contains_key("Type") && !got.cells.contains_key("Format"), "the master's row gives them");
    // A master's own empty picture is given the picture of its kind, with the type it has.
    let master = row(&[
        ("Value", Cell::with_formula("Prop.Name", Some(Value::from_text("Name")))),
        ("Format", Cell::constant(Value::from_text(""))),
        ("Type", Cell::constant(Value::from_text("0"))),
    ]);
    let got = fitted_row(&master, false, &times()).expect("an empty picture");
    assert_eq!((cell_of(&got, "Format"), cell_of(&got, "Value").1), ((Some("@".into()), Some("STR".into())), Some("STR".into())));
    // A deleted row is left.
    assert_eq!(fitted_row(&Row { del: true, ..master.clone() }, false, &times()), None);
}
