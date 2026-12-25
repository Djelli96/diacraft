//! The look of a new shape's text in a save into the file: the automatic styles it takes, what the second pass costs, and that no look refuses a
//! save.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Row, Section, Shape, Text, TextPart, Value};
use diacraft_odg::Written;

use crate::support::drawing::Drawing;
use crate::write::plan::write_core::{Open, open, open_bytes, part, real};
use crate::write::shapes::write_new::{push_shape, rectangle};

const BOLD: &str = "fo:font-weight=\"bold\"";

/// The new shape `id` whose words are on the rows `Character` 0 and `Paragraph` 0 of these cells.
fn worded(id: u32, words: &str, run: &[(&str, Value)], paragraph: &[(&str, Value)]) -> Shape {
    let mut shape = rectangle(id, &format!("n{id}"), (2.0, 2.0, 3.0, 2.0));
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (name, cells) in [("Character", run), ("Paragraph", paragraph)] {
        if cells.is_empty() {
            continue;
        }
        let cells = cells.iter().map(|(cell, value)| (CellName::new(cell), Cell::constant(value.clone()))).collect();
        let mut section = Section::new(name, None);
        section.rows.push(Arc::new(Row { ix: Some(0), cells, ..Row::default() }));
        sheet.sections.push(Arc::new(section));
    }
    shape.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(words))], ..Text::default() }));
    shape
}

fn number(value: f64) -> Value {
    Value::from_number(value).unwrap()
}

/// A drawing of one empty page, with `shapes` added and saved.
fn saved(shapes: impl IntoIterator<Item = Shape>) -> (Open, Written) {
    let mut o = open(&Drawing::a4().page(""));
    for shape in shapes {
        push_shape(&mut o.doc, shape);
    }
    let written = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("not saved: {e}"));
    (o, written)
}

fn row_cell(o: &Open, at: usize, section: &str, cell: &str) -> Option<Value> {
    let shape = o.doc.pages.get(0).unwrap().shapes.get(at).unwrap();
    let section = shape.sheet.sections.iter().find(|s| s.name.as_str() == section)?;
    section.rows.iter().next()?.cells.get(cell)?.value.clone()
}

/// Three hundred shapes of one look name one style of a run and one of a paragraph, and the save reads what it made once. Another of the look, added to the file, names the same.
#[test]
fn shapes_of_one_look_share_its_styles_and_a_save_makes_one_second_pass() {
    let bold = |id: u32| worded(id, "words", &[("Style", number(1.0))], &[("HorzAlign", number(2.0))]);
    let (_, written) = saved((1..=300).map(bold));
    let content = part(&written.bytes, "content.xml");
    let styles = |content: &str| (content.matches(BOLD).count(), content.matches("fo:text-align=\"right\"").count());
    assert_eq!(styles(&content), (1, 1), "one style for each look");
    assert_eq!(content.matches(">words</text:span>").count(), 300);
    assert_eq!(written.work.format_reads, 1, "one read for the save, however many shapes ask");
    assert_eq!(content.matches("diacraft:fp-format=").count(), 300, "and each is stamped by the look written");
    let mut o = open_bytes(written.bytes);
    push_shape(&mut o.doc, bold(301));
    let again = real(&o.doc, &o.bytes, &o.index).unwrap();
    let content = part(&again.bytes, "content.xml");
    assert_eq!(styles(&content), (1, 1), "the file's own styles say it");
    assert_eq!(content.matches(">words</text:span>").count(), 301);
}

/// A text of characters alone is written as it was, and asks for no second pass.
#[test]
fn a_new_text_of_characters_alone_costs_no_second_pass() {
    let (_, written) = saved([worded(1, "words\nand more", &[], &[])]);
    let content = part(&written.bytes, "content.xml");
    assert_eq!(written.work.format_reads, 0);
    assert!(content.contains("<text:p>words</text:p><text:p>and more</text:p>"), "{content}");
    assert!(!content.contains("diacraft:text") && !content.contains("fp-format"), "{content}");
}

