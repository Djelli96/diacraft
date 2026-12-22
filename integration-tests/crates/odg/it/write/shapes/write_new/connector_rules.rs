    let mut doc = base.doc.clone();
    let mut shape = connector(id, (10.0, PAGE_HEIGHT_CM - 4.0, 5.0, PAGE_HEIGHT_CM - 4.25));
    mutate(&mut shape);
    push_shape(&mut doc, shape);
    real(&doc, &base.bytes, &base.index)
        Err(WriteError::Unsupported(what)) => assert!(what.contains(words), "{what}"),
        other => panic!("expected a refusal of {words}: {other:?}"),
    assert!(part(&saved.bytes, "content.xml").contains(" diacraft:version=\"1\""));
    let back = open_bytes(saved.bytes);
    let read = back.doc.pages.get(0).unwrap().shapes.get(1).unwrap().clone();
    check(&read);
        &|s| {
            Arc::make_mut(&mut s.sheet).cells.insert(CellName::new("LayerMember"), cell(None, 0.0, None));
        },
        &|r| assert!(r.sheet.cell("LayerMember").is_some()),
    );
    let words = |s: &mut Shape| {
        s.text = Some(Arc::new(diacraft_doc::Text { parts: vec![diacraft_doc::TextPart::Chars(Arc::from("x"))], ..Default::default() }))
    };
    assert!(part(&saved.bytes, "content.xml").contains("<text:p>x</text:p>"));
    let back = open_bytes(saved.bytes);
    assert_eq!(back.doc.pages.get(0).unwrap().shapes.get(1).unwrap().text.as_ref().map(|t| t.parts.len()), Some(1));
    carried(
        &|s| {
            Arc::make_mut(&mut s.sheet).sections.push(Arc::new(Section::new("Control", None)));
        },
        &|r| assert!(r.sheet.section(&diacraft_doc::SectionKey::new("Control", None)).is_some()),
    );
    carried(
        &|s| {
            let mut other = Row { name: Some(Arc::from("Other")), ..Row::default() };
            other.cells.insert(CellName::new("Value"), cell(None, 1.0, None));
            let sheet = Arc::make_mut(&mut s.sheet);
            let user = sheet.sections.iter_mut().find(|x| x.name.as_str() == "User").unwrap();
            Arc::make_mut(user).rows.push(Arc::new(other));
        },
        &|r| {
            let user = r.sheet.section(&diacraft_doc::SectionKey::new("User", None)).unwrap();
            assert!(user.rows.iter().any(|row| row.name.as_deref() == Some("Other")));
        },
    );
        &|s| {
            Arc::make_mut(&mut s.sheet).cells.insert(CellName::new("ShapeRouteStyle"), cell(None, 3.0, None));
        },
        &|r| {
            let number = |name: &str| r.sheet.cell(name).and_then(|c| c.value.as_ref()?.number());
            assert_eq!((number("ShapeRouteStyle"), number("ConLineRouteExt")), (Some(3.0), Some(1.0)));
        },
    );
    for gone in ["ShapeRouteStyle", "ConLineRouteExt"] {
        carried(
            &|s| {
                Arc::make_mut(&mut s.sheet).cells.remove(gone);
            },
            &|r| {
                assert!(r.sheet.cell(gone).is_none(), "{gone} is gone, as the drawing had it");
                let other = if gone == "ShapeRouteStyle" { "ConLineRouteExt" } else { "ShapeRouteStyle" };
                assert!(r.sheet.cell(other).is_some(), "{other} stays");
            },
        );
    }
        let links = &mut Arc::make_mut(&mut s.sheet).links;
        (links.line, links.fill, links.text) = (Some(0), Some(0), Some(0));
    })
    .unwrap();
    assert!(text_of(&part(&saved.bytes, "content.xml"), "connector").contains("<draw:connector "));
    for (route, ext, written) in [(2.0, 1.0, "line"), (1.0, 2.0, "curve")] {
            let cells = &mut Arc::make_mut(&mut s.sheet).cells;
            cells.insert(CellName::new("ShapeRouteStyle"), cell(None, route, None));
            cells.insert(CellName::new("ConLineRouteExt"), cell(None, ext, None));
        })
        .unwrap();
        let connector = text_of(&part(&saved.bytes, "content.xml"), "connector");
        assert!(connector.contains(&format!(" draw:type=\"{written}\"")), "{connector}");
    }
