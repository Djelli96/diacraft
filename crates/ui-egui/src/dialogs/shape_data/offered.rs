}

impl Offered {
    /// The type `kind` names, or a string's for a type the engine does not list.
        self.types.iter().find(|t| t.id == kind).or_else(|| self.types.iter().find(|t| t.id == "string"))
    }

    /// The controls that apply to a field of the type `kind`.
        self.type_of(kind).map_or_else(Live::default, |t| t.live)
    }
}

