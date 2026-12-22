use super::*;

/// The reference order of a class's four points: the middles of the left, right, bottom and top.
const CLASS_ROWS: [(f64, f64); 4] = [(0.0, 0.5), (1.0, 0.5), (0.5, 0.0), (0.5, 1.0)];

fn scaled(rows: [(f64, f64); 4], (w, h): (f64, f64)) -> [(f64, f64); 4] {
    rows.map(|(x, y)| (x * w, y * h))
}

#[test]
fn a_class_with_its_points_left_right_bottom_top_names_the_sides_left_right_bottom_top() {
    // LibreOffice: 0 top, 1 right, 2 bottom, 3 left.
    assert_eq!(sides_of_rows((2.5, 1.0), scaled(CLASS_ROWS, (2.5, 1.0))), Some([3, 1, 2, 0]));
}

#[test]
fn the_order_of_the_basic_shapes_needs_no_ids_of_its_own() {
    let basic = [(0.5, 1.0), (0.0, 0.5), (0.5, 0.0), (1.0, 0.5)];
    assert_eq!(sides_of_rows((3.0, 2.0), scaled(basic, (3.0, 2.0))), None);
}

#[test]
fn rows_that_are_not_the_four_side_middles_once_each_name_nothing() {
    let twice = [(0.0, 0.5), (0.0, 0.5), (0.5, 0.0), (0.5, 1.0)];
    assert_eq!(sides_of_rows((1.0, 1.0), twice), None);
    let corner = [(0.0, 0.0), (1.0, 0.5), (0.5, 0.0), (0.5, 1.0)];
    assert_eq!(sides_of_rows((1.0, 1.0), corner), None);
    assert_eq!(sides_of_rows((0.0, 1.0), CLASS_ROWS), None);
    assert_eq!(sides_of_rows((f64::NAN, 1.0), CLASS_ROWS), None);
    let nan = [(f64::NAN, 0.5), (1.0, 0.5), (0.5, 0.0), (0.5, 1.0)];
    assert_eq!(sides_of_rows((1.0, 1.0), nan), None);
}
