    }
    // A master whose drop places a group a rule builds places that group and no shape of its own (`cmd/stencils.rs`).
    if let Some(group) = spec.built_group() {
    }
    // The Swimlane and the Separator of the Cross-Functional Flowchart stencil are inserted in the lanes and the phases, not dropped as shapes of their own.
    if stencil::hooks::lays_lanes(spec) {
            // preview takes it (`snap::drop_preview`): a built-in master is drawn at 1:1, and beyond the range of eight the pool keeps its size on paper (the master's times the ratio, which is `k`);
            // within it, its drawing size.
            // The size and the drawing units that one inch of it is in: the least of a lane is held to the size in its own unit.
            let (size, inch) = draw::drop_scale::built_in_fit(spec.width, spec.height, k);
    // A position of the ten org chart families is dropped as the master of the same kind in the chart's family, in this same edit; one dropped in its
    // place is its own stencil's master, so the stencil asked for no longer names it.
    let dropping = draw::relayout::org_family::drop_master(doc, page, spec);
    let (spec, from) = (dropping.spec, if dropping.family.is_some() { None } else { from });
    // The new shape joins the layers the master names in the stencil it is dropped from.
    // The stencil is named to the drop by its id, whichever of its titles the caller wrote.
    let held = from.and_then(stencil::named_stencil).map(|stencil| stencil.id);
    let before = doc.page(page).map_or(0, |p| p.shapes.len());
    let mut info = draw::drop_shape_from(doc, page, spec, (x * k, y * k), above, draw::Follow::Page, held)?;
    // A drop from a stencil that lists another's master, where something differs, writes it on the instance.
    if let Some(stencil) = from.and_then(stencil::named_stencil)
        && let Some((width, height)) = draw::apply_membership(doc, page, info.id, stencil.id, spec)?
    {
        (info.width, info.height) = (width, height);
    }
    crate::draw::layers::join_active(doc, page, info.id)?;
    // The shape is snapped where it fell, in the same undo step.
    draw::fit_page(doc, page, &[info.id])?;
    // Pulled to a guide, it is held to it.
    let snapped = snapped.map(|sn| hold(doc, page, &[info.id], sn)).transpose()?;
    // A door, a window, an opening or a wall fixture dropped on a wall sits in it, in the same undo step.
    draw::floorplan::arrive(doc, page, &[info.id])?;
    // A shape let go over a group that accepts drops joins it, and a container leaves it to the group.
    let joined = super::group_drop::join_dropped(doc, page, into_group, &[info.id])?;
    // A shape dropped inside a container joins it; one on a locked layer is passed over, and noted.
    let locked = if joined.ids.is_empty() { draw::container::arrive(doc, page, &[info.id])?.locked } else { Vec::new() };
    let notes = draw::container::locked_notes(doc, page, &locked)?;
    // A duct dropped with its point on another duct's turns into place, takes its size and glues to it, in the same undo step.
    crate::stencil::hooks::ducts_arrive(doc, page, &[info.id])?;
    // A position of an org chart dropped inside another becomes its report, and the chart is laid out again, in this same edit.
    let mut notes = notes;
    notes.extend(left);
    // A calendar, a Gantt Chart frame or a timeline builds itself with its defaults, and a milestone or an event takes its dates from where it lands, in this same edit.
    notes.extend(crate::schedule::on_drop(doc, page, info.id, spec.id, (x * k, y * k), today, above.max(info.id))?);
    // A wireframe bar or list fills itself with its items, in this same edit.
    notes.extend(stencil::hooks::wireframe_items(doc, page, info.id, spec.id, above.max(info.id))?);
    // A UML classifier makes its items, in this same edit, and is as tall as they are: the answer says its size as it now stands.
    if !stencil::hooks::uml_items(doc, page, info.id, spec.id, above.max(info.id))?.is_empty()
        && let Some(frame) = draw::shape_frame(doc, page, info.id)
    {
        (info.width, info.height) = (frame.width, frame.height);
    }
    // A task list fills itself with its tasks, in this same edit.
    notes.extend(stencil::hooks::task_items(doc, page, info.id, spec.id, above.max(info.id))?);
    // A page that has a theme gives it to the new shape (`theme/apply.rs`), in the same undo step, once the builders above have made what the drop makes: the items a
    // list fills itself with, and every other top-level shape (a Gantt chart's rows and columns, a timeline's parts: the last ones of the page's list), in one pass, so that they
    let made = dropped_tops(doc, page, before, info.id);
    crate::theme::new_shapes(doc, page, &made, follow)?;
    // A valve dropped on a pipeline splits it, in this same edit; a split that fails leaves the valve where it fell, and says so.
    let split = match stencil::hooks::split_pipeline(doc, page, info.id, spec, (x * k, y * k), above.max(info.id)) {
        Ok(split) => split.map(|done| (done.cut, done.added)),
        Err(problem) => {
            notes.push(format!("the pipeline under the valve was not split: {}", problem.message));
            None
        }
    };
    // A dimension, a Room measure or a title block shows what its fields work out to where it lands.
    stencil::hooks::show_fields(doc, page, info.id, spec, now);
    // A shape dropped on a connector splits it, in this same edit. It comes last, so that it reads the shape where the hooks
    // above left it and as they built it; a valve that split a pipeline and a position that became a report made a connector of their own, and split nothing more.
    let split = match (split, &linked) {
        (Some(done), _) => Some(done),
        (None, Some(_)) => None,
        (None, None) if joined.ids.is_empty() => split_landed(doc, page, info.id, above.max(info.id), &mut notes),
        (None, None) => None,
    };
    let mut out =
        json!({ "id": info.id, "master": info.master, "name": info.name, "page": page, "width": info.width / k, "height": info.height / k });
    notes.extend(info.note.clone());
    if let Some(factor) = info.drop_scale {
        out["drop_on_page_scale"] = json!(factor);
    }
    if !notes.is_empty() {
        out["notes"] = json!(notes);
    }
    super::group_drop::note_joined(&mut out, &joined);
    if let Some(done) = &linked {
        out["reports_to"] = json!(done.manager);
        out["connector"] = json!(done.linked.connector);
    }
    add_split(&mut out, split);
    // The chart's family, when the master dropped is not the one asked for.
    if let Some(look) = family {
        out["family"] = json!(look.word());
    }
    add_snap(&mut out, snapped.as_ref());
