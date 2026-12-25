//! What a person deletes is in no `.diacraft` file and in no recovery copy, and neither is the picture that the file the drawing came from had of its first page.

use diacraft_doc::PartRole;
use diacraft_native::Limits as NativeLimits;
use diacraft_testkit::package::Pkg;

use super::*;
use crate::support::odg_build::{Drawing, rect};

/// The type of the relationship to the picture of the first page.
const THUMBNAIL: &str = "http://schemas.openxmlformats.org/package/2006/relationships/metadata/thumbnail";
/// The part of that picture.
const PICTURE: &str = "/docProps/thumbnail.emf";
/// What that picture holds.
const OLD_LOOK: &str = "OLD-LOOK";

/// What the file says, as the reader of a `.diacraft` gives it.
fn read_native(desk: &Desk) -> Document {
    diacraft_native::read(&desk.dir.read(&desk.name), &NativeLimits::default()).unwrap().0
}

/// The file of `desk`, opened in a session of its own and saved there as a `.vsdx`.
fn to_vsdx(desk: &Desk) -> Desk {
    let mut other = Desk::opened(&desk.name, &desk.dir.read(&desk.name));
    other.save_as("way.vsdx");
    other
}

/// D with a picture of its first page.
fn with_thumbnail() -> Desk {
    let picture = Pkg::new().part_without_override(PICTURE, document(OLD_LOOK)).rel("/", "rId77", THUMBNAIL, PICTURE);
    Desk::opened("d.vsdx", &drawing().with(picture).build())
}

/// The parts, bytes and rows of `desk`'s file are D's.
#[track_caller]
fn assert_is_d(desk: &Desk) {
    let (package, was) = (desk.package(), Package::read(&drawing().build(), &Limits::default()).unwrap());
    for n in [1, 2] {
        for part in [document_part(n), picture_part(n)] {
            assert_eq!(package.part(&part), was.part(&part), "{part}");
            assert_eq!(package.content_type(&part), was.content_type(&part), "the type of {part}");
        }
    }
    assert_eq!((desk.shown_by(1, 5), desk.shown_by(1, 6)), (document(FIRST), document(SECOND)));
}

#[test]
fn a_deleted_document_is_not_in_a_diacraft_file_and_an_undo_and_a_save_write_it_again() {
    let mut desk = d();
    desk.run("shape.delete", json!({ "ids": [5] }));
    desk.save_as("d.diacraft");
    desk.assert_gone(FIRST);
    desk.assert_there(SECOND);
    let doc = read_native(&desk);
    assert_eq!(doc.parts.iter().filter(|part| part.name.contains("document1") || part.name.contains("image1")).count(), 0);
    let rows: Vec<&str> = doc.vsdx.iter().flat_map(|held| held.rels.iter()).filter(|row| &*row.source == PAGE1).map(|row| &*row.id).collect();
    assert_eq!(rows, ["rId2"]);
    let bytes = desk.dir.read("d.diacraft");
    desk.save();
    assert_eq!(desk.dir.read("d.diacraft"), bytes, "a second save with no edit writes the same bytes");
    assert_first_gone(&to_vsdx(&desk));

    // The session kept it: undone and saved into the file it is there, and redone it is not.
    desk.undo();
    desk.save();
    desk.assert_there(FIRST);
    assert_is_d(&to_vsdx(&desk));
    desk.run("edit.redo", json!({}));
    desk.save();
    desk.assert_gone(FIRST);
}

#[test]
fn of_two_documents_the_one_that_is_left_is_whole_after_a_way_through_a_diacraft_file() {
    let mut start = d();
    start.save_as("way.diacraft");
    let mut desk = Desk::opened("way.diacraft", &start.dir.read("way.diacraft"));
    desk.run("shape.delete", json!({ "ids": [5] }));
    desk.save();
    desk.assert_gone(FIRST);
    assert_first_gone(&to_vsdx(&desk));
    desk.save_as("d.vsdx");
    assert_first_gone(&desk);
    desk.undo();
    desk.save();
    assert_is_d(&desk);
}

