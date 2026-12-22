    let names = edit.changes.iter().map(|(c, _)| *c).filter(|c| !carried.contains(c)).collect();
    (edit, ops, names)
            edit.changes.push((c, Some(CellVal::stand_in())));
            carried.push(c);
            continue;
        }
        // A line whose pattern is a master (254) is a solid stroke for another program, and the cell is tier 2.
        if crate::ext::fingerprint::is_custom_line_pattern(n, cell) {
            edit.changes.push((c, Some(CellVal { text: "1".to_owned(), number: Some(1.0), unit: None })));
            carried.push(c);
            continue;
        }
        let reproduced = if read { native::style_reproduced_read(n, cell) } else { native::style_reproduced(n, cell) };
        // A cell with a formula of its own is written with the value it was worked out to, and its formula rides beside it (`native::rebuilt` gives the reader's constant for it).
        let value = if reproduced { CellVal::of(cell).ok() } else { CellVal::cached(cell) };
        let Some(value) = value else { continue };
        edit.changes.push((c, Some(value)));
    }
        let Some(cell) = sheet.cells.get(name) else { continue };
        let value = if cell.formula == diacraft_doc::FormulaSlot::Inherit {
            // A padding draws the cached length. An ODF reader rebuilds a constant from it, so the inherited cell belongs in the extension.
            carried.push(name);
            CellVal::cached(cell).filter(|v| v.number.is_some())
        } else {
            // A margin with no value the attribute can say stays in the extension.
            CellVal::of(cell).ok()
        };
        if let Some(value) = value {
            edit.margins.push((name, Some(value)));
        }
    }
    let mut ops: Vec<Op>;
    loop {
        ops = Vec::new();
        let mut failed: Option<&'static str> = None;
        for (cell, value) in &edit.changes {
                Ok(more) => ops.extend(more),
                Err(_) => {
                    failed = Some(*cell);
                    break;
                }
            }
        }
        let Some(bad) = failed else { break };
        } else {
            &[]
        };
        edit.changes.retain(|(c, _)| *c != bad && !group.contains(c));
        if group.contains(&"TopMargin") {
            edit.margins.clear();
        }
    let said = edit.fx_ops();
    ops.retain(|o| !said.iter().any(|s| s.prop == o.prop && s.ns == o.ns && s.local == o.local));
    ops.extend(said);
