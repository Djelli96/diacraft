    let mut kids: Vec<Step<'t>> = el.elements().map(|k| Step::Enter(k, modelled, parent)).collect();
    kids.reverse();
    kids
    while let Some(step) = stack.pop() {
        match step {
            Step::Leave(n) => names.leave(n),
            Step::Enter(el, parent_modelled, parent) => {
    r.saw_element();
    let mark = names.enter(el);
    let Some(kind) = shape_kind(names, el) else {
        names.leave(mark);
        return Err(OdgError::Limit { kind: LimitKind::ShapesInAPage, max: most as u64 });
    }
    let attrs = names.attrs(el);
    let key = el as *const El as usize;
    let modelled = parent_modelled && !matches!(kind, Kindof::Kept(_));
    if kind == Kindof::Connector && modelled {
    }
    if let Some(id) = attrs.peek(Ns::Xml, "id").or_else(|| attrs.peek(Ns::Draw, "id")) {
        }
    }
    // A group's own style carries none of DiaCraft's data: its `ID` is what the document file says of it, when it says anything, and that is told once
    // the walk has counted the groups of each name.
    let (id, group, marked) = if kind == Kindof::Group {
        let name = attrs.peek(Ns::Draw, "name").unwrap_or_default();
        *count = count.saturating_add(1);
        (None, Some((name, *count)), None)
    } else {
        let (id, glue_own, marked) = style_dia(r, cx, &attrs);
        if glue_own && lists_own_glue(kind) && modelled {
        }
        (id, None, marked)
    };
    // A group's face: the first marked custom shape of a modelled group.
        key,
        id: id.filter(|_| face.is_none()),
        kind,
        modelled: modelled && face.is_none(),
        group,
        bound: Binding::No,
        parent,
        name,
        face,
    });
    stack.push(Step::Leave(mark));
    if holds_shapes(kind) {
        // A group's children are its members; what a wrapper holds is no member of anything the model holds.
        stack.extend(children(el, modelled, (kind == Kindof::Group).then_some(at)));
    }
        let Some((name, nth)) = met.group else { continue };
        let unique = group_names.get(name).is_some_and(|n| *n == 1);
        met.bound = Binding::of(groups, name, nth, unique);
        let entry = met.bound.get(groups, name);
        met.id = entry.and_then(|e| e.id);
        if let Some(found) = entry.and_then(|e| e.sides) {
            sides.insert(met.key, found);
        }
    }
    let mut taken: HashSet<u32> = HashSet::new();
    let mut owner: HashMap<u32, usize> = HashMap::new();
    for (at, met) in order.iter().enumerate() {
        if let Some(id) = met.id
            && taken.insert(id)
        {
            owner.insert(id, at);
        }
    }
    // An entry no group takes keeps its `ID` all the same: no other shape is numbered it, so a formula that names it reads no shape and never another one.
    taken.extend(groups.values().filter_map(|e| e.id));
    // An entry with no `nth` that a name several groups have is read for none of them: it is dropped here, and the page says so.
    let held = groups.len();
    groups.retain(|(name, nth), _| nth.is_some() || group_names.get(name.as_str()).is_none_or(|n| *n < 2));
    if groups.len() < held {
        r.warn_once("diacraft_group_name_shared", || {
            "DiaCraft's document file holds data for a group whose name several groups of a page have now (it was copied or renamed in another program): that data is not read".to_owned()
        });
    }
    let mut out = HashMap::with_capacity(order.len());
    let mut next = 1u32;
    for (at, met) in order.iter().enumerate() {
        let ordinal = u32::try_from(at + 1).unwrap_or(u32::MAX);
        let own = met.id.filter(|id| owner.get(id) == Some(&at));
        // A shape whose DiaCraft id an earlier shape holds is a copy: it is read from its native markup alone.
        let copy = met.id.is_some() && own.is_none();
        let id = match own {
            Some(id) => id,
            // A group's own figure is no shape of the model, and takes no number.
            None if met.face.is_some() => 0,
            None => {
                if met.id.is_some() {
                    r.warn("diacraft_id_repeated", || "a shape's DiaCraft id is held by an earlier shape too; it is read as a copy".to_owned());
                }
                while taken.contains(&next) {
                    next = next.saturating_add(1);
                }
                let id = next;
                next = next.saturating_add(1);
                id
            }
        };
        out.insert(met.key, Numbered { ordinal, id, copy, kind: met.kind, modelled: met.modelled, bound: met.bound, face: met.face });
    }
