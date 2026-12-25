//! Convert to Group of an embedded object that stands on the copy of a page: the document goes with the last shape that shows it, whichever page is converted first.

use diacraft_doc::PartRole;
use diacraft_engine::Session;
use diacraft_opc::{Limits, Package};
use diacraft_testkit::embedded_documents::{FIRST, document, documents, object, package_type};
use diacraft_testkit::package::{PageSpec, VsdxBuilder};
use serde_json::json;

use crate::run;
use crate::support::native_common::Dir;

/// A session whose drawing has one object, shape 5, on page 1, and a copy of the page. → with the `ID` of the copy.
fn with_a_copied_page(dir: &Dir) -> (Session, u32) {
    let page = PageSpec::new(1, "Page-1").shapes(&object(5, "rId1")).rel("rId1", &package_type(), "../embeddings/document1.docx");
    let path = dir.write("copied.vsdx", &VsdxBuilder::new().page(page).with(documents()).build());
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    let copy = run(&mut s, "page.duplicate", json!({ "id": 1 }))["id"].as_u64().unwrap();
    (s, u32::try_from(copy).unwrap())
}

/// How many parts of the file, saved, hold the document.
fn in_the_file(s: &mut Session, dir: &Dir) -> usize {
    run(s, "file.save", json!({}));
    let package = Package::read(&dir.read("copied.vsdx"), &Limits::default()).unwrap();
    package.parts().filter(|name| package.part(name).is_some_and(|bytes| bytes == document(FIRST))).count()
}

/// Whether the drawing holds a part with the document.
fn in_the_drawing(s: &Session) -> bool {
    s.document().unwrap().parts.iter().any(|part| part.role == PartRole::Embedding && part.bytes[..] == document(FIRST)[..])
}

fn convert(s: &mut Session, page: u32) {
    let shape = s.document().unwrap().page(page).unwrap().shapes.get(0).unwrap().id;
    run(s, "shape.convert_to_group", json!({ "ids": [shape], "page": page }));
}

#[test]
fn the_document_of_an_object_goes_when_the_page_and_its_copy_are_both_converted() {
    for copy_first in [true, false] {
        for save_between in [true, false] {
            let what = format!("the copy first: {copy_first}, saved between: {save_between}");
            let dir = Dir::new();
            let (mut s, copy) = with_a_copied_page(&dir);
            if save_between {
                assert_eq!(in_the_file(&mut s, &dir), 1, "{what}");
            }
            let order = if copy_first { [copy, 1] } else { [1, copy] };
            convert(&mut s, order[0]);
            assert!(in_the_drawing(&s), "{what}: the other page still shows it");
            assert_eq!(in_the_file(&mut s, &dir), 1, "{what}: the other page still shows it");
            convert(&mut s, order[1]);
            assert!(!in_the_drawing(&s), "{what}: the drawing holds the document that no shape shows");
            assert_eq!(in_the_file(&mut s, &dir), 0, "{what}: the file holds the document that no shape shows");

            // The undo of the last step gives the object back whole.
            run(&mut s, "edit.undo", json!({}));
            assert_eq!(in_the_file(&mut s, &dir), 1, "{what}: after the undo");
            let mut again = Session::isolated();
            run(&mut again, "file.open", json!({ "path": dir.path("copied.vsdx") }));
            let doc = again.document().unwrap();
            let page = doc.page(order[1]).unwrap();
            let shape = page.shapes.get(0).unwrap();
            let id = shape.foreign.as_ref().and_then(|foreign| foreign.rel_id.clone()).unwrap();
            let rows = &doc.vsdx.as_ref().unwrap().rels;
            let row = rows.iter().find(|row| Some(&*row.source) == page.part_name.as_deref() && row.id == id);
            assert!(row.is_some_and(|row| row.target.ends_with("document1.docx")), "{what}: the shape leads to its document: {row:?}");
        }
    }
}
