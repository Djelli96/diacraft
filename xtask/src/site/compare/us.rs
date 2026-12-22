/// The DiaCraft cell of a row.
#[derive(Debug, Clone, PartialEq, Eq)]
    /// Computed from the checklist rows the row names, in the data's order.
    Checklist { value: Value, items: Vec<(String, Score)> },
    /// A row that names no checklist row: the value and the document it was read from.
    Manual { value: Value, source: String, note: String },
}

impl Us {
        match self {
            Self::Checklist { value, .. } | Self::Manual { value, .. } => *value,
        }
    }
}

