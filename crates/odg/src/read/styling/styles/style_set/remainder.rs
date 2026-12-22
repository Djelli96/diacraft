    let mut holders: Vec<Holder<'t>> = Vec::new();
    for (holder, attribute, value) in &collect.unmapped {
        match holders.iter_mut().find(|h| h.0 == *holder) {
            Some(h) => h.1.push((attribute, value)),
            None => holders.push((holder, vec![(*attribute, *value)], Vec::new())),
        }
    }
    for (holder, child) in &collect.children {
        match holders.iter_mut().find(|h| h.0 == holder.name.as_str()) {
            Some(h) => h.2.push((holder, child)),
            None => holders.push((holder.name.as_str(), Vec::new(), vec![(holder, child)])),
        }
    }
    for a in attrs.iter() {
        bytes = bytes.saturating_add(a.name.len() + a.value.len());
    }
    for (holder, pairs, children) in &holders {
        items = items.saturating_add(3).saturating_add(pairs.len().saturating_mul(2));
        bytes = bytes.saturating_add(holder.len());
        for (n, v) in pairs {
            bytes = bytes.saturating_add(n.len() + v.len());
        }
        for &(prefix, uri) in collect.declared.get(holder).into_iter().flatten() {
            items = items.saturating_add(2);
            bytes = bytes.saturating_add("xmlns".len() + usize::from(!prefix.is_empty()) + prefix.len() + uri.len());
        }
        for (_, child) in children {
    }
    r.take_items(items)?;
    r.take_bytes(bytes)?;
    let mut children: Vec<RawNode> = Vec::new();
    for (holder, pairs, kids) in holders {
        let mut declarations = Vec::new();
        for &(prefix, uri) in collect.declared.get(holder).into_iter().flatten() {
            let name = if prefix.is_empty() { "xmlns".to_owned() } else { format!("xmlns:{prefix}") };
            declarations.push((name, uri));
        }
        let own = RawAttrs::from_pairs(declarations.iter().map(|(k, v)| (k.as_str(), *v)).chain(pairs));
        let mut inner = Vec::with_capacity(kids.len());
        for group in kids.chunk_by(|a, b| std::ptr::eq(a.0, b.0)) {
            if let Some(&(source, _)) = group.first() {
                names.with_child_locals(source, |names| -> Result<(), OdgError> {
                    for (_, child) in group {
                    }
                    Ok(())
                })?;
            }
        }
        children.push(RawNode::Element(RawElement { name: std::sync::Arc::from(holder), attrs: own, children: inner }));
    }
    }
    let mut kept =
        RawElement { name: std::sync::Arc::from(el.name.as_str()), attrs: RawAttrs::from_pairs(attrs.iter().map(|a| (a.name, a.value))), children };
