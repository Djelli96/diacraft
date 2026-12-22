    named
        .try_reserve(inserted.len())
        .map_err(|_| WriteError::Limit { what: "memory for the paragraphs a save checks", max: inserted.len() as u64 })?;
    for (page, ord, styles) in inserted {
        named.insert((*page, *ord), styles);
    }
    work.order_steps = work.order_steps.saturating_add(inserted.len() as u64);
    // What each shape expects of the zero-width elements put in its paragraphs, indexed once.
    let mut expected_zero: HashMap<(usize, u32), &Vec<zero::Expect>> = HashMap::new();
    expected_zero
        .try_reserve(zeros.len())
        .map_err(|_| WriteError::Limit { what: "memory for the paragraphs a save checks", max: zeros.len() as u64 })?;
    for (page, ord, list) in zeros {
        expected_zero.insert((*page, *ord), list);
    }
