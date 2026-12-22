
/// Says a request is answered when it is let go, an answer or none.

impl Drop for Told {
    fn drop(&mut self) {
        if let Some(done) = self.0.take() {
            // A caller's word that panics is the caller's.
            let _ = catch_unwind(AssertUnwindSafe(done));
        }
    }
