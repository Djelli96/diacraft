    /// How many fields hold an edit that is not finished. For tests.
    pub fn open_edits(&self) -> usize {
        self.edits.len()
    }
}
