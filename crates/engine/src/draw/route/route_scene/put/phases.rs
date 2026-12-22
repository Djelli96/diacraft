    let mut differs: Vec<usize> = Vec::new();
    let (mut seen, mut collision) = (0usize, false);
        if !work.charge_for(Step::Visit, 1) {
            return Err(Stop::Work);
        }
            Some(top) if top.epoch == epoch => collision = true,
            Some(top) => {
                top.epoch = epoch;
                seen += 1;
    let mut next_diff = 0usize;
    for (i, shape) in page.shapes.iter().take(limit).enumerate() {
        let differs_here = differs.get(next_diff) == Some(&i);
        if differs_here {
            next_diff += 1;
        }
            continue;
        }
        // The place of the shape is made for a shape that is read: the others cost no allocation.
            pass.reports.push(ChangedObstacle { id: *id, old: Some(base), new: None });
        }
    }
    }
    pass.reports.shared_sort_by_key(|c| c.id);
    pass.cut.shapes |= page.shapes.len() > limit;
