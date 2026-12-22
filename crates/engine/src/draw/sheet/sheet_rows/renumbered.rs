/// What a call numbered again, as counts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Renumbered {
    /// The rows that took another number.
    pub rows: usize,
    /// The Geometry sections that took another number.
    pub sections: usize,
    /// The formulas written again with the new numbers.
    pub formulas: usize,
    /// The `Connect` rows that followed a connection point or went with it.
    pub connects: usize,
    /// The rows an instance took as its own before an insert in the middle of what it inherits, and the cells of them.
    pub copied_rows: usize,
    pub copied_cells: usize,
    pub work: Work,
}

impl Renumbered {
        Renumbered { rows, sections, formulas: followed.formulas, connects: followed.connects, work: followed.work, ..Renumbered::default() }
    }

    /// The same with the copy an insert took first.
        Renumbered { copied_rows: copy.map_or(0, |c| c.rows.len()), copied_cells: copy.map_or(0, |c| c.cells), ..self }
    }
}

