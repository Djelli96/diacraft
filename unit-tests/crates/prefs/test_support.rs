    /// The text of `config.toml` as it is now.
    pub fn config_text(&self) -> Option<String> {
        self.state().config.clone()
    }

    /// Sets the text of `config.toml` as if another program had written it.
    pub fn set_config(&self, text: &str) {
        self.state().config = Some(text.to_owned());
    }

    /// Sets `file` as if another program had written it.
    pub fn put_file(&self, file: &FileName, bytes: &[u8]) {
        self.state().files.insert(file.clone(), bytes.to_vec());
    }

    /// From now on every write fails with `why`, as a full or forbidden storage would.
    pub fn refuse_writes(&self, why: &str) {
        self.state().refuse = Some(why.to_owned());
    }

    /// Lets writes succeed again.
    pub fn allow_writes(&self) {
        self.state().refuse = None;
    /// Whether there is anything to tell the person.
    pub fn has_problems(&self) -> bool {
        !self.notes.is_empty()
    }
    /// The store with `zone` as the time zone a row's time is told in, in place of the machine's (a test pins one, so that its labels do not depend on the machine).
    #[must_use]
    pub fn with_zone(mut self, zone: TimeZone) -> RecentStore {
        self.zone = Some(zone);
        self
    }

    /// Whether the list's file was written by a newer build: it is read as far as this one understands it and never written over, and the list lives for the run.
    pub fn is_newer(&self) -> bool {
        self.newer
    }
