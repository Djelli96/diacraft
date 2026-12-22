impl Drop for Snapshot {
    fn drop(&mut self) {
        let mut live = self.0.lock();
        if let Some(doc) = live.snapshots.pop() {
            live.model = live.model.saturating_sub(Released::new().release(&doc).bytes);
            // The routing function may still own a reference to this version as the guard is dropped.
            live.exact = false;
        }
    }
}

