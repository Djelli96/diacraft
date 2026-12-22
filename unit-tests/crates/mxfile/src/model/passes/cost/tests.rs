use diacraft_doc::{Cell, Value};

use super::*;

#[test]
fn a_sheet_is_counted_by_its_cells_rows_and_sections() {
    let mut s = Sheet::default();
    let empty = sheet(&s);
    assert_eq!(empty, (0, 0));
    s.cells.insert(CellName::new("Width"), Cell::constant(Value::from_text("1")));
    let one = sheet(&s);
    assert_eq!(one.1, 1);
    assert_eq!(one.0, nodes(1) + word(1), "a map's node and the text of the one value");
    let mut section = Section::new("Geometry", Some(0));
    section.rows.push(std::sync::Arc::new(Row { ix: Some(1), ..Row::default() }));
    s.sections.push(std::sync::Arc::new(section));
    let two = sheet(&s);
    assert_eq!(two.1, 3, "a cell, a section and a row");
    assert!(two.0 >= one.0 + SECTION + ROW);
}

#[test]
fn what_a_sheet_holds_is_what_each_allocation_holds() {
    let mut row = Row { ix: Some(1), row_type: Some(Arc::from("MoveTo")), ..Row::default() };
    row.cells.insert(CellName::new("X"), Cell::constant(Value::from_text("0.5")).with_unit("IN"));
    row.cells.insert(CellName::new("Y"), Cell::constant(Value::from_text("12345678")));
    let (bytes, items) = row_of(&row);
    assert_eq!(items, 3);
    // The row, the text of its type, the node, each cell's value and unit, and the share of the engine's count each cell is charged: a text of 8 bytes is a block of 24 and one of 9 bytes a block of 32.
    assert_eq!(bytes, ROW + word("MoveTo".len()) + nodes(2) + word(3) + word(2) + word(8) + 2 * ROW_CELL);
    assert_eq!(word(8), held(24));
    assert_eq!(word(9), held(32));
}

#[test]
fn a_word_whose_rounding_passes_the_largest_number_costs_all_there_is() {
    // Kani's counterexample, usize::MAX: the counts and the text, saturated and rounded up to a multiple of eight, wrapped (a panic where overflow is checked).
    for len in [usize::MAX - 22, usize::MAX - 8, usize::MAX - 1, usize::MAX] {
        assert_eq!(word(len), usize::MAX, "{len}");
    }
    // The last length whose rounding is a number: priced as before, saturated.
    assert_eq!(word(usize::MAX - 23), usize::MAX);
    assert_eq!((word(0), word(1), word(1_000)), (held(16), held(24), held(1_016)));
}

#[test]
fn a_map_of_cells_is_charged_a_node_for_eleven_and_at_the_most_a_leaf_for_each_six_after() {
    assert_eq!(nodes(0), 0);
    assert_eq!(nodes(1), nodes(11));
    assert_eq!(nodes(11), held(LEAF));
    assert_eq!(nodes(12), 2 * held(LEAF) + held(INNER), "two leaves and the node above them");
    assert_eq!(nodes(18), 3 * held(LEAF) + held(INNER));
    let mut last = 0;
    for n in 0..2_000 {
        assert!(nodes(n) >= last, "{n}");
        last = nodes(n);
    }
    assert!(nodes(usize::MAX) >= nodes(1_000_000));
}

#[test]
fn a_charge_that_does_not_fit_is_refused_and_keeps_nothing() {
    let mut tally = Tally::new(100);
    assert!(tally.charge(60).is_ok() && tally.charge(40).is_ok());
    assert_eq!(tally.bytes(), 100);
    assert!(tally.charge(1).is_err());
    assert_eq!(tally.bytes(), 100);
    let mut tally = Tally::new(u64::MAX);
    assert!(tally.charge(usize::MAX).is_ok());
    assert!(tally.charge(usize::MAX).is_err() || tally.bytes() == u64::MAX);
}
