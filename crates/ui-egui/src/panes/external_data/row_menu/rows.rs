    let data_graphic_fields = Row {
        label: "Data Graphic Fields",
        name: "externaldata.rowmenu.data_graphic_fields".to_owned(),
        trail: Trail::None,
        ticked: Some(facts.data_graphic_fields_shown),
        enabled: facts.data_graphic_fields,
        why: None,
    };
        chosen = Some(Choice::DataGraphicFields(!facts.data_graphic_fields_shown));
    }
            chosen = Some(choice);
        }
    }
    let list = Row {
        label: "Linked Shapes",
        name: "externaldata.rowmenu.linked_shapes".to_owned(),
        trail: Trail::Opens,
        ticked: None,
        enabled: facts.linked_shapes,
        why: None,
    };
    if facts.linked_shapes {
        SubMenu::new().config(list_config()).show(ui, &list, |ui| {
        });
    }
    let why = (!facts.link_data).then_some("Link Data needs a data set and a shape on the page.");
    for (slug, label, verdict, choice) in [
        ("refresh", "Refresh Data...", &facts.refresh, Choice::RefreshData),
        ("configure_refresh", "Configure Refresh...", &facts.configure_refresh, Choice::ConfigureRefresh),
    ] {
        chosen = Some(Choice::ColumnSettings);
    }
    let arrange = Row {
        label: "Arrange by",
        name: "externaldata.rowmenu.arrange_by".to_owned(),
        trail: Trail::Opens,
        ticked: None,
        enabled: facts.arrange_by,
        why: None,
    };
    if facts.arrange_by {
        SubMenu::new().config(list_config()).show(ui, &arrange, |ui| {
        });
    }
    let source = Row {
        label: "Data Source",
        name: "externaldata.rowmenu.data_source".to_owned(),
        trail: Trail::Opens,
        ticked: None,
        enabled: true,
        why: None,
    };
