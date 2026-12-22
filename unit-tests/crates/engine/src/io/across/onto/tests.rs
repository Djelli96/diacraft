use std::sync::Arc;

use diacraft_doc::{CellName, ForeignData, Media, Passthrough, Placed, RawNode};

use super::*;

/// A picture frame an `.odg` held, with the four cells of the box missing, and a node among its cells after each of the counts `afters`.
fn frame(afters: &[u32]) -> Shape {
    let mut shape = Shape::new(1);
    shape.kind = ShapeType::Foreign;
    shape.ext.make_mut().odf.style_name = Some(Arc::from("gr1"));
    shape.foreign = Some(Arc::new(ForeignData {
        picture: Some(Arc::new(Media { part: Arc::from("Pictures/a.png"), content_type: Arc::from("image/png"), bytes: Arc::from(&b"png"[..]) })),
        ..ForeignData::default()
    }));
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (name, text) in [("Height", "1"), ("PinX", "2"), ("PinY", "2"), ("Width", "3")] {
        sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_text(text)));
    }
    shape.passthrough = Passthrough::from_nodes(
        afters.iter().map(|after| Placed { after: *after, node: RawNode::Comment(Arc::from(format!("after {after}"))) }).collect(),
    );
    shape
}

/// The four cells of the picture's box go in as the writers of the model put a cell in, so a node among the cells of the frame stays after the cell it followed (the four
/// are written after the frame's own cells, and a node that followed the last of those trails them).
#[test]
fn the_cells_of_a_pictures_box_go_in_ahead_of_the_nodes_that_followed_the_cell_before_them() {
    let boxed = boxed(&frame(&[0, 1, 2, 4])).expect("a frame with a picture and no box is given one");
    let names: Vec<&str> = boxed.sheet.cells.keys().map(CellName::as_str).collect();
    assert_eq!(names, ["Height", "ImgHeight", "ImgOffsetX", "ImgOffsetY", "ImgWidth", "PinX", "PinY", "Width"]);
    let places: Vec<u32> = boxed.passthrough.iter().map(|placed| placed.after).collect();
    assert_eq!(places, [0, 1, 2, 8]);
    // A frame that holds the box already is left as it is.
    assert!(super::boxed(&boxed).is_none());
}
