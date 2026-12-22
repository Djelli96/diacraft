    /// The value of `key`, if it is held, without counting it as looked at.
    pub fn peek(&self, key: &str) -> Option<&V> {
        self.held.get(key).map(|slot| &slot.value)
    }
