/// The paint and the text settings an element passes to the elements inside it.
#[derive(Clone, Debug)]
}

impl Default for Style {
    /// SVG's initial values.
    fn default() -> Style {
        Style {
            fill: Paint::Colour([0, 0, 0]),
            fill_shown: true,
            fill_rule: FillRule::NonZero,
            stroke: Paint::None,
            stroke_shown: true,
            stroke_width: 1.0,
            dashes: Vec::new(),
            dash_offset: 0.0,
            cap: Cap::Butt,
            join: Join::Miter,
            miter: 4.0,
            visible: true,
            font_size: 16.0,
            bold: false,
            anchor: Anchor::Start,
        }
    }
}
