    /// Autolink After Refresh.
    pub(crate) autolink: bool,
    /// When, by the window's clock, the window last asked which data sets are due.
}

impl RefreshState {
    /// Whether a box or a question of refreshing is on the screen, or the browser's chooser is open.
    pub(crate) fn is_open(&self) -> bool {
        self.dialog.is_some()
            || self.run.as_ref().is_some_and(|run| !run.asking.is_empty())
            || !self.failures.is_empty()
            || self.web.is_some()
            || self.configure.is_open()
            || self.conflicts.is_open()
    }

    /// Whether a question or a box of an unreadable data set, which stand over the Refresh Data box, is up.
        self.run.as_ref().is_some_and(|run| !run.asking.is_empty()) || !self.failures.is_empty()
    }
}

