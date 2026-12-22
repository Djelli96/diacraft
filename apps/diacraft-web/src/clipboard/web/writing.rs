
impl PendingPut for Writing {
    fn poll(&mut self) -> Option<Result<Written, String>> {
        self.0.try_borrow_mut().ok().and_then(|mut slot| slot.take())
    }

    /// A write the browser has begun cannot be called back: a newer copy goes on top of it.
    fn cancel(&mut self) {}
}

