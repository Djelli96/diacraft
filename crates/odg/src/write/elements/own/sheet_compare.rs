    // The three links name one style sheet or they do not: a shape whose links were one style and are another is written as another parent of its automatic style
    // Any other change of the links is refused.
    let mut parent: Option<u32> = None;
    if old.links != new.links {
        let one = |l: &diacraft_doc::Links| {
            let (line, fill, text) = (l.line.unwrap_or(0), l.fill.unwrap_or(0), l.text.unwrap_or(0));
            (line == fill && fill == text).then_some(line)
        };
        match (one(&old.links), one(&new.links)) {
            (Some(was), Some(now)) => parent = (was != now).then_some(now),
    // What the file's markup does not say is carried by the extension: a changed section of another name is carried whole, and so is a `User` section that
    // differs in more than a modifier's value, and a `Control` section that no modifier follows.
    if !(fa.len() == fb.len() && fa.iter().zip(&fb).all(|(x, y)| user_same_but_values(x, y, steps))) {
        // Carried whole, the title and the description among its rows (the reader reconciles them with their elements).
    // **The text's rows that hold a formula ride in DiaCraft's data**: the retext writes each run's and paragraph's style with the value a formula was worked out to
    // (`runs::Rows::of_values`), and the markup cannot say the formula, so the rows are carried whole while one of them holds one.
    let names: std::collections::BTreeSet<&diacraft_doc::CellName> = old.cells.keys().chain(new.cells.keys()).collect();
    for name in names {
        if POSE_CELLS.contains(&name.as_str()) {
    // A change of a pose cell's value is the frame's, written natively; a change of its formula, error, attributes or content is carried.
    match (old.cells.get(name), new.cells.get(name)) {
        (Some(a), Some(b)) if a.formula.text() != b.formula.text() || a.error != b.error || a.raw != b.raw || a.extra != b.extra => {
            delta.cells.insert(name.clone(), b.clone());
        }
        // The place of the pin edited as a constant: the markup cannot say it, and it is carried (a move or a resize that leaves the place is the frame's).
        (Some(_), Some(b)) if PIN_PLACES.contains(&name.as_str()) && pin_place_edited(old, new, name.as_str()) => {
            delta.cells.insert(name.clone(), b.clone());
        }
        (None, Some(b)) => {
            delta.cells.insert(name.clone(), b.clone());
        }
        (Some(_), None) => delta.removed_cells.push(name.as_str().to_owned()),
        _ => {}
    }
    let (was, now) = (old.cells.get(name), new.cells.get(name));
    if let (Some(a), Some(b)) = (was, now)
    }
    // A gradient that is not enabled writes no attribute, and a cell that is 0 is the same as one that is not there (a fill turned to none reads
    // back with no such cell, where the model made of a solid fill had it at 0).
    let off = |c: Option<&diacraft_doc::Cell>| c.is_none_or(|c| c.value.as_ref().and_then(diacraft_doc::Value::number) == Some(0.0));
    if name.as_str() == "FillGradientEnabled" && off(was) && off(now) {
    }
    *steps = steps.saturating_add(1);
    let Some(cell) = static_cell(name.as_str()) else {
        // A cell no attribute of the file stands for is carried by the extension.
    };
    // The custom end (254) is drawn as number 4's marker and its cell is carried: the reader rebuilds 4 from the marker.
    }
    // A style cell held as an inherited one is written, so that another program draws its value, and carried, so that the file read again holds it inherited.
    if let Some(c) = now.filter(|c| c.formula == diacraft_doc::FormulaSlot::Inherit)
        && let Some(value) = CellVal::cached(c)
    {
        edit.changes.push((cell, Some(value)));
    }
    match now.map(CellVal::of).transpose() {
        Ok(value) => edit.changes.push((cell, value)),
        // A style cell that holds a formula is carried; the attribute the file has is its last value written.
    if edit.changes.iter().any(|(c, _)| MARGINS.iter().any(|(m, _)| m == c)) {
        for (cell, _) in MARGINS {
            let Some(c) = static_cell(cell) else { continue };
            let margin = new.cells.get(cell);
            match margin.map(CellVal::of).transpose() {
                Ok(v) => edit.margins.push((c, v)),
                Err(_) => {
                    // Rebuilding the four paddings also rewrites unchanged inherited siblings. Draw their cached lengths and carry the inherited cells.
                    if let Some(value) = margin.filter(|m| m.formula == diacraft_doc::FormulaSlot::Inherit).and_then(CellVal::cached)
                        && value.number.is_some()
                    {
                        edit.margins.push((c, Some(value)));
                    }
                }
            }
        }
    }
    // A change the attributes cannot say is carried instead, and the style cells that go with it are not written either, as a group.
    loop {
        let Some(bad) = failed else { break };
        let group: &[&str] = if MARGINS.iter().any(|(m, _)| *m == bad) {
            &["TopMargin", "BottomMargin", "LeftMargin", "RightMargin"]
        } else {
            &[]
        };
        let gone: Vec<&'static str> = edit.changes.iter().map(|(c, _)| *c).filter(|c| *c == bad || group.contains(c)).collect();
        edit.changes.retain(|(c, _)| !gone.contains(c));
        if group.contains(&"TopMargin") {
            edit.margins.clear();
        }
        for name in gone {
        .iter()
        .map(|change| diacraft_doc::CellName::new(change.0))
        .filter(|name| {
            crate::ext::fingerprint::is_fingerprinted_cell(name.as_str())
                && new.cells.get(name).is_some_and(|c| c.formula == diacraft_doc::FormulaSlot::Inherit)
        })
