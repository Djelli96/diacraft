    /// The file the question is about, while it is on the screen.
    pub fn bin_question_file(&self) -> Option<&Path> {
    /// The file the second question is about, while it is on the screen.
    pub fn bin_warning_file(&self) -> Option<&Path> {
        self.binning.warning.as_ref().map(|warning| warning.path.as_path())
    }

    /// Whether a file is on its way to the bin.
    pub fn binning_now(&self) -> bool {
        self.binning.moving.is_some()
    }
