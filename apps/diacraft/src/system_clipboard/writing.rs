
impl PendingPut for Writing {
    fn poll(&mut self) -> Option<Result<Written, String>> {
        self.0.poll().map(said)
    }

    fn cancel(&mut self) {
        self.0.cancel();
    }
}

