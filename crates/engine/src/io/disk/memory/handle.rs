    /// The process's ledger, or a `static` ledger of a unit test.
    Static(&'static Ledger),
    /// A ledger of its own (`Budget::private`), kept alive by every hold, reservation and session that is on it. Only a test makes one.
    Shared(Arc<Ledger>),
}

impl Deref for Handle {
    type Target = Ledger;

    fn deref(&self) -> &Ledger {
        match self {
            Handle::Static(ledger) => ledger,
            Handle::Shared(ledger) => ledger,
        }
    }
}

impl From<&'static Ledger> for Handle {
    fn from(ledger: &'static Ledger) -> Handle {
        Handle::Static(ledger)
    }
}

