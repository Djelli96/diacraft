
/// The most rows of a target's `Connection` section that are read to know whether it has the row a glue names (counted over the shape, its master and its styles before they
/// are merged). A target with more makes no record: a glue to it is left as the file has it.
        let (res, refs) = (self.res, self.refs);
        let rows = self.known.entry(target.shape).or_insert_with(|| {
            let sheet = SheetRef::Shape(refs.get(&target.shape)?.clone());
            let section = SectionKey::new("Connection", None);
            if res.rows_held(&sheet, &section)? > MAX_TARGET_ROWS {
                return None;
            }
            let found = res.effective_row_keys(&sheet, &section)?;
            // A row's number in a formula is its `IX` plus one; a named row has the place it is at (as the engine numbers the points it reads).
            Some(
                found
                    .iter()
                    .enumerate()
                    .map(|(position, row)| match &row.key {
                        RowKey::Ix(ix) => ix.saturating_add(1),
                        RowKey::Name(_) => u32::try_from(position).unwrap_or(u32::MAX).saturating_add(1),
                    })
                    .collect(),
            )
        });
        rows.as_ref().is_some_and(|rows| rows.contains(&target.row))
    }
}

