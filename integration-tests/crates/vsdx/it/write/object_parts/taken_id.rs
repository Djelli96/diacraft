//! An embedded object that an undo gives back keeps its relationship `Id`, and what a save gave that `Id` in between moves to another and keeps what it leads to.
//!
//! What was deleted is taken out of the drawing by hand here, so that the writer is looked at alone.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{Document, ForeignData, Media, RawAttrs, Shape, ShapeType, SharedVec, VsdxHeld};
use diacraft_opc::name::fold;
use diacraft_testkit::embedded_documents::{FIRST, SECOND, document, document_part, documents, drawing, metafile, object, package_type, rectangle};
use diacraft_testkit::package::{DIR, MasterSpec, PageSpec, VsdxBuilder, cell, shape};

use crate::support::saved::{Saved, rows_of, shape_in, with_shapes, without};
use crate::write::model::model_writer::{PAGE1, package, text_of};

const RED: &[u8] = b"\x89PNG\r\n\x1a\n the red picture";
const BLUE: &[u8] = b"\x89PNG\r\n\x1a\n the blue picture";

/// A picture inserted from a file: it names no relationship.
fn picture(id: u32, bytes: &[u8]) -> Shape {
    let mut shape = Shape::new(id);
    shape.kind = ShapeType::Foreign;
    shape.foreign = Some(Arc::new(ForeignData {
        attrs: RawAttrs::from_pairs([("ForeignType", "Bitmap")]),
        picture: Some(Arc::new(Media {
            part: Arc::from(format!("{DIR}/media/new{id}.png")),
            content_type: Arc::from("image/png"),
            bytes: Arc::from(bytes),
        })),
        ..ForeignData::default()
    }));
    shape
}

/// The drawing without the shape `id` that shows document `n`, and without that document.
fn let_go(doc: &Document, id: u32, n: u32) -> Document {
    let mut out = without(doc, 0, id);
    let part = document_part(n);
    out.parts = SharedVec::from_vec(out.parts.iter().filter(|held| *held.name != *part).cloned().collect());
    let held = out.vsdx.as_deref().unwrap();
    let rels = held.rels.iter().filter(|row| !row.target.ends_with(&format!("document{n}.docx"))).cloned().collect();
    out.vsdx = Some(Arc::new(VsdxHeld { rels, ..VsdxHeld::clone(held) }));
    out
}

/// The bytes that the row of `Id` `id` of the page part leads to.
fn led_to(bytes: &[u8], id: &str) -> Vec<u8> {
    let package = package(bytes);
    let rels = package.rels(PAGE1).unwrap();
    let mut found = rels.items.iter().filter(|row| row.id == id);
    let row = found.next().unwrap_or_else(|| panic!("the page has no row {id}"));
    assert!(found.next().is_none(), "the page has two rows {id}");
    package.part(row.target.as_deref().unwrap()).unwrap_or_else(|| panic!("{id} leads to a part the file lacks")).to_vec()
}

fn rows(bytes: &[u8]) -> Vec<(String, String, String)> {
    rows_of(bytes, PAGE1)
}

fn assert_shows(bytes: &[u8], id: u32, picture: &[u8]) {
    let shape = shape_in(bytes, id);
    let shown = shape.foreign.as_ref().and_then(|foreign| foreign.picture.as_ref()).map(|media| media.bytes.to_vec());
    assert_eq!(shown.as_deref(), Some(picture), "what shape {id} shows in the file, whose page has the rows {:?}", rows(bytes));
}

/// Shape `id` shows document `n`, whose text is `text`, through its own `Id`.
fn assert_object(bytes: &[u8], id: u32, n: u32, text: &str) {
    let rel = shape_in(bytes, id).foreign.as_ref().and_then(|foreign| foreign.rel_id.as_deref().map(str::to_owned)).unwrap();
    assert_eq!(rel, format!("rId{n}"), "the object of shape {id} keeps its Id");
    assert_eq!(led_to(bytes, &rel), document(text), "the document of shape {id}");
    assert_shows(bytes, id, &metafile(40 + n as i32 * 10));
}

#[test]
fn a_picture_that_took_the_id_of_a_deleted_object_stays_when_the_object_comes_back() {
    let file = Saved::opened(drawing().build());
    let inserted = with_shapes(&file.document, 0, |shapes| shapes.push(Arc::new(picture(8, RED))));
    let object_gone = let_go(&inserted, 5, 1);
    let both_gone = without(&object_gone, 0, 8);

    let first = file.save_whole(&both_gone);
    assert_eq!(rows(&first.bytes).len(), 1, "one object is left: {:?}", rows(&first.bytes));
    let second = first.save_whole(&object_gone);
    assert_eq!(led_to(&second.bytes, "rId1"), RED, "the picture has the Id the object had");
    let third = second.save_whole(&inserted);
    assert_shows(&third.bytes, 8, RED);
    assert_object(&third.bytes, 5, 1, FIRST);
    assert_object(&third.bytes, 6, 2, SECOND);

    // Nothing is left to write, and the redo takes the object out again and leaves the picture.
    assert_eq!(third.save_whole(&inserted).bytes, third.bytes, "a save with no edit writes the same bytes");
    let fourth = third.save_whole(&object_gone);
    assert_shows(&fourth.bytes, 8, RED);
    assert_eq!(rows(&fourth.bytes).len(), 2, "{:?}", rows(&fourth.bytes));
}

