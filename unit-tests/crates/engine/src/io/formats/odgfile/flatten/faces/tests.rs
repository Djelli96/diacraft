use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder, StyleBuilder};

use super::*;

/// The faces of the shapes of page 1, by their `ID`s.
fn faces(shapes: impl IntoIterator<Item = ShapeBuilder>) -> Vec<(u32, String)> {
    let mut page = PageBuilder::new().name("Page-1");
    for shape in shapes {
        page = page.shape(shape);
    }
    let words = MasterBuilder::new().name("Words").shape(ShapeBuilder::new(5).text("Name"));
    let doc = DocBuilder::new()
        .root(|root| root.row_cell("Character", None, RowKey::Ix(0), "Font", "Root Face"))
        .style(3, StyleBuilder::new().name("Sheet").row_cell("Character", None, RowKey::Ix(0), "Font", "Sheet Face"))
        .master(1, words)
        .page(1, page)
        .build();
    let found = text_faces(&doc, &mut Work::new(1_000, u64::MAX)).unwrap();
    let mut found: Vec<(u32, String)> = found.iter().map(|((page, shape), face)| (*page * 100 + *shape, face.to_string())).collect();
    found.sort();
    found
}

#[test]
fn a_text_with_no_face_of_its_own_has_the_one_that_its_styles_give() {
    let own = |id: u32, name: &str| ShapeBuilder::new(id).text("hello").row_cell("Character", None, RowKey::Ix(0), "Font", name);
    let found = faces([
        ShapeBuilder::new(1).text("hello"),
        ShapeBuilder::new(2).text("hello").links(None, None, Some(3)),
        own(3, "Own Face"),
        own(4, "Themed"),
        ShapeBuilder::new(5),
        ShapeBuilder::new(6).master(1),
        ShapeBuilder::new(7).group().child(ShapeBuilder::new(8).text("hello")),
    ]);
    let of = |id: u32, face: &str| (100 + id, face.to_owned());
    assert_eq!(found, [of(1, "Root Face"), of(2, "Sheet Face"), of(4, "Root Face"), of(6, "Root Face"), of(8, "Root Face")]);
}

#[test]
fn the_walk_is_counted_and_refused_past_the_cap() {
    let page = PageBuilder::new().name("Page-1").shape(ShapeBuilder::new(1).text("a")).shape(ShapeBuilder::new(2).text("b"));
    let doc = DocBuilder::new().page(1, page).build();
    assert!(text_faces(&doc, &mut Work::new(4, u64::MAX)).is_ok());
    assert!(text_faces(&doc, &mut Work::new(3, u64::MAX)).is_err());
}
