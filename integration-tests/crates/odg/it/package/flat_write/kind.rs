    for asked in [None, Some(Variant::Template)] {
        let saved = write_with(
            &o.doc,
            Some(&OriginalPackage { bytes: &o.bytes, index: &o.index }),
            &WriteOptions { variant: asked, ..WriteOptions::default() },
        )
        .unwrap();
        assert_eq!((saved.edited, saved.bytes == o.bytes), (false, true), "{asked:?}");
    }
    let saved = save_as(&o.doc, &o.bytes, &o.index, Variant::Drawing).unwrap();
    assert!(!saved.edited, "a change of kind alone is no edit");
    assert_eq!(text_of(&saved.bytes), drawing.text());
    assert_eq!(sniff(&saved.bytes), Some(Variant::Drawing));
    second_save_is_no_edit_as(&o.doc, &saved, Variant::Drawing);
    let o = open_bytes(drawing.bytes());
    let saved = save_as(&o.doc, &o.bytes, &o.index, Variant::Template).unwrap();
    assert_eq!(text_of(&saved.bytes), template.text());
    assert_eq!(sniff(&saved.bytes), Some(Variant::Template));
    let mut o = open_bytes(template.bytes());
    move_by(&mut o.doc, 0, 2, 1.0, 0.0);
    let as_template = save(&o.doc, &o.bytes, &o.index).unwrap();
    assert_eq!(sniff(&as_template.bytes), Some(Variant::Template));
    let as_drawing = save_as(&o.doc, &o.bytes, &o.index, Variant::Drawing).unwrap();
    assert!(as_drawing.edited && sniff(&as_drawing.bytes) == Some(Variant::Drawing));
    assert_eq!(
        text_of(&as_drawing.bytes).replace(&format!("office:mimetype=\"{MIME}\""), &format!("office:mimetype=\"{MIME}-template\"")),
        text_of(&as_template.bytes)
    );
    second_save_is_no_edit_as(&o.doc, &as_drawing, Variant::Drawing);
    for (what, root) in [
        ("no media type", drawing.root.replace(&format!(" office:mimetype=\"{MIME}\""), "")),
        ("a flat-xml media type", drawing.root.replace(MIME, &format!("{MIME}-flat-xml"))),
    ] {
        let mut odd = drawing.clone();
        odd.root = root;
        let o = open_bytes(odd.bytes());
        for asked in [Variant::Drawing, Variant::Template] {
            let saved = save_as(&o.doc, &o.bytes, &o.index, asked).unwrap();
            assert!(!saved.edited, "{what}");
            assert_eq!(sniff(&saved.bytes), Some(asked), "{what}: asking states the kind");
            assert_eq!(read(&saved.bytes, &Limits::default()).unwrap().1.warned("mimetype_irregular"), 0, "{what}");
        }
        // Not asked: the file as it is.
        assert_eq!(save(&o.doc, &o.bytes, &o.index).unwrap().bytes, o.bytes, "{what}");
    }
    let o = open_bytes(own);
    let saved = save_as(&o.doc, &o.bytes, &o.index, Variant::Template).unwrap();
    assert!(text_of(&saved.bytes).contains(&format!("o:mimetype=\"{MIME}-template\"")), "{}", text_of(&saved.bytes));
    assert_eq!(sniff(&saved.bytes), Some(Variant::Template));
    let o = open_bytes(default);
    let saved = save_as(&o.doc, &o.bytes, &o.index, Variant::Template).unwrap();
    assert_eq!(sniff(&saved.bytes), Some(Variant::Template));
        .into_iter()
        .collect::<Vec<u8>>();
    let none = text_of(&none).replace("<office:", "<").replace("</office:", "</").into_bytes();
    if let Ok(o) = std::panic::catch_unwind(|| open_bytes(none)) {
        let err = save_as(&o.doc, &o.bytes, &o.index, Variant::Template).expect_err("no prefix to write the attribute under");
        assert_eq!(err.class(), "write_media_type");
    }
    let mut flat = drawing.clone();
    flat.meta = String::new();
    let text = flat.text().replacen(&flat.root, &root, 1).replace("</office:document>", close);
    text.into_bytes()
