use super::*;

#[test]
fn a_column_is_as_wide_as_its_content_between_the_bounds_and_finite_for_any_input() {
    assert_eq!(column_width(10.0, COL_MIN, COL_MAX), COL_MIN);
    assert_eq!(column_width(100.0, COL_MIN, COL_MAX), 100.0);
    assert_eq!(column_width(1000.0, COL_MIN, COL_MAX), COL_MAX);
    assert_eq!(column_width(f32::NAN, COL_MIN, COL_MAX), COL_MIN);
    assert_eq!(column_width(f32::INFINITY, COL_MIN, COL_MAX), COL_MIN, "an infinite width is none");
    assert_eq!(column_width(500.0, COL_MIN, ROW_COL_MAX), ROW_COL_MAX, "the Row column stops at 200");
    assert_eq!(column_width(5.0, 100.0, 50.0), 100.0, "a maximum under the minimum is the minimum");
}

#[test]
fn a_dragged_column_is_as_wide_as_the_drag_makes_it_between_a_least_and_a_most_and_finite_for_any_input() {
    assert_eq!(dragged_width(100.0, 60.0), 160.0);
    assert_eq!(dragged_width(100.0, -400.0), DRAG_MIN, "no narrower than the least");
    assert_eq!(dragged_width(100.0, 1.0e9), DRAG_MAX, "no wider than the most");
    assert_eq!(dragged_width(f32::NAN, 5.0), DRAG_MIN);
    assert_eq!(dragged_width(100.0, f32::INFINITY), DRAG_MIN, "a width that is not a number is the least");
    assert_eq!(dragged_width(100.0, f32::NEG_INFINITY), DRAG_MIN);
}

#[test]
fn the_row_column_shows_the_key_and_the_type_after_it() {
    assert_eq!(row_label("3", Some("LineTo")), "3  LineTo");
    assert_eq!(row_label("Prop.Cost", None), "Prop.Cost");
    assert_eq!(row_label("1", Some("")), "1");
}

#[test]
fn the_list_keeps_its_room_for_the_scroll_bars() {
    let list = Rect::from_min_size(pos2(0.0, 0.0), vec2(400.0, 200.0));
    let (body, hbar) = room_of(list, 100.0, 22.0);
    assert!(!hbar && body.width() == 400.0 - BAR && body.height() == 200.0);
    let (body, hbar) = room_of(list, 900.0, 22.0);
    assert!(hbar && body.height() == 200.0 - BAR, "a table wider than the view takes the bottom for its bar");
}
