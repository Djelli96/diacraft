use diacraft_doc::{CellAddr, CellEdit, CellWrite, Document, Owner, ShapeRef, SheetRef, Value, WriteOrigin, WriteOutcome};

    check_scope(doc, scope)?;
    crate::draw::text_edit::check_text(with)?;
    let mut work = Work::new(MAX_FIND_STEPS);
    {
        let shared: &Document = doc;
        let worked = Worked::new(shared);
            Some(left) => Problem::failed(format!("that match is not replaced: {}", left.why.words())),
            None => Problem::failed(format!(
                "the text at {start} to {end} is no longer a match: it changed, or the place ({}) is not there",
                spot.kind.word()
            )),
        });
    }
    let steps = work.used();
        && (visit.page != spot.page || visit.shape.id != spot.id)
    {
        return Ok(Flow::Next);
    }
    let mut matches: Vec<(usize, usize)> = Vec::new();
    let mut too_many = false;
        if planned.saturating_add(matches.len()) >= MAX_REPLACEMENTS {
            too_many = true;
            return false;
        }
        matches.push((s, e));
        true
    })?;
    if too_many {
            "more than {MAX_REPLACEMENTS} matches: replace in the selection or one page, or look for something longer"
        )));
    }
    // A shape on a locked layer is not edited: every match of it is left, with nothing planned or charged for it.
    let planned_place = if on_locked {
        Ok((Vec::new(), matches.into_iter().map(|(s, e)| (s, e, Why::Locked)).collect(), None))
    } else {
    };
    let (apply, left, new_text) = match planned_place {
        Ok(planned_place) => planned_place,
        Err(problem) => {
    }
    // Every match counts towards the cap, those that are left as well as those that are replaced.
    let spot = Spot { page: visit.page, id: visit.shape.id, kind: src.kind, row: src.row.clone() };
    for (start, end, why) in left {
    let mut cell_writes: Vec<(SheetRef, CellWrite)> = Vec::new();
    let mut touched: Vec<(SheetRef, CellAddr)> = Vec::new();
    let mut cell_places: Vec<(usize, usize)> = Vec::new();
        let sheet_ref = ShapeRef { owner: Owner::Page(plan.page), path: plan.path.clone() };
        for (place_ix, place) in plan.places.iter_mut().enumerate() {
            match (&place.how, &place.new_text) {
                (How::Name, Some(new)) => {
                    let shape = shape_mut(doc, plan.page, &plan.path).ok_or_else(|| Problem::failed("a shape went away"))?;
                    let old = shape.name.as_deref().filter(|n| !n.is_empty()).map(str::to_owned);
                    let new_name: Arc<str> = Arc::from(new.as_str());
                    match old {
                        Some(old) => {
                            if shape.name_u.as_deref() == Some(old.as_str()) {
                                shape.name_u = Some(Arc::clone(&new_name));
                            }
                            shape.name = Some(new_name);
                        }
                        None => shape.name_u = Some(new_name),
                    }
                }
                (How::Text { .. }, _) => {
                    let Some(Block { parts, ext, over_master }) = place.block.take() else { continue };
                    let shape = shape_mut(doc, plan.page, &plan.path).ok_or_else(|| Problem::failed("a shape went away"))?;
                    // A text replaced to nothing stays an empty `Text` of its own over a master's text.
                    shape.text = kept_over(parts, ext, || over_master);
                    touched.push((SheetRef::Shape(sheet_ref.clone()), CellAddr::direct("TheText")));
                }
                (How::Cell { key, how }, Some(new)) => {
                    let section = if place.kind == Kind::Data { "Property" } else { "User" };
                    let addr = CellAddr::in_row(section, None, key.clone(), "Value");
                    let edit = match how {
                        CellHow::Literal => {
                            CellEdit::Formula { formula: Arc::new(diacraft_formula::parse(&quoted(new))), value: Some(Value::from_text(new)) }
                        }
                        _ => CellEdit::Value(Value::from_text(new)),
                    };
                    cell_writes.push((SheetRef::Shape(sheet_ref.clone()), CellWrite { addr: addr.clone(), edit, origin: WriteOrigin::Drawing }));
                    touched.push((SheetRef::Shape(sheet_ref.clone()), addr));
                    cell_places.push((shape_ix, place_ix));
                }
                _ => {}
            }
        }
    }
    let outcomes = doc.write_batch(cell_writes).map_err(Problem::from)?;
    let mut guarded: Vec<(usize, usize)> = Vec::new();
    for (outcome, at_place) in outcomes.iter().zip(&cell_places) {
        if *outcome != WriteOutcome::Written {
            guarded.push(*at_place);
        }
    }
    let mut shapes = 0_usize;
    for (shape_ix, plan) in plans.iter().enumerate() {
        let mut shape_changed = false;
        for (place_ix, place) in plan.places.iter().enumerate() {
            if guarded.contains(&(shape_ix, place_ix)) {
                for &(start, end) in &place.apply {
                    result.skipped_total = result.skipped_total.saturating_add(1);
                    if result.skipped.len() < MAX_SKIPPED_LISTED {
                        let spot = Spot { page: plan.page, id: plan.id, kind: place.kind, row: place.row.clone() };
                        result.skipped.push(Skipped { spot, start, end, why: Why::NotAllowed });
                    }
                }
                continue;
            }
            result.replaced = result.replaced.saturating_add(place.apply.len());
            shape_changed = true;
        }
        if shape_changed {
            shapes += 1;
            if !pages.contains(&plan.page) {
                pages.push(plan.page);
            }
        }
    }
    result.shapes = shapes;
        let cells = touched.iter().filter(|(sheet, _)| matches!(sheet, SheetRef::Shape(at) if at.owner == Owner::Page(*page))).cloned().collect();
        (*page, cells)
    if let (Some((spot, start, _)), Some(plan)) = (at, plans.first())
        && result.replaced > 0
    {
        result.next = Some(Cursor { spot: Spot { page: plan.page, ..spot.clone() }, offset: start.saturating_add(with.chars().count()) });
    }
