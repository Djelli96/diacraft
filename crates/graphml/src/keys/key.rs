pub(crate) struct Key {
    /// What its values are called: the name programs use, else its id.
    pub(crate) label: Arc<str>,
    pub(crate) holds: Holds,
    pub(crate) default: Option<Value>,
}

impl Key {
    pub(crate) fn is_of(&self, domain: Domain) -> bool {
        self.domain == domain || self.domain == Domain::All
    }

    /// Whether the key holds the texts called `name`.
        self.holds == Holds::Values(Kind::Text) && self.label.eq_ignore_ascii_case(name)
    }
}

