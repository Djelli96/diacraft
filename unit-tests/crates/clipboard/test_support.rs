    /// Whether the time the request was given has passed since it was started. The request may still run.
    pub fn overdue(&self) -> bool {
        self.deadline.is_some_and(|deadline| Instant::now() >= deadline)
    }
}
