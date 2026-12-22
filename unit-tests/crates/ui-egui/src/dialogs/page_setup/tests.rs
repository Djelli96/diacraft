#[test]
fn a_background_name_avoids_a_pages_universal_name_too() {
    let mut session = diacraft_engine::Session::new();
    session.execute("file.new", &json!({})).unwrap();
    session
        .edit_if("test", |doc| {
            let page = std::sync::Arc::make_mut(doc.pages.get_mut(0).unwrap());
            page.name_u = Some(std::sync::Arc::from("Background-1"));
            Ok(((), true))
        })
        .unwrap();
    assert_eq!(background_name(session.document().unwrap()), "Background-2");
}
