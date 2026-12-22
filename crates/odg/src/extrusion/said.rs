/// What the markup of one shape says, for [`cells_of`].
pub(crate) struct Said<'a> {
    /// The value of an attribute of the geometry, or of the style's `draw:secondary-fill-color`.
    pub value: &'a dyn Fn(Name) -> Option<String>,
    /// The shape's fill colour, for sides that have none of their own.
    pub fill: Option<&'a str>,
    /// The shape's larger side, in inches.
    pub side: f64,
    /// The bevel heights that are in the depth, in inches.
    pub heights: f64,
}

        self.get(Ns::Draw, local).and_then(|text| plain_number(text.trim().trim_end_matches('%')))
    }
}

