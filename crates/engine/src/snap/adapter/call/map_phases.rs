        let mut dx = 0.0;
        let mut dy = 0.0;
        for h in &res.hits {
            let Some(target) = target_of(h.kind) else { continue };
            if target == Target::Size {
                // Told below, from its mark: the library's hit says which side was pulled and what it matched, not which of the width and the height.
                continue;
            }
            let anchor = anchor_of(h.side, &query.subject);
        let Some(axis) = page_axis(direction) else {
            // A line along no page axis: a side of the turned subject's own, lined up with the like side of a shape turned alike or with a slanted guide parallel to it.
            if let Some(frame) = self.subject_frame() {
                out.hits.push(own_hit(target, h, direction, &frame, res, &query.subject));
            }
        let line = anchor_at(&query.subject, axis, anchor) + d;
        let mut hit = Hit {
            target,
            axis: Some(axis),
            normal: None,
            line,
            at: None,
            anchor,
            shape: h.id.and_then(|i| u32::try_from(i.0).ok()),
            point: None,
            span: None,
            gap: None,
            extension: None,
        };
        match target {
            Target::Alignment => {
                // How far the line reaches along its own length: the subject's extent across, as it was dragged, and the shape's.
                let mine = along(&region, other(axis));
                let theirs = hit.shape.and_then(|n| page.shapes(doc).find(n)).map(|i| along(&i.bbox, other(axis)));
                hit.span = theirs.map(|t| (mine.0.min(t.0), mine.1.max(t.1)));
                // The adoption's line mark runs from the box to the nearest shape on the line, which may not be the shape that pulled.
                if policy.line_span != cs::LineSpan::Every
                    && let Some(span) = res.marks.iter().find_map(|m| match m {
                        cs::Mark::Line { direction, offset, segment, hit: true, .. }
                            if page_axis(*direction) == Some(axis) && (*offset - hit.line).abs() <= 1.0e-9 * hit.line.abs().max(1.0) =>
                        {
                            let (a, b) = match axis {
                                Axis::X => (segment.p0.y, segment.p1.y),
                                Axis::Y => (segment.p0.x, segment.p1.x),
                            };
                            Some((a.min(b), a.max(b)))
                        }
                        _ => None,
                    })
                {
                    hit.span = Some(span);
                }
            }
            Target::Spacing => {
                let mid = (along(&region, axis).0 + along(&region, axis).1) / 2.0;
                hit.line = mid + d;
                hit.anchor = Anchor::Middle;
                let gap = res.marks.iter().find_map(|m| match m {
                    cs::Mark::Gap { direction, segment, value, subject: true, hit: true, .. } if page_axis(*direction) == Some(axis) => {
                        let (a, b) = match axis {
                            Axis::X => (segment.p0.x, segment.p1.x),
                            Axis::Y => (segment.p0.y, segment.p1.y),
                        };
                        Some((a.min(b), a.max(b), *value))
                    }
                    _ => None,
                });
                if let Some((a, b, value)) = gap {
                    hit.span = Some((a, b));
                    hit.gap = Some(value);
                }
            }
            _ => {}
        }
        for m in &res.marks {
            let cs::Mark::Size { value, side, matched, hit: true, .. } = m else { continue };
            let axis = if (side.p0.y - side.p1.y).abs() <= (side.p0.x - side.p1.x).abs() { Axis::X } else { Axis::Y };
            // The side that moved on that axis; and when both sides of it move or neither (a resize that keeps the proportions grows the other axis about its middle), the
            // middle of the box, which is what the length was matched about.
            let sides = match axis {
                Axis::X => (e.left, e.right),
                Axis::Y => (e.bottom, e.top),
            };
            let anchor = match sides {
                (true, false) => Anchor::Low,
                (false, true) => Anchor::High,
                _ => Anchor::Middle,
            };
            let d = match (anchor, after) {
                (Anchor::Middle, Some(f)) => {
                    let (now, then) = (along(&r, axis), along(&Rect { x0: f.x0, y0: f.y0, x1: f.x1, y1: f.y1 }, axis));
                    finite((then.0 + then.1) / 2.0 - (now.0 + now.1) / 2.0)
                }
                (Anchor::Middle, None) => 0.0,
            };
            let line = anchor_at(&query.subject, axis, anchor) + d;
            out.hits.push(Hit {
                target: Target::Size,
                axis: Some(axis),
                normal: None,
                line,
                at: None,
                anchor,
                shape: matched.and_then(|(id, _)| u32::try_from(id.0).ok()),
                point: None,
                span: None,
                gap: Some(*value),
                extension: None,
            });
            match axis {
        cs::Mark::Place { at, kind, id, number, hit: true } if *kind == h.kind && *id == h.id && *number == h.number => Some(*at),
        _ => None,
    let shape = h.id.and_then(|i| u32::try_from(i.0).ok());
    let point = h.number.filter(|_| target == Target::ConnectionPoint);
    out.hits.push(Hit {
        target,
        axis: None,
        normal: None,
        line: at.x,
        at: Some((at.x, at.y)),
        anchor: Anchor::Point,
        shape,
        point,
        span: None,
        gap: None,
        extension: None,
    });
    if gluing {
        out.glue = match target {
            Target::ConnectionPoint => shape.zip(point).map(|(shape, point)| Glue::ConnectionPoint { shape, point }),
            Target::Vertex => shape.map(|shape| Glue::Vertex { shape }),
            Target::Handle => shape.map(|shape| Glue::Handle { shape }),
            Target::Outline => shape.map(|shape| Glue::Outline { shape }),
            _ => None,
        };
    }
        (Subject::Edges(r, _), Some(f)) => match (axis, anchor) {
            (Axis::X, Anchor::Low) => f.x0 - r.x0,
            (Axis::X, _) => f.x1 - r.x1,
            (Axis::Y, Anchor::Low) => f.y0 - r.y0,
            (Axis::Y, _) => f.y1 - r.y1,
        },
        _ => match axis {
            Axis::X => res.delta.x,
            Axis::Y => res.delta.y,
        },
    }
