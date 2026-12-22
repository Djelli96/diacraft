#[derive(Default)]
pub(crate) struct ConflictsState {
}

impl ConflictsState {
    /// Whether Select Matching Row is on the screen.
    pub(crate) fn is_open(&self) -> bool {
        self.matching.is_some()
    }
}

