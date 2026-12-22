/// The headings of the New page, in order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]

    /// The heading's words.
    pub const fn heading(self) -> &'static str {
        match self {
            NewTab::Personal => "Personal",
            NewTab::Templates => "Templates",
            NewTab::Featured => "Featured",
            NewTab::Samples => "Sample Diagrams",
        }
    }

    /// Whether the heading has anything behind it: Personal needs a folder of the person's own templates, which the window has no setting for yet.
