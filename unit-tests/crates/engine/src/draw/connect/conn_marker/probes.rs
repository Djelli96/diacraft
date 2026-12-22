    /// (the exact spelling names the row first), so `ROW_5` is not the point a term of `Row_5` stands for. A reference with no row is row 1.
    pub fn generation_of(&self, row: &RowName) -> u8 {
        let wanted = if *row == RowName::Default { &RowName::Number(1) } else { row };
        self.terms.iter().find(|t| t.row == *wanted).map_or(0, |t| t.generation)
    }
