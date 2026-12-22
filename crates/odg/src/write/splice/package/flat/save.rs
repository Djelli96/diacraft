        return Err(WriteError::Mismatch(
            "the index is the one a save made for other bytes than these: a save's index goes with the document that save gave",
        ));
    }
    let figures = crate::figures::of(doc);
    work.model_walk_steps = figures.steps;
    let grown = growth(&figures, &original.index.read_cost().figures);
    work.grown_bytes = grown;
    work.estimated_memory = beside.holds(original.index.read_cost());
    work.memory_cap = limits.max_write_memory;
    let baseline_limits = save_limits(limits, original.index.read_cost(), &beside)?;
    let (baseline, base_markers) = match crate::delmarkers::take(&baseline) {
        Some((without, markers)) => (without, std::sync::Arc::new(markers)),
        None => (baseline, std::sync::Arc::default()),
    };
    work.base_del_markers = base_markers;
    let cost = report.work.cost();
    work.estimated_memory = work.estimated_memory.max(beside.holds(&cost));
    work.memory_room = limits.max_write_memory.saturating_sub(work.estimated_memory);
    work.set_tree_room(&cost, limits);
    work.take_markup_layers(&report.native);
    work.baseline_read = report.work;
    let mut diff = compare::compare_with(doc, &baseline, original.index, &report.index, true, limits, work)?;
    let back = &diff.pages_plan.back;
    if !(back.masters.is_empty() && back.removed.is_empty() && back.relayout.is_empty() && back.pages.is_empty() && back.layouts.is_empty()) {
        return Err(WriteError::Unsupported(WORDS_FLAT_BACKGROUND));
    }
