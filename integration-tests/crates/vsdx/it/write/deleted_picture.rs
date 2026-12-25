//! What a save into a file does with the picture of a shape that was deleted.

use std::sync::Arc;

use diacraft_doc::{Shape, ShapeType};
use diacraft_opc::{Limits, Package};
use diacraft_testkit::package::{MasterSpec, OD, PageSpec, Pkg, VsdxBuilder, cell, shape};
use diacraft_vsdx::{OriginalBytes, WriteOptions, write_with};

use crate::read_ok;
use crate::write::model::model_writer::PAGE1;

const ONE: &[u8] = b"\x89PNG a private picture";

fn picture_of_one() -> String {
    r#"<Shape ID="7" Type="Foreign"><Cell N="PinX" V="6"/><ForeignData ForeignType="Bitmap" CompressionType="PNG"><Rel r:id="rId1"/></ForeignData></Shape>"#.to_owned()
}

fn two_page_drawing() -> Vec<u8> {
    let shapes = format!("{}{}", shape(6, &cell("PinX", "1")), picture_of_one());
    VsdxBuilder::new()
        .page(PageSpec::new(1, "P").shapes(&shapes).rel("rId1", &format!("{OD}image"), "../media/image1.png"))
        .page(PageSpec::new(2, "Q").shapes(&shape(8, &cell("PinX", "1"))))
        .with(Pkg::new().part("/visio/media/image1.png", "image/png", ONE))
        .build()
}

#[test]
fn the_picture_of_a_deleted_shape_that_nothing_else_names_is_not_left_in_the_file() {
    let picture = r#"<Shape ID="7" Type="Foreign"><Cell N="PinX" V="6"/><ForeignData ForeignType="Bitmap" CompressionType="PNG"><Rel r:id="rId1"/></ForeignData></Shape>"#;
    let shapes = format!("{}{picture}", shape(6, &cell("PinX", "1")));
    let original = VsdxBuilder::new()
        .page(PageSpec::new(1, "P").shapes(&shapes).rel("rId1", &format!("{OD}image"), "../media/image1.png"))
        .with(Pkg::new().part("/visio/media/image1.png", "image/png", b"\x89PNG a private picture"))
        .build();
    let (doc, _) = read_ok(&original);
    let mut edited = doc.clone();
    let gone = Arc::make_mut(edited.pages.get_mut(0).unwrap()).shapes.remove(1).unwrap();
    assert!(gone.foreign.is_some(), "the shape that shows the picture");
    let written = write_with(&edited, Some(&OriginalBytes { bytes: &original, baseline: Some(&doc) }), &WriteOptions::default()).unwrap();
    let package = Package::read(&written.bytes, &Limits::default()).unwrap();
    let media: Vec<&str> = package.parts().filter(|part| part.contains("/media/")).collect();
    assert!(media.is_empty(), "the file still holds {media:?}, and the save says {:?}", written.warnings);
}

