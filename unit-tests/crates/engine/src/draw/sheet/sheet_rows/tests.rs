use super::*;

fn held(ixs: &[u32]) -> HashSet<u32> {
    ixs.iter().copied().collect()
}

#[test]
fn an_insert_at_a_free_number_moves_nothing_and_at_a_held_one_moves_the_run_after_it_up() {
    assert_eq!(run_up(&held(&[1, 2, 3, 5, 6]), 4, 10), Some(vec![]));
    assert_eq!(run_up(&held(&[1, 2, 3, 5, 6]), 3, 10), Some(vec![(3, 4)]), "4 is free: only row 3 moves, and the rows after the gap stay");
    assert_eq!(run_up(&held(&[1, 2, 3]), 2, 10), Some(vec![(2, 3), (3, 4)]));
    assert_eq!(run_up(&held(&[]), 1, 10), Some(vec![]));
}

#[test]
fn an_insert_that_would_push_a_row_past_the_largest_number_has_no_run() {
    assert_eq!(run_up(&held(&[9, 10]), 9, 10), None);
    assert_eq!(run_up(&held(&[u32::MAX]), u32::MAX, u32::MAX), None);
    assert_eq!(run_up(&held(&[u32::MAX - 1, u32::MAX]), u32::MAX - 1, u32::MAX), None);
    assert_eq!(run_up(&held(&[u32::MAX - 1]), u32::MAX - 1, u32::MAX), Some(vec![(u32::MAX - 1, u32::MAX)]));
}

#[test]
fn a_delete_closes_up_the_run_after_the_row_and_no_more() {
    assert_eq!(run_down(&held(&[1, 2, 3, 4, 5]), 3), vec![(4, 3), (5, 4)]);
    assert_eq!(run_down(&held(&[1, 2, 4, 5]), 2), Vec::<(u32, u32)>::new(), "a gap is not closed");
    assert_eq!(run_down(&held(&[u32::MAX]), u32::MAX - 1), vec![(u32::MAX, u32::MAX - 1)]);
    assert_eq!(run_down(&held(&[u32::MAX]), u32::MAX), Vec::<(u32, u32)>::new());
}

#[test]
fn a_name_is_the_parsers_name_and_unique_in_any_letter_case() {
    let taken: HashSet<RowKey> = [RowKey::name("Cost"), RowKey::name("Row_1")].into_iter().collect();
    assert!(check_name("Price", &taken).is_ok());
    assert!(check_name("_x9", &taken).is_ok());
    for bad in ["", "1st", "a b", "a-b", "a.b"] {
        assert!(check_name(bad, &taken).is_err(), "{bad:?}");
    }
    assert!(check_name("COST", &taken).unwrap_err().message.contains("already has a row Cost"));
    assert!(check_name(&"n".repeat(MAX_NAME_CHARS), &taken).is_ok());
    assert!(check_name(&"n".repeat(MAX_NAME_CHARS + 1), &taken).unwrap_err().message.contains("at most 256 characters"));
}

#[test]
fn the_next_name_is_the_first_row_number_free_in_any_letter_case() {
    let names = |list: &[&str]| -> HashSet<RowKey> { list.iter().map(|n| RowKey::name(n)).collect() };
    assert_eq!(next_name(&names(&[])).unwrap(), "Row_1");
    assert_eq!(next_name(&names(&["Cost", "Row_1", "ROW_3"])).unwrap(), "Row_2");
    assert_eq!(next_name(&names(&["row_1", "Row_2"])).unwrap(), "Row_3");
}

#[test]
fn a_row_number_is_the_ix_in_geometry_and_the_ix_plus_one_elsewhere() {
    assert_eq!(number_text(true, 4), "4");
    assert_eq!(number_text(false, 4), "5");
    assert_eq!(max_ix(true), u32::MAX);
    assert_eq!(max_ix(false), u32::MAX - 1);
    assert_eq!(number_text(false, u32::MAX - 1), u32::MAX.to_string());
}

#[test]
fn a_geometry_row_holds_the_cells_its_type_uses() {
    let names = |ty: &str| geometry_cells(ty, None, None).into_iter().map(|(n, _)| n).collect::<Vec<_>>();
    assert_eq!(names("LineTo"), ["X", "Y"]);
    assert_eq!(names("ArcTo"), ["X", "Y", "A"]);
    assert_eq!(names("NURBSTo"), ["X", "Y", "A", "B", "C", "D", "E"]);
    for ty in GEOMETRY_ROW_TYPES {
        let cells = geometry_cells(ty, None, None);
        assert!(cells.len() >= 2, "{ty}");
    }
    assert!(begins_a_path("Ellipse") && !begins_a_path("LineTo"));
}

#[test]
fn a_section_is_named_by_its_reference_its_label_or_its_name_in_a_file() {
    let entry = |t: &str| DISPLAY_ORDER.iter().find(|d| d.element != Some("Geometry") && named_by(d, &norm(t))).map(|d| d.label);
    assert_eq!(entry("Prop"), Some("Shape Data"));
    assert_eq!(entry("Property"), Some("Shape Data"));
    assert_eq!(entry("shape data"), Some("Shape Data"));
    assert_eq!(entry("Connections"), Some("Connection Points"));
    assert_eq!(entry("Connection Points"), Some("Connection Points"));
    assert_eq!(entry("SmartTags"), Some("Action Tag"));
    assert_eq!(entry("User"), Some("User-defined Cells"));
    assert_eq!(entry("User-defined Cells"), Some("User-defined Cells"));
    assert_eq!(entry("FillGradientStops"), Some("Fill Gradient"));
    assert_eq!(entry("Char"), Some("Character"));
    assert_eq!(entry("Shape Transform"), Some("Shape Transform"));
    assert_eq!(entry("Nonsense"), None);
}
