//! What a person deletes rides in no `.odg` or `.otg`, and the object of an `.odg` in no VSDX file.

use diacraft_testkit::embedded_documents::metafile;
use diacraft_testkit::package::Pkg;

use super::*;
use crate::io::across::across::{compound, object_frame};
use crate::support::odg_build::{Drawing, content_of};

/// What the object holds that an `.odg` has a form for.
const OLE: &str = "OLE-SECRET";
/// The bytes of the VBA project.
const VBA: &str = "a VBA project, never run";

const OLE_PART: &str = "/visio/embeddings/oleObject1.bin";

impl Desk {
    /// `file.save` or, with a name, `file.save_as`, of an `.odg`, whose check may name other differences than those of objects, pictures and parts. It names none of these, and no warning
    /// speaks of an object. → whether the save says that the file carries objects.
    #[track_caller]
    fn save_odg(&mut self, name: Option<&str>) -> bool {
        let answer = match name {
            Some(name) => self.run("file.save_as", json!({ "path": self.dir.path(name) })),
            None => self.run("file.save", json!({})),
        };
        self.name = name.unwrap_or(&self.name).to_owned();
        let checked = &answer["checked"];
        assert_eq!(checked["done"], json!(true), "{answer}");
        let named: Vec<&str> = checked["classes"].as_array().unwrap().iter().filter_map(|class| class["class"].as_str()).collect();
        assert!(!["objects", "pictures", "kept-data"].iter().any(|class| named.contains(class)), "{answer}");
        let warnings = answer["warnings"].as_array().cloned().unwrap_or_default();
        assert!(!warnings.iter().any(|said| said.as_str().unwrap_or_default().contains("object")), "{answer}");
        assert!(!self.s.is_dirty(), "the drawing is clean after a save");
        answer["carried"]["objects"].as_bool().unwrap()
    }

    /// The picture of an object, the metafile that is `wide` units wide, is no entry.
    #[track_caller]
    fn assert_no_picture(&self, wide: i32) {
        use diacraft_container::zip::Archive;
        let (bytes, picture) = (self.dir.read(&self.name), metafile(wide));
        let mut archive = Archive::read(&bytes, &diacraft_container::Limits::default()).unwrap();
        for at in 0..archive.entries().len() {
            let Ok(data) = archive.inflate(at, &mut diacraft_container::Work::default()) else { continue };
            assert_ne!(data, picture, "{} is the picture of the object", archive.entries()[at].name);
        }
    }

    /// The file, opened in a session of its own and saved there as a `.vsdx`.
    fn way_to_vsdx(&self) -> Desk {
        let mut other = Desk::opened(&self.name, &self.dir.read(&self.name));
        let path = other.dir.path("way.vsdx");
        other.run("file.save_as", json!({ "path": path }));
        other.name = "way.vsdx".to_owned();
        other
    }
}

/// A compound file that holds [`OLE`]: an object that goes into an `.odg` as an object frame.
fn ole() -> Vec<u8> {
    let mut bytes = compound();
    bytes[600..600 + OLE.len()].copy_from_slice(OLE.as_bytes());
    bytes
}

/// D's documents, which ride in an `.odg`, and the object of shape 8, which goes into it as an object frame.
fn with_ole() -> VsdxBuilder {
    let parts = documents()
        .part(OLE_PART, "application/vnd.openxmlformats-officedocument.oleObject", ole())
        .part_without_override(&picture_part(3), metafile(90))
        .rel(OLE_PART, "rId1", &format!("{OD}image"), "../media/image3.emf")
        .rel(PAGE1, "rId3", &format!("{OD}oleObject"), "../embeddings/oleObject1.bin");
    VsdxBuilder::new().page(page(&object(8, "rId3"))).with(parts)
}

/// Shapes 5 and 8 were deleted: neither object is in the file, and the document that is left is.
#[track_caller]
fn assert_both_gone(desk: &Desk) {
    desk.assert_gone(FIRST);
    desk.assert_gone(OLE);
    desk.assert_there(SECOND);
    desk.assert_no_picture(50);
    desk.assert_no_picture(90);
    assert!(!content_of(&desk.dir.read(&desk.name)).contains("draw:object"), "no frame holds an object");
}

