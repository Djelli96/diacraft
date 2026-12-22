/// What an element stands in: the style and the map it inherits, and what its percentages are of.
#[derive(Clone)]
    pub style: Style,
    /// From the element's parent's user units to viewport pixels.
    pub map: Affine,
    pub frame: Frame,
}

impl Context {
    /// The frame with the letter size of `style`.
