/// Which of a shape's two paths is sketched: each wobbles on its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Channel {
    /// The line (channel 0), by `SketchLineChange`.
    Stroke,
    /// The fill outline (channel 1), by `SketchFillChange`.
    Fill,
}

impl Channel {
