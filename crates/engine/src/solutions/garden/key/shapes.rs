fn constant(text: &str) -> Cell {
    Cell::constant(Value::from_text(text))
}

fn plain(n: f64) -> Cell {
    constant(&number_text(n))
}

fn text_cell(text: &str) -> Cell {
    constant(text).with_unit("STR")
}

/// The white box with a line round it that covers the whole key.
    let mut own = art::placed_cells((size.0 * 0.5, size.1 * 0.5), size);
    own.extend([
        ("FillPattern", plain(1.0)),
        ("FillForegnd", constant("#ffffff")),
        ("LinePattern", plain(1.0)),
        ("LineColor", constant("#404040")),
        ("LineWeight", art::points(0.75)),
    ]);
    art::shape(id, own, vec![art::rectangle(size, false, false)], None)
}

/// The cells of a text box of the key: no fill, no line, the words in the middle of its height, and locked against typing. It holds a rectangle that draws nothing, so that
/// the `.odg` writer has a box for other programs.
fn text_box(centre: (f64, f64), size: (f64, f64), align: f64) -> (Vec<(&'static str, Cell)>, Vec<Arc<Section>>) {
    let mut own = art::placed_cells(centre, size);
    own.extend([
        ("FillPattern", plain(0.0)),
        ("LinePattern", plain(0.0)),
        ("VerticalAlign", plain(1.0)),
        ("LeftMargin", length(0.02)),
        ("RightMargin", length(0.02)),
        ("TopMargin", length(0.0)),
        ("BottomMargin", length(0.0)),
        ("LockTextEdit", plain(1.0)),
    ]);
    let mut paragraph = Section::new("Paragraph", None);
    paragraph.append_row(ix_row(0, vec![("HorzAlign", plain(align))]));
    (own, vec![art::rectangle(size, true, true), Arc::new(paragraph)])
}

fn ix_row(ix: u32, cells: Vec<(&str, Cell)>) -> Arc<Row> {
    Arc::new(Row { ix: Some(ix), cells: cells_of(cells.into_iter().map(|(n, c)| (CellName::new(n), c))), ..Row::default() })
}

/// The text of a variety's entry: its name in bold in its tint, and the lines under it.
    let (cells, mut sections) = text_box(centre, size, 0.0);
    let mut character = Section::new("Character", None);
    character.append_row(ix_row(0, vec![("Size", art::points(NAME_PT)), ("Style", plain(1.0)), ("Color", constant(&entry.tint))]));
    character.append_row(ix_row(1, vec![("Size", art::points(BODY_PT)), ("Style", plain(0.0)), ("Color", constant("#000000"))]));
    sections.push(Arc::new(character));
    let parts = vec![
        TextPart::Cp(0),
        TextPart::Pp(0),
        TextPart::Chars(Arc::from(format!("{}\n", entry.name))),
        TextPart::Cp(1),
        TextPart::Chars(Arc::from(entry.lines.join("\n"))),
    ];
    art::shape(id, cells, sections, Some(parts))
}

/// A line of the key's own words ("and 6 more"), centred.
    let (cells, mut sections) = text_box(centre, size, 1.0);
    let mut character = Section::new("Character", None);
    character.append_row(ix_row(0, vec![("Size", art::points(BODY_PT)), ("Style", plain(0.0)), ("Color", constant("#000000"))]));
    sections.push(Arc::new(character));
    art::shape(id, cells, sections, Some(vec![TextPart::Chars(Arc::from(words))]))
}

    let share = |formula: &str, n: f64| Cell::with_formula(formula, Some(Value::from_text(&number_text(n)))).with_unit("IN");
    let cells: Vec<(&str, Cell)> = vec![
        ("PinX", length(pin.0)),
        ("PinY", length(pin.1)),
        ("Width", length(w)),
        ("Height", length(h)),
        ("LocPinX", share("Width*0.5", w * 0.5)),
        ("LocPinY", length(h)),
        ("LockRotate", plain(1.0)),
        ("LockTextEdit", plain(1.0)),
        ("FillPattern", plain(0.0)),
        ("LinePattern", plain(0.0)),
        ("ShdwPattern", plain(0.0)),
    ];
    let mut user = Section::new("User", None);
    user.append_row(Arc::new(Row {
        name: Some(Arc::from(PART_ROW)),
        cells: cells_of([(CellName::new("Value"), text_cell(PART_WORD))]),
        ..Row::default()
    }));
    let names: Vec<&str> = dates::LANGUAGES.iter().map(|(name, ..)| *name).collect();
    let mut data = Section::new("Property", None);
    data.append_row(Arc::new(Row {
        name: Some(Arc::from(LANGUAGE_ROW)),
        cells: cells_of(
            [
                ("Label", text_cell("Language")),
                ("Type", plain(1.0)),
                ("Format", text_cell(&names.join(";"))),
                ("Value", text_cell(names.first().copied().unwrap_or("English"))),
            ]
            .into_iter()
            .map(|(n, c)| (CellName::new(n), c)),
        ),
        ..Row::default()
    }));
    Sheet {
        cells: cells_of(cells.into_iter().map(|(name, cell)| (CellName::new(name), cell))),
        sections: vec![Arc::new(user), Arc::new(data)],
        ..Sheet::default()
    }
}

