/// What a master that is a line end holds, counted before it is built.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Survey {
    /// Shapes of the master, a group's members counted.
    pub shapes: usize,
    pub rows: usize,
    /// The master's `PatternFlags`.
    pub flags: u32,
    /// The master's `ID`.
    pub master: u32,
}

impl Survey {
    /// Whether the end is scaled with the drawing (`PatternFlags` 1024): it keeps the master's own size and ignores the line's weight.
    pub(crate) fn scaled(&self) -> bool {
        self.flags & SCALED != 0
    }
}

