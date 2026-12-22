    n: u32,
}

impl Ids {
    /// The least `rId` no row of the part has: the walk goes up the numbers once, however many are asked for.
        loop {
            self.n = self.n.checked_add(1)?;
            let id = format!("rId{}", self.n);
            if !self.by_id.contains_key(&id.to_ascii_lowercase()) {
                return Some(id);
            }
        }
