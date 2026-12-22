use super::*;

#[test]
fn a_range_between_two_cells_is_written_with_its_sheet() {
    assert_eq!(range_text("Data", (0, 0), (2, 1)), "Data!A1:B3");
    assert_eq!(range_text("Data", (2, 1), (0, 0)), "Data!A1:B3", "dragged backwards");
    assert_eq!(range_text("My Sheet", (0, 25), (0, 26)), "'My Sheet'!Z1:AA1");
    assert_eq!(range_text("It's", (0, 0), (0, 0)), "'It''s'!A1:A1");
}

#[test]
fn the_cells_of_a_range_are_read_back() {
    assert_eq!(chosen_cells("Data", "Data!A1:B3"), Some(((0, 0), (2, 1))));
    assert_eq!(chosen_cells("My Sheet", "'My Sheet'!AA10:AB11"), Some(((9, 26), (10, 27))));
    for no in ["A1:B3", "Other!A1:B3", "Data!A0:B1", "Data!1:2", "Data!ABCD1:B2", ""] {
        assert_eq!(chosen_cells("Data", no), None, "{no}");
    }
}

#[test]
fn a_pointer_outside_the_grid_names_its_nearest_cell() {
    let origin = pos2(10.0, 10.0);
    assert_eq!(cell_at(origin, pos2(0.0, 0.0)), (0, 0));
    assert_eq!(cell_at(origin, pos2(1e9, 1e9)), (GRID_ROWS - 1, GRID_COLUMNS - 1));
    assert_eq!(cell_at(origin, pos2(origin.x + ROW_NUMBERS + CELL.x * 1.5, origin.y + CELL.y * 3.5)), (2, 1));
}

#[test]
fn a_list_of_ticks_gives_the_places_left_out() {
    assert_eq!(skipped(&[true, false, true]), Some(BTreeSet::from([1])));
    assert_eq!(skipped(&[false, false]), None);
    assert_eq!(skipped(&[]), None);
}
