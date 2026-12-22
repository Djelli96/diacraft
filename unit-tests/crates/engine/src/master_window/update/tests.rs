use diacraft_doc::{Cell, Value};
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};

use super::*;
use crate::master_window::window_document;

fn sheet(cells: &[(&str, Cell)]) -> Sheet {
    let mut sheet = Sheet::default();
    for (name, cell) in cells {
        sheet.set_cell(&CellAddr::direct(name), cell.clone()).unwrap();
    }
    sheet
}

fn number(text: &str) -> Cell {
    Cell::constant(Value::from_text(text))
}

fn formula(source: &str, value: &str) -> Cell {
    Cell::with_formula(source, Some(Value::from_text(value)))
}

fn drawing() -> Document {
    let master = MasterBuilder::new().name("Box").shape(ShapeBuilder::new(1).cell("Width", "2"));
    DocBuilder::new().master(1, master).page(1, PageBuilder::new().shape(ShapeBuilder::new(10).master(1))).build()
}

fn window_of(shapes: Vec<ShapeBuilder>) -> Document {
    let mut page = PageBuilder::new();
    for shape in shapes {
        page = page.shape(shape);
    }
    DocBuilder::new().page(WINDOW_PAGE, page).build()
}

fn names(found: &[CellAddr]) -> Vec<&str> {
    found.iter().map(|addr| addr.cell.as_str()).collect()
}

#[test]
fn a_cell_that_was_a_formula_or_another_number_and_is_a_number_now_is_found() {
    let was = sheet(&[("Width", formula("Height*2", "4")), ("Height", number("2")), ("Angle", formula("0", "0"))]);
    let now = sheet(&[("Width", number("3")), ("Height", number("5")), ("Angle", formula("0", "0"))]);
    let found = changed_literals(&was, &now);
    let mut found_names = names(&found);
    found_names.sort_unstable();
    assert_eq!(found_names, ["Height", "Width"]);
}

#[test]
fn a_cell_that_is_the_same_number_or_still_a_formula_is_not_found() {
    let was = sheet(&[("Height", number("2")), ("Angle", formula("0", "0"))]);
    let now = sheet(&[("Height", number("2")), ("Angle", formula("1", "1"))]);
    assert!(changed_literals(&was, &now).is_empty());
}

#[test]
fn a_cell_that_is_new_or_only_has_another_unit_is_found() {
    let was = sheet(&[("Height", number("2"))]);
    let now = sheet(&[("Height", number("2").with_unit("MM")), ("Width", number("3"))]);
    let found = changed_literals(&was, &now);
    let mut found_names = names(&found);
    found_names.sort_unstable();
    assert_eq!(found_names, ["Height", "Width"]);
}

#[test]
fn a_window_with_no_live_shape_is_refused_in_words() {
    let ids = |_page: u32| (10_u32, 1_usize);
    let refused = plan(&drawing(), &window_of(vec![ShapeBuilder::new(1).deleted()]), 1, &UpdateCaps::default(), &ids).err().unwrap();
    assert_eq!(refused.message, NO_SHAPE);
}

#[test]
fn a_master_that_is_gone_is_refused_in_words() {
    let ids = |_page: u32| (10_u32, 1_usize);
    let refused = plan(&drawing(), &window_of(vec![ShapeBuilder::new(1)]), 99, &UpdateCaps::default(), &ids).err().unwrap();
    assert_eq!(refused.message, GONE);
}

#[test]
fn an_update_of_a_window_nobody_changed_changes_nothing() {
    let mut doc = drawing();
    let window = window_document(&doc, 0).unwrap();
    let ids = |_page: u32| (10_u32, 1_usize);
    let update = plan(&doc, &window, 1, &UpdateCaps::default(), &ids).unwrap();
    let masters_before = doc.masters.clone();
    let done = apply(&mut doc, update).unwrap();
    assert_eq!((done.changed, done.instances, done.updated, done.added, done.removed), (false, 1, 0, 0, 0));
    assert!(doc.masters == masters_before, "the master is as it was");
}
