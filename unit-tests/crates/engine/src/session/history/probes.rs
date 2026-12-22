    /// Whether older undo steps were let go for the bytes they hold.
    pub fn undo_was_cut(&self) -> bool {
        self.undo_cut
    }

    /// Whether older redo steps were let go for the bytes they hold.
    pub fn redo_was_cut(&self) -> bool {
        self.redo_cut
    }

