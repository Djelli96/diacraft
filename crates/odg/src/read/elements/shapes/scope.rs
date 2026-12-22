/// What reading one page's shapes keeps as it goes: the numbering, the ids connectors name, the index, and the `Connect` rows.
pub(crate) struct Scope<'a, 't> {
    /// The glue DiaCraft's data carries for ends glued to a connector: put among `connects` once the page's shapes are numbered and read, those whose
    /// target the page holds.
}

impl Scope<'_, '_> {
    /// The `ID`s the page's modelled shapes have.
        let numbers = self.numbers;
        self.modelled.get_or_insert_with(|| numbers.values().filter(|n| n.modelled).map(|n| n.id).collect())
    }
}

