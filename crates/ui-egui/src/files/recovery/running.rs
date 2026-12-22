
/// One removal that runs: it counts itself out when its thread ends, or when the thread could not start.

impl Drop for Running {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::AcqRel);
    }
}

