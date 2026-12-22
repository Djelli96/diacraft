
/// The spaces a part is in or is aimed at: one, or for a double-pole breaker one and the next of its column.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
    /// The lower space number.
    pub first: u32,
    pub double: bool,
}

impl Place {
    /// The space numbers, the lower first.
        [Some(self.first), self.double.then(|| self.first.saturating_add(2))].into_iter().flatten()
    }
}
