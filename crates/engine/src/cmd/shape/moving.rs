    let (axis, forward) = match (dx != 0.0, dy != 0.0) {
        (true, false) => (Axis::X, dx > 0.0),
        (false, true) => (Axis::Y, dy > 0.0),
    };
    let zoom = ask.map_or(crate::snap::DEFAULT_ZOOM, |a| a.zoom);
        let r = b.rect;
        let moved = Rect { x0: r.x0 + sx, y0: r.y0 + sy, x1: r.x1 + sx, y1: r.y1 + sy };
        // The shapes that kept the box round their corners are counted in the result. What their boxes cost is `b.cost`, paid by the budget of that function.
        snapped.corner_boxes = b.by_corners;
        snapped
    })
}
    // A member or a callout whose move a GUARD refuses is left where it is, and said.
    // A shape named goes no further than its move locks let it, and is listed with words that say why.
    let mut passed = Vec::new();
    let mut split = None;
    let mut split_notes = Vec::new();
    let mut joined = draw::group_drop::Joined::default();
    // A shape its locks left where it was has not arrived anywhere: it joins nothing and is hung on nothing, as a move of it alone changes nothing. It is
    // still one of the shapes the move names, for what they are to each other.
    let stayed: std::collections::HashSet<u32> = locked.iter().filter(|h| h.stayed).map(|h| h.id).collect();
    if moved > 0 {
        // A duct moved with its point onto another duct's joins it.
        crate::stencil::hooks::ducts_arrive(doc, page, &went).map_err(|p| p.into_engine(ID))?;
        // The shapes let go over a group that accepts drops join it, as Add to Group adds them, and a container leaves them to the group.
        joined = super::group_drop::join_dropped(doc, page, into_group, &went).map_err(|p| p.into_engine(ID))?;
        let still: std::collections::HashSet<u32> = stayed.iter().copied().chain(joined.ids.iter().copied()).collect();
        // A shape moved into or out of a container joins or leaves it, and the containers are fitted; a container on a locked layer is
        // passed over, and noted.
        // A door, a window, an opening or a wall fixture moved onto a wall sits in it, and one moved off its wall lets go.
        draw::floorplan::arrive(doc, page, &went).map_err(|p| p.into_engine(ID))?;
    }
    // The shapes whose own edge the snap put on a guide are held to it; the move broke any hold it did not renew. A shape its locks left
    // where it was did not land on a guide, and is not held to one.
    let mut held = snapped.map(|sn| hold(doc, page, &went, sn)).transpose().map_err(|p| p.into_engine(ID))?;
    // One shape moved onto a connector splits it, in this same edit, where the hooks above left it; a move of several shapes splits nothing.
        split = split_landed(doc, page, *id, above, &mut split_notes);
    }
    let changed = moved > 0 || held.as_ref().is_some_and(Held::wrote);
    // The move locks held it all and nothing changed: the move fails.
    if let Some(h) = held.as_mut() {
        h.changed = changed;
    }
    let mut out = json!({ "page": page, "moved": moved });
    note_left(&left, &mut out);
    note_move_locks(&locked, &mut out);
    add_notes(&mut out, split_notes);
    super::group_drop::note_joined(&mut out, &joined);
