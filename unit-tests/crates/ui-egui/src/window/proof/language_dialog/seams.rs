    /// The tag the window marks. For tests and agents.
    pub fn language_dialog_chosen(&self) -> Option<&str> {
        self.ui.proof.language_dialog.as_ref().and_then(|d| d.chosen.as_deref())
    }
