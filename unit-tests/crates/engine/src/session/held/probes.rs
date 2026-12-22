    /// Whether the count may be more than what is held, by anything.
    pub fn may_be_more(&self) -> bool {
        self.drifted || self.slack > 0
    }
}

