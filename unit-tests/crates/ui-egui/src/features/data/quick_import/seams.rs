    /// Whether a chooser is open or the phases are running.
    pub(crate) fn working(&self) -> bool {
        self.file.choosing() || self.stage == Stage::Running
