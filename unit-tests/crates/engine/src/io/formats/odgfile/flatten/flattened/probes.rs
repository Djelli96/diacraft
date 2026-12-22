    pub(crate) fn contains(&self, page: u32, shape: u32) -> bool {
        self.entries.contains_key(&(page, shape))
    }
