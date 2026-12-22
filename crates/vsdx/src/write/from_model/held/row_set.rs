
/// The rows of the relationships of one source, in the order they are written, with the `Id`s in use (ASCII case-insensitively) and the walk that makes a new one.
#[derive(Default)]
    pub rows: Vec<RelRow>,
    ids: HashMap<String, usize>,
    n: u32,
}

impl RowSet {
    /// The rows of the model's `rows`, the first of each `Id`: OPC knows one row by an `Id`, and a second is not written.
        let mut set = RowSet::default();
        for row in rows {
            set.push(RelRow { id: row.id.to_string(), ty: row.kind.to_string(), target: row.target.to_string(), external: row.external });
        }
        set
    }

    /// Adds a row, unless its `Id` is in use. → whether it was added.
        crate::work::model_row();
        let key = row.id.to_ascii_lowercase();
        if self.ids.contains_key(&key) {
            return false;
        }
        self.ids.insert(key, self.rows.len());
        self.rows.push(row);
        true
    }

    /// The row with this `Id`.
        self.ids.get(&id.to_ascii_lowercase()).and_then(|at| self.rows.get(*at))
    }

    /// The least `rId` that is not in use and that no walk before gave: the walk goes up the numbers once, however many are asked for.
        loop {
            self.n = self.n.checked_add(1)?;
            crate::work::id_scan(1);
            let id = format!("rId{}", self.n);
            if !self.ids.contains_key(&id.to_ascii_lowercase()) {
                return Some(id);
            }
        }
    }

    /// Adds a row of a new `Id`. → the `Id`.
        let id = self.fresh_id()?;
        self.push(RelRow { id: id.clone(), ty: ty.to_owned(), target: target.to_owned(), external });
        Some(id)
    }

    /// Takes out every row `goes` says goes, in one pass.
        let rows = std::mem::take(&mut self.rows);
        self.ids.clear();
        for row in rows {
            if !goes(&row) {
                self.ids.insert(row.id.to_ascii_lowercase(), self.rows.len());
                self.rows.push(row);
            }
        }
    }

    /// The first row of this type that leads to a part inside the package.
