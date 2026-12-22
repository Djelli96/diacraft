    let flipped = |c: u32| {
        diff.target_flips.get(&c).is_some_and(|(x, y)| x != y)
            && match target_of(c) {
                Ok(Target::Ord(o)) => scan.shape(o).is_some_and(|t| glue_on_frame(t.kind)),
                Err(_) => false,
            }
    };
    let mut texts: Vec<String> = Vec::new();
    texts.try_reserve_exact(news.len()).map_err(|_| WriteError::Limit { what: "memory for the new shapes of a page", max: news.len() as u64 })?;
    let mut wrote_all = Vec::with_capacity(news.len());
    for (k, n) in news.iter().enumerate() {
    match (new_at.get(&id), held.ordinal(id)) {
        (Some(i), _) => Ok(Target::New(*i)),
        (None, Some(o)) => Ok(Target::Ord(o)),
        _ => Err(WriteError::Unsupported("a connector glued to a shape the file does not hold")),
    }
    let news = &diff.new;
    let new_at: HashMap<u32, usize> = news.iter().enumerate().map(|(i, n)| (n.shape.id, i)).collect();
    let mut by_connector: HashMap<u32, Vec<&Connect>> = HashMap::new();
    for c in &diff.new_connects {
        by_connector.entry(c.from_sheet).or_default().push(c);
    }
    // The segments of a geometry of their own that are written as the outline they draw, by the shape's place in the list: found before the elements are made. **Only a segment
    // that is glued at no end**: a polyline has no glue another program keeps, so a segment glued at an end, at one or at both, is a connector of the type `line`
    // ([`Editor::connector_text`]), whose glue is the element's own. A polyline has no glue, so the connections of the page are all the glue the elements are written with.
    let new_ids: HashSet<u32> = news.iter().map(|n| n.shape.id).collect();
        glued.shared_sort_by_key(|c| c.from_cell.as_deref().is_some_and(|f| f.starts_with("End")));
        for c in glued {
        }
    }
    // Then the shapes the connectors of the file are glued to now, in the order of the connectors and their ends.
    }
    let Names { ids, to_write, .. } = names;
    for (ord, value) in to_write {
        let shape = scan.shape(ord).ok_or(WriteError::Mismatch("a shape the connector names is not in the part"))?;
    let glued_parts: Vec<(u32, u32)> = diff
        .new_connects
        .iter()
        .filter_map(|c| Some((c.to_sheet, c.to_part?)))
    let mut standard_glued: HashMap<u32, Vec<u32>> = HashMap::new();
    for (shape, row) in glued_parts.iter().filter_map(|(shape, part)| Some((*shape, part.checked_sub(100).filter(|row| *row < 4)?))) {
        standard_glued.entry(shape).or_default().push(row);
    }
    referenced.extend(diff.tied.iter().copied());
    for c in &diff.new_connects {
        // The shape a connector is glued to is named by it; the connector, which names, is not named.
        referenced.insert(c.to_sheet);
    }
    let too_many = || WriteError::Limit { what: "memory for the new shapes of a page", max: news.len() as u64 };
    let mut members_of: Vec<Vec<usize>> = Vec::new();
    members_of.try_reserve_exact(news.len()).map_err(|_| too_many())?;
    members_of.resize_with(news.len(), Vec::new);
    for (m, n) in news.iter().enumerate() {
        if let Some(list) = n.parent.and_then(|p| members_of.get_mut(p)) {
            list.try_reserve(1).map_err(|_| too_many())?;
            list.push(m);
    // The element is a child of the page, whatever it follows: its prefixes are those the page binds, and not those a shape it follows
    // declares on its own start tag.
    }
    // A line whose pattern is a master is solid in the file, and the save says so.
    let sheet = &*n.shape.sheet;
    // A 1-D shape that has a route (a connector's route cells), or that is glued to a shape (`connector.add` makes one with neither route cell), is a
    // connector; one that is neither is a line, drawn with the line tool.
    // A new picture: a frame holding the picture, inline in a flat drawing and as a new entry of a package.
        Kind::Group
    } else if is_new_picture(&n.shape) {
        Kind::Picture
    } else if sheet.cell("BeginX").is_none() {
        Kind::Custom
    let (text, wrote) = match kind {
        Kind::Group => {
            let own = members_of.get(k).map_or(&[][..], Vec::as_slice);
            let turned = n.outer_turn.then(&n.shape.sheet).is_none_or(|turn| !turn.is_upright());
            let kept = diff.kept_frames.get(&n.shape.id).copied();
            if (turned || !boxed) && !faced && kept.is_none() {
            }
            // A flat drawing has no document file: its kept frame rides on the group's own style.
