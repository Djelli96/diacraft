
impl Builder {
    /// Gives the made connector `shape` the rows the ends on it added, charged to the work and the memory of the model as every section is (its place in the sheet's list was paid with
    /// the sheet).
        let Some(section) = target.section(&mut self.forms())? else { return Ok(()) };
        let (mut bytes, mut items) = (cost::section(section.rows.capacity()), 1usize);
        for row in &section.rows {
            let (b, n) = cost::row(row);
            bytes = bytes.saturating_add(b);
            items = items.saturating_add(n);
        }
        reading.charge(Unit::ModelItems, u64::try_from(items).unwrap_or(u64::MAX))?;
        self.tally.charge(bytes)?;
        match self.let_go.as_mut() {
            // A read that only counts keeps no sheet whole: the rows are let go, as the sections of the shape were.
            Some(gone) => *gone = gone.saturating_add(u64::try_from(bytes).unwrap_or(u64::MAX)),
            None => Arc::make_mut(&mut Arc::make_mut(shape).sheet).sections.push(Arc::new(section)),
        }
        Ok(())
    }
}
