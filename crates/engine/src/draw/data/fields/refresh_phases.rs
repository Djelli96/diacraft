    let res = Resolver::new(&evaldoc);
    let cells = CellReader::new(&evaldoc);
    // What each field shows now: the shape's own text's, or for a text its master gives it, the shape's own rows as the readers show them.
    let inherited_now: Cow<'_, [TextPart]> = if f.inherited {
    } else {
        Cow::Borrowed(&[][..])
    };
    let shown_parts: &[TextPart] = if f.inherited { &inherited_now } else { shape.text.as_ref().map_or(&[][..], |t| t.parts.as_slice()) };
    let mut shown_now: HashMap<u32, &str> = HashMap::new();
    for part in shown_parts {
        if let TextPart::Fld { ix, text } = part {
            shown_now.entry(*ix).or_insert(text.as_ref());
        }
    }
    let mut row_written = false;
    let mut new_texts: Vec<(u32, String)> = Vec::new();
    // Whether the budget ended in this shape: no further field is worked out, and what was written for it stands and is settled like any other.
    let mut spent = false;
    // The `IX` values the shape's master gives rows for, found once for the shape and only when a field has no row of its own.
    let mut inherited: Option<HashSet<u32>> = None;
    for ix in &f.fields {
        if f.inherited {
            // A field of the master's text: the shape's own row keeps the value it shows (`F` `Inh` where the shape holds no formula of it, as the reference application
            // saves it), and the shape is given no `Text`.
            if let Some(text) = &worked.shown
                && shown_now.get(ix).copied() != Some(text.as_str())
                && let Some(edit) = cache_edit(&worked.value)
            {
                row_written = true;
            }
        } else if let Some(text) = &worked.shown
            && shown_now.get(ix).copied() != Some(text.as_str())
        {
            new_texts.push((*ix, text.clone()));
            // The value the row shows is kept with it, where the row works its value out by a formula of its own.
            if value_cell.is_some_and(|c| matches!(c.formula, FormulaSlot::Local(_)))
                && let Some(edit) = cache_edit(&worked.value)
            {
                return Err(Problem::failed("the fields take more work than one call does: name a shape or a page"));
            }
            // A budget the call shares with the pages it reached is spent: the call is refused as a routing that passes it is.
        for row in section.rows.iter() {
            if let Some(RowKey::Ix(ix)) = row.key("Field") {
                rows.entry(ix).or_insert(row);
            }
        }
    }
    }
    // A row that reads the file's name is left alone by a refresh that does not know it: its own formula's, or for a master's text the formula it inherits.
            let upper = s.to_ascii_uppercase();
            upper.contains("FILENAME") || upper.contains("DIRECTORY")
        let Some(shape) = shape_mut(doc, *page, &at.path) else { continue };
        let Some(text) = shape.text.clone() else { continue };
        let by_ix: HashMap<u32, &str> = texts.iter().map(|(i, t)| (*i, t.as_str())).collect();
        let mut parts = text.parts.clone();
        for part in parts.iter_mut() {
            if let TextPart::Fld { ix, text: shown } = part
                && let Some(new) = by_ix.get(ix)
                && shown.as_ref() != *new
            {
                *shown = Arc::from(*new);
                updated += 1;
            }
        }
        shape.text = Some(Arc::new(Text { parts, ext: text.ext.clone() }));
    }
    write_results(doc, results)?;
    updated += rows_updated;
    for (page, at) in changes.iter().map(|(page, at, _)| (page, at)).chain(rows_only.iter().map(|(page, at)| (page, at))) {
        match left.as_deref_mut() {
            // The commit that works out what reads the text, and the routing of the pages it reaches, take their steps off the budget the call shares.
