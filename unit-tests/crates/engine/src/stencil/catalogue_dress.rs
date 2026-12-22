    let property = shape.sheet.sections.iter().find(|s| s.name.as_str() == "Property").expect("Shape Data");
    let rows: Vec<(&str, String, String, String, Option<&str>)> = property
        .rows
        .iter()
        .map(|r| {
            let text = |n: &str| {
                r.cells.get(&diacraft_doc::CellName::new(n)).and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned()).unwrap_or_default()
            };
            let unit = r.cells.get(&diacraft_doc::CellName::new("Value")).and_then(|c| c.unit.as_deref());
            (r.name.as_deref().unwrap(), text("Type"), text("Value"), text("Format"), unit)
        })
        .collect();
    assert_eq!(
        rows,
        [
            ("Name", "0".into(), "Name".into(), String::new(), Some("STR")),
            ("Kind", "1".into(), "Box".into(), "Box;Ring".into(), Some("STR")),
            ("Abstract", "3".into(), "0".into(), String::new(), Some("BOOL")),
            ("Count", "2".into(), "3".into(), String::new(), None),
        ]
    );
    let sort_keys: Vec<String> =
        property.rows.iter().map(|r| r.cells[&diacraft_doc::CellName::new("SortKey")].value.as_ref().unwrap().text().to_owned()).collect();
    assert_eq!(sort_keys, ["0001", "0002", "0003", "0004"]);
    assert_eq!(property.rows[0].cells[&diacraft_doc::CellName::new("Prompt")].value.as_ref().unwrap().text(), "The name");
    let fields = shape.sheet.sections.iter().find(|s| s.name.as_str() == "Field").expect("Field section");
    let shown: Vec<(String, String)> = fields
        .rows
        .iter()
        .map(|r| {
            let c = &r.cells[&diacraft_doc::CellName::new("Value")];
            (
                match &c.formula {
                    FormulaSlot::Local(f) => f.source.to_string(),
                    _ => String::new(),
                },
                c.value.as_ref().unwrap().text().to_owned(),
            )
        })
        .collect();
    assert_eq!(shown, [("Prop.Name".into(), "Name".into()), ("Prop.Kind".into(), "Box".into())]);
    let chars = shape.sheet.sections.iter().find(|s| s.name.as_str() == "Character").expect("Character section");
    assert_eq!(chars.rows.len(), 2);
    let num =
        |r: &std::sync::Arc<diacraft_doc::Row>, n: &str| r.cells[&diacraft_doc::CellName::new(n)].value.as_ref().and_then(|v| v.number()).unwrap();
    assert!((num(&chars.rows[0], "Size") - 11.0 / 72.0).abs() < 1e-9 && num(&chars.rows[0], "Style") == 1.0);
    assert!((num(&chars.rows[1], "Size") - 8.0 / 72.0).abs() < 1e-9);
    assert!(chars.rows[1].cells[&diacraft_doc::CellName::new("Color")].value.is_some(), "the colour formula is settled");
    assert!(!chars.rows[0].cells.contains_key(&diacraft_doc::CellName::new("Color")), "no colour formula: the style's");
    let user = shape.sheet.sections.iter().find(|s| s.name.as_str() == "User").expect("User section");
    let named: Vec<&str> = user.rows.iter().filter_map(|r| r.name.as_deref()).collect();
    assert_eq!(
        named,
        [
            "msvStructureType",
            "DiaCraftContainerHeading",
            "DiaCraftContainerMargin",
            "DiaCraftContainerResize",
            "DiaCraftContainerLock",
            "DiaCraftTest"
        ]
    );
    let user_value = |n: &str| {
        user.rows.iter().find(|r| r.name.as_deref() == Some(n)).unwrap().cells[&diacraft_doc::CellName::new("Value")]
            .value
            .as_ref()
            .unwrap()
            .text()
            .to_owned()
    };
    assert_eq!(
        (user_value("msvStructureType").as_str(), user_value("DiaCraftContainerHeading").as_str(), user_value("DiaCraftTest").as_str()),
        ("Container", "3", "Marker")
    );
    assert!((user_value("DiaCraftContainerMargin").parse::<f64>().unwrap() - 0.3).abs() < 1e-9);
    let text = shape.text.as_ref().expect("the master has a text");
    let master_text = shown_text(text);
    assert_eq!(master_text, "Name\nBox");
    let instance = doc.shape(&doc.find_shape(Owner::Page(page), id).unwrap()).unwrap().clone();
    assert_eq!(shown_text(instance.text.as_ref().expect("an own text")), "Name\nBox");
