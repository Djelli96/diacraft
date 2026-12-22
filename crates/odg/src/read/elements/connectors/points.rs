    let (s, c) = place.sin_cos();
    let (fx, fy) = (if flip.0 { -1.0 } else { 1.0 }, if flip.1 { -1.0 } else { 1.0 });
    let (x, y) = (Linear { w: (p.0 - 0.5) * fx, ..Linear::ZERO }, Linear { h: (p.1 - 0.5) * fy, ..Linear::ZERO });
    (x.times(c).plus(y.times(-s)), x.times(s).plus(y.times(c)))
    let (vx, vy) = (x.at(size), y.at(size));
    if !(vx.is_finite() && vy.is_finite()) {
        return;
    }
    let b = best.get_or_insert([(vx, x), (vx, x), (vy, y), (vy, y)]);
    if vx < b[0].0 {
        b[0] = (vx, x);
    }
    if vx > b[1].0 {
        b[1] = (vx, x);
    }
    if vy < b[2].0 {
        b[2] = (vy, y);
    }
    if vy > b[3].0 {
        b[3] = (vy, y);
    }
    let direction = match attrs.peek(Ns::Draw, "escape-direction") {
        Some("left") => Some((-1.0, 0.0)),
        Some("right") => Some((1.0, 0.0)),
        Some("up") => Some((0.0, 1.0)),
        Some("down") => Some((0.0, -1.0)),
        _ => None,
    };
    // The way out is the page's own direction on a shape whose box LibreOffice measures ([`Place`]): taken back through the turn and the flips. A kind that was not
    // The glue point's element, held exactly beside the row it made (Glue): its attributes as written (the escape direction, `draw:align`, a position as a percentage or a
    // length), stamped by the row, whole. The element stays in the shape's kept markup, where the splice writer reads it. Charged before it is made.
    let (items, bytes) = attrs.iter().fold((0usize, 0usize), |(i, b), a| (i.saturating_add(2), b.saturating_add(a.name.len() + a.value.len())));
        let held = diacraft_doc::Held {
            group: diacraft_doc::HeldGroup::Glue,
            stamp: Some(diacraft_doc::stamp_row(row)),
            attrs: RawAttrs::from_pairs(attrs.iter().map(|a| (a.name, a.value))),
            kept: diacraft_doc::Passthrough::new(),
        };
        row.ext.make_mut().odf.held = Some(held);
    }
