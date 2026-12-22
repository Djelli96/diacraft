use super::*;

/// The rows of the lines, top to bottom, as a grid arranged some way shows them.
const LINES: [u32; 5] = [3, 1, 5, 2, 4];

fn rows(s: &Selection) -> Vec<u32> {
    s.rows.iter().copied().collect()
}

#[test]
fn a_click_takes_one_row_and_ctrl_click_adds_and_takes_away() {
    let mut s = Selection::default();
    s.only(1);
    s.only(2);
    assert_eq!((rows(&s), s.focus), (vec![2], Some(2)));
    s.toggle(4);
    assert_eq!((rows(&s), s.focus), (vec![2, 4], Some(4)));
    s.toggle(2);
    assert_eq!((rows(&s), s.focus), (vec![4], Some(2)), "taken out, and still the focus row");
}

#[test]
fn shift_click_takes_the_run_from_the_focus_row_as_the_lines_show_it() {
    let mut s = Selection::default();
    s.only(1);
    s.run_to(&LINES, 2, false);
    assert_eq!((rows(&s), s.focus), (vec![1, 2, 5], Some(1)));
    // Another runs from the same row, upwards too.
    s.run_to(&LINES, 3, false);
    assert_eq!(rows(&s), [1, 3]);
    // With Ctrl the run joins what is selected.
    s.toggle(4);
    s.run_to(&LINES, 2, true);
    assert_eq!(rows(&s), [1, 2, 3, 4]);
    // With nothing to run from it is a click.
    let mut fresh = Selection::default();
    fresh.run_to(&LINES, 5, false);
    assert_eq!((rows(&fresh), fresh.focus), (vec![5], Some(5)));
}

#[test]
fn a_right_click_keeps_a_selection_that_holds_the_row() {
    let mut s = Selection::default();
    s.only(1);
    s.toggle(3);
    s.context(1);
    assert_eq!((rows(&s), s.focus), (vec![1, 3], Some(1)));
    s.context(5);
    assert_eq!((rows(&s), s.focus), (vec![5], Some(5)));
}
