}

impl Cursor {
    /// The offset of the next `n` bytes, which are then passed.
        let here = self.at;
        let end = here.checked_add(n)?;
        if end > self.len {
            return None;
        }
        self.at = end;
        Some(here)
    }

    /// As `take`, only when `flags` has `bit`.
