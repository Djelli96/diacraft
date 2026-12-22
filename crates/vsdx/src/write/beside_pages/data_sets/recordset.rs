    let (connection, command) = connections.of_set.get(&set.id()).cloned().unwrap_or_default();
    let mut attrs = vec![attr("ID", set.id().to_string())];
    attrs.extend(connection.map(|id| attr("ConnectionID", id.to_string())));
    attrs.extend(command.map(|c| attr("Command", c)));
    attrs.push(attr("Name", set.name()));
    attrs.extend(settings.time_refreshed.as_deref().map(|t| attr("TimeRefreshed", t)));
    attrs.push(attr("NextRowID", set.next_row_id().to_string()));
    if rows_read && *set.key() == Key::RowOrder {
        attrs.push(attr("RowOrder", "1"));
    }
    if settings.overwrite {
        attrs.push(attr("RefreshOverwriteAll", "1"));
    }
    if settings.no_conflict_window {
        attrs.push(attr("RefreshNoReconciliationUI", "1"));
    }
    if settings.interval > 0 {
        attrs.push(attr("RefreshInterval", settings.interval.to_string()));
    }
    if settings.options != 0 {
        attrs.push(attr("Options", settings.options.to_string()));
    }
    // A save writes 0, which says the application works the checksum out again; a read-only data set keeps the one read.
    let checksum = record.and_then(|r| r.attrs.get("Checksum")).filter(|_| set.read_only().is_some()).unwrap_or("0");
    attrs.push(attr("Checksum", checksum));
    // The link replace rule: Never as 0 and Always as 1, Prompt with no attribute, or the value a file gave that counts as Prompt while the rule is that (which `with_raw` below keeps).
    match settings.replace_links {
        LinkReplace::Never | LinkReplace::Always => attrs.push(attr("ReplaceLinks", settings.replace_links.code().to_string())),
        LinkReplace::Prompt => {}
    }
    if let Some(record) = record {
        attrs = with_raw(attrs, &record.attrs);
    }
    let mut columns_attrs = Vec::new();
    if let Some(sort) = sets.sort_of(set.id()) {
        columns_attrs.push(attr("SortColumn", &sort.column));
        columns_attrs.push(attr("SortAsc", if sort.ascending { "1" } else { "0" }));
    }
    if let Some(record) = record {
        columns_attrs = with_raw(columns_attrs, &record.columns_attrs);
    }
    if rows_read && let Key::Columns(named) = set.key() {
        let by_id: HashMap<u32, &diacraft_doc::data_sets::Row> = set.rows().iter().map(|r| (r.id, &**r)).collect();
        let mut linked: Vec<u32> = links.iter().map(|l| l.row).collect();
        linked.dedup();
        for identity in named {
            let at = set.columns().iter().position(|c| c.identity == *identity);
            let values = linked
                .iter()
                .filter_map(|id| {
                    let row = by_id.get(id)?;
                    let value = at.and_then(|at| row.values.get(at)).and_then(Option::as_deref).unwrap_or_default();
                    let value = element("RowKeyValue", vec![attr("RowID", id.to_string()), attr("Value", value)], Vec::new());
                })
                .collect();
            let key = element("PrimaryKey", vec![attr("ColumnNameID", identity)], values);
            let map = element(
                "RowMap",
                vec![attr("RowID", l.row.to_string()), attr("PageID", l.page.to_string()), attr("ShapeID", l.shape.to_string())],
                Vec::new(),
            );
            let conflict = element(
                "RefreshConflict",
                vec![attr("RowID", c.row.to_string()), attr("ShapeID", c.shape.to_string()), attr("PageID", c.page.to_string())],
                Vec::new(),
            );
            let (context, label) = match &r.target {
                LinkTarget::Text => ("1", ""),
                LinkTarget::Field(label) => ("2", &**label),
                LinkTarget::Name => return None,
            };
            let attrs = vec![attr("ColumnName", &r.column), attr("ContextType", context), attr("ContextTypeLabel", label)];
            let rule = LinkRule { column: r.column.clone(), target: r.target.clone() };
/// `el` with what the file held on the record `record`.
fn marked(markup: &mut Markup<'_>, record: &DataRecord, mut el: El) -> El {
    markup.put(&mut el, record);
    el
}

