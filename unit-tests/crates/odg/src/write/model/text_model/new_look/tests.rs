use std::sync::Arc;

use diacraft_doc::{Cell, CellName, OdfParagraph, OdfRun, RawNode, Section, Text, Value};

use super::*;

/// A shape whose text is a field on each of the formulas, each showing `shown`.
fn fields(formulas: &[(&str, &str)]) -> Shape {
    let mut shape = Shape::new(1);
    let mut section = Section::new("Field", None);
    let mut parts = Vec::new();
    for (ix, (formula, shown)) in (0u32..).zip(formulas) {
        let mut row = Row { ix: Some(ix), ..Row::default() };
        row.cells.insert(CellName::new("Value"), Cell::with_formula(formula, Some(Value::from_text(shown))));
        section.rows.push(Arc::new(row));
        parts.push(TextPart::Fld { ix, text: Arc::from(*shown) });
    }
    Arc::make_mut(&mut shape.sheet).sections.push(Arc::new(section));
    shape.text = Some(Arc::new(Text { parts, ..Text::default() }));
    shape
}

#[test]
fn a_page_number_a_page_count_and_a_file_name_have_an_element_and_a_date_and_another_formula_have_none() {
    assert_eq!(fields_without_element(&fields(&[("PAGENUMBER()", "1"), ("PAGECOUNT()", "3"), ("FILENAME()", "a.odg")])), 0);
    assert_eq!(fields_without_element(&fields(&[("NOW()", "12/23/2026"), ("Width*2", "4 in"), ("PAGENUMBER()", "1")])), 2);
}

#[test]
fn a_field_that_shows_nothing_or_white_space_at_an_end_is_its_characters() {
    assert_eq!(fields_without_element(&fields(&[("PAGENUMBER()", ""), ("FILENAME()", "a.odg ")])), 2);
    assert_eq!(fields_without_element(&Shape::new(1)), 0);
}

#[test]
fn a_text_holds_markup_when_a_run_is_a_link_or_a_part_is_a_mark() {
    let el = RawElement { name: Arc::from("text:a"), attrs: RawAttrs::new(), children: Vec::new() };
    let text = |parts: Vec<TextPart>, element: Option<RawElement>| {
        let mut text = Text { parts, ..Text::default() };
        let runs = vec![OdfRun { element: element.map(Arc::new), ..OdfRun::default() }];
        text.ext.make_mut().odf.paragraphs = vec![OdfParagraph { runs, ..OdfParagraph::default() }];
        let mut shape = Shape::new(1);
        shape.text = Some(Arc::new(text));
        shape
    };
    assert!(holds_text_markup(&text(Vec::new(), Some(el.clone()))));
    assert!(holds_text_markup(&text(vec![TextPart::OdfRaw(Box::new(RawNode::Element(el)))], None)));
    assert!(!holds_text_markup(&text(vec![TextPart::Chars(Arc::from("words"))], None)) && !holds_text_markup(&Shape::new(1)));
}