#[test]
fn a_picture_whose_file_binds_another_prefix_to_the_relationships_keeps_its_picture_too() {
    let page = format!(
        r#"<PageContents xmlns="{}" xmlns:rel="{}"><Shapes>{}{}</Shapes></PageContents>"#,
        diacraft_testkit::package::NS_2012,
        diacraft_testkit::package::NS_R,
        object(5, "rId1").replace("r:id", "rel:id"),
        rectangle(7),
    );
    let spec = PageSpec::new(1, "Page-1").part(&page).rel("rId1", &package_type(), "../embeddings/document1.docx");
    let file = Saved::opened(VsdxBuilder::new().page(spec).with(documents()).build());
    let inserted = with_shapes(&file.document, 0, |shapes| shapes.push(Arc::new(picture(8, RED))));
    let object_gone = let_go(&inserted, 5, 1);
    let second = file.save_whole(&without(&object_gone, 0, 8)).save_whole(&object_gone);
    assert_eq!(led_to(&second.bytes, "rId1"), RED);
    let third = second.save_whole(&inserted);
    assert_shows(&third.bytes, 8, RED);
    assert_object(&third.bytes, 5, 1, FIRST);
}

#[test]
fn a_master_that_took_the_id_of_a_deleted_object_keeps_its_row_when_the_object_comes_back() {
    let master = MasterSpec::new(1, "M").shapes(&shape(4, &cell("Width", "1")));
    let file = Saved::opened(drawing().master(master).build());
    let dropped = with_shapes(&file.document, 0, |shapes| {
        let mut instance = Shape::new(8);
        instance.kind = ShapeType::Shape;
        instance.master = Some(1);
        shapes.push(Arc::new(instance));
    });
    let object_gone = let_go(&dropped, 5, 1);
    let second = file.save_whole(&without(&object_gone, 0, 8)).save_whole(&object_gone);
    let master_row = |bytes: &[u8]| rows(bytes).into_iter().find(|(_, kind, _)| kind == "master");
    assert_eq!(master_row(&second.bytes).map(|(id, ..)| id).as_deref(), Some("rId1"), "the master has the Id the object had");
    let third = second.save_whole(&dropped);
    let (id, _, target) = master_row(&third.bytes).unwrap_or_else(|| panic!("the page has no row to its master: {:?}", rows(&third.bytes)));
    assert_ne!(id, "rId1");
    assert!(target.ends_with("masters/master1.xml"), "{target}");
    assert_object(&third.bytes, 5, 1, FIRST);
    assert_eq!(shape_in(&third.bytes, 8).master, Some(1));
}

#[test]
fn an_object_in_a_group_takes_no_row_of_a_picture_when_it_comes_back() {
    let members = format!("{}{}", object(5, "rId1"), rectangle(7));
    let group = format!(r#"<Shape ID="9" Type="Group"><Shapes>{members}</Shapes></Shape>"#);
    let page = PageSpec::new(1, "Page-1").shapes(&format!("{group}{}", object(6, "rId2")));
    let page = page.rel("rId1", &package_type(), "../embeddings/document1.docx").rel("rId2", &package_type(), "../embeddings/document2.docx");
    let file = Saved::opened(VsdxBuilder::new().page(page).with(documents()).build());
    let inserted = with_shapes(&file.document, 0, |shapes| shapes.push(Arc::new(picture(8, RED))));
    let group_gone = let_go(&inserted, 9, 1);
    let second = file.save_whole(&without(&group_gone, 0, 8)).save_whole(&group_gone);
    assert_eq!(led_to(&second.bytes, "rId1"), RED);
    let third = second.save_whole(&inserted);
    assert_shows(&third.bytes, 8, RED);
    assert_object(&third.bytes, 5, 1, FIRST);
    assert_object(&third.bytes, 6, 2, SECOND);
}

#[test]
fn two_objects_that_come_back_at_once_take_no_row_of_the_pictures_that_had_their_ids() {
    let file = Saved::opened(drawing().build());
    let inserted = with_shapes(&file.document, 0, |shapes| {
        shapes.push(Arc::new(picture(8, RED)));
        shapes.push(Arc::new(picture(10, BLUE)));
    });
    let objects_gone = let_go(&let_go(&inserted, 5, 1), 6, 2);
    let second = file.save_whole(&without(&without(&objects_gone, 0, 8), 0, 10)).save_whole(&objects_gone);
    let taken: HashSet<String> = rows(&second.bytes).into_iter().map(|(id, ..)| id).collect();
    assert_eq!(taken, HashSet::from(["rId1".to_owned(), "rId2".to_owned()]), "the pictures have the Ids the objects had");
    let third = second.save_whole(&inserted);
    assert_shows(&third.bytes, 8, RED);
    assert_shows(&third.bytes, 10, BLUE);
    assert_object(&third.bytes, 5, 1, FIRST);
    assert_object(&third.bytes, 6, 2, SECOND);
    assert_eq!(rows(&third.bytes).len(), 4, "{:?}", rows(&third.bytes));
}

#[test]
fn an_object_that_comes_back_to_a_free_id_is_written_as_before() {
    let file = Saved::opened(drawing().build());
    let back = file.save_whole(&let_go(&file.document, 5, 1)).save_whole(&file.document);
    let row = |n: u32| format!(r#"<Relationship Id="rId{n}" Type="{}" Target="../embeddings/document{n}.docx"/>"#, package_type());
    let rels = text_of(&back.bytes, "/visio/pages/_rels/page1.xml.rels");
    let written: String = rels.split_once("<Relationship ").map(|(_, rest)| format!("<Relationship {rest}")).unwrap();
    assert_eq!(written, format!("{}{}</Relationships>", row(2), row(1)));
    assert_object(&back.bytes, 5, 1, FIRST);
    assert_object(&back.bytes, 6, 2, SECOND);
    let names: HashSet<String> = package(&back.bytes).parts().map(fold).collect();
    assert_eq!(names, package(&file.bytes).parts().map(fold).collect::<HashSet<_>>(), "the parts are the file's");
}
