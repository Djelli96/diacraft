
impl<T> PendingAnswer<T> for Known<T> {
    fn poll(&mut self) -> Option<T> {
        self.0.take()
