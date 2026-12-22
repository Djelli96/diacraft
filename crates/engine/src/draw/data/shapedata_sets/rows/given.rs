}

impl Given {
    /// The names a row this field is in can have, in lower case: its own, and the one the record says.
        [Some(self.row.as_str()), Some(self.name.as_str()), record.row_of(self)].into_iter().flatten().map(str::to_lowercase).collect()
    }

    /// Whether the shape's field has this field's label, in any case. A field with no label shows its row name.
        let label = field.label.trim();
        let shown = if label.is_empty() { field.row.as_str() } else { label };
        shown.to_lowercase() == self.label.to_lowercase()
    }
}

/// The fields `set` gives a shape, in its order; of two with one row name, in any case, the first.
    let mut seen = HashSet::new();
    set.fields
        .iter()
        .filter(|f| seen.insert(f.row.to_lowercase()))
        .map(|f| {
            let field = field_of(f);
            let label = clean(&field.label, MAX_TEXT_CHARS, false).trim().to_owned();
            let cut: String = f.row.chars().take(MAX_NAME_CHARS).collect();
            let name = if writable(&cut) { cut } else { name_of(&cut) };
            let name = [name, name_of(&label)].into_iter().find(|n| !n.is_empty()).unwrap_or_else(|| "Property1".to_owned());
            let label = if label.is_empty() { name.clone() } else { label };
            Given { set: set.name.to_string(), row: f.row.to_string(), name, label, field }
        })
        .collect()
}

/// Gives each field that has no row yet the name of a new one, which `taken` (the names the shape uses, lower case) holds then too. A field whose own name is free has it, the first of two of one
/// name; the others are numbered after that, so no number takes a name that a set gives. Two fields with one name and one label are one row. → the fields that make a row and their names, in order.
    let mut firsts: HashMap<(String, String), usize> = HashMap::new();
    let mut made: Vec<(usize, Option<String>)> = Vec::new();
    let mut follows: Vec<(usize, usize)> = Vec::new();
    for (n, g) in given.iter().enumerate().filter(|(n, _)| of.get(*n).is_some_and(Option::is_none)) {
        let at = *firsts.entry((g.name.to_lowercase(), g.label.to_lowercase())).or_insert_with(|| {
            made.push((n, taken.insert(g.name.to_lowercase()).then(|| g.name.clone())));
            made.len() - 1
        });
        follows.push((n, at));
    }
    let named: Vec<(usize, String)> = made
        .into_iter()
        .map(|(n, name)| {
            let name = name.unwrap_or_else(|| {
                let base = given.get(n).map(|g| g.name.as_str()).unwrap_or_default();
                let free = free_name(base, taken);
                taken.insert(free.to_lowercase());
                free
            });
            (n, name)
        })
        .collect();
    for (n, at) in follows {
        if let (Some(place), Some((_, name))) = (of.get_mut(n), named.get(at)) {
            *place = Some(name.clone());
        }
    }
    named
}