#[test]
fn a_deleted_object_does_not_ride_in_an_odg() {
    let mut desk = Desk::opened("d.vsdx", &with_ole().build());
    desk.run("shape.delete", json!({ "ids": [5, 8] }));
    assert!(desk.save_odg(Some("d.odg")), "the second document rides");
    assert_both_gone(&desk);
    desk.run("shape.delete", json!({ "ids": [6] }));
    assert!(!desk.save_odg(Some("e.odg")), "no object is named");
    desk.assert_gone(SECOND);

    // Saved with its objects first, and then without.
    let mut desk = Desk::opened("d.vsdx", &with_ole().build());
    assert!(desk.save_odg(Some("d.odg")));
    for text in [FIRST, SECOND, OLE] {
        desk.assert_there(text);
    }
    desk.run("shape.delete", json!({ "ids": [5, 8] }));
    desk.save_odg(None);
    assert_both_gone(&desk);
    let bytes = desk.dir.read("d.odg");
    desk.save_odg(None);
    assert_eq!(desk.dir.read("d.odg"), bytes, "a second save with no edit writes the same bytes");
}

#[test]
fn an_undo_after_a_save_into_an_odg_gives_the_objects_back_to_the_file() {
    let mut desk = Desk::opened("d.vsdx", &with_ole().build());
    desk.save_odg(Some("d.odg"));
    desk.run("shape.delete", json!({ "ids": [5, 8] }));
    desk.save_odg(None);
    desk.undo();
    desk.save_odg(None);
    for text in [FIRST, SECOND, OLE] {
        desk.assert_there(text);
    }
    assert!(content_of(&desk.dir.read("d.odg")).contains("draw:object-ole"), "the object has its frame");
    desk.run("edit.redo", json!({}));
    desk.save_odg(None);
    assert_both_gone(&desk);
}

#[test]
fn a_document_that_rides_in_an_odg_leaves_it_when_its_shape_is_deleted_after_the_file_was_opened() {
    let mut start = d();
    start.save_odg(Some("d.odg"));
    let mut desk = Desk::opened("d.odg", &start.dir.read("d.odg"));
    desk.assert_there(FIRST);
    let first = desk.doc().pages.get(0).and_then(|page| page.shapes.iter().next()).map(|shape| shape.id);
    desk.run("shape.delete", json!({ "ids": [first] }));
    desk.save_odg(None);
    desk.assert_gone(FIRST);
    desk.assert_there(SECOND);
    desk.assert_no_picture(50);
    let vsdx = desk.way_to_vsdx();
    vsdx.assert_gone(FIRST);
    vsdx.assert_there(SECOND);
}

#[test]
fn a_deleted_object_leaves_a_template_with_a_macro_project_and_comes_back_as_an_object_frame() {
    let parts = Pkg::new()
        .default_type("emf", "image/x-emf")
        .part(OLE_PART, "application/vnd.openxmlformats-officedocument.oleObject", ole())
        .part_without_override(&picture_part(1), metafile(50))
        .rel(OLE_PART, "rId1", &format!("{OD}image"), "../media/image1.emf")
        .default_type("bin", "application/vnd.ms-office.vbaProject")
        .part_without_override("/visio/vbaProject.bin", VBA)
        .rel("/visio/document.xml", "rId50", "http://schemas.microsoft.com/office/2006/relationships/vbaProject", "vbaProject.bin");
    let shapes = format!("{}{}", object(5, "rId1"), rectangle(7));
    let one = PageSpec::new(1, "Page-1").shapes(&shapes).rel("rId1", &format!("{OD}oleObject"), "../embeddings/oleObject1.bin");
    let kind = diacraft_vsdx::Variant::from_extension("vsdm").unwrap();
    let mut desk = Desk::opened("v.vsdm", &VsdxBuilder::new().document_type(kind.content_type()).page(one).with(parts).build());
    desk.save_odg(Some("v.otg"));
    desk.assert_there(OLE);
    desk.run("shape.delete", json!({ "ids": [5] }));
    desk.save_odg(None);
    desk.assert_gone(OLE);
    desk.assert_there(VBA);
    let (back, _) = diacraft_odg::read(&desk.dir.read("v.otg"), &diacraft_odg::Limits::default()).unwrap();
    let project = back.parts.iter().find(|part| &*part.name == "/visio/vbaProject.bin").expect("the project rides under its own name");
    assert_eq!(&*project.bytes, VBA.as_bytes());
    assert!(!back.parts.iter().any(|part| part.name.contains("oleObject")), "no part is the object");
    desk.undo();
    desk.save_odg(None);
    desk.assert_there(OLE);
    desk.assert_there(VBA);
    assert!(content_of(&desk.dir.read("v.otg")).contains("draw:object-ole"), "the object has its frame");
}

