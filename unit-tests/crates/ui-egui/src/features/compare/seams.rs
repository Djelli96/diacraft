    /// Whether a comparison is being made, or a file is being chosen for one.
    pub fn comparing_now(&self) -> bool {
        let c = &self.ui.compare;
        c.job.is_some() || c.pending.is_some() || c.browse.is_some() || c.save.is_some() || c.want_save || c.want_browse
    }
