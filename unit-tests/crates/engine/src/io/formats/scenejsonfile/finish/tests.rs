use super::*;
#[test]
fn finish_respects_process_reservation() {
    let bytes = diacraft_testkit::scenejson::encoded(&[diacraft_testkit::scenejson::rect("a", 0., 0., 96., 48.)]);
    let mut read = diacraft_scenejson::read(&bytes, &Default::default()).unwrap();
    let model = diacraft_sheetxml::model::held_bytes_of([&read.doc], u64::MAX);
    let e = finish(&mut read.doc, &mut read.report, model).unwrap_err();
    assert_eq!(e.class, "scenejson_out_of_memory");
    assert!(e.words.contains("memory"));
}
#[test]
fn missing_font_notes_count_text_shapes_not_font_families() {
    use std::sync::Arc;
    let mut a = diacraft_testkit::scenejson::rect("a", 0., 0., 96., 96.);
    a["type"] = serde_json::json!("text");
    a["text"] = serde_json::json!("first");
    a["fontFamily"] = serde_json::json!(1);
    let mut z = a.clone();
    z["id"] = serde_json::json!("z");
    let mut r = diacraft_scenejson::read(&diacraft_testkit::scenejson::encoded(&[a, z]), &Default::default()).unwrap();
    let name = "DiaCraftTestUnavailableFamily918341";
    assert!(!diacraft_fonts::FontDb::bundled().has_family(name));
    Arc::make_mut(&mut r.doc.fonts).get_mut(0).unwrap().name_u = Arc::from(name);
    for i in 0..2 {
        let shape = Arc::make_mut(r.doc.pages.get_mut(0).unwrap()).shapes.get_mut(i).unwrap();
        let sheet = Arc::make_mut(&mut Arc::make_mut(shape).sheet);
        let section = sheet.sections.iter_mut().find(|s| s.name.as_str() == "Character").unwrap();
        let row = Arc::make_mut(Arc::make_mut(section).rows.get_mut(0).unwrap());
        row.cells.insert(diacraft_doc::CellName::new("Font"), diacraft_doc::Cell::constant(diacraft_doc::Value::from_text(name)));
    }
    finish(&mut r.doc, &mut r.report, u64::MAX).unwrap();
    assert_eq!(r.report.notes["scenejson_font_substituted"].count, 2);
}
