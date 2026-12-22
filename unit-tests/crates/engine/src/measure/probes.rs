    /// Whether the faces are in hand.
    pub fn is_ready(&self) -> bool {
        self.0.ready.get().is_some()
    }

    /// Whether `other` holds the same faces: a clone of this one.
    pub fn same_as(&self, other: &SharedFonts) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
