const SWATCH_ITEM: &str = "data-legend.color-by-value-item";
const ICON_ITEM: &str = "data-legend.icon-item";
const TEXT_ITEM: &str = "data-legend.text-item";
/// What the mark of an entry is.
#[derive(Clone, Debug, PartialEq, Eq)]
    /// A square of this colour (`#rrggbb` or a colour of the theme).
    Swatch(String),
    Icon,
    /// No mark: the words alone.
    Text,
    /// A sample of a data bar: a swatch under a role of its own.
    Bar,
}

impl Mark {
        match self {
            Mark::Swatch(_) | Mark::Bar => SWATCH_ITEM,
            Mark::Icon => ICON_ITEM,
            Mark::Text => TEXT_ITEM,
        }
    }
}

