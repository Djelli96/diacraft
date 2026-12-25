//! Notes of the flattening: a save note names a page by its place in the drawing, counted from 1.

use diacraft_container::zip::{ArchiveWriter, Method};
use serde_json::json;

use crate::Session;

const DRAWING: &str = "application/vnd.oasis.opendocument.graphics";
const NS: &str = concat!(
    r#"xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" "#,
    r#"xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" "#,
    r#"xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0""#
);

/// A two-page .odg package whose first page holds `shapes` and whose second page is empty, written by hand from the ODF standard.
fn two_pages(shapes: &str) -> Vec<u8> {
    let content = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><office:document-content {NS} office:version=\"1.3\"><office:automatic-styles><style:style style:name=\"gr1\" style:family=\"graphic\"><style:graphic-properties draw:fill=\"solid\" draw:fill-color=\"#3465a4\" draw:stroke=\"solid\" svg:stroke-color=\"#000000\"/></style:style></office:automatic-styles><office:body><office:drawing><draw:page draw:name=\"p1\" draw:master-page-name=\"Default\">{shapes}</draw:page><draw:page draw:name=\"p2\" draw:master-page-name=\"Default\"/></office:drawing></office:body></office:document-content>"
    );
    let styles = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><office:document-styles {NS} office:version=\"1.3\"><office:styles/><office:automatic-styles><style:page-layout style:name=\"PM1\"><style:page-layout-properties fo:page-width=\"21cm\" fo:page-height=\"29.7cm\" style:print-orientation=\"portrait\"/></style:page-layout></office:automatic-styles><office:master-styles><draw:layer-set><draw:layer draw:name=\"layout\"/></draw:layer-set><style:master-page style:name=\"Default\" style:page-layout-name=\"PM1\"/></office:master-styles></office:document-styles>"
    );
    let manifest = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><manifest:manifest xmlns:manifest=\"urn:oasis:names:tc:opendocument:xmlns:manifest:1.0\" manifest:version=\"1.3\"><manifest:file-entry manifest:full-path=\"/\" manifest:media-type=\"{DRAWING}\"/><manifest:file-entry manifest:full-path=\"content.xml\" manifest:media-type=\"text/xml\"/><manifest:file-entry manifest:full-path=\"styles.xml\" manifest:media-type=\"text/xml\"/></manifest:manifest>"
    );
    let mut w = ArchiveWriter::new();
    w.add("mimetype", DRAWING.as_bytes(), Method::Stored).unwrap();
    w.add("content.xml", content.as_bytes(), Method::Deflated).unwrap();
    w.add("styles.xml", styles.as_bytes(), Method::Deflated).unwrap();
    w.add("META-INF/manifest.xml", manifest.as_bytes(), Method::Deflated).unwrap();
    w.finish().unwrap()
}

/// A session that has opened `bytes` from a file of its own, and the folder to take away.
fn opened_with(bytes: &[u8]) -> (Session, std::path::PathBuf) {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!(
        "diacraft-engine-flatten-note-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("a.odg");
    std::fs::write(&path, bytes).unwrap();
    let mut s = Session::new();
    s.execute("file.open", &json!({ "path": path.to_str().unwrap() })).unwrap();
    (s, dir)
}

/// A save note names a page by its place in the drawing, counted from 1, even when an .odg read gives the first page the id 0.
#[test]
fn a_memberless_group_names_its_page_by_its_place_counted_from_one() {
    let shapes = r#"<draw:rect draw:style-name="gr1" svg:x="1cm" svg:y="1cm" svg:width="2cm" svg:height="1cm"><text:p>Label</text:p></draw:rect>"#;
    let (mut s, dir) = opened_with(&two_pages(shapes));
    let doc = s.document().unwrap();
    assert_eq!(doc.pages.iter().map(|page| page.id).collect::<Vec<_>>(), [0, 1], "an .odg read numbers its pages from 0");
    let id = doc.pages.get(0).unwrap().shapes.get(0).unwrap().id;
    s.execute("shape.convert_to_group", &json!({ "ids": [id] })).unwrap();
    let copy = dir.join("copy.odg");
    let saved = s.execute("file.save_as", &json!({ "path": copy })).unwrap();
    let said: Vec<String> = saved["warnings"].as_array().unwrap().iter().map(|w| w.as_str().unwrap().to_owned()).collect();
    let note = said.iter().find(|w| w.contains("group with no members was written as a plain shape")).unwrap_or_else(|| panic!("no note: {said:?}"));
    assert!(note.contains("on page 1)"), "{note}");
    assert!(!note.contains("on page 0"), "{note}");
    let _ = std::fs::remove_dir_all(dir);
}
