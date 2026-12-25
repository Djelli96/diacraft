//! **A drawing with no page is saved as it was read**: an `.odg`, an `.otg` or a `.fodg` whose `office:drawing` holds no `draw:page` (the standard asks for none). No page is
//! added to the file and none is spoken of, as for a drawing whose only page elements are master pages, which the reader gives as background pages.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::io::formats::odgfile::odg_flat::two_pages;
use crate::run;
use crate::support::native_common::opened;
use crate::support::odg_build::{DRAWING, Dir, Drawing, TEMPLATE, package, part_names, part_of, read_back, rect};

/// The master page of the composed drawings, which holds no shape.
const MASTER: &str = "<style:master-page style:name=\"Default\" style:page-layout-name=\"PM1\"/>";

/// `text` with a rectangle on its master page.
fn with_a_shape_behind(text: &str) -> String {
    let shape = rect("Behind", (1.0, 1.0, 3.0, 2.0), "wall");
    let held = MASTER.replace("/>", &format!(">{shape}</style:master-page>"));
    assert_eq!(text.matches(MASTER).count(), 1);
    text.replace(MASTER, &held)
}

/// The package of a drawing with no page, of the kind `media`: its master page holds a rectangle when `behind`.
fn packaged(media: &str, behind: bool) -> Vec<u8> {
    let drawing = Drawing::new();
    let styles = if behind { with_a_shape_behind(&drawing.styles_xml()) } else { drawing.styles_xml() };
    let files = [("content.xml", drawing.content_xml()), ("styles.xml", styles), ("meta.xml", drawing.meta_xml())];
    package(media, files.map(|(name, text)| (name.to_owned(), text.into_bytes())).to_vec())
}

/// The drawings with no page: what each is, the name of its file, its bytes and how many background pages it is read with.
fn drawings() -> Vec<(&'static str, &'static str, Vec<u8>, usize)> {
    let drawing = Drawing::new();
    let flat = drawing.flat_xml(DRAWING);
    // The part of the styles is left out: the package holds the content and the fields.
    let bare = package(
        DRAWING,
        vec![("content.xml".to_owned(), drawing.content_xml().into_bytes()), ("meta.xml".to_owned(), drawing.meta_xml().into_bytes())],
    );
    vec![
        ("a drawing", "plan.odg", packaged(DRAWING, false), 0),
        ("a drawing with a shape on its master page", "plan.odg", packaged(DRAWING, true), 1),
        ("a drawing with no styles", "plan.odg", bare, 0),
        ("a template", "plan.otg", packaged(TEMPLATE, false), 0),
        ("a template with a shape on its master page", "plan.otg", packaged(TEMPLATE, true), 1),
        ("a flat drawing", "plan.fodg", flat.clone().into_bytes(), 0),
        ("a flat drawing with a shape on its master page", "plan.fodg", with_a_shape_behind(&flat).into_bytes(), 1),
    ]
}

/// How many pages the session's drawing has, and how many of them are background pages.
fn pages(s: &Session) -> (usize, usize) {
    let doc = s.document().unwrap();
    (doc.pages.len(), doc.pages.iter().filter(|page| page.background).count())
}

/// The warnings of a save and what its check found.
fn told(saved: &Value) -> (&Value, &Value) {
    (&saved["warnings"], &saved["checked"]["classes"])
}

/// Save As `.odg` writes the drawing with no page: nothing is refused, nothing is told, the file holds no `draw:page`, and what it is read as is what was read.
#[test]
fn a_drawing_with_no_page_is_saved_as_an_odg_as_it_was_read() {
    for (what, name, bytes, behind) in drawings() {
        let dir = Dir::new();
        let mut s = opened(&dir.write(name, &bytes));
        assert_eq!(pages(&s), (behind, behind), "{what}: as it is read");
        let saved = run(&mut s, "file.save_as", json!({ "path": dir.path("copy.odg") }));
        assert_eq!(told(&saved), (&json!([]), &json!([])), "{what}: {saved}");
        assert_eq!(pages(&s), (behind, behind), "{what}: the drawing in hand has no page more");
        let written = dir.read("copy.odg");
        assert!(!part_of(&written, "content.xml").contains("<draw:page"), "{what}: no page is added");
        let (doc, _) = read_back(&written);
        assert_eq!(doc.pages.len(), behind, "{what}: as it is read again");
        let names: Vec<String> =
            doc.pages.iter().flat_map(|page| page.shapes.iter()).map(|shape| shape.name.as_deref().unwrap_or_default().to_owned()).collect();
        assert_eq!(names, vec!["Behind"; behind], "{what}");
        assert_eq!(dir.read(name), bytes, "{what}: the file it was opened from is as it was");
        // The next save is of the file written, with nothing to write.
        let again = run(&mut s, "file.save", json!({}));
        assert_eq!((again["edited"].as_bool(), told(&again)), (Some(false), (&json!([]), &json!([]))), "{what}: {again}");
        assert_eq!(dir.read("copy.odg"), written, "{what}: a save that changes nothing is the file");
    }
}

