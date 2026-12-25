use diacraft_doc::{Format, Part, PartRole, RawAttrs, SharedVec};

use super::*;

fn holding(role: PartRole) -> Document {
    let mut doc = Document::empty();
    let part = Part {
        format: Format::Odf,
        name: Arc::from("Thumbnails/thumbnail.png"),
        media_type: Arc::from("image/png"),
        role,
        manifest: RawAttrs::new(),
        rels: Arc::new(Vec::new()),
        bytes: Arc::from(&b"a picture"[..]),
    };
    doc.parts = SharedVec::from_vec(vec![Arc::new(part)]);
    doc
}

#[test]
fn a_drawing_with_nothing_to_leave_out_is_written_as_it_is() {
    let doc = Arc::new(holding(PartRole::Other));
    assert!(Arc::ptr_eq(&without_shared(&doc), &doc));
    // Whether it was edited may cost a pass over the drawing, and nothing needs the answer.
    assert!(for_native(&doc, || panic!("nobody asks")).is_none());
}

#[test]
fn the_picture_from_before_an_edit_is_left_out_and_one_of_the_drawing_as_it_was_read_is_not() {
    let doc = holding(PartRole::Thumbnail);
    assert!(for_native(&doc, || false).is_none());
    let less = for_native(&doc, || true).expect("a copy without the picture");
    assert_eq!((less.parts.len(), doc.parts.len()), (0, 1));
}
