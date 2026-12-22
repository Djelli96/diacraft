    // Whether the first shape left as it is was left for a Protection lock.
    let mut first_by_protection: Option<bool> = None;
    let mut plain: Vec<(u32, ShapeRef)> = Vec::new();
    for (id, at, kind) in kinds {
        let skip = match kind {
            Kind::Picture(picture) => {
                wanted.push((id, at, picture));
                continue;
            }
            Kind::Plain(_) if !pictures => {
                plain.push((id, at));
                continue;
            }
            Kind::Instance(_) if !pictures && break_master => {
                plain.push((id, at));
                continue;
            }
            Kind::Instance(name) => Skip {
                refuses: Some(format!(
                    "{name} was made from a master, and Convert to Group breaks its link to the master: pass break_master true to do that"
                )),
                ..Skip::new(format!("{name} is not a picture"))
            },
            Kind::Plain(name) => Skip::new(format!("{name} is not a picture")),
            Kind::Skip(skip) => skip,
        };
        first_by_protection = first_by_protection.or(Some(skip.by_protection));
        let says = match skip.refuses {
            Some(case) if !pictures => case,
            _ => skip.says,
        };
        outcome.skipped.push((id, says));
    }
    if !plain.is_empty() {
    }
    if wanted.is_empty() {
        // Refused in the words of the first shape left as it is, as `hyperlink.add` refuses when it adds to none; for a Protection lock, as every refusal by one ends.
        let words = outcome.skipped.first().map_or_else(|| "nothing was converted".to_owned(), |(_, words)| words.clone());
        return Err(if first_by_protection == Some(true) { Problem::failed(format!("{words}{}", protect::CLEAR_LOCK)) } else { Problem::bad(words) });
    }
    // Every picture is read before anything is written.
    let mut spent = Spent::default();
    let mut reads = Vec::with_capacity(wanted.len());
    for (id, at, picture) in wanted {
        reads.push(read_one(doc, page, id, at, &picture, &mut spent)?);
    }
    let objects: Vec<object::Named> = reads.iter().filter(|read| read.gone.is_some()).filter_map(|read| object::named(doc, &read.at)).collect();
    let before = doc.clone();
    let mut notes = Notes::default();
    let mut floor = above;
    let mut moves: Vec<Move> = Vec::with_capacity(reads.len());
    let mut groups: Vec<ShapeRef> = Vec::with_capacity(reads.len());
    for read in &reads {
        notes.absorb(&read.made.notes);
        let fragment = copy.to_fragment()?;
        let reservation = crate::memory::reserve_read_brief();
        let limits = diacraft_native::Limits {
            max_memory: reservation.bytes().min(crate::nativefile::open::READ_BUDGET),
            ..diacraft_native::fragment::limits()
        };
        floor = brought.highest.max(group_id);
        offset_members(&mut brought.shapes, read.offset)?;
        let shapes = count_below(&brought.shapes);
        if count.saturating_add(shapes) > MAX_SHAPES_PER_PAGE {
            return Err(Problem::failed(format!("a page holds at most {MAX_SHAPES_PER_PAGE} shapes")));
        }
        let name = doc.shape(&read.at).and_then(|s| s.name_u.clone().or_else(|| s.name.clone()));
        let stem = doc.shape(&read.at).and_then(|s| change_ids::stem_of(doc, s));
        let mut group = group_of(doc, &read.at, read.id, brought.shapes)?;
        if read.at.path.len().saturating_sub(1).saturating_add(levels(&group)) > MAX_GROUP_DEPTH {
            return Err(Problem::failed(format!("shapes are nested too deeply to convert here (at most {MAX_GROUP_DEPTH} levels)")));
        }
        // A formula that named the picture by its name names the group by `Sheet.<id>`, which a name of that form is read as: the name is held while the formulas are followed, and then taken off.
        if name.is_some() {
            group.name_u = Some(Arc::from(format!("Sheet.{group_id}")));
        }
        *shape_mut(doc, page, &read.at.path).ok_or_else(|| Problem::failed("the picture went away"))? = group;
        moves.push(Move { at: read.at.clone(), was: read.id, now: group_id, name, stem });
        groups.push(read.at.clone());
        outcome.converted.push(Converted { picture: read.id, group: group_id, shapes });
        outcome.highest = floor;
        outcome.notes.extend(brought.notes);
    }
    change_ids::renumber(doc, page, &moves)?;
    object::drop_parts(doc, &objects);
    for at in &groups {
        if let Some(group) = shape_mut(doc, page, &at.path) {
            group.name_u = None;
        }
    }
    let changed = frame_changes(doc, &groups);
    commit(doc, page, &Changes { cells: changed, ..Changes::default() })?;
    let touched: Vec<u32> = outcome.converted.iter().map(|c| c.group).collect();
    settle(doc, &before, page, &touched, &[])?;
    outcome.notes.extend(notes.lines());
    outcome.notes.extend(reads.iter_mut().filter_map(|read| read.gone.take()));
    if reads.iter().any(|r| r.cropped) {
        outcome.notes.push("the picture was cropped: what the crop hid shows again".to_owned());
    }
