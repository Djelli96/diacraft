//! What a person deleted and still uses stays in every file: a document or a picture that an undo brings back, that another page, a master
//! or a copy shows, or that the clipboard gives back, is in the `.vsdx`, the `.diacraft` and the `.odg` that is saved, and in the recovery copy written before that save. The same holds for a picture and an
//! object of an `.odg`. Each way is tried with the drawing saved into a file of the type from the start, and with each save a Save As to a new file of the type.

use std::sync::atomic::{AtomicUsize, Ordering};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use diacraft_testkit::embedded_documents::metafile;
use diacraft_testkit::package::{Pkg, cell};

use super::*;
use crate::io::across::across::{compound, object_frame};
use crate::support::odg_build::{Drawing, id_of};

/// What the object of the `.odg` holds.
const ODF_OLE: &str = "ODF-OLE-SECRET";

/// A type a drawing is saved as, and whether it is saved as that type before the steps, so that each later save is a save into the file, or each save is a Save As to a new file of the
/// type.
#[derive(Clone, Copy, Debug)]
struct Case {
    kind: &'static str,
    into: bool,
}

impl Desk {
    /// Before the steps: with `into`, a Save As to the type.
    fn begin(&mut self, case: Case) {
        if case.into {
            self.store(case, true);
        }
    }

    /// A save of the drawing: into its file of the type, or a Save As to a new file of the type. The save is not refused, the drawing is clean after it, and the check after it names nothing
    /// lost of objects, pictures or kept data.
    #[track_caller]
    fn store(&mut self, case: Case, as_new: bool) {
        let answer = if case.into && !as_new {
            self.run("file.save", json!({}))
        } else {
            self.name = format!("{}-{}.{}", case.kind, fresh(), case.kind);
            let path = self.dir.path(&self.name);
            self.run("file.save_as", json!({ "path": path }))
        };
        let checked = &answer["checked"];
        if !checked.is_null() {
            assert_eq!(checked["done"], json!(true), "{case:?}: {answer}");
            let named: Vec<&str> = checked["classes"].as_array().unwrap().iter().filter_map(|class| class["class"].as_str()).collect();
            let lost = ["objects", "pictures", "kept-data"];
            assert!(!lost.iter().any(|class| named.contains(class)), "{case:?}: {answer}");
        }
        assert!(!self.s.is_dirty(), "{case:?}: the drawing is clean after a save");
    }

    /// The last step's save: of the type, into the file or as a new one.
    #[track_caller]
    fn save_now(&mut self, case: Case) {
        self.store(case, !case.into);
    }

    /// The bytes of a recovery copy of the drawing as it is now, which has changes that are not saved.
    fn recovery_copy(&self) -> Vec<u8> {
        let name = format!("recovery-{}.diacraft", fresh());
        let capture = self.s.recovery_capture().expect("a drawing with unsaved changes");
        capture.write(std::path::Path::new(&self.dir.path(&name))).unwrap();
        self.dir.read(&name)
    }

    /// The file holds `bytes` whole in one of its entries.
    #[track_caller]
    fn assert_kept(&self, case: Case, bytes: &[u8], what: &str) {
        assert!(!entries_holding(&self.dir.read(&self.name), bytes).is_empty(), "{case:?}: {what} is not in {}", self.name);
    }

    /// The file, opened in a session of its own and saved there as a `.vsdx`: what another program reads of it, shape by shape.
    fn way_back(&self) -> Desk {
        if self.name.ends_with(".vsdx") {
            return Desk::opened(&self.name, &self.dir.read(&self.name));
        }
        let mut other = Desk::opened(&self.name, &self.dir.read(&self.name));
        let path = other.dir.path("back.vsdx");
        other.run("file.save_as", json!({ "path": path }));
        other.name = "back.vsdx".to_owned();
        other
    }
}

/// Every type, both ways.
fn cases() -> impl Iterator<Item = Case> {
    ["vsdx", "diacraft", "odg"].into_iter().flat_map(|kind| [true, false].map(|into| Case { kind, into }))
}

