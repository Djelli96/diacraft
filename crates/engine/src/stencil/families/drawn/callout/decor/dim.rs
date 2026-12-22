/// What a design is made at: its box and the units to an inch of the page (all in drawing units).
#[derive(Clone, Copy, Debug)]
    pub width: f64,
    pub height: f64,
    pub units: f64,
}

impl Dim {
    /// `n` recipe pixels, in drawing units.
        n * PIXEL * self.units
    }

    /// `n` recipe pixels, as a number in a formula.
