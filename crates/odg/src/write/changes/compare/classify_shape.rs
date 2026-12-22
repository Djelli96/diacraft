        own::ShapeChange::Refuse(words) => return Err(WriteError::Unsupported(words)),
        own::ShapeChange::Memory => {
            return Err(WriteError::Limit {
                what: "bytes of memory a save holds (the model and the file read again beside it)",
                max: work.memory_cap,
            });
        }
    };
        own::decide_fill(&mut edit, &d.sheet, |cell| pair.fills.number(&d.sheet, cell, &mut work.cells_compared));
        // The numbers a line end's attributes are worked out from, the shape's own or its line style's.
        own::decide_line_end(&mut edit, &d.sheet, |cell| pair.fills.line_number(&d.sheet, cell, &mut work.cells_compared));
        edit
    let style = match shadow.then(|| pair.places.at(pair.page, d.id)).flatten() {
        Some(at) => {
    // The formula of a connector's end cell is the glue's: it changes when the glue does, and then the connection says so. A formula set on an end with the glue as
    // it was is not written (the file would rebuild the end from its glue), so it is refused in words and not dropped.
    // **An end is judged by its own glue**: the other end of a connector whose one end was glued anew keeps the rule.
    if connector {
        let held: Vec<&&'static str> =
            END_PAIRS.iter().zip(&pair.glue).filter(|(_, glue)| glue.is_none()).flat_map(|(cells, _)| cells.iter()).collect();
        if !own::pose_extras_same(&b.sheet, &d.sheet, held) {
            return Err(WriteError::Unsupported(WORDS_END_FORMULA));
        }
    }
    // **What the file's glue rebuilds is not carried**: the cells of an end that is glued to a point by the formula the reader gives it, or glued to no point (or to none)
    // and a plain place, are what the reader makes of the glue and the end's place written in the file. A copy in DiaCraft's extension would name a shape by the `ID` it has in the
    // session, which the file may number otherwise, so it is left out of what an edit carries and out of what the style carried before.
    let rebuilt: Vec<&'static str> = if connector { rebuilt_end_cells(&d.sheet, &pair.glue) } else { Vec::new() };
    let onto = if connector { glued_onto_new(pair) } else { Vec::new() };
    let delta = delta.and_then(|mut carried| {
        for name in &rebuilt {
            carried.cells.remove(*name);
            carried.removed_cells.retain(|n| n != name);
        }
        (!carried.is_empty()).then_some(carried)
    });
    // A group's own text is written in its face (`face_edit`): `own::shape_change` gives a group no text edit.
    // A turn or a flip of a group of the file is written (the bullet on flips item 5): its members are written by their kinds, as any shape whose page pose changed is, and the
    // group's entry's `turn` follows.
    if group {
        let words = WriteError::Unsupported("a position, size or turn cell that is not a number");
        pair.base.own_turn.ok_or(words.clone())?;
        pair.doc.own_turn.ok_or(words)?;
    }
    // A group's own data (its cells beyond what the markup says) belongs in DiaCraft's document file, keyed by the page and the group's `draw:name` and number
    // The file's entries are made from the model, so a change to it is the file's, and no edit of the group's element. **Its name
    // is the key**, and a change to it is not written (the entry is found by it, and the element's `draw:name` is not regenerated for a group): refused in words.
    if group && delta.as_ref().is_some_and(|d| d.fields) {
        return Err(WriteError::Unsupported(WORDS_GROUP_NAME));
    }
    // A group's frame cells are what the reader rebuilds from the box of its members: no entry of the document file carries them (`ext::docfile::GROUP_FRAME`), so
    // a change of one that is more than a move or a resize (the place of the pin in the box given as a number, a formula set on a frame cell) would be written nowhere
    // and read back as the box's centre, with the save saying nothing: refused in words, as the turn of a group is.
    // (A turn cell the model gained at 0 is the turn the file's group has: it is no pin, and is not refused here.)
        return Err(WriteError::Unsupported(WORDS_GROUP_PIN));
    }
    // **A group's own outline is no edit of its element**: a `draw:g` holds no geometry, and the group's `Geometry` sections are its own data, which its entry in
    // DiaCraft's document file carries from the model, as it carries the rest of the group's sections. A resize of a group that draws a figure of its own (a face's disc, a cylinder's body,
    // a ribbon's panel) changes that figure's values, which reached `Editor::outline` with the group's element and were refused there. A modifier's change is left as it was, and its
    // members' outlines are their own elements' edits, as before.
    // **An outline the file's path does not give back rides in DiaCraft's data**: a custom shape's section a formula hides or a coordinate a formula gives is written as the
    // path its values draw, and its sections are carried, formulas and all.
        let mut carried = delta.unwrap_or_default();
        own::geometry_into_delta(&b.sheet, &d.sheet, &mut carried, &mut work.cells_compared);
        (!carried.is_empty()).then_some(carried)
    } else {
        delta
    let frame = if group || !pair.pose_may_differ { FrameChange::None } else { frame_change(pair, one_d)? };
    let flip = match &frame {
        FrameChange::Reshape { pose, .. } if !group && !one_d => Some(flip_of(pair, pose)?),
        _ => None,
    };
    // The route is written in the page's coordinates (`svg:d`), so a connector whose ends moved (it was moved itself, or its glue was) has it written again
    // even when its own route, in its frame, is as it was (a Data Flow moved after its first save was drawn where it had been).
    // **Rows that spell the route another way are no new route** (the milestone-1 rerun's W1): a connector no edit touched has its rows rebuilt in the
    // engine's form by a later rebuild of line jumps (a hop taken away, a point on a leg dropped), and writing that would draw it elsewhere (its `draw:line-skew` goes
    // with a route written anew). The ends being as they were, its rows are compared by the corners of the route on the page ([`route::corners`]).
    // **A change of the page's height is no edit of a connector**: it keeps `PinY`, so every shape and every connector end moves down the
    // page together and the route cells, which are measured from the page's bottom, stay as they are. The connector keeps its own path through it, shifted by what the page
    // grew (`plan.rs`, `apply_shape`: the file's path is a fixed distance from the page's top), so a route whose corners are the file's is no route to write. **And it is not
    // named again**: a connector whose rows and ends are as they were is routed by nothing, whatever the page's height did; a route the save kept for a hop
    // was said in the save that kept it, and a path with two subpaths, which reads as a route with a second `MoveTo`, is no hop and was never to be said.
    let rows_same = own::route_same(&b.sheet, &d.sheet, &mut work.cells_compared);
    // **The route the file holds is what the model's is compared with, and that is not always the baseline's**: a save that kept the file's path (a hop, said) left the
    // model as the baseline and the file as it was, so a route that lost its hop is the baseline's by its corners and not the file's.
    let mut file_route = None;
    let route = if !connector || (rows_same && !ends_moved) {
        None
    } else if ends_moved {
        let route = doc_route(pair);
        if matches!(route, Route::Unreadable) {
            file_route = file_route_of(pair, &mut work.cells_compared);
        }
        Some(route)
    } else {
        let held = file_route_of(pair, &mut work.cells_compared);
        let route = spelled_route(pair, held.as_deref(), &mut work.cells_compared);
        if matches!(route, Some(Route::Unreadable)) {
            file_route = held;
        }
        route
    };
    // A segment of the fixed geometry's route style (16) that lost an end's glue is a change even when no cell of it did (the shape it was glued to was deleted: the end keeps the place it had):
    // the file may hold it as a polyline, whose glue DiaCraft's data carries, and that edit takes it out (`Tier2Edit::unglued`). For any other it is an edit that writes nothing.
    // The connection points the model changed, as glue points of the file.
    // (A connector's points are carried in DiaCraft's data, LibreOffice dropping the glue points of a `draw:connector`; a `draw:line` keeps them.)
        None
    } else {
        points_edit((b, pair.base.own_turn.unwrap_or(PageTurn::NONE)), (d, pair.doc.own_turn.unwrap_or(PageTurn::NONE)), &mut work.cells_compared)
    // **The connection points of a shape whose pose changed ride in DiaCraft's data where its markup would give them back elsewhere** ([`connection_rows_ride`]): the
    // `Connection` section whole, as an edit of a row is carried (the glue rows), so that a read with DiaCraft's data has the rows the session has.
        let mut carried = delta.unwrap_or_default();
        for section in d.sheet.sections.iter().filter(|s| s.name.as_str() == "Connection") {
            if !carried.sections.iter().any(|s| s.name == section.name && s.ix == section.ix) {
    // **A bevel or a turn is judged by what the shape shows**: its own cells, or its theme's, master's or style sheet's, which can change while no cell of the shape does.
    // A line, a dimension line and a group's face are written with no extrusion: their effect cells are DiaCraft's data only.
    let key = (pair.page.id, pair.doc.id);
    let inherited = work.shown.contains_key(&key);
        && !pair.stamp
        // (The perspective's viewpoint moves with a size, which is a change of the frame above.)
    // Only a shape that carries tier 2 in the file, or whose edit adds some, has the extension looked at: the edit of any other costs what it did.
    // A copy has no tier 2 of its own: an edit that adds some gives it one, and an edit of its style (which names the style of the shape it is a copy of) gives it
    // a style that does not repeat the other shape's `ID` and data.
    // A shape written again for its flips may carry something the new markup does not say (`write::flip`), which the plan puts in: the edit of its data is there for it. **So does a callout or a
    // 3-D scene that is turned**: its frame is written upright, and the turn is DiaCraft's data.
        delta: delta.unwrap_or_default(),
        stale: pair.stale.to_vec(),
        natives: pair.natives.clone(),
        unglued: [false; 2],
        onto,
        glue_now: pair.glue_now.clone(),
        rebuilt,
    // A dimension line of the page written from its second point to its first holds its ends in DiaCraft's data; one written in their own order holds none (the bullet on flips, item 6).
    // (A member of a group is measured as its markup says, whatever is carried.)
    if let Some(edit) = tier2.as_mut().filter(|_| matches!(frame, FrameChange::Ends(_)) && crate::read::is_dimension_line(&b.sheet)) {
        let other_order = pair.doc.parent.is_none() && own::page_flips(&d.sheet, pair.doc.outer_turn).is_some_and(|(x, y)| x != y);
        for name in END_PAIRS.into_iter().flatten() {
            if other_order {
                let key = diacraft_doc::CellName::new(name);
                own::carry(&mut edit.delta, &key, d.sheet.cells.get(&key));
            } else {
                edit.rebuilt.push(name);
            }
        }
    }
