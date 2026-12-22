}

impl At<'_> {
    /// Whether this is the cell `User.DiaCraftAddedPoints.Value`.
        name.as_str() == "Value"
            && self.section.is_some_and(|s| s.name.as_str() == "User")
            && self.row.is_some_and(|r| r.name.as_deref() == Some(MARKER_ROW))
    }

    /// The cell as a reference spells it, for the words of a refusal.
        let direct = || CellAddr::direct(name.as_str());
        match (self.section, self.row) {
            (None, _) => direct(),
            (Some(section), None) => CellAddr::in_section(section.name.as_str(), section.ix, name.as_str()),
            (Some(section), Some(row)) => match row.key(section.name.as_str()) {
                Some(key) => CellAddr::in_row(section.name.as_str(), section.ix, key, name.as_str()),
                None => direct(),
            },
        }
    }
}

