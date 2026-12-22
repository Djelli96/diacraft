    // The master page each copy is a copy of: one that is a background page and no copy itself. A copy of none is read as any master page is.
    let original: Vec<Option<usize>> = masters
        .iter()
        .map(|m| {
            let at = *first_of.get(m.copy_of.as_deref()?)?;
            masters.get(at).filter(|o| o.background.is_some() && o.copy_of.is_none()).map(|_| at)
        })
        .collect();
    let backgrounds = masters.iter().zip(&original).filter(|(m, o)| m.background.is_some() && o.is_none()).count();
        return Err(OdgError::Limit { kind: LimitKind::Pages, max: most as u64 });
    }
        ids.push((m.background.is_some() && original.is_none()).then(|| {
            let id = next;
            next = next.saturating_add(1);
            id
        }));
    }
    let back_page_of: HashMap<String, u32> = first_of
        .iter()
        .filter_map(|(name, &at)| {
            let at = original.get(at).copied().flatten().unwrap_or(at);
            ids.get(at).copied().flatten().map(|id| ((*name).to_owned(), id))
        })
        .collect();
    let mut infos = Vec::with_capacity(masters.len());
    for (at, m) in masters.iter().enumerate() {
        let page = ids.get(at).copied().flatten();
        if let Some(id) = page
            && first_of.get(m.name.as_str()) == Some(&at)
        {
            let place = first_page.saturating_add((id as usize).saturating_sub(first_page));
            r.take_items(1)?;
            r.take_bytes(m.name.len())?;
            r.master_pages.insert(m.name.clone(), place);
        }
        let copy_of = original.get(at).copied().flatten();
        if let Some(of) = copy_of.and_then(|o| masters.get(o)) {
            r.take_items(1)?;
            r.take_bytes(m.name.len().saturating_add(of.name.len()))?;
            r.master_copies.push((m.name.clone(), of.name.clone()));
        }
        infos.push(MasterInfo { page, copy_of, ..m.info.clone() });
    }
    for (i, out) in pages.into_iter().enumerate() {
        let mut page = out.page;
        page.id = u32::try_from(i).unwrap_or(u32::MAX);
        page.back_page = out.master.as_deref().and_then(|m| back_page_of.get(m)).copied();
        let id = page.id;
        if !out.annotations.is_empty() {
            r.gather.pages.push((i, out.annotations));
        }
        doc.pages.push(Arc::new(page));
        index.push(out.index.with_page_id(id));
    }
        // (A copy has no `ID`: it is no page.)
        if let (Some((mut page, shapes_index)), Some(id)) = (m.background, id) {
            page.id = id;
            doc.pages.push(Arc::new(page));
            index.push(shapes_index.with_page_id(id));
        }
    }
