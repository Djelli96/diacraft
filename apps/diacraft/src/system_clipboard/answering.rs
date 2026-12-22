
/// Paste Special's answer from the service's thread.

impl<T> PendingAnswer<T> for Answering<T> {
    fn poll(&mut self) -> Option<T> {
        self.0.poll().map(|answer| answer.unwrap_or_else(self.1))
    }
}

