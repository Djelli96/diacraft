
impl PendingOffer for Reading {
    fn poll(&mut self) -> Option<ShapesOffer> {
        self.0.try_borrow_mut().ok().and_then(|mut slot| slot.take())
    }
}

