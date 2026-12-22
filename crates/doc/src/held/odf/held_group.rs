///
/// **A group is only a grouping**. A shape's `held` list may hold several values of one group, and each carries its own stamp
/// all, the union of what its values rest on: **the reader of a file stamps a value by the spec's list for that value, never by a group's.** `LineWeight`
/// is in one group only, `LineEnds`, for the width of DiaCraft's own marker that no size class matches: a foreign marker's width and a dash's lengths are
/// their own, so a weight edit leaves both right.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HeldGroup {
    /// `draw:fill` as `gradient`, `hatch` or `bitmap`, its names and parameters, `draw:opacity-name`: the gradient stops are the rows of `FillGradient`.
    Fill,
    /// A dash DiaCraft did not write and `draw:stroke-linejoin`.
    Line,
    /// A marker DiaCraft did not write at either end, with its width and centre flag.
    LineEnds,
    /// The shadow attributes the table does not map.
    Shadow,
    /// The text area's alignment (`justify`), padding as one attribute and writing mode.
    Text,
    /// A shear and the extra terms of `draw:transform`, and the form a circle or ellipse given by its centre was written in. **Not stamped**: these are
    /// judged by the shape's pose on the page through every enclosing group, so a value of this group has no stamp and the group stamps no cell.
    Frame,
    Glue,
    /// The kept `draw:enhanced-geometry`, whole: its stamp is rows, the `Geometry` sections and the `User` rows `ODFEq<i>`, and no cell.
    Geometry,
}

impl HeldGroup {
    /// [`HeldGroup::Frame`]**, which is not stamped. A value's own stamp covers the cells the spec names for it, which may be fewer.
    ///
    /// A stamp covers the shape's own sheet: the cells of an enclosing group, and the page's, are for the caller to mix in.
    pub fn cells(self) -> &'static [&'static str] {
        match self {
            // `FillForegnd` is the colour of a hatch read as `FillPattern` 1, which a colour set on it makes solid; the opacity name rests on `FillForegndTrans`; and a fill's
            // `FillGradientAngle`, the angle of a linear or axial gradient's stand-in, which the `.odg` reader's fill stamp covers.
            HeldGroup::Fill => &["FillPattern", "FillGradientEnabled", "FillGradientDir", "FillGradientAngle", "FillForegnd", "FillForegndTrans"],
            // The join rests on `LineCap` and `draw:stroke="dash"` on `LinePattern`; a foreign dash is written as held on every save, beside the `draw:stroke` a `LinePattern` of 0 or 1 writes.
            HeldGroup::Line => &["LineCap", "LinePattern"],
            // `LineWeight` is for the width of DiaCraft's own marker that no size class matches, which the splice writer names again on a weight edit.
            HeldGroup::LineEnds => &["BeginArrow", "BeginArrowSize", "EndArrow", "EndArrowSize", "LineWeight"],
            HeldGroup::Shadow => &["ShdwPattern", "ShapeShdwType", "ShdwForegnd", "ShdwForegndTrans", "ShapeShdwOffsetX", "ShapeShdwOffsetY"],
            HeldGroup::Text => &["VerticalAlign", "TopMargin", "BottomMargin", "LeftMargin", "RightMargin", "TextDirection"],
            // The pose of the shape and of every group around it says whether a frame value is good: no cell of the shape is stamped for it.
            HeldGroup::Frame => &[],
            HeldGroup::Glue => &[],
            HeldGroup::Geometry => &[],
        }
    }

    pub fn sections(self) -> &'static [&'static str] {
        match self {
            HeldGroup::Fill => &["FillGradient"],
            HeldGroup::Geometry => &["Geometry"],
            HeldGroup::Line | HeldGroup::LineEnds | HeldGroup::Shadow | HeldGroup::Text | HeldGroup::Frame | HeldGroup::Glue => &[],
        }
    }
