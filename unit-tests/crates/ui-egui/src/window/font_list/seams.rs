    /// Whether a scan was started and has not answered yet.
    pub fn scanning(&self) -> bool {
        self.waiting.is_some()
    }
