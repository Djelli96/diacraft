
/// What `shape.glow` writes: a size in points, a colour, a transparency in percent.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
    pub colour: Option<Rgb>,
    pub size: Option<f64>,
    pub transparency: Option<f64>,
}

impl GlowFormat {
    /// "No Glow": the size alone (the colour stays).
        GlowFormat { colour: over.colour.or(self.colour), size: over.size.or(self.size), transparency: over.transparency.or(self.transparency) }
    }
}

