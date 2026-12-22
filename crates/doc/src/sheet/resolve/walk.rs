}

impl<'a> Walk<'a> {
    /// Notes a cell on the way; true when it ends the search.
        self.met_a_cell = true;
        if self.first_value.is_none() && cell.value.is_some() {
            self.first_value = Some(Located { source: source.clone(), cell: Some(cell) });
        }
        if cell.ends_search() {
            self.stopper = Some(Located { source, cell: Some(cell) });
            return true;
        }
        false
    }

    /// A row or section deleted (`Del`) at a step after the sheet's own ends the walk (nothing below it is
    /// inherited). What the walk found before it stands (a cell of the sheet's own that holds a `V` has the last word, `Inh` or
    /// not): the answer is what was found, and `None` when it found no cell at all.
        Resolved {
            formula: self.stopper.unwrap_or_else(Located::nowhere),
            value: self.first_value.unwrap_or_else(Located::nowhere),
            on,
            rebind: self.rebind,
            default: self.default,
            listed: self.listed,
            warnings: self.warnings,
        }
    }
}

