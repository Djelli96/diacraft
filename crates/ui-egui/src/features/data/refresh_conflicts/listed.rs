        let text = |key: &str| entry.get(key).and_then(Value::as_str).map(str::to_owned);
        let (page, shape) = (id_of(entry, "page")?, id_of(entry, "shape")?);
        Some(Listed {
            set: id_of(entry, "set")?,
            set_name: text("set_name").unwrap_or_default(),
            page,
            page_name: text("page_name").unwrap_or_else(|| format!("Page {page}")),
            shape,
            shape_name: text("shape_name").unwrap_or_else(|| format!("Sheet.{shape}")),
            repeated: entry.get("kind").and_then(Value::as_str) == Some("repeated_row"),
            rows: entry
                .get("rows")
                .and_then(Value::as_array)
                .map(|rows| rows.iter().filter_map(|r| r.as_u64().and_then(|n| u32::try_from(n).ok())).collect())
                .unwrap_or_default(),
            rows_left_out: count_of(entry.get("rows_left_out")),
        })
    }

    /// The line of the list: the data set's name, a colon and the shape's name.
        format!("{}: {}", shown(&self.set_name, NAME_CHARS), shown(&self.shape_name, NAME_CHARS))
    }

