        (true, (Some(bx), Some(by)), (Some(ex), Some(ey))) => {
            let moved = if scaling.beyond() {
                // The master's length times the ratio, along its direction, centred on (x, y) (DROPSCALE-1D-1).
                let (Some(hx), Some(hy)) = (scaling.scale((ex - bx) / 2.0), scaling.scale((ey - by) / 2.0)) else { return Ok(None) };
                let moved = [x - hx, y - hy, x + hx, y + hy];
                if moved.iter().any(|v| !v.is_finite() || v.abs() > MAX_COORD) {
                    return Ok(None);
                }
                moved
            } else {
                // A line goes where the centre is: its ends are the master's, moved so that their middle is (x, y).
                let (dx, dy) = (x - (bx + ex) / 2.0, y - (by + ey) / 2.0);
                [bx + dx, by + dy, ex + dx, ey + dy]
            };
            (vec![("BeginX", moved[0]), ("BeginY", moved[1]), ("EndX", moved[2]), ("EndY", moved[3])], Some(moved))
        }
        _ => (centre_cells(&g, x, y), None),
    };
    let below = descendants(shape, MAX_LISTED_MEMBERS);
    Ok(Some(Layout {
        kind: shape.kind.clone(),
        cells,
        exact,
        factor: scaling.factor(),
        note,
        ends: line,
        members: Vec::new(),
        shapes: 1 + if below <= MAX_LISTED_MEMBERS { below } else { 0 },
    }))
}
    let below = many.len().saturating_add(below_all) <= MAX_LISTED_MEMBERS;
    let (cells, exact) = if scaling.beyond() {
        // The frame is the box times the ratio, the local pin its middle.
        let (Some(w), Some(h)) = (scaling.scale(width), scaling.scale(height)) else { return Ok(None) };
        (vec![("PinX", x), ("PinY", y)], vec![("Width", w), ("Height", h), ("LocPinX", w / 2.0), ("LocPinY", h / 2.0)])
    } else {
    };
    let mut members: Vec<Member> = Vec::with_capacity(placed.len());
    for (at, one_d, g) in placed {
        // The member's cells are its master's pin (or the ends of a line) in the frame of the group: the box's lower-left corner is
        // the origin.
        let (mut cells, mut exact, mut ends) = (Vec::new(), Vec::new(), None);
        if one_d {
            let raw = [n("BeginX") - left, n("BeginY") - bottom, n("EndX") - left, n("EndY") - bottom];
            let names = ["BeginX", "BeginY", "EndX", "EndY"];
            let mut scaled = raw;
            if scaling.beyond() {
                for (slot, v) in scaled.iter_mut().zip(raw) {
                    let Some(v) = scaling.scale(v) else { return Ok(None) };
                    *slot = v;
                }
                exact = names.into_iter().zip(scaled).collect();
            } else {
                cells = names.into_iter().zip(scaled).collect();
            }
            ends = Some(scaled);
        } else {
            let pin = (g.pose.pin.0 - left, g.pose.pin.1 - bottom);
            if scaling.beyond() {
                let (Some(px), Some(py)) = (scaling.scale(pin.0), scaling.scale(pin.1)) else { return Ok(None) };
                exact = vec![("PinX", px), ("PinY", py)];
            } else {
                cells = vec![("PinX", pin.0), ("PinY", pin.1)];
            }
        }
        // The member that stands for a top-level shape is sized as the top-level shape is.
        exact.extend(sizes);
        members.push(Member { of: at, cells, exact, factor: scaling.factor(), ends, below });
    }
    Ok(Some(Layout {
        kind: ShapeType::Group,
        cells,
        exact,
        factor: scaling.factor(),
        note,
        ends: None,
        shapes: 1 + many.len() + if below { below_all } else { 0 },
        members,
    }))
    let (mut left, mut bottom, mut right, mut top) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    let mut below_all = 0_usize;
    for at in many.iter().copied() {
        for (cx, cy) in page_box(&g) {
            left = left.min(cx);
            bottom = bottom.min(cy);
            right = right.max(cx);
            top = top.max(cy);
        }
        if let Some(shape) = master.shapes.get(at) {
            below_all = below_all.saturating_add(descendants(shape, MAX_LISTED_MEMBERS));
        }
    }
    let (width, height) = ((right - left).max(0.0), (top - bottom).max(0.0));
