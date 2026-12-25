//! A picture that an undo puts aside leaves the file: the picture that comes back has a row of its own when another has its `Id`, and the other one goes with its part.

use std::sync::Arc;

use diacraft_doc::{Document, ForeignData, Media, RawAttrs, Shape, ShapeType};
use diacraft_testkit::package::{DIR, OD, PageSpec, Pkg, VsdxBuilder, cell, shape};

use crate::support::saved::{Saved, shape_in, with_shapes, without};

const A: &str = "PICTURE-A";
const B: &str = "PICTURE-B";

fn png(text: &str) -> Vec<u8> {
    [b"\x89PNG\r\n\x1a\n".as_slice(), text.as_bytes()].concat()
}

fn with_picture_a() -> Saved {
    let held = r#"<Shape ID="7" Type="Foreign"><Cell N="PinX" V="6"/><ForeignData ForeignType="Bitmap" CompressionType="PNG"><Rel r:id="rId1"/></ForeignData></Shape>"#;
    let page =
        PageSpec::new(1, "P").shapes(&format!("{}{held}", shape(6, &cell("PinX", "1")))).rel("rId1", &format!("{OD}image"), "../media/image1.png");
    Saved::opened(VsdxBuilder::new().page(page).with(Pkg::new().part(&format!("{DIR}/media/image1.png"), "image/png", png(A))).build())
}

/// `doc` with a shape `id` that shows picture B, as an insert makes it.
fn showing_b(doc: &Document, id: u32) -> Document {
    with_shapes(doc, 0, |shapes| {
        let mut shape = Shape::new(id);
        shape.kind = ShapeType::Foreign;
        shape.foreign = Some(Arc::new(ForeignData {
            attrs: RawAttrs::from_pairs([("ForeignType", "Bitmap")]),
            picture: Some(Arc::new(Media { part: Arc::from(""), content_type: Arc::from("image/png"), bytes: Arc::from(png(B)) })),
            ..ForeignData::default()
        }));
        shapes.push(Arc::new(shape));
    })
}

fn shows(file: &Saved, id: u32) -> Vec<u8> {
    shape_in(&file.bytes, id).foreign.and_then(|foreign| foreign.picture.as_ref().map(|media| media.bytes.to_vec())).unwrap_or_default()
}

#[test]
fn a_picture_that_an_undo_puts_aside_leaves_the_file() {
    let file = with_picture_a();
    let changed = showing_b(&without(&file.document, 0, 7), 9);
    // The picture in the place of the other takes its number at once, or after a save in between has freed it.
    for second in [file.save_whole(&changed), file.save_whole(&without(&file.document, 0, 7)).save_whole(&changed)] {
        assert_eq!((shows(&second, 9), second.holding(A)), (png(B), Vec::new()));
        let undone = second.save_whole(&file.document);
        assert_eq!(shows(&undone, 7), png(A));
        assert_eq!(
            undone.holding(B),
            Vec::<String>::new(),
            "the picture that was put aside is in the file, whose page has the rows {:?}",
            undone.rows()
        );
        assert_eq!(undone.rows().len(), 1, "{:?}", undone.rows());
    }
}

#[test]
fn a_picture_that_an_undo_puts_aside_stays_for_another_shape_that_shows_it() {
    let file = with_picture_a();
    let both = showing_b(&showing_b(&without(&file.document, 0, 7), 9), 10);
    let second = file.save_whole(&both);
    let undone = second.save_whole(&showing_b(&file.document, 10));
    assert_eq!((shows(&undone, 7), shows(&undone, 10)), (png(A), png(B)), "the page has the rows {:?}", undone.rows());
    assert_eq!(undone.holding(B).len(), 1);
}
