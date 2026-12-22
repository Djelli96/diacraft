    let superseded = |name: &str| old.by_master.is_some() && matches!(name, "Width" | "Height" | "LocPinX" | "LocPinY");
    for (name, cell) in &held.cells {
        if cell.origin() != Origin::Local || (locks.format && is_format(name.as_str())) || superseded(name.as_str()) {
            continue;
        }
    }
    for (name, cell) in old.frozen.iter().filter(|(name, _)| !superseded(name)) {
        // A size the new master keeps as a formula under its lock (a group of compartments is as tall as its text) is the master's, whatever the old shape's was.
        if (*name == "Width" && keeps.0) || (*name == "Height" && keeps.1) {
            continue;
        }
        // A frame cell the old master supplied is written when the new master would give another result; the pin and the ends of a line always.
        let always = old.one_d || matches!(*name, "PinX" | "PinY");
        let differs = number_of(cell).zip(new_numbers.get(name)).is_none_or(|(was, now)| (was - now).abs() > EPS);
        if always || differs {
    for (pin, size, of) in [("LocPinX", "Width", "Width*0.5"), ("LocPinY", "Height", "Height*0.5")] {
        if let Some(b) = base
            && (superseded(pin) || !is_local(held, pin))
            && b.cell(pin).is_some_and(|c| !c.owns_formula())
            && let Some(length) = cells.get(size).and_then(number_of)
        {
        }
    }
    let skip = |section: &Section| replaced(old, locks, section);
    let mut sections: Vec<Arc<Section>> = Vec::new();
    let mut seen: HashSet<(&str, Option<u32>)> = HashSet::new();
    for section in held.sections.iter().inspect(|_| note_step()).filter(|s| !skip(s)) {
        seen.insert((section.name.as_str(), section.ix));
        // The points a two-dimensional shape took from the new master are originals, so the marker of the points a doubling made (a row of its own `User`
        // section) goes with the points it named; the rest of the section stays.
        match marker_free(section, old.one_d) {
            Some(Some(without)) => sections.push(Arc::new(without)),
            Some(None) => {}
            None => sections.push(Arc::clone(section)),
        }
    }
    if let Some(b) = base {
        for section in b.sections.iter().inspect(|_| note_step()) {
            if seen.insert((section.name.as_str(), section.ix)) {
                if sections.len() >= MAX_SECTIONS_PER_SHEET {
                    return Err(Problem::failed(format!(
                        "the changed shape would hold more than {MAX_SECTIONS_PER_SHEET} sections of its own, the most a sheet holds: use a master with fewer, or take sections off the shape first"
                    )));
                }
                sections.push(Arc::clone(section));
            }
        }
    }
    let links = if locks.format {
        base.map(|b| b.links).unwrap_or_default()
    } else {
        let from = base.map(|b| b.links).unwrap_or_default();
        diacraft_doc::Links { line: held.links.line.or(from.line), fill: held.links.fill.or(from.fill), text: held.links.text.or(from.text) }
    };
    sheet.take_places_of_where(held, |section| !replaced(old, locks, section));
    sheet.check_limits().map_err(|e| Problem::failed(format!("the changed shape would break a limit of a sheet: {e}")))?;
    Ok(sheet)