/// A package is written on the package it was read from: every part but the fields is the bytes it was, and a package without a part of styles gets none. (A template is made a drawing, which writes its parts
/// again.)
#[test]
fn the_parts_of_a_package_with_no_page_stay_as_they_were() {
    for (what, name, bytes, _) in drawings().into_iter().filter(|(_, name, ..)| *name == "plan.odg") {
        let dir = Dir::new();
        let mut s = opened(&dir.write(name, &bytes));
        run(&mut s, "file.save_as", json!({ "path": dir.path("copy.odg") }));
        let written = dir.read("copy.odg");
        for part in part_names(&bytes).iter().filter(|part| part.ends_with(".xml") && *part != "meta.xml" && *part != "META-INF/manifest.xml") {
            assert_eq!(part_of(&written, part), part_of(&bytes, part), "{what}: {part}");
        }
        assert_eq!(
            part_names(&written).iter().any(|part| part == "styles.xml"),
            part_names(&bytes).iter().any(|part| part == "styles.xml"),
            "{what}"
        );
    }
}

/// The same drawings by way of a `.diacraft` file, whose model says that the file it came from held no page.
#[test]
fn a_drawing_with_no_page_comes_back_from_a_diacraft_file_without_one() {
    for (what, name, bytes, behind) in drawings() {
        let dir = Dir::new();
        let mut s = opened(&dir.write(name, &bytes));
        run(&mut s, "file.save_as", json!({ "path": dir.path("plan.diacraft") }));
        let mut s = opened(&dir.path("plan.diacraft"));
        assert_eq!(pages(&s), (behind, behind), "{what}: as it is read");
        let saved = run(&mut s, "file.save_as", json!({ "path": dir.path("copy.odg") }));
        assert_eq!(told(&saved), (&json!([]), &json!([])), "{what}: {saved}");
        assert!(!part_of(&dir.read("copy.odg"), "content.xml").contains("<draw:page"), "{what}: no page is added");
    }
}

/// A page put into such a drawing is written, and is all that is added. A save into the package it was opened from may be refused, for no page there names a master page a new one could take; the words then
/// send the person to a `.diacraft` file, which is saved as an `.odg`.
#[test]
fn a_page_added_to_a_drawing_with_no_page_is_written_by_way_of_a_diacraft_file() {
    for (what, name, bytes, behind) in drawings() {
        let dir = Dir::new();
        let mut s = opened(&dir.write(name, &bytes));
        run(&mut s, "page.add", json!({ "name": "Added" }));
        let direct = s.execute("file.save_as", &json!({ "path": dir.path("direct.odg") }));
        let refused = direct.err().map(|e| e.to_string()).unwrap_or_default();
        assert!(refused.is_empty() || refused.contains("a .diacraft file"), "{what}: {refused}");
        run(&mut s, "file.save_as", json!({ "path": dir.path("plan.diacraft") }));
        let mut s = opened(&dir.path("plan.diacraft"));
        run(&mut s, "file.save_as", json!({ "path": dir.path("copy.odg") }));
        let (doc, _) = read_back(&dir.read("copy.odg"));
        assert_eq!((doc.pages.len(), doc.pages.iter().filter(|page| page.background).count()), (behind + 1, behind), "{what}");
        assert_eq!(doc.pages.iter().find(|page| !page.background).map(|page| page.name.to_string()).as_deref(), Some("Added"), "{what}");
    }
}

/// A drawing that lost its pages has one still, as before: the last page is not taken away.
#[test]
fn the_last_page_of_a_drawing_is_not_taken_away() {
    let dir = Dir::new();
    let mut s = opened(&dir.write("plan.odg", &two_pages().bytes()));
    let ids: Vec<u32> = s.document().unwrap().pages.iter().map(|page| page.id).collect();
    run(&mut s, "page.delete", json!({ "id": ids[0] }));
    assert!(s.execute("page.delete", &json!({ "id": ids[1] })).is_err());
    assert_eq!(pages(&s), (1, 0));
}
