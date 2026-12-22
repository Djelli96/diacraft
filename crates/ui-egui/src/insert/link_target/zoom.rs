
/// One item of the Zoom list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
    /// The follow keeps the view's zoom.
    Default,
    /// The follow shows the page at this percentage.
    Percent(u16),
    /// A choice whose `ExtraInfo` has not been read: listed greyed.
    NotRead(&'static str),
}

        match self {
            Zoom::Default => "Default Zoom".to_owned(),
            Zoom::Percent(n) => format!("{n}%"),
            Zoom::NotRead(words) => words.to_owned(),
        }
    }