/// A number no other file of the tests was given.
fn fresh() -> usize {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

/// The entries of the package `file`, inflated, that hold `bytes`, as they are or as base64 text (an `.odg` holds the pictures of a master so, in DiaCraft's document file).
fn entries_holding(file: &[u8], bytes: &[u8]) -> Vec<String> {
    use diacraft_container::zip::Archive;
    let text = STANDARD.encode(bytes);
    let mut archive = Archive::read(file, &diacraft_container::Limits::default()).unwrap();
    let mut found = Vec::new();
    for at in 0..archive.entries().len() {
        let entry = archive.entries()[at].name.clone();
        let Ok(data) = archive.inflate(at, &mut diacraft_container::Work::default()) else { continue };
        let holds = |needle: &[u8]| data.windows(needle.len()).any(|window| window == needle);
        if holds(bytes) || holds(text.as_bytes()) {
            found.push(entry);
        }
    }
    found
}

/// The recovery copy holds `bytes`.
#[track_caller]
fn assert_recovered(desk: &Desk, case: Case, bytes: &[u8], what: &str) {
    assert!(!entries_holding(&desk.recovery_copy(), bytes).is_empty(), "{case:?}: {what} is not in the recovery copy");
}

/// The last save, and a recovery copy written just before it: each of `kept` is in both.
fn finish(desk: &mut Desk, case: Case, kept: &[(Vec<u8>, &str)]) {
    for (bytes, what) in kept {
        assert_recovered(desk, case, bytes, what);
    }
    desk.save_now(case);
    for (bytes, what) in kept {
        desk.assert_kept(case, bytes, what);
    }
}

/// The first document and its picture, as `finish` takes them.
fn first_kept() -> [(Vec<u8>, &'static str); 2] {
    [(document(FIRST), "the first document"), (metafile(50), "the picture of the first document")]
}

// ---- an embedded document -----------------------------------------------------------------------------------------------------------

#[test]
fn a_document_that_an_undo_brings_back_is_in_every_file() {
    for case in cases() {
        let mut desk = d();
        desk.begin(case);
        desk.run("shape.delete", json!({ "ids": [5] }));
        desk.store(case, !case.into);
        desk.undo();
        finish(&mut desk, case, &first_kept());
        if case.kind != "odg" {
            assert_eq!(desk.way_back().shown_by(1, 5), document(FIRST), "{case:?}");
        }
    }
}

#[test]
fn a_document_that_another_page_shows_is_in_every_file() {
    for case in cases() {
        let one = PageSpec::new(1, "Page-1").shapes(&object(5, "rId1")).rel("rId1", &package_type(), "../embeddings/document1.docx");
        let two = PageSpec::new(2, "Page-2").shapes(&object(6, "rId4")).rel("rId4", &package_type(), "../embeddings/document1.docx");
        let mut desk = Desk::opened("shared.vsdx", &VsdxBuilder::new().page(one).page(two).with(documents()).build());
        desk.begin(case);
        desk.run("shape.delete", json!({ "ids": [5], "page": 1 }));
        finish(&mut desk, case, &first_kept());
        if case.kind != "odg" {
            assert_eq!(desk.way_back().shown_by(2, 6), document(FIRST), "{case:?}");
        }
    }
}

#[test]
fn a_document_that_a_master_shows_is_in_every_file() {
    for case in cases() {
        let master = MasterSpec::new(4, "Letterhead").shapes(&object(5, "rId3")).rel("rId3", &package_type(), "../embeddings/document1.docx");
        let mut desk = Desk::opened("master.vsdx", &drawing().master(master).build());
        desk.begin(case);
        desk.run("shape.delete", json!({ "ids": [5] }));
        finish(&mut desk, case, &first_kept());
    }
}

#[test]
fn a_document_that_a_copy_on_its_page_shows_is_in_every_file() {
    for case in cases() {
        let mut desk = d();
        desk.begin(case);
        let copy = desk.run("shape.duplicate", json!({ "ids": [5] }))["ids"][0].as_u64().unwrap();
        desk.run("shape.delete", json!({ "ids": [5] }));
        finish(&mut desk, case, &first_kept());
        if case.kind != "odg" {
            assert_eq!(desk.way_back().shown_by(1, u32::try_from(copy).unwrap()), document(FIRST), "{case:?}");
        }
    }
}

#[test]
fn a_document_that_the_copy_of_its_page_shows_is_in_every_file() {
    for case in cases() {
        let mut desk = d();
        desk.begin(case);
        desk.run("page.duplicate", json!({ "id": 1 }));
        desk.run("shape.delete", json!({ "ids": [5], "page": 1 }));
        finish(&mut desk, case, &first_kept());
    }
}

#[test]
fn a_document_that_the_clipboard_gives_back_is_in_every_file() {
    for (case, command) in cases().flat_map(|case| [(case, "edit.copy"), (case, "edit.cut")]) {
        let mut desk = d();
        desk.begin(case);
        desk.run(command, json!({ "ids": [5] }));
        if command == "edit.copy" {
            desk.run("shape.delete", json!({ "ids": [5] }));
        }
        desk.store(case, !case.into);
        let pasted = desk.run("edit.paste", json!({ "page": 1 }))["ids"][0].as_u64().unwrap();
        finish(&mut desk, case, &first_kept());
        if case.kind != "odg" {
            assert_eq!(desk.way_back().shown_by(1, u32::try_from(pasted).unwrap()), document(FIRST), "{case:?} {command}");
        }
    }
}

// ---- a picture --------------------------------------------------------------------------------------------------------------------

/// A shape `id` of `Type` `Foreign` that shows a PNG picture through the relationship `rel`.
fn picture(id: u32, rel: &str) -> String {
    let frame = [("PinX", "5"), ("PinY", "5"), ("Width", "1"), ("Height", "1"), ("LocPinX", "0.5"), ("LocPinY", "0.5")];
    let image = [("ImgOffsetX", "0"), ("ImgOffsetY", "0"), ("ImgWidth", "1"), ("ImgHeight", "1")];
    let cells: String = frame.iter().chain(&image).map(|(name, value)| cell(name, value)).collect();
    let data = format!(r#"<ForeignData ForeignType="Bitmap" CompressionType="PNG"><Rel r:id="{rel}"/></ForeignData>"#);
    format!(r#"<Shape ID="{id}" Type="Foreign">{cells}{data}</Shape>"#)
}

/// The picture the drawings of pictures show.
fn shown() -> Vec<u8> {
    png(201)
}

/// A drawing whose first page shows the picture by shape 7, with `more` pages and masters.
fn pictures(more: impl FnOnce(VsdxBuilder) -> VsdxBuilder) -> Desk {
    let shapes = format!("{}{}", picture(7, "rId5"), rectangle(8));
    let page = PageSpec::new(1, "Page-1").shapes(&shapes).rel("rId5", &format!("{OD}image"), "../media/image9.png");
    let parts = Pkg::new().part(&format!("{DIR}/media/image9.png"), "image/png", shown());
    Desk::opened("pictures.vsdx", &more(VsdxBuilder::new().page(page).with(parts)).build())
}

/// The picture, as `finish` takes it.
fn picture_kept() -> [(Vec<u8>, &'static str); 1] {
    [(shown(), "the picture")]
}

#[test]
fn a_picture_that_an_undo_brings_back_is_in_every_file() {
    for case in cases() {
        let mut desk = pictures(|builder| builder);
        desk.begin(case);
        desk.run("shape.delete", json!({ "ids": [7] }));
        desk.store(case, !case.into);
        desk.undo();
        finish(&mut desk, case, &picture_kept());
    }
}

#[test]
fn a_picture_that_another_page_shows_is_in_every_file() {
    for case in cases() {
        let two = PageSpec::new(2, "Page-2").shapes(&picture(9, "rId2")).rel("rId2", &format!("{OD}image"), "../media/image9.png");
        let mut desk = pictures(|builder| builder.page(two));
        desk.begin(case);
        desk.run("shape.delete", json!({ "ids": [7], "page": 1 }));
        finish(&mut desk, case, &picture_kept());
    }
}

#[test]
fn a_picture_that_a_master_shows_is_in_every_file() {
    for case in cases() {
        let master = MasterSpec::new(4, "Logo").shapes(&picture(5, "rId1")).rel("rId1", &format!("{OD}image"), "../media/image9.png");
        let mut desk = pictures(|builder| builder.master(master));
        desk.begin(case);
        desk.run("shape.delete", json!({ "ids": [7] }));
        finish(&mut desk, case, &picture_kept());
    }
}

#[test]
fn a_picture_that_a_copy_on_its_page_shows_is_in_every_file() {
    for case in cases() {
        let mut desk = pictures(|builder| builder);
        desk.begin(case);
        desk.run("shape.duplicate", json!({ "ids": [7] }));
        desk.run("shape.delete", json!({ "ids": [7] }));
        finish(&mut desk, case, &picture_kept());
    }
}

#[test]
fn a_picture_that_the_copy_of_its_page_or_another_page_shows_is_in_every_file() {
    for (case, copy_page) in cases().flat_map(|case| [(case, true), (case, false)]) {
        let mut desk = pictures(|builder| builder.page(PageSpec::new(2, "Page-2").shapes(&rectangle(10))));
        desk.begin(case);
        if copy_page {
            desk.run("page.duplicate", json!({ "id": 1 }));
            desk.run("shape.delete", json!({ "ids": [7], "page": 1 }));
        } else {
            desk.run("shape.transfer_page", json!({ "page": 1, "to": 2, "ids": [7] }));
        }
        finish(&mut desk, case, &picture_kept());
    }
}

#[test]
fn a_picture_that_the_clipboard_gives_back_is_in_every_file() {
    for (case, command) in cases().flat_map(|case| [(case, "edit.copy"), (case, "edit.cut")]) {
        let mut desk = pictures(|builder| builder);
        desk.begin(case);
        desk.run(command, json!({ "ids": [7] }));
        if command == "edit.copy" {
            desk.run("shape.delete", json!({ "ids": [7] }));
        }
        desk.store(case, !case.into);
        desk.run("edit.paste", json!({ "page": 1 }));
        finish(&mut desk, case, &picture_kept());
    }
}

// ---- the pictures and objects of an .odg ------------------------------------------------------------------------------------------

/// A picture frame called `name` that shows `Pictures/b.png`, `x` centimetres from the left.
fn picture_frame(name: &str, x: u32) -> String {
    let image = r#"<draw:image xlink:href="Pictures/b.png" xlink:type="simple" xlink:show="embed" xlink:actuate="onLoad"/>"#;
    let place = format!(r#"svg:width="3cm" svg:height="2cm" svg:x="{x}cm" svg:y="8cm""#);
    format!(r#"<draw:frame draw:style-name="gr1" draw:layer="layout" draw:name="{name}" {place}>{image}</draw:frame>"#)
}

/// An `.odg` whose page holds the object frame `A` (a compound file with a PNG of its own for its replacement) and a picture frame for each of `pictures`.
fn odg(pictures: &[&str]) -> Desk {
    let mut ole = compound();
    ole[600..600 + ODF_OLE.len()].copy_from_slice(ODF_OLE.as_bytes());
    let frames: String = std::iter::once(object_frame()).chain(pictures.iter().zip(8..).map(|(name, x)| picture_frame(name, x))).collect();
    let drawing = Drawing::new().page(&frames).file("Object 1", &ole).file("ObjectReplacements/Object 1", &png(77)).file("Pictures/b.png", &shown());
    Desk::opened("own.odg", &drawing.bytes())
}

/// The cases for a shape of an `.odg` that comes back to a page or is added to one: every case but the Save As from a VSDX file made of the `.odg` to another, which refuses such a shape
/// in words and writes nothing, as a shape new to a page of the file that holds another format's data. The session keeps it.
fn coming_back() -> impl Iterator<Item = Case> {
    cases().filter(|case| case.into || case.kind != "vsdx")
}

/// The `ID` of the shape called `name` on the first page.
fn called(desk: &Desk, name: &str) -> u32 {
    id_of(desk.doc(), 0, name)
}

/// The object of the `.odg`, its picture and the picture of frame `B`, as `finish` takes them.
fn odg_kept() -> [(Vec<u8>, &'static str); 3] {
    [(ODF_OLE.as_bytes().to_vec(), "the object"), (png(77), "the picture of the object"), (shown(), "the picture")]
}

#[test]
fn an_object_and_a_picture_of_an_odg_that_an_undo_brings_back_are_in_every_file() {
    for case in coming_back() {
        let mut desk = odg(&["B"]);
        desk.begin(case);
        // An object that an undo brings back after a save took it out is refused in words by a save into an `.odg`, and by a save into a VSDX file, to which it is
        // a shape new to a page the file has that holds another format's data: there only the picture is deleted.
        let (names, kept): (&[&str], Vec<_>) =
            if case.kind == "diacraft" { (&["A", "B"], odg_kept().to_vec()) } else { (&["B"], odg_kept()[2..].to_vec()) };
        let ids: Vec<u32> = names.iter().map(|name| called(&desk, name)).collect();
        desk.run("shape.delete", json!({ "ids": ids }));
        desk.store(case, !case.into);
        desk.undo();
        finish(&mut desk, case, &kept);
    }
}

#[test]
fn a_picture_of_an_odg_that_another_frame_shows_is_in_every_file() {
    for case in cases() {
        let mut desk = odg(&["B", "C"]);
        desk.begin(case);
        desk.run("shape.delete", json!({ "ids": [called(&desk, "B")] }));
        finish(&mut desk, case, &odg_kept());
    }
}

#[test]
fn a_picture_of_an_odg_that_a_copy_or_the_clipboard_shows_is_in_every_file() {
    for (case, command) in coming_back().flat_map(|case| [(case, "shape.duplicate"), (case, "edit.copy"), (case, "edit.cut")]) {
        let mut desk = odg(&["B"]);
        desk.begin(case);
        let picture = called(&desk, "B");
        desk.run(command, json!({ "ids": [picture] }));
        if command != "edit.cut" {
            desk.run("shape.delete", json!({ "ids": [picture] }));
        }
        if command != "shape.duplicate" {
            desk.store(case, !case.into);
            let page = desk.doc().pages.get(0).map(|page| page.id);
            desk.run("edit.paste", json!({ "page": page }));
        }
        finish(&mut desk, case, &odg_kept());
    }
}
