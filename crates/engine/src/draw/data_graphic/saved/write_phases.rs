    let item_places: HashSet<usize> =
        plan.old.map_or_else(HashSet::new, |o| o.held.iter().filter_map(|h| if let Held::Member(at) = h { Some(*at) } else { None }).collect());
    let strays: Vec<Arc<Shape>> =
        old_members.iter().enumerate().filter(|(at, m)| !item_places.contains(at) && !is_border(m)).map(|(_, m)| Arc::clone(m)).collect();
    let old_border = old_members.iter().find(|m| is_border(m)).cloned();
    let mut used = used_suffixes(doc, master.id);
    used.extend(strays.iter().flat_map(|m| suffixes_of(m)));
    for i in 0..definition.items.len() {
        if let Some((_, Held::Member(at))) = plan.was(i)
            && plan.stays(i)
            && let Some(member) = old_members.get(*at)
        {
            used.extend(suffixes_of(member));
        }
    }
    let dropped_colour_rows: HashSet<String> = plan.old.map_or_else(HashSet::new, |o| {
        o.held
            .iter()
            .enumerate()
            .filter_map(|(at, h)| {
                let Held::TheirColour(name) = h else { return None };
                let kept = (0..definition.items.len()).any(|i| plan.origins.get(i) == Some(&Some(at)) && plan.stays(i));
                (!kept).then(|| name.clone())
            })
            .collect()
    });
    used.extend(Rows::of(&top.sheet).starting(COLOR_ITEM_PREFIX).filter(|n| !dropped_colour_rows.contains(*n)).filter_map(colour_suffix));
    let mut as_read: HashSet<u32> = HashSet::new();
    for (i, item) in definition.items.iter().enumerate() {
        if item.kind == ItemType::ColorByValue {
            continue;
        }
        let position = item.place(definition.default_position);
        let kept = match plan.was(i) {
            Some((_, Held::Member(at))) if plan.stays(i) => old_members.get(*at),
            _ => None,
        };
        let shape = match kept {
            Some(member) => {
                let mut shape = (**member).clone();
                if Rows::of(&shape.sheet).value(ITEM_ID_ROW) != Some(item.number.to_string().as_str()) {
                    set_user(&mut shape, ITEM_ID_ROW, constant(&item.number.to_string()))?;
                }
                    as_read.insert(shape.id);
                }
                shape
            }
            None => {
                let style = plan.styles.get(i).copied().flatten().and_then(|id| doc.master(id));
                let Some((style_master, style_top)) = style.and_then(|m| top_of(m).map(|t| (m, t))) else {
                    return Err(Problem::failed("the master of a style of the data graphic is not there"));
                };
                // An item edited keeps the number of its field row where it is free.
                let former = match plan.was(i) {
                    Some((_, Held::Member(at))) => old_members.get(*at).and_then(|m| suffixes_of(m).into_iter().next()),
                    _ => None,
                };
                let style_name = style_master.name_u.as_deref().or(style_master.name.as_deref()).unwrap_or(&item.style);
                // The width of a Text callout that follows the shape, against the top group.
                let wide = callout::follows_shape(item).then(|| {
    let placed = |definition: &Definition| -> Vec<(u32, Position)> {
        definition.items.iter().filter(|i| i.kind != ItemType::ColorByValue).map(|i| (i.number, i.place(definition.default_position))).collect()
    };
    let all_kept = definition.items.iter().enumerate().all(|(i, item)| item.kind == ItemType::ColorByValue || plan.stays(i));
    if !all_kept || plan.old.is_none_or(|old| placed(&old.definition) != placed(definition)) {
    children.extend(strays);
    children.extend(members.into_iter().rev().map(|(_, shape)| Arc::new(shape)));
    top.edit_members(|list| *list = ShapeList::from_vec(children));
