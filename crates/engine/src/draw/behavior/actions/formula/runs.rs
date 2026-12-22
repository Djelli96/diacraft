/// What an item whose formula can run does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
    /// The formula is the one call `DOCMD(n)`.
    Command(Effect),
    /// The formula sets cells, and may call `DOCMD(n)` beside that.
    Cells,
}

impl Runs {
        match self {
            Runs::Command(effect) => effect,
            Runs::Cells => Effect::SetCells,
        }
    }
}

