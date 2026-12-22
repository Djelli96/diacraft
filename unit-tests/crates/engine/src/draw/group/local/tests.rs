use super::*;

fn sheet_with(rows: usize, other_sections: usize) -> Sheet {
    let mut section = Section::new(GEOMETRY, Some(0));
    for k in 0..rows {
        let mut row = Row { ix: u32::try_from(k).ok(), ..Row::default() };
        row.cells.insert(CellName::new("X"), Cell::default());
        row.cells.insert(CellName::new("Y"), Cell::default());
        section.rows.push(Arc::new(row));
    }
    let mut sheet = Sheet::default();
    sheet.sections.push(Arc::new(section));
    sheet.sections.extend((0..other_sections).map(|_| Arc::new(Section::new("Connection", None))));
    sheet
}

#[test]
fn the_work_of_a_sheet_is_a_section_each_row_and_each_cell_and_one_for_a_section_of_another_name() {
    let mut left = 1_000;
    charge_sheet(&sheet_with(10, 0), &mut left).unwrap();
    assert_eq!(left, 1_000 - (1 + 10 * 3), "a section, and a row and its two cells for each row");
    let mut left = 1_000;
    charge_sheet(&sheet_with(0, 7), &mut left).unwrap();
    assert_eq!(left, 1_000 - (1 + 7), "a section of another name costs one, so a sheet of very many is not free to look through");
}

#[test]
fn the_work_past_what_is_left_is_refused_in_words_and_stops_at_it() {
    let mut left = 20;
    let e = charge_sheet(&sheet_with(10_000, 0), &mut left).unwrap_err();
    assert!(e.message.contains("more than 1000000") && e.message.contains("fewer shapes"), "{}", e.message);
    assert!(!e.bad_params, "the drawing is at fault, not the call");
    assert!(left < 20, "the count went as far as it could, and no further than the sheet's own sections");
}

#[test]
fn a_row_is_keyed_by_its_ix_or_by_its_name_and_holds_the_type_and_cells_of_its_plan() {
    let cells = vec![(CellName::new("X"), Cell::default())];
    let by_ix = new_row(RowPlan { key: RowKey::Ix(4), row_type: Some(Arc::from("LineTo")), cells: cells.clone() });
    assert_eq!((by_ix.ix, by_ix.name, by_ix.row_type.as_deref(), by_ix.cells.len()), (Some(4), None, Some("LineTo"), 1));
    let by_name = new_row(RowPlan { key: RowKey::name("Row_1"), row_type: None, cells });
    assert_eq!((by_name.ix, by_name.name.as_deref(), by_name.row_type), (None, Some("Row_1"), None));
}
