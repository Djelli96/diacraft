
use std::collections::{HashMap, HashSet};

use diacraft_doc::cells_of;
    // What the page lost and gained besides its shapes' own cells, before the shapes are compared: the shapes the model deleted, the levels it reordered, the new
    // shapes, and the glue that went (a connector's end formulas change with it).
    // The layers a new shape is written on are looked at only for a page that gains a shape.
    if !page.new.is_empty() {
    // **The shapes of the file that something names get their `ID`s**: those a formula of a new shape or a new connection names, and those the writing before
    // this one found the file numbers otherwise than the model does. A save that puts, takes away or moves a shape moves places, and the reader numbers by place.
    // The lists of the nodes the model holds as the file has them: a node whose list is another is one that Group, Ungroup, Add to Group or Remove from Group moved.
    let mut moved = vec![false; nodes.doc.len()];
    for (i, d) in nodes.doc.iter().enumerate() {
        let b = nodes.by_ord.get(&d.ord).and_then(|b| nodes.base.get(*b));
        moved[i] = b.is_none_or(|b| b.home != d.home) || d.parent.is_some_and(|p| moved.get(p).copied().unwrap_or(false));
    }
    let regrouped = nodes.doc.iter().any(|d| nodes.by_ord.get(&d.ord).and_then(|b| nodes.base.get(*b)).is_some_and(|b| b.home != d.home))
        || page.new.iter().any(|n| n.in_group.is_some());
    if !page.new.is_empty() || !page.deleted.is_empty() || !page.levels.is_empty() || regrouped {
    // The flips of the shapes connectors are glued to anew: one look at each shape of the page, when any is.
    if !page.new_connects.is_empty() || page.glue.iter().any(|g| g.to.is_some()) {
        let glued_to = page.glue.iter().filter_map(|g| g.to.map(|to| to.target));
        let targets: HashSet<u32> = page.new_connects.iter().map(|c| c.to_sheet).chain(glued_to).collect();
        // The flips as the page shows them (R38 under R60: a target's glue ids are numbered by its page flips).
        let flips = |sheet: &diacraft_doc::Sheet, outer: PageTurn| own::page_flips(sheet, outer).map(|(x, y)| (x == -1.0, y == -1.0));
        work.order_steps = work.order_steps.saturating_add((nodes.doc.len() + page.new.len()) as u64);
        let of_file = nodes.doc.iter().map(|n| (n.id, &*n.shape.sheet, n.outer_turn));
        let of_new = page.new.iter().map(|n| (n.shape.id, &*n.shape.sheet, n.outer_turn));
        page.target_flips = of_file
            .chain(of_new)
            .filter(|(id, _, _)| targets.contains(id))
            .filter_map(|(id, sheet, outer)| flips(sheet, outer).filter(|f| *f != (false, false)).map(|f| (id, f)))
            .collect();
    }
    // What the model did to each end of the connectors whose glue it changed, by the connector's ordinal.
    let mut glue_of: HashMap<u32, [Option<Option<GlueTo>>; 2]> = HashMap::new();
    for edit in &page.glue {
        glue_of.entry(edit.ord).or_default()[usize::from(!edit.start)] = Some(edit.to);
    }
    // The shapes read as copies, by `ID`, indexed once (each is one look, charged as the page's other lookups are).
    work.order_steps = work.order_steps.saturating_add(tier2_in_file.copies().len() as u64);
    for (i, d) in nodes.doc.iter().enumerate() {
        page.survivors.push((d.id, d.ord));
        let Some(&bi) = nodes.by_ord.get(&d.ord) else { return Err(WriteError::Mismatch("a shape of the drawing is not in the file")) };
        let b = nodes.base.get(bi).ok_or(WriteError::Mismatch("a shape of the drawing is not in the file"))?;
        changed_own[i] = !pose_cells_same(&b.shape.sheet, &d.shape.sheet);
        changed_above[i] = d.parent.is_some_and(|p| changed_above.get(p).copied().unwrap_or(false) || changed_own.get(p).copied().unwrap_or(false));
        let dh = page.grew_by();
        let copy = copies.contains(&b.id);
        let glued_anew = glue_of.get(&d.ord).is_some_and(|ends| ends.iter().flatten().flatten().any(|to| matches!(to.at, Joined::New(_))));
        let glue_now = if d.shape.sheet.cell("BeginX").is_some() && (in_file || glued_anew) {
            // The cells of a shape moved into or out of a group are another frame's, whatever they say: its page pose is worked out through each side's map of the groups around it.
            pose_may_differ: changed_own[i] || changed_above[i] || dh != 0.0 || moved[i],
            dh,
            in_file,
            copy,
            glue: glue_of.get(&d.ord).copied().unwrap_or_default(),
            stamp: d.shape.children.is_empty() && page.stamped.contains(&d.id),
            moved: moved[i],
        };
        if !d.shape.children.is_empty() && page.stamped.contains(&d.id) {
            page.stamped_groups.push(d.id);
        }
        // The figure a group of the file draws itself.
        if !d.shape.children.is_empty() {
            let stands = pair.remeasured && dh == 0.0 && same_page_pose(b, d);
            let figured = Pair { pose_may_differ: pair.pose_may_differ && !stands, ..pair };
    // A turn or a flip that DiaCraft's data carries for a member of a turned or flipped group is written as the page shows it (the reader takes it
    // back into the group's frame with the markup's).
    // (A line or a connector is left as it is: the reader takes no turn of the group off its flips, which its markup does not say.)
    if let Some(edit) = change.tier2.as_mut().filter(|_| !change.one_d) {
        if d.outer_turn != own::PageTurn::NONE {
            edit.delta.read_as = cells_of(
            );
        }
        crate::ext::native::turn_cells_on_page(&mut edit.delta.cells, d.outer_turn);
    }
    // A member of a group of the file, and a shape of the file put into a new group (its group is no node, but its `home` is not the page's).
    {
        work.member_positions = true;
    }
    // The ends of this shape that lost their glue: a segment the file holds as a polyline carries its glue in DiaCraft's data, which the edit of its tier 2 takes them out of.
    if let Some(edit) = change.tier2.as_mut() {
        for lost in page.glue.iter().filter(|e| e.to.is_none()) {
            if lost.ord == d.ord {
                edit.unglued[usize::from(!lost.start)] = true;
            }
        }
    }
    if matches!(change.frame, FrameChange::Reshape { .. }) && !change.group {
            change.layer = Some(layer.name);
        }
    }
    page.shapes.push(change);
    // A figure written is on the group's layer, which the page's layers name.
    if !page.faces.is_empty() && !layers_made {
    // The groups of the file the edit changed something under, whose frame is not the box of their members; and what is glued to the groups a note is made of.
    let figures = std::sync::Arc::clone(&work.figures);
