use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
use serde_json::json;

use super::*;

fn page_of(shapes: Vec<ShapeBuilder>) -> Document {
    let mut page = PageBuilder::new();
    for shape in shapes {
        page = page.shape(shape);
    }
    DocBuilder::new().page(WINDOW_PAGE, page).build()
}

#[test]
fn a_group_is_listed_with_its_members_and_a_shape_without() {
    let group = ShapeBuilder::new(1).named("Frame", "Frame").group().child(ShapeBuilder::new(2).named("Left", "Left")).child(ShapeBuilder::new(3));
    let listed = listing(&page_of(vec![group, ShapeBuilder::new(4)]));
    assert_eq!((listed.rows, listed.truncated), (4, false));
    assert_eq!(
        listed.shapes,
        [
            json!({"id": 1, "name": "Frame", "type": "group", "members": [{"id": 2, "name": "Left", "type": "shape"}, {"id": 3, "name": "Sheet.3", "type": "shape"}]}),
            json!({"id": 4, "name": "Sheet.4", "type": "shape"}),
        ]
    );
}

#[test]
fn a_deleted_shape_is_not_listed() {
    let listed = listing(&page_of(vec![ShapeBuilder::new(1), ShapeBuilder::new(2).deleted()]));
    assert_eq!(listed.rows, 1);
    assert_eq!(listed.shapes, [json!({"id": 1, "name": "Sheet.1", "type": "shape"})]);
}

#[test]
fn a_window_with_no_page_lists_nothing() {
    let listed = listing(&DocBuilder::new().build());
    assert_eq!((listed.rows, listed.truncated, listed.shapes.len()), (0, false, 0));
}

#[test]
fn the_listing_stops_at_the_cap_and_says_so() {
    let shapes: Vec<ShapeBuilder> = (1..=u32::try_from(MAX_LISTED_ROWS + 1).unwrap()).map(ShapeBuilder::new).collect();
    let listed = listing(&page_of(shapes));
    assert_eq!((listed.rows, listed.truncated, listed.shapes.len()), (MAX_LISTED_ROWS, true, MAX_LISTED_ROWS));
}
