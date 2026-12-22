/// What an offer is of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
    /// A shape extension line (`extend.rs`).
    Extension(Extension),
}

impl Kind {
    /// What a hit on it is told as.
        match self {
            Kind::Extension(kind) if kind.is_place() => Target::ExtensionPoint,
            Kind::Extension(_) => Target::Extension,
        }
    }

    /// How far it pulls, in screen pixels.
        match self {
            Kind::Extension(_) => strength.extensions,
        }
    }
}
