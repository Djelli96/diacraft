    for (cell, value) in &plan.cells {
        sheet.cells.insert(CellName::new(cell), length(checked(cell, *value)?));
    }
    for (cell, value) in &plan.exact {
        sheet.cells.insert(CellName::new(cell), exact_length(checked(cell, *value)?));
    }
    if let Some(factor) = plan.factor {
        sheet.cells.insert(CellName::new("DropOnPageScale"), factor_cell(factor));
    }
        .cells
        .iter()
        .chain(&plan.exact)
        .map(|(cell, _)| (Vec::new(), *cell))
        .chain(plan.factor.map(|_| (Vec::new(), "DropOnPageScale")))
        .collect();
    // The lines among them (the instance and its members) and their ends, with the path below the instance of the shape.
    let mut listed: Vec<Arc<Shape>> = Vec::with_capacity(plan.members.len());
    for member in &plan.members {
        let Some(of) = master.shapes.get(member.of) else { continue };
        // The one index the member has below the instance, for the cells written and for the pins checked alike: its place in `listed`.
        let slot = u32::try_from(listed.len()).unwrap_or(u32::MAX);
        if let Some(ends) = member.ends {
            lines.push((vec![slot], ends));
        }
        let mut shape = Shape::new(member_id);
        shape.kind = of.kind.clone();
        shape.master_shape = Some(of.id);
        for (cell, value) in &member.cells {
            sheet.cells.insert(CellName::new(cell), length(checked(cell, *value)?));
            written.push((vec![slot], *cell));
        }
        for (cell, value) in &member.exact {
            sheet.cells.insert(CellName::new(cell), exact_length(checked(cell, *value)?));
            written.push((vec![slot], *cell));
        }
        if let Some(factor) = member.factor {
            sheet.cells.insert(CellName::new("DropOnPageScale"), factor_cell(factor));
            written.push((vec![slot], "DropOnPageScale"));
        }
        shape.sheet = Arc::new(sheet);
        if member.below && !of.children.is_empty() {
    // What reads a cell the instance now holds is worked out again: a formula inherited from the master that reads `PinX`, or the pin and size of
    // a line that read its ends.
    let below_at = |below: &[u32], cell: &str| {
        let mut path = at.clone();
        path.path.extend(below.iter().copied());
        (SheetRef::Shape(path), CellAddr::direct(cell))
    };
    drop_scale::recalculate(doc, page, written.iter().map(|(below, cell)| below_at(below, cell)).collect())?;
    // Then the pins of the lines, set where a number the master holds has gone stale, and what reads them is worked out in turn.
    drop_scale::recalculate(doc, page, fixed.iter().map(|(below, cell)| below_at(below, cell)).collect())?;
    // A shape of one box that was scaled has its pin put where the new box has its middle at the drop point: the local pin is the master's formula, which follows the size and which
    // the drop does not write.
    if plan.factor.is_some() && plan.members.is_empty() && plan.ends.is_none() {
    }
    // The members of a master of several shapes are in the instance's frame, which the master has no shape of: their size and pin are formulas of the
    // instance, as a file's nested shapes are. The members of a master of one group shape inherit its
    // formulas and hold nothing (absent or `Inh` on 94% of the members of an instance).
    if !plan.members.is_empty() {
    // know the master draws the members). The instance does not: it is on the page, and holds only what differs. A master whose members' geometry is
    // more than one command copies is dropped with them listed and none copied (MS-VSDX lets an instance hold only what differs): a drop is not
    // refused for it.
    if charge_all(doc, &listed).is_ok() {
        localise_geometry(doc, page, &listed)?;
    }