#[test]
fn the_object_of_an_odg_that_was_saved_as_a_vsdx_leaves_it_with_its_shape_and_does_not_ride_in_its_place() {
    let source = Drawing::new().page(&object_frame()).file("Object 1", &ole()).file("ObjectReplacements/Object 1", &png(77)).bytes();
    let mut desk = Desk::opened("a.odg", &source);
    desk.save_as("a.vsdx");
    desk.assert_there(OLE);
    let id = desk.doc().pages.get(0).and_then(|page| page.shapes.iter().next()).map(|shape| shape.id);
    desk.run("shape.delete", json!({ "ids": [id] }));
    desk.save();
    desk.assert_gone(OLE);
    let package = desk.package();
    let pictures = package.parts().filter(|name| package.part(name) == Some(&png(77)[..])).count();
    assert_eq!((package.parts().filter(|name| name.contains("oleObject")).count(), pictures), (0, 0));
    desk.undo();
    desk.save();
    desk.assert_there(OLE);
}

#[test]
fn a_page_and_a_master_take_their_documents_along_in_an_odg() {
    let loose = documents().part_without_override(&format!("{DIR}/embeddings/loose.docx"), document("LOOSE-BYTES"));
    let first = page("").rel("rId9", &package_type(), "../embeddings/loose.docx");
    let builder = VsdxBuilder::new().page(first).page(PageSpec::new(2, "Page-2").shapes(&rectangle(8))).with(loose);
    let mut desk = Desk::opened("pages.vsdx", &builder.build());
    desk.run("page.delete", json!({ "id": 1 }));
    desk.save_odg(Some("pages.odg"));
    for text in [FIRST, SECOND, "LOOSE-BYTES"] {
        desk.assert_gone(text);
    }

    let master = MasterSpec::new(4, "Letterhead").shapes(&object(5, "rId3")).rel("rId3", &package_type(), "../embeddings/document1.docx");
    let second = PageSpec::new(1, "Page-1").shapes(&object(6, "rId2")).rel("rId2", &package_type(), "../embeddings/document2.docx");
    let mut desk = Desk::opened("master.vsdx", &VsdxBuilder::new().master(master).page(second).with(documents()).build());
    desk.run("master.delete", json!({ "stencil": "document", "masters": ["Letterhead"] }));
    desk.save_odg(Some("master.odg"));
    desk.assert_gone(FIRST);
    desk.assert_there(SECOND);
}

#[test]
fn a_document_that_no_shape_showed_stays_by_way_of_an_odg() {
    let loose = format!("{DIR}/embeddings/loose.docx");
    let parts = documents().part_without_override(&loose, document("LOOSE-BYTES"));
    let mut desk =
        Desk::opened("loose.vsdx", &VsdxBuilder::new().page(page("").rel("rId9", &package_type(), "../embeddings/loose.docx")).with(parts).build());
    desk.run("shape.delete", json!({ "ids": [5] }));
    desk.save_odg(Some("loose.odg"));
    desk.assert_gone(FIRST);
    let vsdx = desk.way_to_vsdx();
    vsdx.assert_gone(FIRST);
    assert_eq!(vsdx.package().part(&loose), Some(&document("LOOSE-BYTES")[..]));
}

#[test]
fn a_save_as_an_odg_that_leaves_the_objects_out_says_nothing_of_the_deleted_ones() {
    let mut desk = d();
    desk.run("shape.delete", json!({ "ids": [5, 6] }));
    let path = desk.dir.path("less.odg");
    let answer = desk.run("file.save_as", json!({ "path": path, "drop_objects": true }));
    let said = answer["warnings"].to_string();
    assert!(!said.contains("object"), "{answer}");
    assert_eq!(answer["carried"]["objects"], json!(false));
    desk.name = "less.odg".to_owned();
    desk.assert_gone(FIRST);
    desk.assert_gone(SECOND);
}
