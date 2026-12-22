    /// Which columns are ticked.
    Columns(Vec<bool>),
    /// Which rows are ticked, and the words of those the list shows.
    Rows {
        ticked: Vec<bool>,
        listed: Vec<String>,
    },
    Range(RangeBox),
}

impl Boxed {
        match self {
            Boxed::Columns(_) => "columns",
            Boxed::Rows { .. } => "rows",
            Boxed::Range(_) => "range",
        }
    }

        match self {
            Boxed::Columns(_) => "Select Columns",
            Boxed::Rows { .. } => "Select Rows",
            Boxed::Range(_) => "Select Custom Range",
        }
    }
}

