
/// What may still be spent on work that a drawing can make repeat: matching selectors, or reading its elements again.
    max: u64,
    /// What a refusal says there was too much of.
    what: &'static str,
}

impl Budget {
    /// The budget of selector tests.
        Budget { used: 0, max, what: "style rule tests" }
    }

    /// The budget of the bytes read as elements are drawn.
        Budget { used: 0, max, what: "bytes of elements read over" }
    }

        self.used = self.used.saturating_add(n);
        if self.used > self.max {
            return Err(ReadError::TooLarge { what: self.what, limit: self.max });
        }
        Ok(())
    }
}

