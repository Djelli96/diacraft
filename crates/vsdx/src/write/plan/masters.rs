        }
        // (A part patched is an edit when its patch changes its bytes: `rewrite_all`. A master that has no part of its own is one through its index.)
        match self.base_master_parts.get(i).cloned().flatten() {
        let index = match self.masters_index.clone() {
            Some(index) => index,
            None => self.create_index("masters", "masters", "Masters", CT_MASTERS)?,
        };
        self.rels_mut(&index)?;
        // **The rows of the masters that get a part of their own**: a row for every picture their shapes name, found before any master is taken out, as for the pages
        // (`page_rows.rs`). They are the masters the file has no row for, and those whose row names no part (`patch::patch_masters`).
            .map(|(_, m)| *m)
            .collect();
        let carried = self.carry_new_masters(&new_parts)?;
        // The masters taken out go in one pass: their relationships, their parts, their types and what only they reached.
        let out = tree.bytes(&index)?;
        self.set_part(&index, out, None);
        let mut pending: Vec<(u32, String)> = Vec::new();
        // The names and the ids are found by walks that go up the numbers once across all the masters made: a master at a time would try the names
        // from the first and collect the ids in use again for each, which is the square of the masters.
        let mut out_of_numbers = false;
        {
            let mut alloc = |m: &Master, is_new: bool| -> Option<String> {
                if !is_new && m.shapes.is_empty() && m.connects.is_empty() {
                    return None;
                }
                let (Some(part), Some(id)) = (self.next_name(&mut names), ids.next()) else {
                    out_of_numbers = true;
                    return None;
                };
                self.reserved.insert(fold(&part));
                self.master_part.insert(m.id, part.clone());
                pending.push((m.id, part));
                Some(id)
            };
        }
        if out_of_numbers {
            return Err(WriteError::Limit("no part name or relationship id was left for a master"));
        }
        for (id, part) in pending {
            let Some(m) = doc.master(id) else { continue };
            let made = carried.get(&id);
            let shapes = made.and_then(|c| c.shapes.as_ref()).unwrap_or(&m.shapes);
            let content = new_content("MasterContents", shapes, &m.connects, &m.ext)?;
            self.set_part(&part, content.bytes(&part)?, Some(CT_MASTER));
            if let Some(made) = made {
                self.write_carried(&part, made)?;
            }
fn master_row_same(a: &Master, b: &Master) -> bool {
    std::ptr::eq(a, b) || (master_attrs(a) == master_attrs(b) && a.sheet == b.sheet && a.passthrough == b.passthrough && a.icon == b.icon)
}

