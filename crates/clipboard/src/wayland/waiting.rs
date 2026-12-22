
/// Says a call has ended when it is let go, a panic's unwinding included.

impl Drop for Waiting {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

