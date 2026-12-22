}

impl IdWalk {
    /// The least `rId` not in use, which is then in use. `None` only if the numbers run out.
        loop {
            self.n = self.n.checked_add(1)?;
            let id = format!("rId{}", self.n);
            if self.used.insert(id.clone()) {
                return Some(id);
            }
        }
    }
}

