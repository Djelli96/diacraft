
/// How many rows and how many columns the dialog opens with.
const START_ROWS: &str = "2";
const START_COLUMNS: &str = "3";

/// The spacing the rows open with, in drawing inches: half an inch, or 10 mm on a metric page.
const START_ROW_SPACING_US: f64 = 0.5;
const START_ROW_SPACING_METRIC: f64 = 10.0 / 25.4;

/// The spacing the columns open with, in drawing inches: an inch, or 25 mm on a metric page.
const START_COLUMN_SPACING_US: f64 = 1.0;
const START_COLUMN_SPACING_METRIC: f64 = 25.0 / 25.4;

/// What the fields hold.
#[derive(Clone, Debug, PartialEq)]
}

impl Draft {
    /// What the dialog opens with, the spacings in `unit` (`metric`: on a metric page).
        let spacing = |us: f64, metric_value: f64| length_text(if metric { metric_value } else { us }, unit);
        Self {
            rows: START_ROWS.to_owned(),
            columns: START_COLUMNS.to_owned(),
            row_spacing: spacing(START_ROW_SPACING_US, START_ROW_SPACING_METRIC),
            column_spacing: spacing(START_COLUMN_SPACING_US, START_COLUMN_SPACING_METRIC),
            edges: false,
            match_rotation: false,
        }
    }
}

