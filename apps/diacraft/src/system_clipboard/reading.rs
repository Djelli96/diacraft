
impl PendingOffer for Reading {
    fn poll(&mut self) -> Option<ShapesOffer> {
        self.0.poll().map(|answer| answer.unwrap_or_else(offer_of))
    }
}

