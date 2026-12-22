
/// The Character tab's Spacing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
        if points > 0.0 {
            Spacing::Expanded
        } else if points < 0.0 {
            Spacing::Condensed
        } else {
            Spacing::Normal
        }
    }
}
