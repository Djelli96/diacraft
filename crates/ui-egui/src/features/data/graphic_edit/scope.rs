/// Which shapes an Edit Data Graphic change is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
    /// Every shape that has the data graphic.
    All,
    /// The shapes selected when the dialog opened: they get a copy of the data graphic.
    Selected,
}

impl Scope {
        match self {
            Scope::All => "all",
            Scope::Selected => "selected",
        }
    }
}

