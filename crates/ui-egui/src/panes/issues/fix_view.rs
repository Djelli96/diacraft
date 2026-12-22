/// The one fix an issue offers (`process.issues`' `fix`).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct FixView {
    pub action: String,
    pub command: String,
    pub params: Value,
}

impl FixView {
    /// The button's words.
        match self.action.as_str() {
            "delete_connector" => "Delete Connector",
            "select_both" => "Select Both",
            _ => "Fix",
        }
    }
}

