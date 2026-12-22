    if connect && (has_box || words.edges.is_some() || words.nudge.is_some() || words.keep || words.rotate.is_some()) {
        return Err(bad(
            "`connect` is for a place, the end of a connector (give `x` and `y`): it does not go with a box (`left`, `bottom`, `right`, `top`), `edges`, `nudge`, `keep` or `rotate`",
        ));
    }
        ((None, None), (Some(l), Some(b), Some(r), Some(t))) => {
            let rect = Rect::of((l, b), (r, t));
    if !words.hovered.is_empty() && !matches!(subject, Subject::Point(_)) {
        return Err(bad(
            "`hovered` goes with a place (`x` and `y`): the extension lines of the shapes the pointer came near pull a drawing tool's point",
        ));
    }
    if words.edges.is_some() && !matches!(subject, Subject::Edges(..)) {
    }
    if words.nudge.is_some() && !matches!(subject, Subject::Box(_)) {
        return Err(bad(
            "`nudge` goes with a box, and not with a place or with `edges`: the box the shapes are in now, which one press of an arrow key moves",
        ));
    }
    if words.lock.is_some() && matches!(subject, Subject::Edges(..)) {
            .map(|f| OwnFrame { centre: (f.centre.0 + r.x0 - b.rect.x0, f.centre.1 + r.y0 - b.rect.y0), ..f }),
        _ => None,
    if let Some(map) = out.as_object_mut() {
        match subject {
            Subject::Point((x, y)) => {
                let (nx, ny) = snapped.apply((x, y));
                map.insert("x".into(), json!(nx));
                map.insert("y".into(), json!(ny));
            }
            Subject::Box(r) => {
                // A press is the distance the command would move the shapes: the snap's, or the tick when it says nothing.
                map.insert("dx".into(), json!(dx));
                map.insert("dy".into(), json!(dy));
                map.insert("left".into(), json!(r.x0 + dx));
                map.insert("bottom".into(), json!(r.y0 + dy));
                map.insert("right".into(), json!(r.x1 + dx));
                map.insert("top".into(), json!(r.y1 + dy));
            }
            Subject::Edges(r, _) => {
                // The box the resize comes to, as `shape.resize` takes it: a snap that would collapse the box is not taken.
                map.insert("left".into(), json!(bx));
                map.insert("bottom".into(), json!(by));
                map.insert("right".into(), json!(bx + bw));
                map.insert("top".into(), json!(by + bh));
            }
        }
    }
