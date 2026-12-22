/// One piece of a run, written as one record: its reference point, its UTF-16 units and their advances, all in the run's units, and its
/// cell in device pixels, the record's `Bounds`, kept so that the run drawn again over a see-through fill has the same.
}

impl Piece {
    /// The sum of the advances, in the run's units: the cell's length along the baseline. A pair's second unit adds its 0.
        self.advances.iter().fold(0i64, |sum, a| sum.saturating_add(i64::from(*a)))
    }
}

