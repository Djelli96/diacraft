//! The first text of a shape whose element in the `.odg` file holds no paragraph, as other programs write a shape with no text: a save puts it where the element's content model has it.

use diacraft_doc::TextPart;
use diacraft_engine::Session;
use serde_json::json;

use crate::run;
use crate::support::odg_build::{Dir, Drawing, content_of, id_of, open_bytes_in, read_back};

/// The attributes of a shape's frame.
const FRAME: &str = r#"draw:style-name="gr1" draw:name="R" svg:x="1cm" svg:y="1cm" svg:width="4cm" svg:height="2cm""#;

fn opened(dir: &Dir, shapes: &str) -> Session {
    open_bytes_in(dir, "a.odg", &Drawing::new().page(shapes).bytes())
}

/// The content part of the drawing after `text` is typed on the shape `R` and the drawing is saved, checked to read back as that text.
fn saved_with(shapes: &str, text: &str) -> String {
    let dir = Dir::new();
    let mut s = opened(&dir, shapes);
    let id = id_of(s.document().unwrap(), 0, "R");
    run(&mut s, "shape.set_text", json!({ "id": id, "text": text }));
    let said = s.execute("file.save", &json!({}));
    assert!(said.is_ok(), "the save of a typed text: {}", said.unwrap_err());
    let bytes = dir.read("a.odg");
    assert_eq!(text_of(&bytes), text);
    content_of(&bytes)
}

/// The characters of the shape `R` as a drawing is read.
fn text_of(bytes: &[u8]) -> String {
    let (doc, _) = read_back(bytes);
    let shape = doc.pages.iter().flat_map(|page| page.shapes.iter()).find(|s| s.name_u.as_deref() == Some("R")).expect("the shape");
    let parts = shape.text.iter().flat_map(|text| &text.parts);
    parts.filter_map(|part| if let TextPart::Chars(chars) = part { Some(chars.to_string()) } else { None }).collect()
}

/// Where each of `marks` stands in `content`, in the order given: each is there once, and after the one before it.
fn in_order(content: &str, marks: &[&str]) {
    let places: Vec<usize> = marks.iter().map(|mark| content.find(mark).unwrap_or_else(|| panic!("{mark} in {content}"))).collect();
    assert!(places.is_sorted(), "{marks:?} stand at {places:?} in {content}");
    assert!(marks.iter().all(|mark| content.matches(mark).count() == 1), "{marks:?} each once in {content}");
}

