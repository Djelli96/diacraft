
/// What a formula reaches beyond the cells of its own sheet that its text names.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Reach {
    /// A reference with a qualifier: `Sheet.4!PinX`, `ThePage!User.Row`.
    pub qualified: bool,
    pub dynamic: bool,
    /// Whether `TEXTWIDTH` or `TEXTHEIGHT` is called: it reads the page's scale, which is another sheet's.
    pub measures_text: bool,
}

impl Reach {
    /// Whether the formula reads anything beyond the unqualified cells it names.
        self.qualified || self.frame || self.dynamic || self.measures_text
    }
}

