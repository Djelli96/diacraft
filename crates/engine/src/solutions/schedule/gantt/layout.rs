/// A primary scale cell: 6.3291 mm (the frame's `User.Scalar`).
const CELL: f64 = 6.3291 / 25.4;
}

impl Layout {
    /// A primary unit is one cell wide: a day is a cell over the days in the unit.
        let span = days_between(chart.options.start, chart.options.end).max(1) as f64;
        let per_day = CELL / chart.options.primary.days();
        Layout {
            start: chart.options.start,
            per_day,
            scale_left: data_width(),
            scale_width: span * per_day,
            height: HEADER + ROW * chart.tasks.len() as f64,
        }
    }

    /// The x of the start of `date`, from the frame's left.
        self.scale_left + days_between(self.start, date) as f64 * self.per_day
    }

        self.scale_left + self.scale_width
    }

    /// The y of the middle of the row of task `k`, from the frame's top (downwards).
