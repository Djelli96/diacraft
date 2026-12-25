//! A page part with two relationships of one `Id`: the first is the one that the `Id` names, as the reader takes it, and the other is named by nothing.

use std::sync::Arc;

use diacraft_doc::Shape;
use diacraft_testkit::embedded_documents::{FIRST, SECOND, documents, object, package_type, rectangle};
use diacraft_testkit::package::{DIR, OD, PageSpec, Pkg, VsdxBuilder, cell, shape};

use crate::support::saved::{Saved, shape_in, with_shapes, without};

const FIRST_PICTURE: &[u8] = b"\x89PNG the first of the two";
const SECOND_PICTURE: &[u8] = b"\x89PNG the second of the two";

/// A page with two image rows `rId1`, whose shape 7 shows the picture of the first.
fn two_pictures() -> Saved {
    let held = r#"<Shape ID="7" Type="Foreign"><Cell N="PinX" V="6"/><ForeignData ForeignType="Bitmap" CompressionType="PNG"><Rel r:id="rId1"/></ForeignData></Shape>"#;
    let kind = format!("{OD}image");
    let page = PageSpec::new(1, "P").shapes(&format!("{}{held}", shape(6, &cell("PinX", "1"))));
    let page = page.rel("rId1", &kind, "../media/image1.png").rel("rId1", &kind, "../media/image2.png");
    let part = |parts: Pkg, n: u32, bytes: &[u8]| parts.part(&format!("{DIR}/media/image{n}.png"), "image/png", bytes);
    Saved::opened(VsdxBuilder::new().page(page).with(part(part(Pkg::new(), 1, FIRST_PICTURE), 2, SECOND_PICTURE)).build())
}

fn shows(file: &Saved, id: u32) -> Vec<u8> {
    shape_in(&file.bytes, id).foreign.and_then(|foreign| foreign.picture.as_ref().map(|media| media.bytes.to_vec())).unwrap_or_default()
}

#[test]
fn a_shape_shows_the_picture_of_the_first_row_after_another_shape_was_edited() {
    let file = two_pictures();
    assert_eq!(shows(&file, 7), FIRST_PICTURE);
    let edited = with_shapes(&file.document, 0, |shapes| {
        let mut named = Shape::clone(shapes.get(0).unwrap());
        named.name = Some(Arc::from("edited"));
        shapes.set(0, Arc::new(named)).unwrap();
    });
    let saved = file.save(&edited);
    assert_eq!(shows(&saved, 7), FIRST_PICTURE);
    assert_eq!(saved.rows(), file.rows());
}

#[test]
fn a_shape_that_was_cut_and_pasted_shows_the_picture_of_the_first_row_by_it() {
    let file = two_pictures();
    let pasted = with_shapes(&file.document, 0, |shapes| {
        let mut copy = Shape::clone(&shapes.remove(1).unwrap());
        copy.id = 9;
        shapes.push(Arc::new(copy));
    });
    let saved = file.save(&pasted);
    assert_eq!(shows(&saved, 9), FIRST_PICTURE);
    assert_eq!(saved.rows(), file.rows(), "no third row is made");
}

#[test]
fn a_deleted_picture_goes_with_the_first_row_and_the_other_stays() {
    let file = two_pictures();
    let saved = file.save(&without(&file.document, 0, 7));
    assert_eq!(saved.holding("the first of the two"), Vec::<String>::new());
    assert_eq!(saved.holding("the second of the two").len(), 1, "no shape showed it, so it is the file's own");
    assert_eq!(saved.rows(), [("rId1".to_owned(), "image".to_owned(), "../media/image2.png".to_owned())]);
}

#[test]
fn a_deleted_object_goes_with_the_first_row_and_comes_back_by_it() {
    let page = PageSpec::new(1, "P").shapes(&format!("{}{}", object(5, "rId1"), rectangle(7)));
    let page = page.rel("rId1", &package_type(), "../embeddings/document1.docx").rel("rId1", &package_type(), "../embeddings/document2.docx");
    let file = Saved::opened(VsdxBuilder::new().page(page).with(documents()).build());
    let saved = file.save(&without(&file.document, 0, 5));
    assert_eq!(saved.holding(FIRST), Vec::<String>::new());
    assert_eq!(saved.holding(SECOND).len(), 1, "no shape showed it, so it is the file's own");
    let back = saved.save(&file.document);
    assert_eq!((back.holding(FIRST).len(), back.holding(SECOND).len()), (1, 1));
    let first = back.rows().into_iter().find(|(id, ..)| id == "rId1").unwrap();
    assert!(first.2.ends_with("document1.docx"), "the shape's Id names its document first: {:?}", back.rows());
}
