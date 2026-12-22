    let section = doc
        .masters
        .get(at)
        .and_then(|m| m.shapes.get(0))
        .and_then(|s| s.sheet.section(&SectionKey::new("User", None)))
        .ok_or_else(|| Problem::failed("the set's master has no rows"))?;
    let writes: Vec<CellWrite> = rows
        .into_iter()
        .filter(|(name, colour)| {
            section
                .rows
                .iter()
                .find(|r| r.name.as_deref() == Some(*name))
                .is_some_and(|r| r.cells.get("Value").and_then(|c| c.value.as_ref()).and_then(|v| parsed(v.text())) != Some(*colour))
        })
        .map(|(name, colour)| CellWrite {
            addr: CellAddr::in_row("User", None, RowKey::name(name), "Value"),
            edit: CellEdit::Value(Value::from_text(&hex(colour))),
            origin: WriteOrigin::AutomationForce,
        })
        .collect();
    if !writes.is_empty() {
        doc.write_cells(&SheetRef::Shape(ShapeRef::top(Owner::Master(set.master), 0)), writes)?;
    }
    if renamed && let Some(old) = old_name_u {
        let quoted = |text: &str| format!("\"{}\"", text.replace('"', "\"\""));
        let mut writes = Vec::new();
        for u in uses {
            let FormulaSlot::Local(f) = &u.cell.formula else { continue };
            if !f.source.contains(&old) {
                continue;
            }
            let mut cell = u.cell.clone();
            cell.formula = FormulaSlot::Local(Arc::new(diacraft_formula::parse(&f.source.replace(&old, &new))));
            let write = CellWrite { addr: CellAddr::direct(COLOUR_CELL), edit: CellEdit::Cell(cell), origin: WriteOrigin::AutomationForce };
            writes.push((u.sheet, write));
        }
        doc.write_batch(writes)?;
    }
