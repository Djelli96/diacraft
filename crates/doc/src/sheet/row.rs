
/// A row of a section.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Row {
    /// `N`, in a section keyed by name.
    pub name: Option<Arc<str>>,
    /// `IX`, in a section keyed by index. An absent `IX` is the number of rows before this one:
    /// the reader gives the row that number, so it is a key like any other.
    pub ix: Option<u32>,
    /// `LocalName`: the localised name beside the universal `N`.
    pub local_name: Option<Arc<str>>,
    /// `T`: the row type, in `Geometry` and `Connection` (`MoveTo`, `LineTo`, ...). Verbatim: a type no spec lists is kept.
    pub row_type: Option<Arc<str>>,
    /// `Del`: the row is deleted here, so its inherited values are not.
    pub del: bool,
    pub cells: Cells,
    pub raw: RawAttrs,
    pub passthrough: Passthrough,
    /// The row's ODF data (a glue point held exactly, a paragraph or run's automatic style name) and the VSDX elements and unknown `.diacraft` content it
        let mut row = Row { ix: Some(ix), row_type: kind.map(Arc::from), ..Row::default() };
        for (name, cell) in cells {
    pub fn put_cell(&mut self, name: &CellName, cell: Cell) -> Result<Option<Cell>, DocError> {
        put(&mut self.cells, &mut self.passthrough, name, cell, CellPlace::Row(""))
    }

    /// The row's key in a section called `section`: by `N` where the section is keyed by name, by `IX` where it is keyed by
    /// index, and by `N` when there is one in a section keyed either way. `None` for a row with
    /// neither.
    pub fn key(&self, section: &str) -> Option<RowKey> {
        let by_name = || self.name.as_ref().map(|n| RowKey::Name(Arc::clone(n)));
        let by_index = || self.ix.map(RowKey::Ix);
        match keying(section) {
            Keying::Indexed => by_index().or_else(by_name),
            Keying::Named | Keying::Either => by_name().or_else(by_index),
        }
    }

        let by_name = |name: &str| self.name.as_deref() == Some(name);
        let by_index = |ix: u32| self.ix == Some(ix);
        match (keying, key) {
            (Keying::Indexed, RowKey::Ix(ix)) => by_index(*ix),
            (Keying::Indexed, RowKey::Name(n)) => self.ix.is_none() && by_name(n),
            (_, RowKey::Name(n)) => by_name(n),
            (_, RowKey::Ix(ix)) => self.name.is_none() && by_index(*ix),
        }
    }
}

