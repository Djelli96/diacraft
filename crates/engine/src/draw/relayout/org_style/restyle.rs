        if org_group::form(doc, &position.at) == Form::Group {
            groups.push((position.id, org_group::parts(doc, &position.at)));
        }
    }
    let of_member: HashMap<u32, u32> = groups.iter().flat_map(|(group, parts)| parts.members.iter().map(move |m| (m.id, *group))).collect();
    let named: Vec<u32> = positions.iter().map(|p| p.id).chain(connectors.iter().copied()).chain(of_member.keys().copied()).collect();
    let before = doc.clone();
    let k = units_per_inch(&before, page);
    let res = Resolver::new(&before);
    let mut out =
        Change { positions: positions.len(), connectors: chart.links.iter().map(|l| l.connector).collect::<HashSet<_>>().len(), ..Change::default() };
    let mut plans: Vec<(ShapeRef, u32, Plan)> = Vec::new();
    let mut cards: Vec<Fitted> = Vec::new();
    let mut member_cells = 0_usize;
        let Some(shape) = before.shape(&position.at) else { continue };
        let parts = groups.iter().find(|(id, _)| *id == position.id).map(|(_, parts)| parts);
        if let Some(parts) = parts.filter(|p| p.is_capped())
            && (family.is_some() || style_of(&before, &position.at).is_some())
        {
            return Err(Problem::bad(capped_words(position.id, parts)));
        }
        let homes = org_group::text_homes(&before, &position.at);
        let (words, half) = (homes.on(&position.at), Half::of_homes(&homes, &position.at));
        let held = Held::of(&before, &position.at);
        let (mut plan, sizes) = plan_card(&before, &res, &position.at, shape, family, k, (true, into_odg), (held, half, words))?;
        out.made_tall += usize::from(plan.tall);
        out.pictures_not_shown += usize::from(plan.picture_not_shown);
        // The position's own words, and its members' (Compact's, Belt's name), are fitted as one card to one size ((4)), each measured whether or not it has a run to size.
        let mut card = (family.is_some() && words).then(|| Fitted {
            id: position.id,
            parts: vec![(position.at.clone(), std::mem::take(&mut plan.words))],
            own_sizes: plan.own_sizes,
            chars: plan.chars,
        });
        plans.push((position.at.clone(), position.id, plan));
        if let Some(parts) = parts {
            let members = plan_members(&before, &res, (position.id, &position.at), parts, family.zip(sizes), true)?;
            let position_cells = members.cells_written();
            member_cells = member_cells.saturating_add(position_cells);
            member_budget(position.id, position_cells, member_cells)?;
            card = match (card, members.fitted) {
                (Some(mut own), Some(theirs)) => {
                    own.parts.extend(theirs.parts);
                    own.own_sizes = own.own_sizes || theirs.own_sizes;
                    own.chars = own.chars.saturating_add(theirs.chars);
                    Some(own)
                }
                (own, theirs) => own.or(theirs),
            };
            plans.extend(members.plans);
        }
        // A card with no run to size is not measured.
        cards.extend(card.filter(|card| card.parts.iter().any(|(_, rows)| !rows.is_empty())));
    }
        let Some(at) = at_of(id) else { continue };
        let Some(shape) = before.shape(&at) else { continue };
        let plan = plan_connector(&res, &at, shape, family)?;
        plans.push((at, id, plan));
    }
    let mut touched = Vec::new();
    let mut writes = Vec::new();
    for (at, id, plan) in plans {
        if plan.is_empty() {
            continue;
        }
        // A member's change is its position's: the connectors glued to the position are the ones that follow it.
        let id = of_member.get(&id).copied().unwrap_or(id);
        if !touched.contains(&id) {
            touched.push(id);
        }
        apply_plan(doc, page, &at, plan, &mut writes)?;
    }
    if !touched.is_empty() {
        write_cells(doc, writes)?;
    }
    for id in fit_words(doc, &cards, k)? {
        if !touched.contains(&id) {
            touched.push(id);
        }
    }
    if !touched.is_empty() {
        out.changed = *doc != before;
        if out.changed {
            settle(doc, &before, page, &touched, &[])?;
        }
    }
    Ok(out)
