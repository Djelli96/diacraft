/// The most rows of `Character` or `Paragraph` that a text names: the numbers 0 to 65,535, all a reader takes.
const MAX_ROWS: usize = 65_536;

        let mut index = HashMap::new();
        index.insert(base.clone(), 0);
        Rows { index, list: vec![base] }
    }

    /// The row of `key`: made when there is none and there is room for it; `None` when there is neither.
        if let Some(row) = self.index.get(&key) {
            return Some(*row);
        }
        if self.list.len() >= MAX_ROWS {
            return None;
        }
        let row = u32::try_from(self.list.len()).ok()?;
        self.index.insert(key.clone(), row);
        self.list.push(key);
        Some(row)
    }
}