#[test]
fn a_picture_brought_back_by_an_undo_gets_a_row_of_its_own_when_a_master_has_taken_its_id() {
    let shapes = format!("{}{}", shape(6, &cell("PinX", "1")), picture_of_one());
    let master = MasterSpec::new(1, "M").shapes(&shape(4, &cell("Width", "1")));
    let original = VsdxBuilder::new()
        .page(PageSpec::new(1, "P").shapes(&shapes).rel("rId1", &format!("{OD}image"), "../media/image1.png"))
        .master(master)
        .with(Pkg::new().part("/visio/media/image1.png", "image/png", b"\x89PNG a private picture"))
        .build();
    let (doc, _) = read_ok(&original);
    let mut deleted = doc.clone();
    let mut instance = Shape::new(8);
    instance.kind = ShapeType::Shape;
    instance.master = Some(1);
    {
        let page = Arc::make_mut(deleted.pages.get_mut(0).unwrap());
        page.shapes.remove(1).unwrap();
        page.shapes.push(Arc::new(instance));
    }
    let first = write_with(&deleted, Some(&OriginalBytes { bytes: &original, baseline: Some(&doc) }), &WriteOptions::default()).unwrap();
    let first_package = Package::read(&first.bytes, &Limits::default()).unwrap();
    let first_rows = first_package.rels(PAGE1).unwrap();
    assert!(
        first_rows.items.iter().any(|r| r.id == "rId1" && r.ty.ends_with("/master")),
        "the first save gave the master the picture's id: {:?}",
        first_rows.items
    );
    // The undo brings the picture's shape back as it was, beside the master's instance.
    let mut undone = deleted.clone();
    let picture = doc.pages.get(0).unwrap().shapes.get(1).cloned().unwrap();
    Arc::make_mut(undone.pages.get_mut(0).unwrap()).shapes.insert(1, picture).unwrap();
    let second =
        write_with(&undone, Some(&OriginalBytes { bytes: &first.bytes, baseline: Some(&first.document) }), &WriteOptions::default()).unwrap();
    let (back, _) = read_ok(&second.bytes);
    let page = back.pages.get(0).unwrap();
    let shown = page.shapes.iter().filter_map(|s| s.foreign.as_ref()?.picture.as_ref()).map(|m| m.bytes.to_vec()).collect::<Vec<_>>();
    assert_eq!(shown, [ONE.to_vec()], "the picture is not in the file the second save wrote: {:?}", second.warnings);
    assert!(page.shapes.iter().any(|s| s.master == Some(1)), "the instance of the master was lost");
    let package = Package::read(&second.bytes, &Limits::default()).unwrap();
    let rows = package.rels(PAGE1).unwrap();
    assert!(
        rows.items.iter().any(|r| r.ty.ends_with("/master") && r.target.as_deref().is_some_and(|t| t.ends_with("masters/master1.xml"))),
        "the page lost its row to the master: {:?}",
        rows.items
    );
}

#[test]
fn a_picture_moved_to_a_page_that_had_no_relationships_keeps_its_part() {
    let original = two_page_drawing();
    let (doc, _) = read_ok(&original);
    let mut edited = doc.clone();
    let mut moved = (**doc.pages.get(0).and_then(|page| page.shapes.get(1)).unwrap()).clone();
    Arc::make_mut(moved.foreign.as_mut().unwrap()).rel_id = None;
    Arc::make_mut(edited.pages.get_mut(1).unwrap()).shapes.push(Arc::new(moved));
    edited.pages.remove(0).unwrap();
    let written = write_with(&edited, Some(&OriginalBytes { bytes: &original, baseline: Some(&doc) }), &WriteOptions::default()).unwrap();
    let package = Package::read(&written.bytes, &Limits::default()).unwrap();
    let parts: Vec<&str> = package.parts().collect();
    assert!(parts.contains(&"/visio/media/image1.png"), "the file holds {parts:?}");
    let (back, _) = read_ok(&written.bytes);
    let page = back.pages.iter().find(|page| page.id == 2).unwrap();
    let shape = page.shapes.iter().find(|shape| shape.id == 7).unwrap();
    let bytes = shape.foreign.as_ref().and_then(|foreign| foreign.picture.as_ref()).map(|media| &*media.bytes);
    assert_eq!(bytes, Some(ONE));
}

#[test]
fn a_picture_deleted_from_one_page_goes_while_another_page_has_no_relationships() {
    let original = two_page_drawing();
    let (doc, _) = read_ok(&original);
    let mut edited = doc.clone();
    let gone = Arc::make_mut(edited.pages.get_mut(0).unwrap()).shapes.remove(1).unwrap();
    assert!(gone.foreign.is_some(), "the shape that shows the picture");
    let written = write_with(&edited, Some(&OriginalBytes { bytes: &original, baseline: Some(&doc) }), &WriteOptions::default()).unwrap();
    let package = Package::read(&written.bytes, &Limits::default()).unwrap();
    let media: Vec<&str> = package.parts().filter(|part| part.contains("/media/")).collect();
    assert!(media.is_empty(), "the file still holds {media:?}, and the save says {:?}", written.warnings);
}
