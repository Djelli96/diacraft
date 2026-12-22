    /// A threaded reader whose thread calls `hook` before each request it works on: a test holds the work back with it, and counts it.
    pub fn threaded_with(hook: Hook) -> SnapReader {
        SnapReader { hook: Some(hook), ..SnapReader::threaded() }
    }

    /// Whether a request is waiting for its answer.
    pub fn busy(&self) -> bool {
        !self.pending.is_empty()
    }
