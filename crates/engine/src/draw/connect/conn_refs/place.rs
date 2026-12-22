
/// A row as it stands after the change: its `IX` (the number `ToPart` is 100 plus and `Connections.X<n>` names less one), and its name when it has one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    pub index: u32,
    pub name: Option<String>,
}

impl Place {
    /// How a formula names the row: by its name when it has one, else by its number.
        match &self.name {
            Some(name) => RowName::Name(name.clone()),
            None => RowName::Number(row_number(self.index).unwrap_or(0)),
        }
    }
}
