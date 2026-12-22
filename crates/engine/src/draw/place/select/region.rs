        let sheet = SheetRef::Shape(at.clone());
        // A shape that is to lie wholly inside has its box inside the polygon's, and one that is to be touched has its box meeting the polygon's: **but a connector's box is the
        // line between its ends and its route bends away from it**, so a connector is tried by its path whatever its box.
        // Whether the shape is taken by less than all it draws: a path the budget could not pay for, or paths that came to too many pieces.
        let mut coarse = built.too_big > 0;
            // A net, wholly: the box round the corners and the paths, in one test.
            (Some(net), false) => {
                for path in &built.paths {
                    let b = path.bounding_box();
                    if b.x0.is_finite() && b.y0.is_finite() && b.x1.is_finite() && b.y1.is_finite() {
                        all = Rect { x0: all.x0.min(b.x0), y0: all.y0.min(b.y0), x1: all.x1.max(b.x1), y1: all.y1.max(b.y1) };
                    }
                }
                box_inside(&all, &net)
            }
            _ => {
    if polygon.len() > MAX_SELECT_POINTS {
        return Err(Problem::bad(format!("`polygon` holds at most {MAX_SELECT_POINTS} points, and this has {}", polygon.len())));
    }
    if polygon.iter().any(|p| !(p.0.is_finite() && p.1.is_finite())) {
        return Err(Problem::bad("each point of `polygon` must be a pair of finite numbers"));
    }
    let poly = normalised(polygon);
    let mut distinct = poly.clone();
    distinct.shared_sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    distinct.dedup();
    let Some(pbox) = Rect::round(&poly).filter(|_| distinct.len() >= 3) else {
        return Err(Problem::bad("a region needs at least three different points"));
    };
    let rect = as_rect(&poly);
    let k = units_per_inch(doc, page);
    let reader = Reader::new(doc);
    let layers = read_layers(doc, page)?;
    let table: HashMap<u32, &Layer> = layers.iter().map(|l| (l.ix, l)).collect();
    let needs_lists = layers.iter().any(|l| l.lock || !l.visible);
