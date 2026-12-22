    // The places a kid names another by are of the part's list; `kids` is the shape's own.
    let base = shape.kids.0 as usize;
    let local = |at: usize| at.checked_sub(base).and_then(|k| kids.get(k));
    let mut paras: Vec<ParaAt> = Vec::new();
    // A soft page break between paragraphs is anchored at the start of the paragraph after it (R10 item 1): the breaks before each paragraph are a range of one list.
    let mut brk: Option<usize> = None;
    let mut breaks: Vec<(usize, usize)> = Vec::new();
    let mut brk_from = 0usize;
            breaks.push((*lead, *end));
            brk.get_or_insert(*lead);
        }
        if let Kid::Para { open, empty, close_start, end, scope, lead, item, list } = kid {
            let item = (*item).and_then(local).and_then(|k| match k {
                Kid::Item { lead, end, children, header, .. } => Some(ItemAt { lead: *lead, end: *end, alone: *children == 1, header: *header }),
                _ => None,
            });
            let list = (*list).and_then(local).and_then(|k| match k {
                Kid::List { lead, end } => Some((*lead, *end)),
                _ => None,
            });
            paras.try_reserve(1).map_err(|_| WriteError::Limit { what: "memory for the paragraphs of a shape", max: paras.len() as u64 })?;
            paras.push(ParaAt {
                open: *open,
                empty: *empty,
                close_start: *close_start,
                end: *end,
                scope: *scope,
                lead: *lead,
                item,
                list,
                brk: brk.take(),
                brks: (brk_from, breaks.len()),
            });
            brk_from = breaks.len();
        }
    }
    // For each step, the paragraph of the file at or after it that is kept or edited (the one an insertion is put before when none comes first).
    let mut following: Vec<Option<usize>> = vec![None; edit.steps.len() + 1];
    for (k, step) in edit.steps.iter().enumerate().rev() {
        following[k] = match *step {
            Step::Keep { old, .. } | Step::Edit { old, .. } => Some(old),
            _ => following[k + 1],
        };
    }
    let mut cache = NearCache { breaks, ..NearCache::default() };
    cache.near_inserted.try_reserve_exact(paras.len()).map_err(|_| WriteError::Limit { what: MEMORY_WORDS, max: paras.len() as u64 })?;
    cache.near_inserted.resize(paras.len(), false);
    {
        let mut prior: Option<usize> = None;
        for (k, step) in edit.steps.iter().enumerate() {
            match *step {
                Step::Keep { old, .. } | Step::Edit { old, .. } => prior = Some(old),
                Step::Insert { .. } => {
                    for beside in [prior, following.get(k).copied().flatten()].into_iter().flatten() {
                        if let Some(slot) = cache.near_inserted.get_mut(beside) {
                            *slot = true;
                        }
                    }
                }
                Step::Remove { .. } => {}
            }
        }
    }
    let mut pending: Option<PendingList> = None;
    for (k, step) in edit.steps.iter().enumerate() {
        if !matches!(step, Step::Insert { .. }) {
            cache.last = None;
        }
        match *step {
            Step::Keep { old, new } => {
                if !incoming.is_empty() {
                let (Some(o), Some(n)) = (o, n) else { return Err(WriteError::Mismatch("a plan names a paragraph the text does not have")) };
                let plan = plans.get_mut(k).and_then(Option::take).ok_or(WriteError::Mismatch("a plan names a paragraph that was not read"))?;
            }
            Step::Insert { new } => {
                let n = edit.new.get(new).ok_or(WriteError::Mismatch("a plan names a paragraph the text does not have"))?;
                let (prev, next) = (before, following.get(k).copied().flatten());
                let mut zeros = incoming.remove(&Target::New(new)).unwrap_or_default();
    if !incoming.is_empty() {
        return Err(WriteError::Mismatch("a zero-width element a text edit carries over was put in no paragraph"));
    }
    Ok(Retexted { styles: cache.inserted, expect: cache.expect })
