    // A design of several paints is a group: the callout and its members count.
    let each = style.members().saturating_add(1);
    if count.saturating_add(wanted.saturating_mul(each)) > MAX_SHAPES_PER_PAGE {
        return Err(Problem::failed(format!("a page holds at most {MAX_SHAPES_PER_PAGE} shapes")));
    }
    let (size_x, size_y) = style.size_in(units);
    let (width, height) = (size_x * k, size_y * k);
    let mut target_ats: Vec<ShapeRef> = Vec::with_capacity(wanted);
    {
        let reader = Reader::new(doc);
        let sheet = SheetRef::Page(page);
        let (page_w, page_h) = (reader.number(&sheet, "PageWidth"), reader.number(&sheet, "PageHeight"));
        if targets.is_empty() {
            let (x, y) = at.unwrap_or((page_w * 0.5, page_h * 0.5));
            plans.push(((x, y), None));
        } else {
            let mut seen: HashSet<u32> = HashSet::new();
            let unique: Vec<u32> = targets.iter().copied().filter(|id| seen.insert(*id)).collect();
            // The targets are found by one walk of the page, not a search of it for each.
            let found: HashMap<u32, ShapeRef> = found_in(doc, page, &unique)?.into_iter().collect();
            for id in unique {
                let t_at = found.get(&id).cloned().ok_or_else(|| Problem::bad(format!("page {page} has no shape {id}")))?;
                target_ats.push(t_at.clone());
                let shape = doc.shape(&t_at).ok_or_else(|| Problem::failed("the shape went away"))?;
                if t_at.path.len() != 1 {
                    return Err(Problem::bad(format!(
                        "shape {id} is inside a group: a callout points at a shape of the page's top level, so tie it to the group"
                    )));
                }
                if shape.kind == ShapeType::Guide {
                    return Err(Problem::bad(format!("shape {id} is a guide: a callout cannot point at one")));
                }
                let t_sheet = SheetRef::Shape(t_at.clone());
                let held = Ties::of_sheet(&reader, &t_sheet).count(CALLOUTS);
                if held >= MAX_CALLOUTS_PER_SHAPE {
                    return Err(Problem::failed(format!("shape {id} has {held} callouts, the most a shape has")));
                }
                let corners = reader.corners(&t_at);
                let (mut lo, mut hi) = ((f64::INFINITY, f64::INFINITY), (f64::NEG_INFINITY, f64::NEG_INFINITY));
                for (x, y) in corners {
                    lo = (lo.0.min(x), lo.1.min(y));
                    hi = (hi.0.max(x), hi.1.max(y));
                }
                if !(lo.0.is_finite() && lo.1.is_finite() && hi.0.is_finite() && hi.1.is_finite()) {
                    return Err(Problem::failed(format!("shape {id} has no box on the page")));
                }
                let gap = GAP * k;
                // Up and to the right of the shape, or to its left when the leader leaves by the right side of the callout; the other way when the page has no room.
                let (right_of, left_of) = (hi.0 + gap * 0.5 + width * 0.5, lo.0 - gap * 0.5 - width * 0.5);
                let (mut cx, other) = if style.faces_right() { (left_of, right_of) } else { (right_of, left_of) };
                let mut cy = hi.1 + gap + height * 0.5;
                if page_h > 0.0 && cy + height * 0.5 > page_h {
                    cy = lo.1 - gap - height * 0.5;
                }
                if page_w > 0.0
                    && (cx + width * 0.5 > page_w || cx - width * 0.5 < 0.0)
                    && other - width * 0.5 >= 0.0
                    && other + width * 0.5 <= page_w
                {
                    cx = other;
                }
                // A shape that has callouts already gets the next one above the last.
                cy += f64::from(u32::try_from(held).unwrap_or(u32::MAX)) * (height + gap * 0.3);
                plans.push(((checked("x", cx)?, checked("y", cy)?), Some(id)));
            }
        }
    }
    let mut ids: Vec<u32> = Vec::with_capacity(plans.len());
    for k_id in 0..plans.len() {
        // The callouts and their members take consecutive `ID`s: `each` for every callout.
        ids.push(id);
    }
    let mut added: Vec<Added> = Vec::with_capacity(plans.len());
    for ((pin, target), id) in plans.iter().zip(ids) {
        let shape = callout_shape(id, style, &frame, text);
        page_mut(doc, page).ok_or_else(|| Problem::failed("the page went away"))?.push_shape(Arc::new(shape));
    // The ties are made with the shapes in the page, so that the formulas find their sheets.
    let mut writes = Vec::new();
    for (k_at, a) in added.iter().enumerate() {
        if let (Some(target), Some(t_at)) = (a.target, target_ats.get(k_at)) {
            let place = u32::try_from(base.saturating_add(k_at)).map_err(|_| Problem::failed("a page holds too many shapes"))?;
            let c_at = ShapeRef { owner: Owner::Page(page), path: vec![place] };
            writes.extend(tie_writes_for(doc, page, (a.id, &c_at), (target, t_at))?);
        }
    }
