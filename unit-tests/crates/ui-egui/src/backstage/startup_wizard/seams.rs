    /// Whether a real File > New operation is running; the user may cancel it before installation.
    pub fn wizard_working(&self) -> bool {
        self.ui.new_page.wizard.as_ref().is_some_and(|setup| setup.job.is_some())
    }

