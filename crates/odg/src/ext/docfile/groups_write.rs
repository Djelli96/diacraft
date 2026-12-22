    while let Some(shape) = stack.pop() {
        if !steps.take(1) {
            return Ok(out);
        }
        if shape.children.is_empty() {
            continue;
        }
        if !charge_sheet(steps, &shape.sheet) || !charge_sheet(steps, &shape.sheet) {
            return Ok(out);
        }
        let name = shape.name_u.as_deref().unwrap_or_default();
            let count = by_name.entry(name).or_insert(0);
            *count = count.saturating_add(1);
    if !keyed {
        attrs.push(("nth".to_owned(), count.to_string()));
    }
    // The links to a master: a group has no style of its own to carry them, so its entry does. **A group that is an instance of a master, or stands for a shape of
    // one, keeps its `ID` too**: it has an entry for its links whatever else it holds, so the `ID` costs it no entry, and a trip through an `.odg` gives it the number it
    // had, as it gives a master's instance that is no group.
    let linked = shape.master.is_some() || shape.master_shape.is_some();
    // **A group the save gives an `ID`** has it in its entry, with `nth` where its name is not its own: the reader finds the entry by the group's place among those of its name.
        attrs.push(("id".to_owned(), shape.id.to_string()));
    }
    if let Some(master) = shape.master {
        attrs.push(("master".to_owned(), master.to_string()));
    }
    if let Some(master_shape) = shape.master_shape {
        attrs.push(("master-shape".to_owned(), master_shape.to_string()));
    }
    if let Some(frame) = frame {
        attrs.extend(frame.attrs());
    }
    // The standard glue ids of the group's four first rows, when they are on the four sides in an order of their own: the connectors glued to the group name them, and the reader
    // gives each id back its row. The caller worked them out, for a group of a package that is named and so has this entry.
    }
    // `delta_el` makes the element when it holds data or the attributes say something: a group with neither is none.
    let mut native = group_native_of(shape, keyed, gate.model_path());
    // A flat drawing keeps a frame on the group's style and no formula of the frame: such a cell is no data there that the save would refuse to lose, as before this rule.
    if gate.flat_check {
        for name in GROUP_FRAME {
            if let Some(cell) = shape.sheet.cells.get(name) {
                native.cells.insert(diacraft_doc::CellName::new(name), cell.clone());
            }
        }
    }
    if gate.face_said.contains(&shape.id) {
    }
    let data = delta_el("group", Vec::new(), &shape.sheet, &native, gate)?;
    // The group's deleted-member markers: an entry holds them, whatever else it does.
    let markers = Arc::clone(&gate.markers);
    } else {
        data.is_some() || linked || frame.is_some() || forced || !held.is_empty()
    };
    if wanted {
        attrs.append(&mut entry.attrs);
        entry.attrs = attrs;
        entry.children.extend(marker_els(held, steps, gate)?);
        out.push((shape.id, entry));
    }
