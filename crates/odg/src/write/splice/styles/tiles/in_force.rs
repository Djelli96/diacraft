}

impl Drop for InForce {
    fn drop(&mut self) {
        let before = std::mem::take(&mut self.before);
        TILES.with(|t| {
            if let Ok(mut t) = t.try_borrow_mut() {
                *t = before;
            }
        });
    }
}

