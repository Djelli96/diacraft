/// The rows a new part is given for its shapes, in order, with their ids, and the shapes written in its place when a `Rel` was given or changed.
#[derive(Default)]
    pub rows: Vec<(String, Lead)>,
    pub shapes: Option<ShapeList>,
}

impl Carried {
    /// The parts inside the package the rows lead to, folded.
        self.rows.iter().filter(|(_, lead)| !lead.external).map(|(_, lead)| fold(&lead.target))
    }
}

