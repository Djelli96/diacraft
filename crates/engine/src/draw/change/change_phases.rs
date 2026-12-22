        places.push((*id, named.require(*id)?));
    }
    let before = doc.clone();
    let (mid, brought) = bring(doc, page, to)?;
    let new = master_facts(doc, mid)?;
    if new.replace_locked {
        return Err(Problem::failed(format!("master `{}` cannot replace shapes: its LockReplace is on", crate::text::shown(&new.name, 64))));
    }
            master: mid,
            name: new.name.clone(),
            brought,
            changed: Vec::new(),
            unchanged: Vec::new(),
            skipped: Vec::new(),
            reglued: Vec::new(),
            highest_id: 0,
            renumbered: Vec::new(),
    if done.is_empty() {
        if report.unchanged.is_empty()
            && let Some(first) = report.skipped.first()
        {
            let more = report.skipped.len().saturating_sub(1);
            let tail = if more == 0 { String::new() } else { format!(" ({more} more shapes were left as they are)") };
            return Err(Problem::failed(format!("nothing was changed: {}{tail}", first.why)));
        }
            let (dropped, numbers, highest, keeps, trial) = match made {
                Some(d) => (Some(d.shape), d.numbers, d.highest, d.keeps, Some(d.id)),
                None => (None, HashMap::new(), 0, (false, false), None),
            };
            // A file holds no shapes nested deeper than a group may make them (`MAX_GROUP_DEPTH`): the new members go below the shape, which is `at.path.len()` levels down.
            if let Some(shape) = dropped.as_deref() {
                        id,
                        why: format!(
                            "shape {id} would be nested too deeply by master `{}`: {deepest} levels, and at most {} are allowed",
                    return Err(Problem::failed(format!(
                        "the new shapes would list more than {MAX_NEW_MEMBERS} members of their own, the most one change gives out: change fewer shapes at once"
                    )));
                }
            }
            // The new master's name, as the page is now: the shapes changed before hold theirs, and the shape itself does not count. The number after
            // the point is the `ID` the shape has once it is changed.
    let mut moved: Vec<(SheetRef, CellAddr)> = Vec::new();
    for d in &done {
        if recentre(doc, d)? {
            moved.extend(["PinX", "PinY"].iter().map(|n| (SheetRef::Shape(d.at.clone()), CellAddr::direct(n))));
        }
    }
        // The cells the new master lists have the last word: they beat the locks and the shape data above.
        super::change_copy::put(doc, page, &d.at, &d.carry)?;
        if d.old.nested && !d.old.one_d {
            let mut listed = vec![d.at.clone()];
            listed.extend(below(doc, &d.at));
            charge_all(doc, &listed)?;
            localise_geometry(doc, page, &listed)?;
        }
    }
    report.reglued = repair_glue(doc, page, &done)?;
    lay_out_lists(doc, page, &done)?;
    let touched: Vec<u32> = done.iter().map(|d| d.id).collect();
    let moved_ends: Vec<u32> = report.reglued.iter().map(|r| r.connector).collect();
