    /// A session on a **budget of its own** (`crate::memory::Budget::private`), for the tests of a process that runs many of them (`cargo test` of the engine's `it` binary runs every test in one
    /// process: the process's budget is one, and a stencil that one test opens, or a file that another reads, would be charged to all). What the session holds, and the reads it makes, are counted in
    /// its own budget and in no other; a session made beside it to share its memory is [`Session::with_budget`] of `session.budget().clone()`. Test support (the `test-support` feature).
    pub fn isolated() -> Session {
        Session::with_budget(crate::memory::Budget::private())
    }

    /// Start an isolated test with a specified model, fresh history and the session's standard stencils, **on a memory budget of its own** (`Session::isolated`).
    /// Geometry and rendering fixtures can fix the paper and units independently of the regional New command.
    pub fn with_test_document(doc: Document) -> Result<Session> {
        Session::with_test_document_on(crate::memory::Budget::private(), doc)
    }

    /// [`Session::with_test_document`] **on `budget`**: the window's tests make theirs on the process's (`Budget::process`), as the program's session is, and the tests that share a
    /// process make a budget of their own.
    pub fn with_test_document_on(budget: crate::memory::Budget, doc: Document) -> Result<Session> {
        let mut session = Session::with_budget(budget);
        session.replace_document("test fixture", doc)?;
        Ok(session)
    }

    }

    /// Makes the rule of [`Session::set_follow_double`] say that it put the drawing back as it was.
    pub(crate) fn set_master_update_caps(&mut self, caps: crate::master_window::UpdateCaps) {
        self.master_update_caps = caps;
    }

    pub fn set_history_limits(&mut self, steps: usize, bytes: u64) {
        if let Some(state) = self.state.as_mut() {
            state.history.set_limits(steps, bytes);
            let cut = state.history.take_cut();

    /// Publish the current work. A builder that can finish early may offer a Stop button
    /// for the duration of that phase. Headless commands have no window to update.
        if let Some(progress) = &self.wizard_progress {
            progress.report(message, can_stop);
        }
    }
