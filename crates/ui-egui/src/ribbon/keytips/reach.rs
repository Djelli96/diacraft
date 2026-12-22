    /// Nothing: a Mac desktop with KeyTips off, or a system none are built for.
    None,
    /// The Windows and Linux desktop: Alt and F10.
    Desktop,
    /// A Mac desktop: a tap of the key chosen, and never F10.
    Mac(MacKeyTips),
    /// A browser's page: the period chord, and Alt and F10 as the desktop only where they are `measured` safe.
    Browser { measured: bool },
}

impl Reach {
    /// Whether a tap of Alt and F10 show the boxes as on the desktop: there, and in a browser and kind of window measured safe.
        matches!(self, Reach::Desktop | Reach::Browser { measured: true })
    }
}

