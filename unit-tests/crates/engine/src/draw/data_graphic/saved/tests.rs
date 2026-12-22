use super::*;

#[test]
fn a_colour_text_read_whole_gives_the_item_its_method_its_rows_and_its_other_rows() {
    let read = colour_text::parse("1'{Progress}'0R0('0','70',u,u)D0('21','Theme(RGB(191, 64, 64))',u)").expect("read whole");
    let item = whole_colour(read, Position::default());
    assert_eq!((item.number, item.coloring, item.assignments.len(), item.other_assignments.len()), (1, ColoringMethod::Range, 1, 1));
}
