    style.push(("edgeStyle", if right_angles { "orthogonalEdgeStyle" } else { "none" }.to_owned()));
    if curved {
        style.push(("curved", "1".to_owned()));
    }
    if rounding > 0.0 {
        style.push(("rounded", "1".to_owned()));
        style.push(("arcSize", number(rounding * 2.0 * PX)));
    } else {
        style.push(("rounded", "0".to_owned()));
    }
    let (mut source, mut target) = (None, None);
    for connect in glue {
        let begin = of_begin(connect);
        let Some(to) = mapper.ids.get(&connect.to_sheet).cloned() else {
            continue;
        };
        let part = connect.to_part.unwrap_or(0);
        if let Some(index) = part.checked_sub(100) {
            // An end on the middle of a connector's own path floats on it: no point is written, and draw.io keeps it at the middle.
            if !mapper.floats_on(connect.to_sheet, index) {
                match mapper.point_share(connect.to_sheet, index) {
                    Some((x, y)) => style.extend(fixed_keys(begin, x, y)),
                    None => {
                        continue;
                    }
                }
            }
        } else if part != 3 {
            // Glue to a guide, or to anything else of the shape that the file does not hold.
            // An end glued to the whole of a shape on a route DiaCraft keeps at right angles, and that has a bend, is saved at its place, kept there and not moved to an outline
            // So that draw.io and DiaCraft read it where DiaCraft drew it and not where a floating end would lie (it would slide along its side and add a
            // bend). A route with no bend is one level or upright leg between shapes whose centres are on its line: its ends reopen where they were, and float as they did.
            let (x, y) = end_cells(begin);
            if let Some((x, y)) = mapper.share_in_frame(connect.to_sheet, at) {
                style.extend(fixed_keys(begin, x, y));
            }
        }
        if begin {
            source = Some(to);
        } else {
            target = Some(to);
        }
    }
    for &(begin, line) in held {
        // An end holds on a line is glue to the line, at the end's shares of the box of the line's points.
        let (x, y) = end_cells(begin);
        let written = mapper.ids.get(&line).cloned().zip(mapper.share_in_box(line, at));
        let Some((to, (x, y))) = written else {
            continue;
        };
        style.extend(fixed_keys(begin, x, y));
        if begin {
            source = Some(to);
        } else {
            target = Some(to);
        }
    }
    let (source_point, target_point) = (points.first().copied().unwrap_or_default(), points.last().copied().unwrap_or_default());
    let kind = Kind::Edge { source, target, source_point, target_point, points: waypoints };
    let turn = (!label.value.is_empty()).then(|| turn_of(mapper, node, &sheet)).flatten();
    let Some(rotation) = turn else {
    };
    let mut label_style: Vec<(&'static str, String)> = vec![("edgeLabel", String::new())];
    label_style.extend(keys);
    label_style.push(("rotation", number(rotation)));
    let text_cell = Cell {
        id: format!("{id}_label"),
        parent: id.clone(),
        label: label.value,
        style: label_style,
        link: None,
        shape: Kind::Label { x: at.x, y: at.y, offset: (at.dx, at.dy), size: (0.0, 0.0) },
    };
    let edge = Cell { id, parent, label: String::new(), style, link: None, shape: kind };
    Cells { cell: edge, place: None, label: Some((text_cell, label.placeholders)) }
