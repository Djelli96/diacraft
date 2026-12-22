    let mut now: Vec<(Join, u32)> = Vec::new();
    now.try_reserve_exact(mine.len()).map_err(|_| starved(mine.len()))?;
        let Some(from) = held.ordinal(c.from_sheet) else {
            return Err(WriteError::Unsupported("a connection from a shape the file does not hold"));
        };
        let to = match held.ordinal(c.to_sheet).filter(|_| !new_ids.contains(&c.to_sheet)) {
            Some(ord) => Joined::Ord(ord),
            None if new_ids.contains(&c.to_sheet) => Joined::New(c.to_sheet),
            None => return Err(WriteError::Unsupported("a connection to a shape the file does not hold")),
        };
        now.push(((from, c.from_cell.clone(), c.from_part, to, c.to_cell.clone(), c.to_part), c.to_sheet));
    }
    let mut before: HashSet<Join> = HashSet::new();
    before.try_reserve(base.connects.len()).map_err(|_| starved(base.connects.len()))?;
    for c in base.connects.iter() {
        if let (Some(from), Some(to)) = (fresh.ordinal(c.from_sheet), fresh.ordinal(c.to_sheet)) {
            before.insert((from, c.from_cell.clone(), c.from_part, Joined::Ord(to), c.to_cell.clone(), c.to_part));
        }
    }
    let kept: HashSet<&Join> = now.iter().map(|(join, _)| join).collect();
    let dead: HashSet<u32> = deleted.iter().copied().collect();
    let unknown = || WriteError::Unsupported("a connection of a kind the writer does not know");
    for join in before.iter().filter(|join| !kept.contains(join)) {
        if !dead.contains(&join.0) {
            touched.insert((join.0, end_named(join.1.as_deref()).ok_or_else(unknown)?));
        }
    }
    for (join, _) in now.iter().filter(|(join, _)| !before.contains(join)) {
        touched.insert((join.0, end_named(join.1.as_deref()).ok_or_else(unknown)?));
    }
        let Some(start) = end_named(join.1.as_deref()) else { continue };
        if !touched.contains(&(join.0, start)) {
            continue;
        }
        let part = glue_part(join.5).ok_or_else(unknown)?;
        let here = (join.3, part, *id);
        if glued_now.insert((join.0, start), here).is_some_and(|earlier| (earlier.0, earlier.1) != (here.0, here.1)) {
            return Err(WriteError::Unsupported("a connector end glued to two places (the file says one shape and one point for an end)"));
        }
    }
        let Some(start) = end_named(join.1.as_deref()) else { continue };
        if touched.contains(&(join.0, start))
            && let Some(part) = glue_part(join.5)
        {
            glued_before.entry((join.0, start)).or_insert((join.3, part));
        }
    }
    let mut out = Vec::new();
    out.try_reserve_exact(touched.len()).map_err(|_| starved(touched.len()))?;
        match glued_now.get(&(ord, start)) {
            None => out.push(GlueEdit { ord, start, to: None }),
            Some(&(joined, part, target)) => {
                if glued_before.get(&(ord, start)) == Some(&(joined, part)) {
                    // The same shape and part: only a spelling of the connection changed.
                    continue;
                }
                // (A shape the model made is named, and its points numbered, as for a new connector's end: the writer has made it by then.)
                out.push(GlueEdit { ord, start, to: Some(GlueTo { target, part, at: joined }) });
            }
        }
    }