#[test]
fn a_page_and_a_master_take_their_documents_along_in_a_diacraft_file() {
    let loose = documents().part_without_override(&format!("{DIR}/embeddings/loose.docx"), document("LOOSE-BYTES"));
    let first = page("").rel("rId9", &package_type(), "../embeddings/loose.docx");
    let builder = VsdxBuilder::new().page(first).page(PageSpec::new(2, "Page-2").shapes(&rectangle(8))).with(loose);
    let mut desk = Desk::opened("pages.vsdx", &builder.build());
    desk.run("page.delete", json!({ "id": 1 }));
    desk.save_as("pages.diacraft");
    for text in [FIRST, SECOND, "LOOSE-BYTES"] {
        desk.assert_gone(text);
    }
    desk.undo();
    desk.save();
    for text in [FIRST, SECOND, "LOOSE-BYTES"] {
        desk.assert_there(text);
    }

    let master = MasterSpec::new(4, "Letterhead").shapes(&object(5, "rId3")).rel("rId3", &package_type(), "../embeddings/document1.docx");
    let second = PageSpec::new(1, "Page-1").shapes(&object(6, "rId2")).rel("rId2", &package_type(), "../embeddings/document2.docx");
    let mut desk = Desk::opened("master.vsdx", &VsdxBuilder::new().master(master).page(second).with(documents()).build());
    desk.run("master.delete", json!({ "stencil": "document", "masters": ["Letterhead"] }));
    desk.save_as("master.diacraft");
    desk.assert_gone(FIRST);
    desk.assert_there(SECOND);
    desk.undo();
    desk.save();
    desk.assert_there(FIRST);
}

#[test]
fn a_recovery_copy_holds_no_deleted_document_and_no_picture_of_the_drawing_before() {
    let mut desk = with_thumbnail();
    let copy = |desk: &mut Desk, name: &str| {
        desk.s.recovery_capture().expect("a drawing with unsaved changes").write(std::path::Path::new(&desk.dir.path(name))).unwrap();
        desk.name = name.to_owned();
    };
    desk.run("shape.move", json!({ "ids": [7], "dx": 0.25, "dy": 0.0 }));
    copy(&mut desk, "moved.diacraft");
    desk.assert_there(FIRST);
    desk.assert_gone(OLD_LOOK);
    desk.run("shape.delete", json!({ "ids": [5] }));
    copy(&mut desk, "deleted.diacraft");
    desk.assert_gone(FIRST);
    desk.assert_there(SECOND);
    desk.assert_gone(OLD_LOOK);
}

#[test]
fn an_edited_drawing_is_saved_as_a_diacraft_file_without_the_picture_of_its_first_page_from_before() {
    let mut desk = with_thumbnail();
    desk.run("shape.delete", json!({ "ids": [5] }));
    desk.save_as("d.diacraft");
    desk.assert_gone(OLD_LOOK);
    let doc = read_native(&desk);
    assert!(!doc.parts.iter().any(|part| part.role == PartRole::Thumbnail));
    assert!(!doc.vsdx.iter().flat_map(|held| held.rels.iter()).any(|row| *row.kind == *THUMBNAIL), "no relationship leads to it");
    let bytes = desk.dir.read("d.diacraft");
    desk.save();
    assert_eq!(desk.dir.read("d.diacraft"), bytes, "a second save with no edit writes the same bytes");
    let vsdx = to_vsdx(&desk);
    vsdx.assert_gone(OLD_LOOK);
    assert_first_gone(&vsdx);
}

#[test]
fn a_visit_through_a_diacraft_file_with_no_edit_gives_the_picture_of_the_first_page_back() {
    let mut desk = with_thumbnail();
    desk.save_as("d.diacraft");
    desk.assert_there(OLD_LOOK);
    let vsdx = to_vsdx(&desk);
    assert_eq!(vsdx.package().part(PICTURE), Some(&document(OLD_LOOK)[..]));
}

#[test]
fn the_picture_of_the_first_page_of_an_odg_leaves_an_edited_drawing_and_stays_with_an_unedited_one() {
    let source = Drawing::new().page(&rect("A", (2.0, 3.0, 4.0, 2.0), "")).file("Thumbnails/thumbnail.png", &document(OLD_LOOK)).bytes();
    for edited in [false, true] {
        let mut desk = Desk::opened("a.odg", &source);
        desk.assert_there(OLD_LOOK);
        if edited {
            let id = desk.doc().pages.get(0).and_then(|page| page.shapes.iter().next()).map(|shape| shape.id);
            desk.run("shape.move", json!({ "ids": [id], "dx": 0.25, "dy": 0.0 }));
        }
        desk.save_as("a.diacraft");
        assert_eq!(desk.holding(OLD_LOOK).len(), usize::from(!edited), "edited: {edited}");
    }
}
