/// What the comparison found.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ContentDiff {
    pub shown: Vec<Difference>,
    /// How many differences there are, exactly.
    pub count: u64,
}

impl ContentDiff {
    /// Whether the two have the same content.
    pub fn same(&self) -> bool {
        self.count == 0
    }
}

