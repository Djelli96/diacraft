impl Drop for ConnectionSlot {
    fn drop(&mut self) {
        // Each acquisition makes exactly one slot, which cannot be cloned.
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

