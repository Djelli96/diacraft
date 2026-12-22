}

impl Drop for Job {
    fn drop(&mut self) {
        self.progress.cancel();
    }
}