/// Text typed on a shape whose element holds no paragraph, as other programs write one with no text, is saved into the file.
#[test]
fn a_text_typed_on_a_shape_with_no_paragraph_in_the_file_is_saved() {
    let dir = Dir::new();
    let mut s = opened(&dir, r#"<draw:rect draw:style-name="gr1" draw:name="R" svg:x="1cm" svg:y="1cm" svg:width="4cm" svg:height="2cm"/>"#);
    let id = id_of(s.document().unwrap(), 0, "R");
    run(&mut s, "shape.set_text", json!({ "id": id, "text": "typed" }));
    let said = s.execute("file.save", &json!({}));
    assert!(said.is_ok(), "the save of a typed text: {}", said.unwrap_err());
    assert!(content_of(&dir.read("a.odg")).contains("typed</text:p>"));
}

#[test]
fn each_paragraph_typed_on_a_shape_with_no_paragraph_is_saved() {
    let content = saved_with(&format!("<draw:rect {FRAME}/>"), "one\ntwo");
    in_order(&content, &["<draw:rect", "one</text:p>", "two</text:p>", "</draw:rect>"]);
}

/// The text comes after the title and before the outline of a custom shape, as the schema has them.
#[test]
fn the_first_text_of_a_custom_shape_stands_before_its_outline() {
    let outline =
        r#"<draw:enhanced-geometry svg:viewBox="0 0 100 100" draw:type="non-primitive" draw:enhanced-path="M 0 0 L 100 0 100 100 0 100 Z N"/>"#;
    let content = saved_with(&format!("<draw:custom-shape {FRAME}>{outline}</draw:custom-shape>"), "typed");
    in_order(&content, &["<draw:custom-shape", "typed</text:p>", "<draw:enhanced-geometry", "</draw:custom-shape>"]);
    let content = saved_with(&format!("<draw:custom-shape {FRAME}><svg:title>T</svg:title>{outline}</draw:custom-shape>"), "typed");
    in_order(&content, &["<svg:title>T", "typed</text:p>", "<draw:enhanced-geometry"]);
}

#[test]
fn the_first_text_of_a_text_box_stands_in_the_box() {
    for text_box in ["<draw:text-box/>", "<draw:text-box></draw:text-box>"] {
        let content = saved_with(&format!("<draw:frame {FRAME}>{text_box}</draw:frame>"), "typed");
        in_order(&content, &["<draw:frame", "<draw:text-box>", "typed</text:p>", "</draw:text-box>", "</draw:frame>"]);
    }
}

/// An element with no content at all is given its title and its text by one save, in the order the schema has them.
#[test]
fn a_title_and_a_text_given_to_one_empty_element_are_both_saved() {
    let dir = Dir::new();
    let mut s = opened(&dir, &format!("<draw:rect {FRAME}/>"));
    let id = id_of(s.document().unwrap(), 0, "R");
    run(&mut s, "shape.set_text", json!({ "id": id, "text": "typed" }));
    run(&mut s, "shape.alt_text", json!({ "id": id, "title": "Pump" }));
    let said = s.execute("file.save", &json!({}));
    assert!(said.is_ok(), "the save: {}", said.unwrap_err());
    let bytes = dir.read("a.odg");
    in_order(&content_of(&bytes), &["<draw:rect", "<svg:title>Pump", "typed</text:p>", "</draw:rect>"]);
    assert_eq!(text_of(&bytes), "typed");
}

/// A circle written empty that one save stretches and gives its first text is written as an ellipse: the end tag has the name of the start tag, and the text stands between them.
#[test]
fn an_empty_circle_stretched_and_given_a_text_is_read_again_with_both() {
    let dir = Dir::new();
    let circle = r#"<draw:circle draw:style-name="gr1" draw:name="R" svg:x="1cm" svg:y="1cm" svg:width="4cm" svg:height="4cm"/>"#;
    let mut s = opened(&dir, circle);
    let id = id_of(s.document().unwrap(), 0, "R");
    run(&mut s, "sheet.set_cell", json!({ "id": id, "cell": "Width", "formula": "8 cm" }));
    run(&mut s, "shape.set_text", json!({ "id": id, "text": "typed" }));
    run(&mut s, "shape.alt_text", json!({ "id": id, "title": "Pump" }));
    let said = s.execute("file.save", &json!({}));
    assert!(said.is_ok(), "the save: {}", said.unwrap_err());
    let bytes = dir.read("a.odg");
    in_order(&content_of(&bytes), &["<draw:ellipse", "<svg:title>Pump", "typed</text:p>", "</draw:ellipse>"]);
    assert_eq!(text_of(&bytes), "typed");
}

/// The text of such a shape is edited and taken away again as any other is.
#[test]
fn the_first_text_of_a_shape_is_edited_by_the_next_save() {
    let dir = Dir::new();
    let mut s = opened(&dir, &format!("<draw:ellipse {FRAME}/>"));
    let id = id_of(s.document().unwrap(), 0, "R");
    for text in ["typed", "typed and more\nof it", ""] {
        run(&mut s, "shape.set_text", json!({ "id": id, "text": text }));
        let said = s.execute("file.save", &json!({}));
        assert!(said.is_ok(), "the save of {text:?}: {}", said.unwrap_err());
        assert_eq!(text_of(&dir.read("a.odg")), text);
    }
}
