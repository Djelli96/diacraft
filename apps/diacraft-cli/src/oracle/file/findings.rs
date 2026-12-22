        Findings {
            cells: BTreeMap::new(),
            cells_unlisted: CellTally::default(),
            calls: Calls::default(),
            errors: BTreeMap::new(),
            units: BTreeMap::new(),
            values: BTreeMap::new(),
            triggers: BTreeMap::new(),
            cached_formula_cells: 0,
            glued_connectors: 0,
            reserved_user_rows: BTreeMap::new(),
        }
    }
}

