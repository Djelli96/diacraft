/// One finding of the check as the pane keeps it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct FindingView {
    pub rule: String,
    pub severity: String,
    pub page: u32,
    pub page_name: String,
    pub shape: Option<u32>,
    pub row: Value,
    pub name: String,
    pub message: String,
    pub fix: String,
}

impl FindingView {
    /// What the item says: the shape's name and its page, or the page's name.
        match self.shape {
            Some(_) => format!("{} ({})", diacraft_engine::shown(&self.name, 40), diacraft_engine::shown(&self.page_name, 24)),
            None => diacraft_engine::shown(&self.name, 40),
        }
    }

    /// Whether `key` names this finding.
        self.rule == key.rule && self.page == key.page && self.shape == key.shape && self.row == key.row
    }
}

