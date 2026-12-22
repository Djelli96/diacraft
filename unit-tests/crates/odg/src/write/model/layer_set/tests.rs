use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Page, Row, Section, Value};

use super::*;

/// A page `id` whose `Layer` section has a row `Notes` with the flags given.
fn page_with_notes(id: u32, (visible, print, lock): Flags) -> Page {
    let mut row = Row { ix: Some(0), ..Row::default() };
    let flag = |on: bool| Cell::constant(Value::from_text(if on { "1" } else { "0" }));
    row.cells.insert(CellName::new("Name"), Cell::constant(Value::from_text("Notes")));
    for (cell, on) in [("Visible", visible), ("Print", print), ("Lock", lock)] {
        row.cells.insert(CellName::new(cell), flag(on));
    }
    let mut section = Section::new("Layer", None);
    section.rows.push(Arc::new(row));
    let mut page = Page::new(id, &format!("P{id}"));
    Arc::make_mut(&mut page.sheet).sections.push(Arc::new(section));
    page
}

/// The `draw:layer` start tag of `Notes` in the part made.
fn notes_tag(bytes: &[u8]) -> String {
    let text = String::from_utf8_lossy(bytes);
    let at = text.find("draw:name=\"Notes\"").unwrap_or_else(|| panic!("no Notes in {text}"));
    let start = text[..at].rfind('<').unwrap();
    text[start..at + text[at..].find('>').unwrap()].to_owned()
}

/// In the model writer: of the pages' rows of a layer the package declares, the last that differs from the declaration decides; with none, the declaration
/// stays; a layer the package does not declare takes the first page's row.
#[test]
fn the_row_that_differs_from_the_declaration_decides_and_else_the_first_page() {
    let styles = |layers: &str| {
        format!(
            "<office:document-styles xmlns:office=\"urn:oasis:names:tc:opendocument:xmlns:office:1.0\" xmlns:draw=\"urn:oasis:names:tc:opendocument:xmlns:drawing:1.0\">\
                 <office:master-styles><draw:layer-set><draw:layer draw:name=\"layout\"/>{layers}</draw:layer-set></office:master-styles></office:document-styles>"
        )
    };
    let declare_for = |pages: &[Flags], declared: &str| {
        let mut doc = Document::empty();
        for (k, flags) in pages.iter().enumerate() {
            doc.pages.push(Arc::new(page_with_notes(u32::try_from(k).unwrap() + 1, *flags)));
        }
        let mut work = WriteWork { memory_room: u64::MAX, memory_cap: u64::MAX, step_cap: u64::MAX, byte_cap: u64::MAX, ..WriteWork::default() };
        let dressed = Dressed { bytes: styles(declared).into_bytes(), left: super::super::document::Left::default() };
        notes_tag(&declare(dressed, &doc, &Limits::default(), &mut work).unwrap().bytes)
    };
    let printer = "<draw:layer draw:name=\"Notes\" draw:display=\"printer\"/>";
    // The package says printer only, (false, true, false): page 1 is as declared, page 2 is shown too.
    let tag = declare_for(&[(false, true, false), (true, true, false)], printer);
    assert!(tag.contains("draw:display=\"always\""), "the second page's change: {tag}");
    // Both changed: the later page.
    let tag = declare_for(&[(true, false, false), (false, false, true)], printer);
    assert!(tag.contains("draw:display=\"none\"") && tag.contains("draw:protected=\"true\""), "the later page: {tag}");
    // None changed: the declaration as it was.
    let tag = declare_for(&[(false, true, false), (false, true, false)], printer);
    assert!(tag.contains("draw:display=\"printer\"") && !tag.contains("protected"), "{tag}");
    // Not declared: the first page's row.
    let tag = declare_for(&[(true, false, false), (false, true, true)], "");
    assert!(tag.contains("draw:display=\"screen\"") && !tag.contains("protected"), "the first page: {tag}");
}
