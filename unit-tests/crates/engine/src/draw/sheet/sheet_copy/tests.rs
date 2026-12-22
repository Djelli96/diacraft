use diacraft_doc::Value as Held;

use super::*;

fn section_of(rows: &[(u32, &[&str], bool)]) -> Arc<Section> {
    let mut section = Section::new("Scratch", None);
    for (ix, cells, del) in rows {
        let mut row = Row { ix: Some(*ix), del: *del, ..Row::default() };
        for name in *cells {
            row.cells.insert(CellName::new(name), Cell::constant(Held::from_text("1")));
        }
        section.rows.push(Arc::new(row));
    }
    Arc::new(section)
}

#[test]
fn the_masks_are_the_cells_each_number_holds_and_a_row_a_nearer_layer_deletes_holds_none() {
    let near = section_of(&[(0, &["A", "B"], false), (1, &[], true)]);
    let far = section_of(&[(0, &["C"], false), (1, &["A"], false), (2, &["A", "D"], false)]);
    let masks = layer_masks(&[&near, &far], "Scratch");
    let names = |ix: u32| masks.get(&ix).map(|v| v.iter().map(|n| n.as_str().to_owned()).collect::<Vec<_>>());
    assert_eq!(names(0), Some(vec!["A".to_owned(), "B".to_owned(), "C".to_owned()]));
    assert_eq!(names(1), None, "the nearer layer deletes the row, so the one behind it is not read");
    assert_eq!(names(2), Some(vec!["A".to_owned(), "D".to_owned()]));
}

#[test]
fn a_copy_past_the_limit_is_refused_in_words_before_any_cell_is_made() {
    let doc = Document::new_blank();
    let res = Resolver::new(&doc);
    let shapes: Vec<RowShape> =
        (0..10).map(|ix| RowShape { key: RowKey::Ix(ix), row_type: None, cells: vec![CellName::new("A"), CellName::new("B")] }).collect();
    let key = SectionKey::new("Scratch", None);
    let e = plan_copy(&res, &SheetRef::Document, &key, &shapes, &[], "Scratch", 19).err().unwrap();
    assert!(
        e.message.contains("copying the 10 rows of Scratch") && e.message.contains("20 cells") && e.message.contains("held to 19"),
        "{}",
        e.message
    );
    // At the limit the rows are planned (the sheet holds none of the cells, so each is skipped as nothing resolves).
    let plan = plan_copy(&res, &SheetRef::Document, &key, &shapes, &[], "Scratch", 20).unwrap();
    assert_eq!(plan.rows.len(), 10);
}
