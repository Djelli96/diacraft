//! A part of a text is formatted on a shape that holds a row of its master as deleted (`Del`), as a shape with fewer formats than its master does in a file. The part gets a row of its own, numbered
//! after the deleted one, and the deleted one stays.

use std::collections::BTreeSet;

use diacraft_doc::{Document, Owner, RowKey, SectionKey, Shape, TextPart};
use diacraft_engine::Session;
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder};
use serde_json::json;

use crate::run;
use crate::support::native_common::Dir;

/// A drawing of one shape, whose master shows two words in two formats, on two paragraphs, and whose own words use one of each.
fn drawing() -> Vec<u8> {
    let card = concat!(
        r#"<Shape ID="5" Type="Shape"><Cell N="Width" V="2"/><Cell N="Height" V="1"/>"#,
        r#"<Section N="Character"><Row IX="0"><Cell N="Size" V="0.1"/></Row><Row IX="1"><Cell N="Size" V="0.2"/></Row></Section>"#,
        r#"<Section N="Paragraph"><Row IX="0"><Cell N="HorzAlign" V="0"/></Row><Row IX="1"><Cell N="HorzAlign" V="2"/></Row></Section>"#,
        "<Text><cp IX=\"0\"/><pp IX=\"0\"/>Role\n<cp IX=\"1\"/><pp IX=\"1\"/>Place</Text></Shape>",
    );
    let shape = concat!(
        r#"<Shape ID="1" Type="Shape" Master="1"><Cell N="PinX" V="4"/><Cell N="PinY" V="5"/>"#,
        r#"<Section N="Character"><Row IX="1" Del="1"/></Section><Section N="Paragraph"><Row IX="1" Del="1"/></Section>"#,
        "<Text><cp IX=\"0\"/><pp IX=\"0\"/>One\nTwo</Text></Shape>",
    );
    let page = PageSpec::new(1, "P").sheet(r#"<Cell N="PageWidth" V="11"/><Cell N="PageHeight" V="8.5"/>"#).shapes(shape);
    VsdxBuilder::new().master(MasterSpec::new(1, "Card").shapes(card)).page(page).build()
}

fn shape_of(d: &Document) -> &Shape {
    d.shape(&d.find_shape(Owner::Page(1), 1).unwrap()).unwrap()
}

/// The rows of `section` that the words of the shape name, and the ones that the shape holds deleted.
fn named_and_deleted(shape: &Shape, section: &str) -> (BTreeSet<u32>, BTreeSet<u32>) {
    let parts = shape.text.iter().flat_map(|text| &text.parts);
    let named = parts.filter_map(|part| match part {
        TextPart::Cp(ix) if section == "Character" => Some(*ix),
        TextPart::Pp(ix) if section == "Paragraph" => Some(*ix),
        _ => None,
    });
    let rows = shape.sheet.section(&SectionKey::new(section, None)).unwrap();
    let deleted = rows.rows.iter().filter(|row| row.del).filter_map(|row| if let Some(RowKey::Ix(ix)) = row.key(section) { Some(ix) } else { None });
    (named.collect(), deleted.collect())
}

#[test]
fn a_part_of_the_words_is_formatted_beside_a_deleted_row_of_the_master() {
    for (section, change) in [("Character", json!({"italic": true})), ("Paragraph", json!({"align": "right"}))] {
        let dir = Dir::new();
        let path = dir.write("card.vsdx", &drawing());
        let mut s = Session::isolated();
        run(&mut s, "file.open", json!({"path": path}));
        let mut asked = json!({"ids": [1], "page": 1, "start": 0, "end": 3});
        asked.as_object_mut().unwrap().extend(change.as_object().unwrap().clone());
        run(&mut s, "text.format", asked);
        let one = BTreeSet::from([1]);
        let (named, deleted) = named_and_deleted(shape_of(s.document().unwrap()), section);
        assert_eq!(
            (named.len(), named.contains(&1), &deleted),
            (2, false, &one),
            "{section}: the new row is numbered after the deleted one: {named:?}"
        );

        let saved = run(&mut s, "file.save", json!({}));
        assert_eq!(saved["checked"], json!({ "done": true, "classes": [], "as_values": false, "reason": null }), "{section}: {saved}");
        let file = diacraft_vsdx::read(&dir.read("card.vsdx"), &diacraft_vsdx::Limits::default()).unwrap().0;
        assert_eq!(named_and_deleted(shape_of(&file), section), (named, deleted), "{section}: the file holds the same rows");
    }
}
