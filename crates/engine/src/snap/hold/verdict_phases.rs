    let points = match sheet {
        SheetRef::Shape(at) if rows.keys().any(|cell| via_of(reader, sheet, cell).is_some()) => reader.connection_points(at),
        _ => Vec::new(),
    };
    let on_its_line = |cell: &'static str, guide: u32| {
        let Some((axis, anchor)) = place_of(cell) else { return false };
        let edge = match (anchor, via_of(reader, sheet, cell)) {
            (_, Some(n)) => match points.iter().find(|p| p.index.saturating_add(1) == n) {
                Some(p) => {
                    if axis == Axis::X {
                        p.x
                    } else {
                        p.y
                    }
                }
                None => return false,
            },
            (Anchor::Low, None) => low,
            (Anchor::Middle, None) => low + size / 2.0,
            (Anchor::High, None) => low + size,
            (Anchor::Point, None) => return false,
        };
            // The free axis of a hold to one guide: its middle cell has no row.
            None if rows.len() == 1 => {}
        _ => reader.number(sheet, cell),
    };
    let via = |cell: &str| via_of(reader, sheet, cell);
        (1, Some((glued, guide)), None) | (1, None, Some((glued, guide))) => {
            Verdict::Renew(Form::One { glued, guide, value: value(glued), via: via(glued) })
        }
            Verdict::Renew(Form::Point { guide: upright, x: (xc, value(xc)), y: (yc, value(yc)) })
        }
        (2, Some((xc, upright)), Some((yc, level))) => {
            Verdict::Renew(Form::Crossing { x: (xc, upright, value(xc)), y: (yc, level, value(yc)), via: [via(xc), via(yc)] })
        }
        _ => Verdict::Release,
    }
