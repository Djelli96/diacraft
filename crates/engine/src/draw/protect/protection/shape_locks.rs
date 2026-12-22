/// The locks of one shape, in the order of [`Lock::ALL`]: on or off.
#[derive(Clone, Debug, PartialEq, Eq)]
    pub id: u32,
    pub on: [bool; 25],
}

impl ShapeLocks {
    /// Whether `lock` is on.
        Lock::ALL.iter().position(|l| *l == lock).and_then(|i| self.on.get(i)).copied().unwrap_or(false)
    }
}

