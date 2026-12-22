        .page(page)
        .map(|p| {
            let connectors: HashSet<u32> = p
                .connects
                .iter()
                .map(|c| c.from_sheet)
                .collect();
            p.connects.iter().filter(|c| connectors.contains(&c.from_sheet)).flat_map(|c| [c.from_sheet, c.to_sheet]).collect()
        })
        .unwrap_or_default();
    };
    // The limit is on the tries: a connector whose route comes back as none cost what one that is routed does, and so does the test of a fixed route for a crossing
    // (a test is not made outside the limit).
    note_attempted(tried.len());
    // The glue of the ends of every connector tried is read in one pass over the page's `Connect` rows, and the shapes it names are found with the others (
    // a routing searched the page for the connector and for the shape at each end, and passed over the page's `Connect` rows for each end).
    let ids: HashSet<u32> = tried.iter().map(|next| next.id).collect();
    };
    // What reads the routes just made (the path a row is placed on, a shape tied to it) is worked out before the rows are placed: a row placed on a route that still holds the old
    // legs would put the follower's end where the target was.
    // The rows the followers' ends are glued to are placed on the routes just made, and the ends are worked out from them, before the followers are looked for and routed.
    let tried_ids: Vec<u32> = tried.iter().map(|next| next.id).collect();
    if !rows.is_empty() {
        let changes = connector_glue::changes_of(rows);
    if !next_round.is_empty() {
        let reached: BTreeSet<u32> = targets.iter().chain(&next_round).copied().collect();
    let reader = Reader::new(doc);
    let mut plans = Vec::new();
    let mut labels = Vec::new();
    // The document as the command found it: a fixed route whose ends moved is followed from the route it had there.
    let old = Reader::new(before);
    for next in tried {
        let Some(at) = located.get(&next.id) else { continue };
            Fate::Stays => continue,
            Fate::Square(moved) if moved.same_rows => {
                // The native route's endpoint formulas already drew it in the new frame. Its pin and baseline still need that frame.
                let routed = Routed { points: moved.route.points, pose: reader.pose(&SheetRef::Shape(at.clone())), ours: true };
                labels.extend(label::writes_for(&reader, at, &routed, true, Some(&old)));
                continue;
            }
            Fate::Square(moved) => (plan_squared(&reader, next.id, at, moved.route.points), moved.bend_fraction),
            // A connector routed again because a leg crossed a shape it is glued to keeps the setting that asked for it.
            match anchors.and_then(|held| held.get(&plan.id)) {
                Some(anchor) => labels.extend(label::anchored_writes(&reader, &plan.at, &plan.routed, anchor)),
                None => labels.extend(label::writes_placed(&reader, &plan.at, &plan.routed, plan.routed.ours, Some(&old), plan.label_at)),
            }
            plans.push(plan);
        }
    }
    Ok((plans, labels))
        // The routes are written after the recalculation of the edit, so what reads one (a shape tied to it by `POINTALONGPATH`, a text that shows its length) is worked out again now,
        // with what reads the label cells that were written and the routes the jumps wrote, in one commit within the steps the call has: the drawing holds what a full evaluation gives, and
        // the shape follows the route in the edit that moved it. Past the steps left it is no refusal of the edit (a refit of a group, which is strict, refuses): what was not
        // reached holds what it held, as it did before it was worked out here, and the steps taken are spent.
