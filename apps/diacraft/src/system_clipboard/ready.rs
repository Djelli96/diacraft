
impl PendingOffer for Ready {
    fn poll(&mut self) -> Option<ShapesOffer> {
        self.0.take()
    }
}
