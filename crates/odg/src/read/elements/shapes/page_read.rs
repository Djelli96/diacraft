    // A connector names a shape the page models.
    let mut ids = connectors::Ids::default();
    for (name, key) in &pass.names {
        if let Some(n) = pass.numbers.get(key).filter(|n| n.modelled) {
            ids.by_name.insert(*name, n.id);
            if pass.flipped.contains(key) {
                ids.flipped.insert(n.id);
            }
            // A copy is read without DiaCraft's data, so its rows are the reader's: the standard four and the listed points from 4.
            if pass.own.contains(key) && !n.copy {
                ids.own.insert(n.id);
            }
            // A copy is read without DiaCraft's data, so a group's sides are the entry's of the group itself.
            if let Some(sides) = pass.sides.get(key).filter(|_| !n.copy) {
                ids.sides.insert(n.id, *sides);
            }
            if let Some(placed) = pass.placed.get(key).filter(|_| !n.copy) {
                ids.placed.insert(n.id, *placed);
            }
        }
    }
    if !sc.glued.is_empty() {
        sc.modelled_ids();
        let held = sc.modelled.take().unwrap_or_default();
        let mut missing: u64 = 0;
        for connect in std::mem::take(&mut sc.glued) {
            if held.contains(&connect.to_sheet) {
                sc.connects.push(connect);
            } else {
                missing = missing.saturating_add(1);
            }
        }
        if missing > 0 {
            r.warn_counted("diacraft_glue_target_missing", missing, || {
                "a segment's glue in DiaCraft's data names a shape the page does not hold, and is left out".to_owned()
            });
        }
    }
    let mut order: Vec<(i64, usize)> = shapes.iter().enumerate().map(|(at, b)| (b.z.unwrap_or(at as i64), at)).collect();
    order.sort_unstable();
    let mut taken: Vec<Option<Built>> = shapes.drain(..).map(Some).collect();
