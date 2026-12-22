    /// A gate that is closed.
    pub fn closed() -> Arc<PreviewHold> {
        Arc::new(PreviewHold { closed: Mutex::new(true), opened: Condvar::new() })
    }

    /// Lets the jobs the thread holds, and the ones that come, be run.
    pub fn open(&self) {
        *self.closed.lock().unwrap_or_else(PoisonError::into_inner) = false;
        self.opened.notify_all();
    }

    /// Holds the jobs that come.
    pub fn close(&self) {
        *self.closed.lock().unwrap_or_else(PoisonError::into_inner) = true;
    }
