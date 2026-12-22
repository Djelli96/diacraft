        for (k, v) in &e.attrs {
            let v = v.as_str();
            match k.as_str() {
                "ID" => out.id = number(v),
                "ConnectionID" => match number(v) {
                    Some(n) => out.connection = Some(n),
                    // Counts as absent, and is written as it was: the writer writes no number of its own for a set with no connection.
                    None => keep_attr(&mut out.record.attrs, k, v)?,
                },
                "Command" => out.record.command = Some(Arc::from(v)),
                "Name" => out.parts.name = Arc::from(v),
                "TimeRefreshed" => out.parts.settings.time_refreshed = Some(Arc::from(v)),
                "NextRowID" => match number(v) {
                    Some(n) => out.parts.next_row_id = n,
                    None => out.next_row_text = Some(Arc::from(v)),
                },
                "RowOrder" => out.row_order = Some(Arc::from(v)),
                "RefreshOverwriteAll" => out.parts.settings.overwrite = flag(v),
                "RefreshNoReconciliationUI" => out.parts.settings.no_conflict_window = flag(v),
                // One that is no number counts as 0, and is written as it was while the value stays 0 (a writer writes no number of its own for 0).
                "RefreshInterval" => match number(v) {
                    Some(n) => out.parts.settings.interval = n,
                    None => keep_attr(&mut out.record.attrs, k, v)?,
                },
                "Options" => match number(v) {
                    Some(n) => out.parts.settings.options = n,
                    None => keep_attr(&mut out.record.attrs, k, v)?,
                },
                // Never and Always are the rule; any other value counts as Prompt and is kept as read.
                "ReplaceLinks" if matches!(v, "0" | "1") => {
                    out.parts.settings.replace_links = number(v).and_then(LinkReplace::from_code).unwrap_or_default()
                }
                _ if declaration(k, v) => {}
                _ => keep_attr(&mut out.record.attrs, k, v)?,
            }
        }
        // Every one counts, whether it names a column or not.
        if out.key_elements.len() >= MAX_DATA_COLUMNS {
            return Err(Held::because("a key of more columns than the model holds"));
        }
        out.keys.extend(child.attr("ColumnNameID").map(Arc::from));
        if out.maps.len() >= MAX_LINKS_PER_SET {
            return Err(Held::because("more links than the model holds"));
        }
        self.pay(LINK_BYTES)?;
            Some(place) => out.maps.push(place),
            None => out.unnumbered += 1,
        }
        if out.conflicts.len() >= MAX_LINKS_PER_SET {
            return Err(Held::because("more conflicts than the model holds"));
        }
        self.pay(LINK_BYTES)?;
            Some(place) => out.conflicts.push(place),
            None => out.unnumbered += 1,
        }
        self.pay(LINK_BYTES)?;
        match link_rule(child, &out.columns).filter(|rule| out.rules.len() < MAX_LINK_RULES && !out.rules.contains(rule)) {
            Some(rule) => {
                out.record.records.extend(extras.of(DataRecord::Rule(rule.clone())));
                out.rules.push(rule);
            }
            // A rule the model cannot hold, and one that repeats another, stay as they were.
            None => {
                self.keep_child(&mut out.record.kept, typed, child)?;
