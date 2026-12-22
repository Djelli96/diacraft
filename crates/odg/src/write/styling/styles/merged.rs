    // A copy holds none of what its style carries: that is the data of the shape it is a copy of, and its `ID`. What it is given is its own: the edit's
    // additions and its own `ID`, in a style of its own (or none, when it adds nothing, so that it no longer repeats the other shape's `ID`).
    if was.pairs.is_empty()
        && t.delta.is_empty()
        && !t.stamp
        && t.onto.is_empty()
    // A link to a master that went stale is not written, and the shape's own copies of what it inherited are: they are in no markup.
    if t.stale.contains(&crate::ext::fingerprint::Key::Master) {
    // What the edit adds.
    let (put, taken) = (d.cells.len().saturating_add(d.removed_cells.len()), d.sections.len().saturating_add(d.removed_sections.len()));
    // A 1-D element whose style carried none of DiaCraft's data was read with the page-level default of its label's angle where it is an ordinary connector, and the
    // reader gives that default to no style that carries data: data made for it now carries the angle the shape holds, so that the label stays as it was read.
        && m.sheet.cell("BeginX").is_some()
        && let Some(angle) = m.sheet.cells.get("TxtAngle")
        && !t1.cells.contains_key("TxtAngle")
    {
    }
    // The cells of a connector's ends that the file's glue rebuilds are carried by nothing: the model's copy `follow_model` made of one the style held is let go.
    if !t.rebuilt.is_empty() {
        t1.cells.retain(|name, _| !t.rebuilt.contains(&name.as_str()));
        t1.gone.retain(|g| !matches!(g, crate::ext::names::Gone::Cell(n) if t.rebuilt.contains(&n.as_str())));
    }
    // The ends that lost their glue lose it in the data that carries it, too (a segment the file holds as a polyline).
    t1.connects.retain(|glue| !t.unglued[usize::from(!glue.begin)]);
    // The glue the data carries follows the model: an end that moved is said where it is drawn now (the reader keeps it only while the markup puts the end there), and the glue of an end
    // the model glues to another shape, or no more, goes.
    if let Some(now) = &t.glue_now {
        t1.connects.retain_mut(|held| {
            let Some(n) = now.iter().find(|n| n.begin == held.begin && n.to_sheet == held.to_sheet && n.to_part == held.to_part) else {
                return false;
            };
            held.at = n.at;
            true
        });
    }
    // The ends glued anew to a connector the markup cannot say are carried, in place of what the data carried of the end.
    for glue in &t.onto {
        t1.connects.retain(|held| held.begin != glue.begin);
        t1.connects.push(glue.clone());
    }
    t1.gone.sort_by_cached_key(crate::ext::names::Gone::token);
    t1.gone.dedup();
    // A shape something names carries its `ID` whatever else it holds.
    if t.stamp {
        t1.id = Some(t.id);
    }
    // The fingerprints of tier 3 follow the items and the outputs: the file's own where the save leaves an output as it is (a missing one is stamped), made again
    // where the save writes the output from the model, taken out where what it writes is not known.
    // **The words the save writes are not those the file's fingerprint of their formatting counted**. Kept, it judged the rows of the text stale at the next read: a formula of
    // a run was lost without a word, or the save was refused as not read back. So it is taken out. Where the file held one, it is made again from what a read of the file this save makes
    // gives, so that a change another program makes later is still seen: the first pass leaves it out (the rows are then taken as they are) and asks for a second, which writes what that
    if t.retext && t1.carries_text_rows() {
        let format = crate::ext::fingerprint::Key::Format.attr();
        t1.fps.remove(&format);
        if was.tier2.fps.contains_key(&format) {
            }
        }
    }
    // An inherited style cell the save writes is judged by what it writes, so that a value another program changes afterwards stands.
    for name in &d.inherited_written {
        if let Some(shown) = t1.cells.get(name).and_then(|c| c.value.clone()) {
            let written = crate::ext::fingerprint::cell_fp(name.as_str(), Some(&diacraft_doc::Cell::constant(shown)));
            t1.fps.insert(crate::ext::fingerprint::Key::Cell(name.as_str().to_owned()).attr(), written.text());
        }
    }
    for (cell, fp) in &t.extruded {
        let key = crate::ext::fingerprint::Key::Cell((*cell).to_owned()).attr();
        match fp.filter(|_| t1.cells.contains_key(*cell)) {
            Some(fp) => {
                t1.fps.insert(key, fp.text());
            }
            None => {
                t1.fps.remove(&key);
            }
        }
    }
    let mut attrs = match crate::ext::payload::encode(&t1) {
        Ok(Some(attrs)) => attrs,
        Err(words) => return Err(WriteError::Unsupported(words)),
    };
    let mut before = was.pairs.clone();
    before.sort();
    attrs.sort();
    // (Sorted to be compared; written in the order the extension makes them.)
    if before == attrs {
        return Ok(None);
    }
    let Some(written) = crate::ext::payload::encode(&t1).ok().flatten() else { return Ok(None) };
    // What the check of the file made compares is what a read gives, where that is not what is written (a member of a turned or flipped group, `Tier2Delta::read_as`).
    if !d.read_as.is_empty() {
