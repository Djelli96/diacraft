use diacraft_doc::{Cell, CellName, Value};

use super::*;

/// A connection row at `ix` with the point (`x`, 0).
fn row(ix: u32, x: &str) -> (u32, Arc<Row>) {
    let mut row = Row { ix: Some(ix), ..Row::default() };
    row.cells.insert(CellName::new("X"), Cell { value: Some(Value::from_text(x)), ..Cell::default() });
    (ix, Arc::new(row))
}

fn rows(xs: &[&str]) -> Vec<(u32, Arc<Row>)> {
    xs.iter().enumerate().map(|(k, x)| row(u32::try_from(k).unwrap(), x)).collect()
}

fn fates(old: &[&str], new: &[&str]) -> Vec<Fate> {
    match_rows(&rows(old), &rows(new)).into_iter().map(|entry| entry.fate).collect()
}

#[test]
fn rows_that_hold_the_same_are_kept_where_they_are() {
    assert_eq!(fates(&["0", "1", "2"], &["0", "1", "2"]), [Fate::Kept(0), Fate::Kept(1), Fate::Kept(2)]);
}

#[test]
fn a_row_taken_out_is_lost_and_the_rows_after_it_move_up() {
    assert_eq!(fates(&["0", "1", "2"], &["0", "2"]), [Fate::Kept(0), Fate::Removed(None), Fate::Kept(1)]);
}

#[test]
fn rows_put_in_front_push_the_old_rows_down() {
    assert_eq!(fates(&["a", "b"], &["x", "y", "z", "a", "b"]), [Fate::Kept(3), Fate::Kept(4)]);
}

#[test]
fn a_row_edited_in_place_is_the_row_at_its_place_when_nothing_else_is_unmatched() {
    assert_eq!(fates(&["0", "1", "2"], &["0", "9", "2"]), [Fate::Kept(0), Fate::Kept(1), Fate::Kept(2)]);
}

#[test]
fn rows_left_over_on_both_sides_in_different_numbers_are_lost() {
    assert_eq!(fates(&["0", "1", "2"], &["0", "8", "9", "7"]), [Fate::Kept(0), Fate::Removed(None), Fate::Removed(None)]);
}

#[test]
fn two_rows_of_one_content_are_matched_in_order() {
    assert_eq!(fates(&["p", "p", "q"], &["q", "p", "p"]), [Fate::Kept(1), Fate::Kept(2), Fate::Kept(0)]);
}

#[test]
fn a_section_with_no_row_gives_no_entry() {
    assert!(match_rows(&[], &rows(&["0"])).is_empty());
}

#[test]
fn the_diff_of_shapes_that_keep_their_sheet_is_empty() {
    let shape = Arc::new(Shape::new(1));
    let list = ShapeList::from_vec(vec![shape]);
    let (changes, unreadable) = diff(&list, &list.clone()).unwrap();
    assert!(changes.is_empty() && unreadable.is_empty());
}
