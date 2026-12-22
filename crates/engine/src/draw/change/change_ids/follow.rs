}

impl Follow {
    /// Makes the formula of a cell of the shape at `at` that was read before the change name the changed shapes by their new `ID`s and names.
        let FormulaSlot::Local(formula) = &cell.formula else { return };
        let peers = at.path.split_last().and_then(|(_, parent)| self.reached.get(parent));
        if let Some(source) = followed(&formula.source, self.page, &self.map, &self.names, peers, self.reached.get(&Vec::new())) {
            cell.formula = Cell::with_formula(&source, None).formula;
        }
    }
}

