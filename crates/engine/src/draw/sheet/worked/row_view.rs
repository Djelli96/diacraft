}

impl<'r, 'a> RowView<'r, 'a> {
    /// The cell `name` of the row as the resolver found it, `None` when the row has none.
    pub fn found(&self, name: &str) -> Option<&'r Resolved<'a>> {
        self.row.cells.iter().find(|(n, _)| n.as_str() == name).map(|(_, r)| r)
    }

    /// The address of the row's cell `name`.
    fn addr(&self, name: &CellName) -> CellAddr {
        CellAddr { section: Some(self.section.clone()), row: Some(self.row.key.clone()), cell: name.clone() }
    }

    pub fn number(&self, name: &str) -> Option<f64> {
        let (cell, found) = self.row.cells.iter().find(|(n, _)| n.as_str() == name)?;
        self.worked.number_of(self.sheet, &self.addr(cell), found)
    }

    pub fn text(&self, name: &str) -> Option<String> {
        let (cell, found) = self.row.cells.iter().find(|(n, _)| n.as_str() == name)?;
        self.worked.text_of(self.sheet, &self.addr(cell), found)
    }

    /// The unit of the cell: the one on the cell that holds its value, and for a cell that holds no saved value the one on the cell that holds its formula.
    pub fn unit(&self, name: &str) -> Option<&'a str> {
        let found = self.found(name)?;
        match found.value.cell {
            Some(cell) => cell.unit.as_deref(),
            None => found.formula.cell.and_then(|c| c.unit.as_deref()),
        }
    }

    /// The key of the row.
    pub fn key(&self) -> &'r RowKey {
        &self.row.key
    }
}

