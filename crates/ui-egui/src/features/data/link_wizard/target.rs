
/// What a pair compares its data column with: the shape's text, its name, or its Shape Data field of a label.
#[derive(Clone, Debug, PartialEq, Eq)]
    Text,
    Name,
    Field(String),
}

impl Target {
    /// What the Shape Field list says of it.
        match self {
            Target::Text => "Shape text".to_owned(),
            Target::Name => "Shape name".to_owned(),
            Target::Field(label) => shown(label, NAME_CHARS),
        }
    }
}
