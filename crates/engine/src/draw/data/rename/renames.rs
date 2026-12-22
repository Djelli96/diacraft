        let shape = doc.shape(at).ok_or_else(|| Problem::failed("the shape went away"))?;
        let old = shape.name_u.clone().or_else(|| shape.name.clone());
        let stem = change_ids::stem_of(doc, shape);
        let moved = Move { at: at.clone(), was: shape.id, now: shape.id, name: old, stem };
        let asked: Vec<&str> = [shape.name_u.as_deref(), shape.name.as_deref(), Some(name)].into_iter().flatten().collect();
    let mut pages = Vec::new();
    let owners: Vec<u32> = doc.pages.iter().map(|p| p.id).collect();
    for on in owners {
        let mut found: Vec<(SheetRef, CellAddr)> = Vec::new();
        change_ids::walk(doc, on, |path, sheet| {
            let holder = holder_of(on, path);
            for (addr, cell) in cells(sheet) {
                if let FormulaSlot::Local(formula) = &cell.formula
                    && change_ids::holds(&formula.source, b"name(")
                {
                    found.push((holder.clone(), addr));
                }
            }
            None
        })?;
