/// The wizard and the question, while they are open.
#[derive(Default)]
}

impl LinkDataState {
    /// Whether the wizard or the question is on the screen.
    pub(crate) fn is_open(&self) -> bool {
        self.wizard.is_some() || self.question.is_some()
    }
}

