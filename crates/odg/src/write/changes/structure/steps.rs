        (0..n).map(Some).collect()
    } else {
        if flat {
            // The same pages in another order are a move, and another number of pages an addition or a deletion: a flat drawing has no way to write either. The same number of
            // pages under other `ID`s is a change of the pages' own fields, which it refuses as it refuses the document file's data.
            let moved = n == held.pages() && by_id(doc, held).is_ok_and(|m| m.iter().all(Option::is_some));
            return Err(if n == held.pages() && !moved { refuse("a change of a page's own fields, size or layers") } else { refuse(FLAT_PAGES) });
        }
        by_id(doc, held)?
    };
    let mut replaced = false;
    if !flat {
        for (page, slot) in doc.pages.iter().zip(matched.iter_mut()) {
            let Some(h) = *slot else { continue };
            let saved = held.page(h).and_then(|e| e.saved());
            let Some(was) = saved.map(|p| &**p).or_else(|| base.pages.get(h).map(|p| &**p)) else { continue };
    let mut foreground = 0usize;
    for at in 0..held.pages() {
        let (Some(h), Some(f)) = (held.page(at), fresh.page(at)) else {
            return Err(WriteError::Mismatch("the index does not hold the pages of the drawing"));
        };
        if h.source != f.source {
            return Err(WriteError::Mismatch("the index does not say where the pages came from"));
        }
        if matches!(h.source, PageSource::Page(_)) {
            foreground += 1;
        }
    }
    st.elements = foreground;
    st.template = (0..held.pages()).find(|at| matches!(held.page(*at).map(|e| e.source), Some(PageSource::Page(_))));
    let mut seen_background = false;
    let mut last_background: Option<usize> = None;
    let mut kept_places: Vec<usize> = Vec::new();
    for (at, page) in doc.pages.iter().enumerate() {
        let entry = st.matched.get(at).copied().flatten();
        let source = entry.and_then(|h| held.page(h)).map(|e| e.source);
        match source {
            Some(PageSource::Page(k)) => {
                if seen_background && slow {
                    return Err(refuse(AFTER_BACKGROUND));
                }
                if page.background {
                    return Err(WriteError::Unsupported("a change of a page's own fields, size or layers"));
                }
                st.order.push(Slot::Old(k));
                kept_places.push(k);
            }
            Some(PageSource::MasterPage(m)) => {
                seen_background = true;
                if !page.background {
                    return Err(WriteError::Unsupported("a change of a page's own fields, size or layers"));
                }
                if slow && last_background.is_some_and(|l| l >= m) {
                    return Err(refuse(AFTER_BACKGROUND));
                }
                last_background = Some(m);
            }
            None => {
                // A new background page is a new master page (`backgrounds.rs`), not an element among the pages.
                if page.background {
                    seen_background = true;
                    continue;
                }
                if seen_background {
                    return Err(refuse(AFTER_BACKGROUND));
                }
                check_new(page)?;
                st.order.push(Slot::New(at));
            }
        }
    }
    let mut used: HashSet<usize> = HashSet::new();
    for h in st.matched.iter().flatten() {
        used.insert(*h);
    }
    let mut gone: Vec<(usize, usize)> = Vec::new();
    for at in 0..held.pages() {
        if used.contains(&at) {
            continue;
        }
        match held.page(at).map(|e| e.source) {
            Some(PageSource::Page(k)) => {
                gone.try_reserve(1).map_err(|_| WriteError::Limit { what: "memory for the pages taken away", max: gone.len() as u64 })?;
                gone.push((k, at));
            }
            // A background page taken away takes its master page out (`backgrounds.rs`).
            Some(PageSource::MasterPage(_)) => {}
            None => return Err(WriteError::Mismatch("the index does not hold the pages of the drawing")),
        }
    }
    gone.sort_unstable();
    (st.deleted, st.deleted_held) = gone.into_iter().unzip();
    for (at, page) in doc.pages.iter().enumerate() {
        let Some(h) = st.matched.get(at).copied().flatten() else { continue };
        let was = base.pages.get(h).map(|p| &p.name);
        if was.is_some_and(|w| **w != *page.name) {
            // A background page is a master page, named by its display name: this save does not rename one.
            if page.background {
                return Err(WriteError::Unsupported("a change of a page's own fields, size or layers"));
            }
            st.renamed.push(at);
        }
    }
    if st.order.is_empty() && st.any() {
        return Err(refuse(NO_PAGE));
    }
    if st.order.iter().any(|s| matches!(s, Slot::New(_))) {
        st.base_sheets = base.pages.iter().map(|p| Arc::clone(&p.sheet)).collect();
    }
    for &k in &st.deleted {
        let page = scan_pages.get(k).ok_or(WriteError::Mismatch("a page taken away is not in the part"))?;
        ed.splicer.remove(page.lead, page.end);
        if let Some(book) = ed.book.as_mut() {
            book.unit_removed(page.lead, page.end, ed.work);
        }
        out.gone.insert(u32::try_from(k).unwrap_or(u32::MAX), filled(page.shapes.len().saturating_add(1), true)?);
    }
    let foreground: Vec<&Arc<Page>> = ctx.doc.pages.iter().filter(|p| !p.background).collect();
    if foreground.len() != st.order.len() {
        return Err(WriteError::Mismatch("the pages of the drawing are not the pages the save leaves"));
    }
    let old: Vec<usize> = st
        .order
        .iter()
        .filter_map(|s| match s {
            Slot::Old(k) => Some(*k),
            Slot::New(_) => None,
        })
        .collect();
    let first_stay = old.iter().find(|k| stay.contains(k)).and_then(|k| scan_pages.get(*k)).map(|p| p.lead);
    let front = first_stay.or_else(|| scan_pages.first().map(|p| p.lead));
        .first()
        .and_then(|p| ed.bytes.get(p.lead..p.open.0))
        .filter(|b| b.len() <= 64 && b.iter().all(|c| matches!(c, b' ' | b'\t' | b'\n' | b'\r')))
        .and_then(|b| std::str::from_utf8(b).ok())
        .unwrap_or_default()
