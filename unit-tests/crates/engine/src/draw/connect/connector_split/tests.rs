use super::*;

#[test]
fn a_point_is_within_a_box_with_its_sides_and_a_box_of_no_area_holds_nothing() {
    let square = [(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)];
    assert!(within(&square, (1.0, 1.0)));
    assert!(!within(&square, (3.0, 1.0)));
    assert!(within(&square, (2.0, 1.0)), "on a side counts");
    assert!(within(&square, (2.0 + ON_SIDE / 2.0, 1.0)), "and a hair beyond it");
    assert!(!within(&square, (2.0 + 1.0e-3, 1.0)), "a thousandth beyond is outside");
    assert!(within(&square, (0.0, 0.0)), "a corner counts");
    // Round the other way, the same.
    let back = [(0.0, 2.0), (2.0, 2.0), (2.0, 0.0), (0.0, 0.0)];
    assert!(within(&back, (1.0, 1.0)));
    assert!(within(&back, (2.0, 1.0)));
    assert!(!within(&back, (3.0, 1.0)));
    let flat = [(0.0, 0.0), (2.0, 0.0), (2.0, 0.0), (0.0, 0.0)];
    assert!(!within(&flat, (1.0, 0.0)));
    assert!(!within(&square, (f64::NAN, 1.0)));
}

#[test]
fn the_distance_to_a_segment_is_to_its_nearest_point_and_a_point_segment_is_a_point() {
    assert!((distance((1.0, 1.0), (0.0, 0.0), (2.0, 0.0)) - 1.0).abs() < 1e-12);
    assert!((distance((3.0, 0.0), (0.0, 0.0), (2.0, 0.0)) - 1.0).abs() < 1e-12);
    assert!((distance((0.0, 1.0), (0.0, 0.0), (0.0, 0.0)) - 1.0).abs() < 1e-12);
}

#[test]
fn a_path_is_one_straight_leg_when_every_point_lies_on_the_line_from_its_first_to_its_last() {
    assert_eq!(straight_leg(&[(0.0, 1.0), (4.0, 1.0)]), Some(((0.0, 1.0), (4.0, 1.0))));
    assert_eq!(straight_leg(&[(0.0, 1.0), (2.0, 1.0), (4.0, 1.0)]), Some(((0.0, 1.0), (4.0, 1.0))), "a point on the line");
    assert_eq!(straight_leg(&[(4.0, 1.0), (0.0, 1.0)]), Some(((4.0, 1.0), (0.0, 1.0))), "the way it runs");
    assert_eq!(straight_leg(&[(0.0, 0.0), (0.0, 3.0), (4.0, 3.0)]), None, "a bend");
    assert_eq!(straight_leg(&[(0.0, 0.0), (6.0, 0.0), (4.0, 0.0)]), None, "a path that doubles back is no leg");
    assert_eq!(straight_leg(&[(1.0, 1.0), (1.0, 1.0)]), None, "no length");
    assert_eq!(straight_leg(&[(1.0, 1.0)]), None);
    assert_eq!(straight_leg(&[]), None);
}

#[test]
fn a_route_read_with_no_path_charges_the_rows_it_read_for_the_chord_it_falls_back_to() {
    use diacraft_doc::RowKey;
    use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
    let shape = ShapeBuilder::new(1)
        .cell("BeginX", "0")
        .cell("BeginY", "0")
        .cell("EndX", "10")
        .cell("EndY", "0")
        .cell("Width", "10")
        .cell("Height", "0")
        .cell("PinX", "0")
        .cell("PinY", "0")
        .row_type("Geometry", Some(0), RowKey::Ix(1), "MoveTo")
        .row_cell("Geometry", Some(0), RowKey::Ix(1), "X", "0")
        .row_cell("Geometry", Some(0), RowKey::Ix(1), "Y", "0");
    let doc = DocBuilder::new().page(1, PageBuilder::new().shape(shape)).build();
    let reader = Reader::new(&doc);
    let at = doc.find_shape(diacraft_doc::Owner::Page(1), 1).unwrap();
    let (points, cost) = path_within(&reader, &SheetRef::Shape(at), ((0.0, 0.0), (10.0, 0.0)), 16).unwrap();
    assert_eq!(points, vec![(0.0, 0.0), (10.0, 0.0)], "the chord");
    assert_eq!(cost, 1, "the one Geometry row the route read is charged, not 0");
}
