
/// A stencil file that was opened: its bytes and document part, and a master's part read when it is asked for.
#[derive(Debug)]
impl Loaded {
    /// The master `spec` is on a page of `units`, as the file holds it. The index says which part a master and units read, so no part is chosen by name and none
    /// the index does not name is read; the part must be the master it should be, and name only masters the index lists.
        let part = record.parts.iter().find(|part| part.master == spec.id).ok_or(Why::WrongFile)?;
        let number = if units == Units::Metric { part.metric } else { part.us };
        let position = *self.positions.get(&number).ok_or(Why::WrongFile)?;
        let read = self.file.master(position);
        self.hold.set(self.base.saturating_add(self.file.cached().bytes));
        let master = read.map_err(|error| why(&error))?;
        if master.raw.get("BaseID") != Some(spec.guid_for(units).as_str()) || !names_only_listed(&master, record) {
            return Err(Why::WrongFile);
        }
        Ok(master)
    }
}

/// Whether every master a shape of `master` names is one the index lists a part for in this stencil.
fn names_only_listed(master: &Master, record: &index::Stencil) -> bool {
    let mut listed: Option<HashSet<u32>> = None;
    let mut stack: Vec<&Shape> = master.shapes.iter().map(AsRef::as_ref).collect();
    while let Some(shape) = stack.pop() {
        let written = shape.raw.get("Master").map(|text| text.parse::<u32>().ok());
        for named in shape.master.map(Some).into_iter().chain(written) {
            let listed = listed.get_or_insert_with(|| record.parts.iter().flat_map(|part| [part.us, part.metric]).collect());
            if !named.is_some_and(|number| listed.contains(&number)) {
                return false;
            }
        }
        stack.extend(shape.children.iter().map(AsRef::as_ref));
    }
    true
}

