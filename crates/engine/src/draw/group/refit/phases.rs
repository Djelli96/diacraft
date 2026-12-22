    if reads > allowance.members {
        let why = format!("it has {reads} members and an edit may read {MAX_REFIT_MEMBERS} in all, of which {} are left", allowance.members);
    let (rect, frame, constant_pin) = {
        let reader = Reader::new(doc);
        let plain = ["Width", "Height", "PinX", "PinY"].iter().all(|name| formula_of(&reader, &group, name).is_none())
            && [("LocPinX", "Width"), ("LocPinY", "Height")]
                .iter()
                .all(|(name, of)| formula_of(&reader, &group, name).is_none_or(|f| is_half_of(&f, of)));
        let carried = member_refs.iter().zip(now.children.iter()).all(|(member, shape)| can_be_carried(&reader, member, group_id, glued, shape.id));
        if !plain || !carried {
        let constant_pin = ["LocPinX", "LocPinY"].map(|name| formula_of(&reader, &group, name).is_none());
        (rect, Frame::of(&reader, &group), constant_pin)
    };
    let size = (rect.x1 - rect.x0, rect.y1 - rect.y0);
    let middle = rect.middle();
    let pin = frame.pose.up(middle);
    if ![rect.x0, rect.y0, size.0, size.1, pin.0, pin.1].iter().all(|v| v.is_finite() && v.abs() <= MAX_COORD) {
    }
    let moved = rect.x0.abs() > SAME_PLACE || rect.y0.abs() > SAME_PLACE;
        let (rows, free) = (own_point_rows(now), allowance.own_points);
        if rows > free {
                group: group_id,
                why: format!(
                    "it has {rows} rows of its own geometry, connection points and controls, and an edit may carry {MAX_OWN_POINT_ROWS} of them in all, of which {free} remain"
                ),
            });
        }
        let weight = own_point_weight(now);
        if weight > free {
                group: group_id,
                why: format!(
                    "its {rows} rows of its own geometry, connection points and controls weigh {weight} (a row of two points counts for two), and an edit may carry {MAX_OWN_POINT_ROWS} in all, of which {free} remain"
                ),
            });
        }
        allowance.own_points = free - weight;
    }
    ];
    let writes: Vec<(&'static str, f64)> =
        wants.iter().filter(|(_, was, now, written)| *written && (now - was).abs() > SAME_PLACE).map(|(name, _, now, _)| (*name, *now)).collect();
    let stale: [bool; 2] = [
        !constant_pin[0] && (local_pin.0 - frame.pose.loc.0).abs() > SAME_PLACE,
        !constant_pin[1] && (local_pin.1 - frame.pose.loc.1).abs() > SAME_PLACE,
    ];
    let mut written: Vec<Vec<&'static str>> = Vec::new();
    if moved {
        let items: Vec<Lift> = member_refs
            .iter()
            .map(|(at, m)| Lift { id: m.id, at: at.clone(), by: Affine::translation(-rect.x0, -rect.y0) })
            .collect();
        written = lift(&mut trial, &items, glued)?;
    }
    let given: Vec<(SheetRef, CellWrite)> = [("LocPinX", held.0 / 2.0, stale[0]), ("LocPinY", held.1 / 2.0, stale[1])]
        .into_iter()
        .filter(|(_, _, stale)| *stale)
        .filter_map(|(name, half, _)| {
            let edit = CellEdit::Cached { value: Value::from_number(half)?, error: None, unit: None };
            Some((group.clone(), CellWrite { addr: CellAddr::direct(name), edit, origin: WriteOrigin::Evaluation }))
        })
        .collect();
    if !given.is_empty() {
        trial.write_batch(given)?;
    }
    changed.extend(["PinX", "PinY", "Width", "Height", "LocPinX", "LocPinY"].map(|name| (group.clone(), CellAddr::direct(name))));
    changed.extend(own);
