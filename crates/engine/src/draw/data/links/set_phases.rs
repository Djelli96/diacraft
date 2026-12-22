    let mut finals: Vec<(Link, bool)> = Vec::with_capacity(specs.len());
    let mut made: Vec<String> = Vec::new();
    for (n, spec) in specs.iter().enumerate() {
        let label = n + 1;
        for (what, text) in [
            ("description", &spec.description),
            ("address", &spec.address),
            ("sub_address", &spec.sub_address),
            ("extra_info", &spec.extra_info),
            ("frame", &spec.frame),
        ] {
            if let Some(text) = text {
                check_text(what, text).map_err(|p| Problem::bad(format!("link {label}: {}", p.message)))?;
            }
        }
        let (mut link, is_new) = match &spec.name {
            Some(name) => {
                let kept = current
                    .iter()
                    .find(|l| l.name == *name)
                    .ok_or_else(|| Problem::bad(format!("the shape has no link named {}", crate::error::shown(name))))?;
                if finals.iter().any(|(l, _)| l.name == *name) {
                    return Err(Problem::bad(format!("link {label}: {} is named twice", crate::error::shown(name))));
                }
                (kept.clone(), false)
            }
            None => {
                made.push(name.clone());
                (Link { name, ..Link::default() }, true)
            }
        };
        if let Some(t) = &spec.description {
            link.description.clone_from(t);
        }
        if let Some(t) = &spec.address {
            link.address.clone_from(t);
        }
        if let Some(t) = &spec.sub_address {
            link.sub_address.clone_from(t);
        }
        if let Some(t) = &spec.extra_info {
            link.extra_info.clone_from(t);
        }
        if let Some(t) = &spec.frame {
            link.frame.clone_from(t);
        }
        link.new_window = spec.new_window.unwrap_or(link.new_window);
        link.default = spec.default.unwrap_or(link.default);
        link.invisible = spec.invisible.unwrap_or(link.invisible);
        if link.address.trim().is_empty() && link.sub_address.trim().is_empty() {
            return Err(Problem::bad(format!("link {label} needs an address or a sub-address")));
        }
        finals.push((link, is_new));
    }
    if finals.iter().filter(|(l, _)| l.default).count() > 1 {
        return Err(Problem::bad("only one link can be the default"));
    }
    let sheet = SheetRef::Shape(at.clone());
    let mut writes: Vec<(SheetRef, CellAddr, CellEdit)> = Vec::new();
    let mut put = |name: &str, cell: &str, edit: CellEdit| {
        writes.push((sheet.clone(), CellAddr::in_row("Hyperlink", None, RowKey::name(name), cell), edit));
    };
        let was = current.iter().find(|l| l.name == link.name);
        let turns = address_turns(was, link);
        let strings = [
            ("Description", &link.description, was.map(|l| &l.description)),
            ("Address", &link.address, was.map(|l| &l.address)),
            ("SubAddress", &link.sub_address, was.map(|l| &l.sub_address)),
            ("ExtraInfo", &link.extra_info, was.map(|l| &l.extra_info)),
            ("Frame", &link.frame, was.map(|l| &l.frame)),
        ];
        for (cell, now, before) in strings {
            // A new row always has the three the dialog shows; the others only when they hold something.
            let always = *is_new && matches!(cell, "Description" | "Address" | "SubAddress");
            if (cell == "SubAddress" && turns) || (before != Some(now) && (always || !now.is_empty() || before.is_some())) {
                // A sub-address that names a page of this drawing is a reference to the page.
                let edit = if cell == "SubAddress" { sub_address_edit(doc, &link.address, now) } else { CellEdit::Value(Value::from_text(now)) };
                put(&link.name, cell, edit);
            }
        }
        for (cell, now, before) in [
            ("NewWindow", link.new_window, was.map(|l| l.new_window)),
            ("Default", link.default, was.map(|l| l.default)),
            ("Invisible", link.invisible, was.map(|l| l.invisible)),
        ] {
            if before != Some(now) && (now || before.is_some()) {
                put(&link.name, cell, CellEdit::Value(Value::from_text(if now { "1" } else { "0" })));
            }
        }
    }
    let shape = shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("the shape went away"))?;
    if shape.sheet.section(&key()).is_some() {
        let mut counted = shape.counted_sheet();
        let section = counted.section_mut(&key()).map_err(|e| Problem::failed(e.to_string()))?;
        section.retain_rows(|row| !row.name.as_deref().is_some_and(|n| gone.iter().any(|g| g.as_str() == n)));
    }
    for name in gone.iter().filter(|g| still.contains(g)) {
        let shape = shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("the shape went away"))?;
        let mut counted = shape.counted_sheet();
        let row: &mut Row = counted.row_mut(&key(), &RowKey::name(name)).map_err(|e| Problem::failed(e.to_string()))?;
        row.del = true;
    }
    if let Some(shape) = shape_mut(doc, page, &at.path)
        && shape.sheet.section(&key()).is_some_and(|s| s.rows.is_empty() && s.cells.is_empty())
    {
        shape.counted_sheet().retain_sections(|s| s.name.as_str() != "Hyperlink");
    }