/// A length past what a file holds, a face with no name and a colour that is none refuse no save: the rest of the look is in the markup, and the cells ride in DiaCraft's data.
#[test]
fn a_look_no_attribute_can_say_refuses_no_save() {
    let run = [("Style", number(1.0)), ("Font", Value::from_text(" ")), ("Color", Value::from_text("no colour")), ("Letterspace", number(1.0e300))];
    let paragraph = [
        ("HorzAlign", number(2.0)),
        ("IndLeft", number(1.0e300)),
        ("Bullet", number(1.0)),
        ("BulletFont", Value::from_text("\"\"")),
        ("BulletFontSize", number(1.0e300)),
    ];
    let (_, written) = saved([worded(1, "words", &run, &paragraph)]);
    let content = part(&written.bytes, "content.xml");
    assert!(content.contains(BOLD) && content.contains("fo:text-align=\"right\"") && content.contains("<text:list "), "{content}");
    let back = open_bytes(written.bytes);
    for (cell, value) in run {
        assert_eq!(row_cell(&back, 0, "Character", cell), Some(value), "{cell}");
    }
    for (cell, value) in paragraph {
        assert_eq!(row_cell(&back, 0, "Paragraph", cell), Some(value), "{cell}");
    }
}

/// A text of two looks that is too long for DiaCraft's data is left to the markup, which says each look, and the save says so once.
#[test]
fn a_new_text_too_long_for_the_data_is_saved_with_its_looks() {
    let mut shape = worded(1, "", &[("Style", number(2.0))], &[]);
    let sheet = Arc::make_mut(&mut shape.sheet);
    let section = sheet.sections.iter_mut().find(|s| s.name.as_str() == "Character").map(Arc::make_mut).unwrap();
    let cells = [(CellName::new("Style"), Cell::constant(number(1.0)))].into_iter().collect();
    section.rows.push(Arc::new(Row { ix: Some(1), cells, ..Row::default() }));
    let parts = vec![TextPart::Chars(Arc::from("word ".repeat(120_000))), TextPart::Cp(1), TextPart::Chars(Arc::from("the end"))];
    shape.text = Some(Arc::new(Text { parts, ..Text::default() }));
    let (_, written) = saved([shape]);
    assert_eq!(written.notes.iter().map(diacraft_odg::SaveNote::class).collect::<Vec<_>>(), ["long_text"]);
    let content = part(&written.bytes, "content.xml");
    assert!(content.contains(">the end</text:span>") && content.contains(BOLD) && content.contains("fo:font-style=\"italic\""));
    assert!(!content.contains("diacraft:text="), "the data has none of it");
}

/// A file with no automatic styles that declares its faces takes a new shape whose words name another face.
#[test]
fn a_face_is_declared_in_a_part_that_has_no_automatic_styles_yet() {
    let o = open(&Drawing::a4().page(""));
    let bare = crate::ext::carry::repack(&o.bytes, "content.xml", |content| {
        let from = content.find("<office:automatic-styles").expect("the part has automatic styles");
        let end = content[from..].find("</office:automatic-styles>").map(|at| from + at + "</office:automatic-styles>".len());
        let end = end.unwrap_or_else(|| from + content[from..].find("/>").unwrap() + 2);
        let faces = if content.contains("<office:font-face-decls") { "" } else { "<office:font-face-decls/>" };
        format!("{}{faces}{}", &content[..from], &content[end..])
    });
    let mut o = open_bytes(bare);
    push_shape(&mut o.doc, worded(1, "words", &[("Font", Value::from_text("Some Face"))], &[]));
    let written = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("not saved: {e}"));
    let content = part(&written.bytes, "content.xml");
    assert!(content.contains("svg:font-family=\"'Some Face'\"") && content.contains("style:font-name=\"Some Face\""), "{content}");
    assert_eq!(row_cell(&open_bytes(written.bytes), 0, "Character", "Font"), Some(Value::from_text("Some Face")));
}
