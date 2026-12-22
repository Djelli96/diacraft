    let mut neighbour = [(prev, true), (next, false)]
        .into_iter()
        .filter_map(|(k, after)| k.map(|k| (k, after)))
        .find(|(k, _)| edit.old.get(*k).is_some_and(|o| o.pp_same(new)));
        let (lead, end) = at.unit().unwrap_or((at.lead, at.end));
        if (if after {
            end
        } else if at.item.is_none() {
            at.before(lead)
        } else {
            lead
        }) < last
        {
            if !outside {
                return Err(WriteError::Unsupported(WORDS_BETWEEN));
            }
            neighbour = None;
        }
    }
    let anchor = prev
        .map(|k| (k, true))
        .or(next.map(|k| (k, false)))
        .ok_or(WriteError::Mismatch("a paragraph is inserted where no paragraph of the file is"))?;
    let bullet = new.pp.as_deref().is_some_and(|p| p.bullet);
    let (style, wrapped, near, as_list) = match neighbour {
        Some((k, after)) => {
            // The neighbour's own style and its own place in a list, whatever its row is: they are what its row says.
            let name = match cache.names.get(&k) {
                Some(found) => found.clone(),
                None => {
                    cache.names.try_reserve(1).map_err(|_| WriteError::Limit { what: "memory for the paragraphs of a shape", max: k as u64 })?;
                    cache.names.insert(k, found.clone());
                    found
                }
            };
            // The neighbour's style is named once more, by the paragraph put beside it.
                && let Some(i) = book.find_def(n, Fam::Paragraph)
            {
                book.add_reference(i);
            }
            let wrapped = match at.item {
                None => false,
                Some(item) if item.alone && !item.header => true,
                Some(_) => return Err(WriteError::Unsupported(WORDS_ITEM)),
            };
            let (lead, end) = at.unit().unwrap_or((at.lead, at.end));
            (
                name,
                wrapped,
                (
                    at,
                    if after {
                        end
                    } else if at.item.is_none() {
                        at.before(lead)
                    } else {
                        lead
                    },
                ),
                false,
            )
        }
        None => {
            // Between two items of one list: no place outside it.
            if let (Some(p), Some(n)) = (prev, next) {
                if before.is_some() && before == after {
                    return Err(WriteError::Unsupported(WORDS_BETWEEN));
                }
            }
    // Where the paragraph goes, and whether that is outside any list: the next one put in at this place goes no earlier than here.
    if cache.last.is_some_and(|(last, _)| place < last) {
        return Err(WriteError::Unsupported(WORDS_BETWEEN));
    }
    cache
        .inserted
        .try_reserve(1)
        .map_err(|_| WriteError::Limit { what: "memory for the paragraphs of a shape", max: cache.inserted.len() as u64 })?;
    cache.inserted.push((new_ix, style.clone()));
    // The neighbours' spans name the styles of the runs they hold: a run of the same row in the new paragraph is given the same.
    let mut maps: Vec<Rc<HashMap<String, String>>> = Vec::new();
    for k in [prev, next].into_iter().flatten() {
    let body = if zeros.is_empty() {
        if cache.checking {
            cache.expect.try_reserve(1).map_err(|_| WriteError::Limit { what: zero::MEMORY_WORDS, max: 0 })?;
            cache.expect.push(zero::Expect::Exact { index: new_ix, items: Vec::new() });
        }
        cache.expect.try_reserve(1).map_err(|_| WriteError::Limit { what: zero::MEMORY_WORDS, max: 0 })?;
        cache.expect.push(zero::Expect::Exact { index: new_ix, items });
        body
    };
    if as_list {
        // An item of a list this save makes: the start tag of the list carries the declarations, and the item and its paragraph none.
        let paragraph = if body.is_empty() { format!("<{t}:p{attr}/>") } else { format!("<{t}:p{attr}>{body}</{t}:p>") };
        let item = format!("<{t}:list-item>{lead}{paragraph}</{t}:list-item>");
        let props = new.pp.clone().ok_or(WriteError::Mismatch("a list item with no row"))?;
        match pending {
            Some(list) if list.place == place && list.props.key == props.key => {
                list.items
                    .try_reserve(1)
                    .map_err(|_| WriteError::Limit { what: "memory for the paragraphs of a shape", max: list.items.len() as u64 })?;
                list.items.push(item);
            }
            _ => {
                *pending = Some(PendingList { place, props, text: pfx.text.clone(), declare: pfx.declare.clone(), items: vec![item] });
            }
        }
        return Ok(());
    }
    let (declare_on_p, declare_on_item) = if wrapped { (String::new(), pfx.declare.clone()) } else { (pfx.declare.clone(), String::new()) };
    let paragraph = if body.is_empty() { format!("<{t}:p{declare_on_p}{attr}/>") } else { format!("<{t}:p{declare_on_p}{attr}>{body}</{t}:p>") };
