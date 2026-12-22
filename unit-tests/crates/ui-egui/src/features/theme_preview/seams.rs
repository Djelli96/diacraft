    /// Makes the copies on the calling thread, at once.
    pub(crate) fn make_inline(&mut self) {
        self.inline = true;
        self.worker = None;
        self.pending = None;
    }

    /// Makes the copies on a thread of their own that waits for `hold` to open before it makes one.
    pub(crate) fn set_hold(&mut self, hold: Arc<PreviewHold>) {
        self.inline = false;
        self.worker = None;
        self.pending = None;
        self.hold = Some(hold);
    }
